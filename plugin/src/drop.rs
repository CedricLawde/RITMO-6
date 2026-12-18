//! Files dropped on the plugin window (Windows and macOS). The egui window the plugin draws in
//! doesn't take part in drag-and-drop, so hosts like Ableton Live can't hand it a sample dragged
//! from their browser, the Explorer or the Finder (the window library takes the drags, but the
//! egui layer never accepts one, so every file is refused). On Windows this puts an OLE drop
//! target on the plugin's own window, inside the host's; on macOS it gives the plugin's own view
//! its own answers to the drag. Either way the dropped files (with where they landed) are kept
//! for the panel to pick up on its next frame.

use std::path::PathBuf;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::{Arc, Mutex};

/// A file dropped on the window: its path and where it landed (window pixels on Windows, the
/// panel's points on macOS, see [`POSITION_IN_PIXELS`]).
pub type Dropped = (PathBuf, f32, f32);

/// Whether [`Dropped`] positions are in pixels (to divide by egui's pixels per point).
pub const POSITION_IN_PIXELS: bool = !cfg!(target_os = "macos");

#[derive(Default)]
pub struct DropZone {
    /// The host window the drop target was set up in (0 = none yet).
    parent: AtomicIsize,
    pub queue: Arc<Mutex<Vec<Dropped>>>,
}

impl DropZone {
    /// Call every frame on the window's thread with the host window the editor is open in: the
    /// first time for a window, the drop target is set up on the plugin's window inside it.
    pub fn watch(&self, parent: isize) {
        // macOS: checked on every frame, as a host may open the plugin's new view in the same
        // window as before (cheap: a look at the window's few views)
        #[cfg(target_os = "macos")]
        if parent != 0 {
            mac::watch(parent, &self.queue);
            return;
        }
        if parent == 0 || self.parent.load(Ordering::Relaxed) == parent {
            return;
        }
        // one try per window (a failure isn't retried on every frame)
        self.parent.store(parent, Ordering::Relaxed);
        #[cfg(windows)]
        if !win::register(parent, self.queue.clone()) {
            nih_plug::nih_log!("Ritmo-6: files can't be dropped on this window (drop target not set up)");
        }
    }

    /// The files dropped since the last call.
    pub fn take(&self) -> Vec<Dropped> {
        self.queue.lock().map(|mut q| std::mem::take(&mut *q)).unwrap_or_default()
    }
}

#[cfg(windows)]
mod win {
    use super::Dropped;
    use std::sync::{Arc, Mutex};
    use windows::core::implement;
    use windows::Win32::Foundation::{HWND, POINT, POINTL};
    use windows::Win32::Graphics::Gdi::ScreenToClient;
    use windows::Win32::System::Com::{IDataObject, DVASPECT_CONTENT, FORMATETC, TYMED_HGLOBAL};
    use windows::Win32::System::Ole::{
        IDropTarget, IDropTarget_Impl, OleInitialize, RegisterDragDrop, ReleaseStgMedium, RevokeDragDrop, CF_HDROP, DROPEFFECT,
        DROPEFFECT_COPY, DROPEFFECT_NONE,
    };
    use windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS;
    use windows::Win32::UI::Shell::{DragQueryFileW, HDROP};
    use windows::Win32::UI::WindowsAndMessaging::{GetClassNameW, GetWindow, GW_CHILD, GW_HWNDNEXT};

    fn hdrop_format() -> FORMATETC {
        FORMATETC {
            cfFormat: CF_HDROP.0,
            ptd: std::ptr::null_mut(),
            dwAspect: DVASPECT_CONTENT.0,
            lindex: -1,
            tymed: TYMED_HGLOBAL.0 as u32,
        }
    }

    #[implement(IDropTarget)]
    struct Target {
        hwnd: HWND,
        queue: Arc<Mutex<Vec<Dropped>>>,
        /// the drag carries files
        files: std::cell::Cell<bool>,
    }

    impl Target {
        fn effect(&self, out: *mut DROPEFFECT) {
            if !out.is_null() {
                unsafe { *out = if self.files.get() { DROPEFFECT_COPY } else { DROPEFFECT_NONE } };
            }
        }
    }

    #[allow(non_snake_case)]
    impl IDropTarget_Impl for Target {
        fn DragEnter(&self, data: Option<&IDataObject>, _keys: MODIFIERKEYS_FLAGS, _pt: &POINTL, effect: *mut DROPEFFECT) -> windows::core::Result<()> {
            let has = data.map(|d| unsafe { d.QueryGetData(&hdrop_format()) }.is_ok()).unwrap_or(false);
            self.files.set(has);
            self.effect(effect);
            Ok(())
        }

        fn DragOver(&self, _keys: MODIFIERKEYS_FLAGS, _pt: &POINTL, effect: *mut DROPEFFECT) -> windows::core::Result<()> {
            self.effect(effect);
            Ok(())
        }

        fn DragLeave(&self) -> windows::core::Result<()> {
            self.files.set(false);
            Ok(())
        }

        fn Drop(&self, data: Option<&IDataObject>, _keys: MODIFIERKEYS_FLAGS, pt: &POINTL, effect: *mut DROPEFFECT) -> windows::core::Result<()> {
            self.effect(effect);
            self.files.set(false);
            let Some(data) = data else { return Ok(()) };
            unsafe {
                let mut medium = data.GetData(&hdrop_format())?;
                let hdrop = HDROP(medium.u.hGlobal.0 as _);
                let n = DragQueryFileW(hdrop, u32::MAX, None);
                let mut p = POINT { x: pt.x, y: pt.y };
                let _ = ScreenToClient(self.hwnd, &mut p);
                let mut got = Vec::new();
                for i in 0..n {
                    let len = DragQueryFileW(hdrop, i, None) as usize;
                    let mut buf = vec![0u16; len + 1];
                    DragQueryFileW(hdrop, i, Some(&mut buf));
                    let path = String::from_utf16_lossy(&buf[..len]);
                    got.push((std::path::PathBuf::from(path), p.x as f32, p.y as f32));
                }
                ReleaseStgMedium(&mut medium);
                if let Ok(mut q) = self.queue.lock() {
                    q.extend(got);
                }
            }
            Ok(())
        }
    }

    /// The plugin's window: the child of the host window made by the window library ("Baseview…").
    fn find_own_window(parent: HWND) -> Option<HWND> {
        unsafe {
            let mut w = GetWindow(parent, GW_CHILD);
            while w.0 != 0 {
                let mut name = [0u16; 64];
                let n = GetClassNameW(w, &mut name) as usize;
                if String::from_utf16_lossy(&name[..n]).starts_with("Baseview") {
                    return Some(w);
                }
                w = GetWindow(w, GW_HWNDNEXT);
            }
            None
        }
    }

    pub fn register(parent: isize, queue: Arc<Mutex<Vec<Dropped>>>) -> bool {
        let Some(hwnd) = find_own_window(HWND(parent as _)) else { return false };
        unsafe {
            // the host has usually done it already on its window thread; harmless if so
            let _ = OleInitialize(None);
            let target: IDropTarget = Target { hwnd, queue, files: std::cell::Cell::new(false) }.into();
            // The window library registers its own drop target, but the egui layer never
            // accepts its drags, so it refuses every file: take its place (it revokes whatever
            // is registered when the window closes).
            let _ = RevokeDragDrop(hwnd);
            RegisterDragDrop(hwnd, &target).is_ok()
        }
    }
}

#[cfg(target_os = "macos")]
mod mac {
    //! The window library makes the plugin's view (a "BaseviewNSView_…" class of its own, one
    //! per window, inside the host's view) and answers drags by asking the egui layer, which
    //! refuses them. Here the view's class gets its own answers instead: a drag carrying files
    //! is accepted as a copy, and the dropped files go to the queue of that view's panel.
    use super::Dropped;
    use objc2::encode::{Encode, Encoding};
    use objc2::ffi;
    use objc2::runtime::{AnyClass, AnyObject, Imp, Sel};
    use objc2::{class, msg_send, sel};
    use std::ffi::{c_char, CStr};
    use std::sync::{Arc, Mutex};

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Point {
        x: f64,
        y: f64,
    }
    unsafe impl Encode for Point {
        const ENCODING: Encoding = Encoding::Struct("CGPoint", &[f64::ENCODING, f64::ENCODING]);
    }

    const DRAG_NONE: usize = 0;
    const DRAG_COPY: usize = 1;

    /// The plugin views given their own drag answers, each with its panel's queue.
    static VIEWS: Mutex<Vec<(usize, Arc<Mutex<Vec<Dropped>>>)>> = Mutex::new(Vec::new());

    pub fn watch(parent: isize, queue: &Arc<Mutex<Vec<Dropped>>>) {
        unsafe {
            let Some(view) = own_view(parent as *mut AnyObject) else { return };
            let cls = (*view).class();
            let entered = sel!(draggingEntered:);
            let ours: unsafe extern "C-unwind" fn(*mut AnyObject, Sel, *mut AnyObject) -> usize = dragging;
            let ours: Imp = std::mem::transmute(ours);
            let now = ffi::method_getImplementation(ffi::class_getInstanceMethod(cls, entered));
            if now.map(|f| f as usize) == Some(ours as usize) {
                return; // this view has its answers already
            }
            if let Ok(mut v) = VIEWS.lock() {
                // a closed view's entry goes when its panel opens a new one
                v.retain(|(p, q)| *p != view as usize && !Arc::ptr_eq(q, queue));
                v.push((view as usize, queue.clone()));
            }
            let cls = cls as *const AnyClass as *mut AnyClass;
            let perform: unsafe extern "C-unwind" fn(*mut AnyObject, Sel, *mut AnyObject) -> bool = perform;
            for (sel, imp) in [
                (entered, ours),
                (sel!(draggingUpdated:), ours),
                (sel!(performDragOperation:), std::mem::transmute::<_, Imp>(perform)),
            ] {
                // the same argument and return types as the methods they replace
                let method = ffi::class_getInstanceMethod(cls, sel);
                if method.is_null() {
                    continue;
                }
                ffi::class_replaceMethod(cls, sel, imp, ffi::method_getTypeEncoding(method));
            }
            nih_plug::nih_log!("Ritmo-6: files can be dropped on the plugin window");
        }
    }

    /// The plugin's view: the window library's, among the host view's own views.
    unsafe fn own_view(parent: *mut AnyObject) -> Option<*mut AnyObject> {
        if parent.is_null() {
            return None;
        }
        let views: *mut AnyObject = msg_send![parent, subviews];
        if views.is_null() {
            return None;
        }
        let n: usize = msg_send![views, count];
        (0..n).rev().find_map(|i| {
            let v: *mut AnyObject = msg_send![views, objectAtIndex: i];
            let v = v.as_ref()?;
            v.class().name().to_str().ok()?.starts_with("BaseviewNSView").then_some(v as *const AnyObject as *mut AnyObject)
        })
    }

    /// The files a drag carries (none when it carries something else).
    unsafe fn files(sender: *mut AnyObject) -> Vec<std::path::PathBuf> {
        let mut got = Vec::new();
        if sender.is_null() {
            return got;
        }
        let board: *mut AnyObject = msg_send![sender, draggingPasteboard];
        if board.is_null() {
            return got;
        }
        let kind: *mut AnyObject = msg_send![class!(NSString), stringWithUTF8String: c"NSFilenamesPboardType".as_ptr()];
        let list: *mut AnyObject = msg_send![board, propertyListForType: kind];
        if list.is_null() {
            return got;
        }
        let is_array: bool = msg_send![list, isKindOfClass: class!(NSArray)];
        if !is_array {
            return got;
        }
        let n: usize = msg_send![list, count];
        for i in 0..n {
            let s: *mut AnyObject = msg_send![list, objectAtIndex: i];
            if s.is_null() {
                continue;
            }
            let c: *const c_char = msg_send![s, UTF8String];
            if !c.is_null() {
                got.push(std::path::PathBuf::from(CStr::from_ptr(c).to_string_lossy().into_owned()));
            }
        }
        got
    }

    /// draggingEntered: / draggingUpdated: — a copy when the drag carries files.
    unsafe extern "C-unwind" fn dragging(_this: *mut AnyObject, _cmd: Sel, sender: *mut AnyObject) -> usize {
        if files(sender).is_empty() {
            DRAG_NONE
        } else {
            DRAG_COPY
        }
    }

    /// performDragOperation: — the files go to the panel, with where they landed.
    unsafe extern "C-unwind" fn perform(this: *mut AnyObject, _cmd: Sel, sender: *mut AnyObject) -> bool {
        let got = files(sender);
        if got.is_empty() {
            return false;
        }
        // window coordinates -> the view's (it is flipped: from its top left, in points, as the
        // panel's mouse positions)
        let at: Point = msg_send![sender, draggingLocation];
        let nil: *mut AnyObject = std::ptr::null_mut();
        let at: Point = msg_send![this, convertPoint: at, fromView: nil];
        let Ok(views) = VIEWS.lock() else { return false };
        let Some((_, queue)) = views.iter().find(|(p, _)| *p == this as usize) else { return false };
        if let Ok(mut q) = queue.lock() {
            q.extend(got.into_iter().map(|p| (p, at.x as f32, at.y as f32)));
        }
        true
    }
}
