//! Files dropped on the plugin window (Windows). The egui window the plugin draws in doesn't
//! take part in Windows drag-and-drop, so hosts like Ableton Live can't hand it a sample dragged
//! from their browser or the Explorer (the window library registers a drop target, but the egui
//! layer never accepts a drag, so every file is refused). This puts an OLE drop target on the plugin's own
//! window, inside the host's, and keeps the dropped files (with where they landed, in the
//! window's pixels) for the panel to pick up on its next frame.

use std::path::PathBuf;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::{Arc, Mutex};

/// A file dropped on the window: its path and where it landed (window pixels).
pub type Dropped = (PathBuf, f32, f32);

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
