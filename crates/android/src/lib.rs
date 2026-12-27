//! Android app for ferrowse: a NativeActivity that draws the bundled example page once.
//! The crate is empty on other systems, so the workspace builds everywhere.
#![cfg(target_os = "android")]

use std::ffi::{c_char, c_int, c_void, CString};

use ndk_sys::{ANativeActivity, ANativeWindow, ANativeWindow_Buffer, ARect};

/// The page drawn on screen. Compiled into the library, so the app needs no file access.
const HTML: &[u8] = include_bytes!("../../../examples/hello.html");
/// ANativeWindow format for 8-bit RGBA, the same byte order as our canvas.
const WINDOW_FORMAT_RGBA_8888: c_int = 1;
/// ANDROID_LOG_INFO.
const LOG_INFO: c_int = 4;

#[link(name = "log")]
extern "C" {
    fn __android_log_write(prio: c_int, tag: *const c_char, text: *const c_char) -> c_int;
}

fn log(message: &str) {
    let text = CString::new(message).unwrap_or_default();
    // SAFETY: both strings are NUL-terminated and live for the call.
    unsafe { __android_log_write(LOG_INFO, c"ferrowse".as_ptr(), text.as_ptr()) };
}

/// Entry point named in the manifest's android.app.lib_name.
///
/// # Safety
/// Called by the Android runtime with a valid `ANativeActivity`.
#[no_mangle]
pub unsafe extern "C" fn ANativeActivity_onCreate(
    activity: *mut ANativeActivity,
    _saved_state: *mut c_void,
    _saved_state_size: usize,
) {
    let callbacks = (*activity).callbacks;
    (*callbacks).onNativeWindowCreated = Some(on_window_created);
}

/// Draw the page into the surface the system gives us.
unsafe extern "C" fn on_window_created(
    _activity: *mut ANativeActivity,
    window: *mut ANativeWindow,
) {
    let width = ndk_sys::ANativeWindow_getWidth(window).max(1) as u32;
    let font = text::Font::system();
    let canvas = engine::render(HTML, width, font.as_ref());

    let (w, h) = (canvas.width as c_int, canvas.height as c_int);
    if ndk_sys::ANativeWindow_setBuffersGeometry(window, w, h, WINDOW_FORMAT_RGBA_8888) != 0 {
        log("could not set buffer geometry");
        return;
    }
    let mut buffer: ANativeWindow_Buffer = std::mem::zeroed();
    let mut bounds: ARect = std::mem::zeroed();
    if ndk_sys::ANativeWindow_lock(window, &mut buffer, &mut bounds) != 0 {
        log("could not lock the window buffer");
        return;
    }
    // Copy row by row: the driver may pad each row to a stride wider than the width.
    let dst = buffer.bits as *mut u8;
    let dst_stride = buffer.stride as usize * 4;
    let src_stride = canvas.width as usize * 4;
    let rows = (buffer.height as usize).min(canvas.height as usize);
    for y in 0..rows {
        std::ptr::copy_nonoverlapping(
            canvas.pixels.as_ptr().add(y * src_stride),
            dst.add(y * dst_stride),
            src_stride,
        );
    }
    ndk_sys::ANativeWindow_unlockAndPost(window);
    log(&format!("drew {}x{}", canvas.width, canvas.height));
}
