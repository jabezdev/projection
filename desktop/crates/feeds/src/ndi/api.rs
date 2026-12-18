use std::ffi::{c_char, c_int, c_void, CString};
use std::path::PathBuf;
use std::ptr;
use std::sync::Arc;

pub const FOURCC_RGBA: u32 = u32::from_le_bytes(*b"RGBA");
pub const FOURCC_RGBX: u32 = u32::from_le_bytes(*b"RGBX");
pub const FORMAT_PROGRESSIVE: c_int = 1;
pub const TIMECODE_SYNTHESIZE: i64 = i64::MAX;
pub const MISSING_RUNTIME: &str = "NDI needs the free NDI Runtime from ndi.video/tools. Install it, then restart PALTO.";

#[repr(C)]
pub struct SendCreate {
    pub name: *const c_char,
    pub groups: *const c_char,
    pub clock_video: bool,
    pub clock_audio: bool,
}

#[repr(C)]
pub struct VideoFrame {
    pub xres: c_int,
    pub yres: c_int,
    pub fourcc: u32,
    pub frame_rate_n: c_int,
    pub frame_rate_d: c_int,
    pub aspect: f32,
    pub format: c_int,
    pub timecode: i64,
    pub data: *const u8,
    pub stride: c_int,
    pub metadata: *const c_char,
    pub timestamp: i64,
}

pub struct Functions {
    pub initialize: unsafe extern "C" fn() -> bool,
    pub destroy: unsafe extern "C" fn(),
    pub send_create: unsafe extern "C" fn(*const SendCreate) -> *mut c_void,
    pub send_destroy: unsafe extern "C" fn(*mut c_void),
    pub send_video: unsafe extern "C" fn(*mut c_void, *const VideoFrame),
    pub connections: unsafe extern "C" fn(*mut c_void, u32) -> c_int,
}

pub struct NdiApi {
    functions: Functions,
    _library: Option<libloading::Library>,
}

impl Drop for NdiApi {
    fn drop(&mut self) {
        unsafe { (self.functions.destroy)() };
    }
}

pub struct Sender {
    api: Arc<NdiApi>,
    handle: *mut c_void,
}

unsafe impl Send for Sender {}

impl Drop for Sender {
    fn drop(&mut self) {
        unsafe { (self.api.functions.send_destroy)(self.handle) };
    }
}

fn library_names() -> Vec<PathBuf> {
    let file = if cfg!(windows) {
        "Processing.NDI.Lib.x64.dll"
    } else if cfg!(target_os = "macos") {
        "libndi.dylib"
    } else {
        "libndi.so.6"
    };
    let mut names = Vec::new();
    if let Some(folder) = std::env::var_os("NDILIB_REDIST_FOLDER") {
        names.push(PathBuf::from(folder).join(file));
    }
    names.push(PathBuf::from(file));
    if cfg!(target_os = "linux") {
        names.push(PathBuf::from("libndi.so.5"));
        names.push(PathBuf::from("libndi.so"));
    }
    names
}

unsafe fn symbol<T: Copy>(library: &libloading::Library, name: &[u8]) -> Result<T, String> {
    library.get::<T>(name).map(|s| *s).map_err(|e| format!("The NDI Runtime is too old or damaged ({e}). Reinstall it from ndi.video/tools."))
}

impl NdiApi {
    pub fn load() -> Result<Arc<Self>, String> {
        let library = library_names().into_iter().find_map(|name| unsafe { libloading::Library::new(name).ok() }).ok_or_else(|| MISSING_RUNTIME.to_string())?;
        let functions = unsafe {
            Functions {
                initialize: symbol(&library, b"NDIlib_initialize\0")?,
                destroy: symbol(&library, b"NDIlib_destroy\0")?,
                send_create: symbol(&library, b"NDIlib_send_create\0")?,
                send_destroy: symbol(&library, b"NDIlib_send_destroy\0")?,
                send_video: symbol(&library, b"NDIlib_send_send_video_v2\0")?,
                connections: symbol(&library, b"NDIlib_send_get_no_connections\0")?,
            }
        };
        Self::start(functions, Some(library))
    }

    pub fn with_functions(functions: Functions) -> Result<Arc<Self>, String> {
        Self::start(functions, None)
    }

    fn start(functions: Functions, library: Option<libloading::Library>) -> Result<Arc<Self>, String> {
        if !unsafe { (functions.initialize)() } {
            return Err("This computer cannot run NDI (its processor is not supported).".into());
        }
        Ok(Arc::new(Self { functions, _library: library }))
    }

    pub fn sender(self: &Arc<Self>, name: &str) -> Result<Sender, String> {
        let name = CString::new(name.replace('\0', " ")).map_err(|e| e.to_string())?;
        let create = SendCreate { name: name.as_ptr(), groups: ptr::null(), clock_video: false, clock_audio: false };
        let handle = unsafe { (self.functions.send_create)(&create) };
        if handle.is_null() {
            return Err("NDI could not start this source. Choose another name or restart PALTO.".into());
        }
        Ok(Sender { api: self.clone(), handle })
    }
}

impl Sender {
    pub fn receivers(&self) -> i32 {
        unsafe { (self.api.functions.connections)(self.handle, 0) }
    }

    pub fn send(&self, width: u32, height: u32, fps: u32, opaque: bool, pixels: &[u8]) {
        let frame = VideoFrame {
            xres: width as c_int,
            yres: height as c_int,
            fourcc: if opaque { FOURCC_RGBX } else { FOURCC_RGBA },
            frame_rate_n: fps.max(1) as c_int,
            frame_rate_d: 1,
            aspect: width as f32 / height.max(1) as f32,
            format: FORMAT_PROGRESSIVE,
            timecode: TIMECODE_SYNTHESIZE,
            data: pixels.as_ptr(),
            stride: (width * 4) as c_int,
            metadata: ptr::null(),
            timestamp: 0,
        };
        unsafe { (self.api.functions.send_video)(self.handle, &frame) };
    }
}

#[cfg(test)]
pub(crate) mod fake {
    use std::sync::atomic::{AtomicI32, AtomicUsize, Ordering};
    use std::sync::Mutex;

    use super::*;

    pub static SENT: Mutex<Vec<(u32, i32, i32, i32)>> = Mutex::new(Vec::new());
    pub static CREATED: AtomicUsize = AtomicUsize::new(0);
    pub static DESTROYED: AtomicUsize = AtomicUsize::new(0);
    pub static RECEIVERS: AtomicI32 = AtomicI32::new(1);
    pub static LOCK: Mutex<()> = Mutex::new(());

    unsafe extern "C" fn initialize() -> bool {
        true
    }
    unsafe extern "C" fn destroy() {}
    unsafe extern "C" fn create(_: *const SendCreate) -> *mut c_void {
        CREATED.fetch_add(1, Ordering::SeqCst);
        ptr::NonNull::<u8>::dangling().as_ptr().cast()
    }
    unsafe extern "C" fn drop_sender(_: *mut c_void) {
        DESTROYED.fetch_add(1, Ordering::SeqCst);
    }
    unsafe extern "C" fn send(_: *mut c_void, frame: *const VideoFrame) {
        let frame = &*frame;
        SENT.lock().unwrap().push((frame.fourcc, frame.xres, frame.yres, frame.stride));
    }
    unsafe extern "C" fn connections(_: *mut c_void, _: u32) -> c_int {
        RECEIVERS.load(Ordering::SeqCst)
    }

    pub fn api() -> Arc<NdiApi> {
        NdiApi::with_functions(Functions { initialize, destroy, send_create: create, send_destroy: drop_sender, send_video: send, connections }).unwrap()
    }

    pub fn reset() {
        SENT.lock().unwrap().clear();
        CREATED.store(0, Ordering::SeqCst);
        DESTROYED.store(0, Ordering::SeqCst);
        RECEIVERS.store(1, Ordering::SeqCst);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_frame_layout_matches_the_ndi_header() {
        assert_eq!(std::mem::size_of::<VideoFrame>(), 72);
        assert_eq!(std::mem::offset_of!(VideoFrame, timecode), 32);
        assert_eq!(std::mem::offset_of!(VideoFrame, data), 40);
        assert_eq!(std::mem::offset_of!(VideoFrame, stride), 48);
        assert_eq!(std::mem::offset_of!(VideoFrame, metadata), 56);
        assert_eq!(std::mem::offset_of!(VideoFrame, timestamp), 64);
        assert_eq!(std::mem::size_of::<SendCreate>(), 24);
        assert_eq!(FOURCC_RGBA, 0x4142_4752);
        assert_eq!(FOURCC_RGBX, 0x5842_4752);
    }

    #[test]
    fn a_missing_runtime_is_reported_in_plain_words() {
        std::env::set_var("NDILIB_REDIST_FOLDER", "/nonexistent-palto-test");
        let loaded = NdiApi::load();
        if let Err(message) = loaded {
            assert!(message.contains("NDI Runtime"));
        }
    }
}
