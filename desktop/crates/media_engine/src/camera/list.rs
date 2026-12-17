use std::ffi::{CStr, CString};
use std::ptr;

use ffmpeg_next::ffi;

use super::Device;

pub(super) fn format_name() -> &'static str {
    if cfg!(windows) {
        "dshow"
    } else {
        "video4linux2"
    }
}

pub(super) fn open_path(device_id: &str) -> String {
    if cfg!(windows) && !device_id.starts_with("video=") {
        format!("video={device_id}")
    } else {
        device_id.to_string()
    }
}

pub fn list() -> anyhow::Result<Vec<Device>> {
    ffmpeg_next::init()?;
    let name = CString::new(format_name())?;
    let mut devices = Vec::new();
    unsafe {
        let format = ffi::av_find_input_format(name.as_ptr());
        anyhow::ensure!(!format.is_null(), "This FFmpeg build cannot read cameras ({} is missing)", format_name());
        let mut list: *mut ffi::AVDeviceInfoList = ptr::null_mut();
        let found = ffi::avdevice_list_input_sources(format, ptr::null(), ptr::null_mut(), &mut list);
        if found < 0 || list.is_null() {
            return Ok(devices);
        }
        for index in 0..(*list).nb_devices as isize {
            let info = *(*list).devices.offset(index);
            if info.is_null() || !has_video(info) {
                continue;
            }
            let id = CStr::from_ptr((*info).device_name).to_string_lossy().into_owned();
            let label = if (*info).device_description.is_null() { String::new() } else { CStr::from_ptr((*info).device_description).to_string_lossy().into_owned() };
            devices.push(Device { id: if cfg!(windows) { format!("video={id}") } else { id.clone() }, name: if label.is_empty() { id } else { label } });
        }
        ffi::avdevice_free_list_devices(&mut list);
    }
    Ok(devices)
}

unsafe fn has_video(info: *const ffi::AVDeviceInfo) -> bool {
    unsafe {
        let count = (*info).nb_media_types;
        count <= 0 || (0..count as isize).any(|i| *(*info).media_types.offset(i) == ffi::AVMediaType::AVMEDIA_TYPE_VIDEO)
    }
}
