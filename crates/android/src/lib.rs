//! Android app for ferrowse: a NativeActivity that draws the bundled example page
//! and scrolls it with touch. The crate is empty on other systems.
//!
//! Threads: the activity's callbacks only queue messages. A worker thread owns the
//! window, the page and the input loop (it runs an ALooper), so the activity thread
//! never blocks.
#![cfg(target_os = "android")]

use std::collections::VecDeque;
use std::ffi::{c_char, c_int, c_void, CString};
use std::ptr;
use std::sync::Mutex;

use ndk_sys::{
    AInputEvent, AInputQueue, ALooper, ALooper_pollAll, ANativeActivity, ANativeWindow,
    ANativeWindow_Buffer, ARect,
};
use paint::Canvas;

/// The page drawn on screen, compiled in so the app needs no file access.
const HTML: &[u8] = include_bytes!("../../../examples/hello.html");
/// Page loaded when the window opens. If it cannot be loaded, the bundled page is drawn.
const HOME_URL: &str = "https://example.com/";
/// ANativeWindow format for 8-bit RGBA, the same byte order as our canvas.
const WINDOW_FORMAT_RGBA_8888: c_int = 1;
/// ANDROID_LOG_INFO.
const LOG_INFO: c_int = 4;
/// Looper identifier for the input queue. Any value >= 0 works.
const INPUT_IDENT: c_int = 1;
const AINPUT_EVENT_TYPE_MOTION: i32 = 1;
const AMOTION_EVENT_ACTION_DOWN: i32 = 0;
const AMOTION_EVENT_ACTION_UP: i32 = 1;
const AMOTION_EVENT_ACTION_MOVE: i32 = 2;
const AMOTION_EVENT_ACTION_CANCEL: i32 = 3;

#[link(name = "log")]
extern "C" {
    fn __android_log_write(prio: c_int, tag: *const c_char, text: *const c_char) -> c_int;
}

fn log(message: &str) {
    let text = CString::new(message).unwrap_or_default();
    // SAFETY: both strings are NUL-terminated and live for the call.
    unsafe { __android_log_write(LOG_INFO, c"ferrowse".as_ptr(), text.as_ptr()) };
}

/// Messages from the activity thread to the worker thread.
enum Msg {
    Window(*mut ANativeWindow),
    WindowGone,
    Queue(*mut AInputQueue),
    QueueGone,
}

// SAFETY: the pointers are only dereferenced on the worker thread, and the
// system keeps them alive until the matching *Gone message arrives.
unsafe impl Send for Msg {}

static MESSAGES: Mutex<VecDeque<Msg>> = Mutex::new(VecDeque::new());

fn send(msg: Msg) {
    if let Ok(mut queue) = MESSAGES.lock() {
        queue.push_back(msg);
    }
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
    (*callbacks).onNativeWindowDestroyed = Some(on_window_destroyed);
    (*callbacks).onInputQueueCreated = Some(on_input_queue_created);
    (*callbacks).onInputQueueDestroyed = Some(on_input_queue_destroyed);
    log("activity created");
    // The activity can be created more than once in a process. Two workers would
    // split the messages, so the window and the input queue could land on different threads.
    static WORKER: std::sync::Once = std::sync::Once::new();
    WORKER.call_once(|| {
        std::thread::spawn(worker);
    });
}

unsafe extern "C" fn on_window_created(
    _activity: *mut ANativeActivity,
    window: *mut ANativeWindow,
) {
    send(Msg::Window(window));
}

unsafe extern "C" fn on_window_destroyed(
    _activity: *mut ANativeActivity,
    _window: *mut ANativeWindow,
) {
    send(Msg::WindowGone);
}

unsafe extern "C" fn on_input_queue_created(
    _activity: *mut ANativeActivity,
    queue: *mut AInputQueue,
) {
    log("input queue created");
    send(Msg::Queue(queue));
}

unsafe extern "C" fn on_input_queue_destroyed(
    _activity: *mut ANativeActivity,
    queue: *mut AInputQueue,
) {
    let _ = queue;
    send(Msg::QueueGone);
}

/// State owned by the worker thread.
struct Worker {
    looper: *mut ALooper,
    window: *mut ANativeWindow,
    queue: *mut AInputQueue,
    page: Option<Canvas>,
    top: f32,
    last_y: Option<f32>,
}

/// The worker loop: apply queued messages, then wait for input or a short timeout.
fn worker() {
    // SAFETY: the looper belongs to this thread and is used only here.
    let looper = unsafe { ndk_sys::ALooper_prepare(0) };
    let mut state = Worker {
        looper,
        window: ptr::null_mut(),
        queue: ptr::null_mut(),
        page: None,
        top: 0.0,
        last_y: None,
    };
    loop {
        let pending: Vec<Msg> = MESSAGES
            .lock()
            .map(|mut queue| queue.drain(..).collect())
            .unwrap_or_default();
        if !pending.is_empty() {
            log(&format!("applying {} message(s)", pending.len()));
        }
        for msg in pending {
            // SAFETY: see Msg; the pointers are valid until their *Gone message.
            unsafe { state.apply(msg) };
        }
        // SAFETY: the looper is this thread's; no output pointers are needed.
        let ident =
            unsafe { ALooper_pollAll(100, ptr::null_mut(), ptr::null_mut(), ptr::null_mut()) };
        if ident >= 0 {
            log(&format!("poll ident {ident}"));
        }
        if ident == INPUT_IDENT && !state.queue.is_null() {
            // SAFETY: the queue was attached to this thread's looper in `apply`.
            unsafe { state.drain_input() };
        }
    }
}

impl Worker {
    /// SAFETY: the caller passes pointers the system has just handed over.
    unsafe fn apply(&mut self, msg: Msg) {
        match msg {
            Msg::Window(window) => {
                self.window = window;
                let width = ndk_sys::ANativeWindow_getWidth(window).max(1) as u32;
                let font = text::Font::system();
                // Draw the bundled page at once, so the window is never blank. Then try
                // the home page; if it loads, draw that instead.
                self.page = Some(engine::render(HTML, width, font.as_ref()));
                self.top = 0.0;
                self.draw();
                // shortcut: the fetch blocks this worker until it finishes or times out;
                // touch input waits meanwhile. Move it to its own thread when that matters.
                match net::fetch(HOME_URL) {
                    Ok(page) if page.status < 400 => {
                        log(&format!("fetched {} bytes", page.body.len()));
                        let images = |src: &str| {
                            let url = net::join(HOME_URL, src).ok()?;
                            net::fetch(&url).ok().map(|page| page.body)
                        };
                        self.page = Some(engine::render_with(
                            &page.body,
                            width,
                            font.as_ref(),
                            &images,
                        ));
                        self.top = 0.0;
                        self.draw();
                    }
                    Ok(page) => log(&format!(
                        "fetch answered {}, keeping the bundled page",
                        page.status
                    )),
                    Err(e) => log(&format!("fetch failed, keeping the bundled page: {e}")),
                }
            }
            Msg::WindowGone => {
                self.window = ptr::null_mut();
            }
            Msg::Queue(queue) => {
                ndk_sys::AInputQueue_attachLooper(
                    queue,
                    self.looper,
                    INPUT_IDENT,
                    None,
                    ptr::null_mut(),
                );
                self.queue = queue;
                log("attached input queue");
            }
            Msg::QueueGone => {
                if !self.queue.is_null() {
                    ndk_sys::AInputQueue_detachLooper(self.queue);
                }
                self.queue = ptr::null_mut();
            }
        }
    }

    /// Read every pending input event and finish it.
    /// SAFETY: `self.queue` is attached to `self.looper`, both owned by this thread.
    unsafe fn drain_input(&mut self) {
        let mut event: *mut AInputEvent = ptr::null_mut();
        while ndk_sys::AInputQueue_getEvent(self.queue, &mut event) >= 0 {
            if ndk_sys::AInputQueue_preDispatchEvent(self.queue, event) != 0 {
                continue;
            }
            let handled = self.handle(event);
            ndk_sys::AInputQueue_finishEvent(self.queue, event, c_int::from(handled));
        }
    }

    /// Scroll on touch drags. Returns whether the event was used.
    /// SAFETY: `event` came from `AInputQueue_getEvent`.
    unsafe fn handle(&mut self, event: *mut AInputEvent) -> bool {
        if ndk_sys::AInputEvent_getType(event) != AINPUT_EVENT_TYPE_MOTION {
            return false;
        }
        let action = ndk_sys::AMotionEvent_getAction(event) & 0xff;
        let y = ndk_sys::AMotionEvent_getY(event, 0);
        match action {
            AMOTION_EVENT_ACTION_DOWN => self.last_y = Some(y),
            AMOTION_EVENT_ACTION_MOVE => {
                if let Some(prev) = self.last_y {
                    self.scroll_by(prev - y);
                }
                self.last_y = Some(y);
            }
            AMOTION_EVENT_ACTION_UP | AMOTION_EVENT_ACTION_CANCEL => self.last_y = None,
            _ => return false,
        }
        true
    }

    fn scroll_by(&mut self, dy: f32) {
        let Some(page) = &self.page else { return };
        // SAFETY: the window pointer is valid while `self.window` is non-null.
        let view_h = if self.window.is_null() {
            return;
        } else {
            unsafe { ndk_sys::ANativeWindow_getHeight(self.window) }.max(1) as u32
        };
        let max = page.max_scroll(view_h) as f32;
        self.top = (self.top + dy).clamp(0.0, max);
        log(&format!("scrolled to {}", self.top as u32));
        // SAFETY: as above.
        unsafe { self.draw() };
    }

    /// Copy the visible part of the page into the window buffer.
    /// SAFETY: `self.window` is null or a valid window handed over by the system.
    unsafe fn draw(&mut self) {
        let (Some(page), false) = (&self.page, self.window.is_null()) else {
            return;
        };
        let (w, h) = (
            ndk_sys::ANativeWindow_getWidth(self.window),
            ndk_sys::ANativeWindow_getHeight(self.window),
        );
        if ndk_sys::ANativeWindow_setBuffersGeometry(self.window, w, h, WINDOW_FORMAT_RGBA_8888)
            != 0
        {
            log("could not set buffer geometry");
            return;
        }
        let mut buffer: ANativeWindow_Buffer = std::mem::zeroed();
        let mut bounds: ARect = std::mem::zeroed();
        if ndk_sys::ANativeWindow_lock(self.window, &mut buffer, &mut bounds) != 0 {
            log("could not lock the window buffer");
            return;
        }
        // The driver may pad each row to a stride wider than the width.
        let dst = buffer.bits as *mut u8;
        let dst_stride = buffer.stride as usize * 4;
        let copy = (buffer.width as usize * 4).min(page.width as usize * 4);
        for y in 0..buffer.height as u32 {
            let out = std::slice::from_raw_parts_mut(dst.add(y as usize * dst_stride), copy);
            match page.row(self.top as u32 + y) {
                Some(row) => out.copy_from_slice(&row[..copy]),
                None => out.fill(0xFF),
            }
        }
        ndk_sys::ANativeWindow_unlockAndPost(self.window);
        log(&format!("drew {}x{} at {}", w, h, self.top as u32));
    }
}
