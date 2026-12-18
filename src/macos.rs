//! macOS: Ritmo-6 files (`.ritmoj` banks, `.ritmom` module sounds) opened from the Finder.
//!
//! On a Mac a double-click doesn't put the file on the program's command line as on Windows:
//! the system sends the app an "open documents" event, when it starts it and again while it is
//! running (a Mac app is opened once; the next double-clicks go to the same app). The window
//! library (winit) does nothing with that event, so just before the app finishes launching this
//! gives winit's application delegate the method that receives it, `application:openURLs:`.
//! The files wait in a queue the app empties on its next frame. The file types themselves (and
//! their icons) are declared in the app's Info.plist, written by bundle.sh.

use objc2::ffi;
use objc2::runtime::{AnyClass, AnyObject, Imp, Sel};
use objc2::{class, msg_send, sel};
use std::ffi::{c_char, CStr};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

static OPENED: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());
static REPAINT: OnceLock<egui::Context> = OnceLock::new();

/// Call once before the window opens: from then on, files opened from the Finder are kept for
/// [`take_opened`].
pub fn listen_for_opened_files() {
    unsafe {
        let center: *mut AnyObject = msg_send![class!(NSNotificationCenter), defaultCenter];
        let name: *mut AnyObject =
            msg_send![class!(NSString), stringWithUTF8String: c"NSApplicationWillFinishLaunchingNotification".as_ptr()];
        // winit has set its delegate by then, and the "open documents" event of a launch by
        // double-click comes right after
        let block = block2::RcBlock::new(|_note: *mut AnyObject| add_open_method());
        let nil: *mut AnyObject = std::ptr::null_mut();
        let _observer: *mut AnyObject = msg_send![center, addObserverForName: name, object: nil, queue: nil, usingBlock: &*block];
    }
}

/// The panel's drawing context, to wake it when a file arrives while the app is idle.
pub fn set_context(ctx: &egui::Context) {
    let _ = REPAINT.set(ctx.clone());
}

/// The files opened from the Finder since the last call.
pub fn take_opened() -> Vec<PathBuf> {
    OPENED.lock().map(|mut q| std::mem::take(&mut *q)).unwrap_or_default()
}

fn add_open_method() {
    unsafe {
        let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        let delegate: *mut AnyObject = msg_send![app, delegate];
        let Some(delegate) = delegate.as_ref() else { return };
        let cls = delegate.class() as *const AnyClass as *mut AnyClass;
        let imp: unsafe extern "C-unwind" fn(*mut AnyObject, Sel, *mut AnyObject, *mut AnyObject) = open_urls;
        // void, self, _cmd, NSApplication *, NSArray<NSURL *> *
        ffi::class_replaceMethod(cls, sel!(application:openURLs:), std::mem::transmute::<_, Imp>(imp), c"v@:@@".as_ptr());
    }
}

unsafe extern "C-unwind" fn open_urls(_this: *mut AnyObject, _cmd: Sel, _app: *mut AnyObject, urls: *mut AnyObject) {
    if urls.is_null() {
        return;
    }
    let n: usize = msg_send![urls, count];
    let mut got = Vec::new();
    for i in 0..n {
        let url: *mut AnyObject = msg_send![urls, objectAtIndex: i];
        if url.is_null() {
            continue;
        }
        let is_file: bool = msg_send![url, isFileURL];
        if !is_file {
            continue;
        }
        let path: *mut AnyObject = msg_send![url, path];
        if path.is_null() {
            continue;
        }
        let s: *const c_char = msg_send![path, UTF8String];
        if !s.is_null() {
            got.push(PathBuf::from(CStr::from_ptr(s).to_string_lossy().into_owned()));
        }
    }
    if let Ok(mut q) = OPENED.lock() {
        q.extend(got);
    }
    if let Some(ctx) = REPAINT.get() {
        ctx.request_repaint();
    }
}
