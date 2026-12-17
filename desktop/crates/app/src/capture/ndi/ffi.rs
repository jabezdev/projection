use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::path::PathBuf;
use std::time::Duration;

use libloading::Library;

use super::{Feed, Frame, Runtime};

#[repr(C)]
struct Source {
    name: *const c_char,
    address: *const c_char,
}

#[repr(C)]
struct FindCreate {
    show_local_sources: bool,
    groups: *const c_char,
    extra_ips: *const c_char,
}

#[repr(C)]
struct RecvCreate {
    source: Source,
    color_format: c_int,
    bandwidth: c_int,
    allow_video_fields: bool,
    name: *const c_char,
}

#[repr(C)]
pub(super) struct VideoFrame {
    xres: c_int,
    yres: c_int,
    fourcc: u32,
    rate_n: c_int,
    rate_d: c_int,
    aspect: f32,
    format_type: c_int,
    timecode: i64,
    data: *const u8,
    stride: c_int,
    metadata: *const c_char,
    timestamp: i64,
}

const COLOR_BGRX_BGRA: c_int = 0;
const BANDWIDTH_HIGHEST: c_int = 100;
const FRAME_VIDEO: c_int = 1;
const FRAME_ERROR: c_int = 4;
const FOURCC_BGRA: u32 = u32::from_le_bytes(*b"BGRA");
const FOURCC_BGRX: u32 = u32::from_le_bytes(*b"BGRX");

type Initialize = unsafe extern "C" fn() -> bool;
type FindCreateFn = unsafe extern "C" fn(*const FindCreate) -> *mut c_void;
type FindWait = unsafe extern "C" fn(*mut c_void, u32) -> bool;
type FindSources = unsafe extern "C" fn(*mut c_void, *mut u32) -> *const Source;
type Destroy = unsafe extern "C" fn(*mut c_void);
type RecvCreateFn = unsafe extern "C" fn(*const RecvCreate) -> *mut c_void;
type Capture = unsafe extern "C" fn(*mut c_void, *mut VideoFrame, *mut c_void, *mut c_void, u32) -> c_int;
type FreeVideo = unsafe extern "C" fn(*mut c_void, *const VideoFrame);

pub struct Ndi {
    _library: Library,
    find_create: FindCreateFn,
    find_wait: FindWait,
    find_sources: FindSources,
    find_destroy: Destroy,
    recv_create: RecvCreateFn,
    recv_destroy: Destroy,
    capture: Capture,
    free_video: FreeVideo,
}

fn candidates() -> Vec<PathBuf> {
    let names: &[&str] = if cfg!(windows) { &["Processing.NDI.Lib.x64.dll"] } else { &["libndi.so.6", "libndi.so.5", "libndi.so"] };
    let mut paths = Vec::new();
    if let Some(folder) = std::env::var_os("NDILIB_REDIST_FOLDER") {
        paths.extend(names.iter().map(|n| PathBuf::from(&folder).join(n)));
    }
    paths.extend(names.iter().map(PathBuf::from));
    paths
}

impl Ndi {
    pub fn load() -> Result<Ndi, String> {
        let library = candidates()
            .into_iter()
            .find_map(|path| unsafe { Library::new(&path).ok() })
            .ok_or("The NDI runtime is not installed. Install NDI Tools from ndi.video (free), then restart PALTO.")?;
        unsafe {
            let symbol = |name: &[u8]| -> Result<*const c_void, String> {
                library.get::<*const c_void>(name).map(|s| *s).map_err(|_| format!("The installed NDI runtime is too old: {} is missing", String::from_utf8_lossy(&name[..name.len() - 1])))
            };
            let initialize: Initialize = std::mem::transmute(symbol(b"NDIlib_initialize\0")?);
            let ndi = Ndi {
                find_create: std::mem::transmute::<*const c_void, FindCreateFn>(symbol(b"NDIlib_find_create_v2\0")?),
                find_wait: std::mem::transmute::<*const c_void, FindWait>(symbol(b"NDIlib_find_wait_for_sources\0")?),
                find_sources: std::mem::transmute::<*const c_void, FindSources>(symbol(b"NDIlib_find_get_current_sources\0")?),
                find_destroy: std::mem::transmute::<*const c_void, Destroy>(symbol(b"NDIlib_find_destroy\0")?),
                recv_create: std::mem::transmute::<*const c_void, RecvCreateFn>(symbol(b"NDIlib_recv_create_v3\0")?),
                recv_destroy: std::mem::transmute::<*const c_void, Destroy>(symbol(b"NDIlib_recv_destroy\0")?),
                capture: std::mem::transmute::<*const c_void, Capture>(symbol(b"NDIlib_recv_capture_v2\0")?),
                free_video: std::mem::transmute::<*const c_void, FreeVideo>(symbol(b"NDIlib_recv_free_video_v2\0")?),
                _library: library,
            };
            if !initialize() {
                return Err("This computer's processor cannot run NDI".into());
            }
            Ok(ndi)
        }
    }
}

struct Receiver {
    runtime: &'static Ndi,
    instance: *mut c_void,
}

unsafe impl Send for Receiver {}

impl Drop for Receiver {
    fn drop(&mut self) {
        unsafe { (self.runtime.recv_destroy)(self.instance) }
    }
}

impl Feed for Receiver {
    fn next(&mut self, wait: Duration, on_frame: &mut dyn FnMut(Frame<'_>)) -> anyhow::Result<bool> {
        unsafe {
            let mut video = std::mem::zeroed::<VideoFrame>();
            match (self.runtime.capture)(self.instance, &mut video, std::ptr::null_mut(), std::ptr::null_mut(), wait.as_millis() as u32) {
                FRAME_VIDEO => {
                    let usable = !video.data.is_null() && video.xres > 0 && video.yres > 0 && video.stride >= video.xres * 4 && matches!(video.fourcc, FOURCC_BGRA | FOURCC_BGRX);
                    if usable {
                        let length = video.stride as usize * video.yres as usize;
                        on_frame(Frame { width: video.xres as u32, height: video.yres as u32, stride: video.stride as usize, data: std::slice::from_raw_parts(video.data, length) });
                    }
                    (self.runtime.free_video)(self.instance, &video);
                    Ok(usable)
                }
                FRAME_ERROR => anyhow::bail!("The NDI connection failed"),
                _ => Ok(false),
            }
        }
    }
}

impl Runtime for Ndi {
    fn sources(&self) -> anyhow::Result<Vec<String>> {
        unsafe {
            let find = FindCreate { show_local_sources: true, groups: std::ptr::null(), extra_ips: std::ptr::null() };
            let finder = (self.find_create)(&find);
            anyhow::ensure!(!finder.is_null(), "NDI could not start looking for sources");
            (self.find_wait)(finder, 1500);
            let mut count = 0u32;
            let sources = (self.find_sources)(finder, &mut count);
            let names = (0..count as usize).filter(|_| !sources.is_null()).filter_map(|i| {
                let name = (*sources.add(i)).name;
                (!name.is_null()).then(|| CStr::from_ptr(name).to_string_lossy().into_owned())
            });
            let names = names.collect();
            (self.find_destroy)(finder);
            Ok(names)
        }
    }

    fn connect(&'static self, name: &str) -> anyhow::Result<Box<dyn Feed>> {
        let name = CString::new(name)?;
        let label = CString::new("PALTO")?;
        let create = RecvCreate { source: Source { name: name.as_ptr(), address: std::ptr::null() }, color_format: COLOR_BGRX_BGRA, bandwidth: BANDWIDTH_HIGHEST, allow_video_fields: false, name: label.as_ptr() };
        let instance = unsafe { (self.recv_create)(&create) };
        anyhow::ensure!(!instance.is_null(), "NDI could not connect to the source");
        Ok(Box::new(Receiver { runtime: self, instance }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_frame_struct_matches_the_sdk_layout() {
        if cfg!(target_pointer_width = "64") {
            assert_eq!(std::mem::size_of::<VideoFrame>(), 72);
            assert_eq!(std::mem::size_of::<RecvCreate>(), 40);
            assert_eq!(std::mem::size_of::<Source>(), 16);
        }
        assert_eq!(FOURCC_BGRA, 0x4152_4742);
    }
}
