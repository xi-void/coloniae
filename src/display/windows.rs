//! Borderless monitor-sized fullscreen. Keep minifb's original HWND and
//! restore the normal rectangle and maximized state on the same monitor.
use super::{viewport::Scaled, Result, Viewport, Window};
use std::{io, mem::size_of, ptr::null_mut};
use windows_sys::Win32::{
    Foundation::{HWND, RECT},
    Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST},
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

pub(super) struct Manager {
    hwnd: HWND,
    style: i32,
    placement: WINDOWPLACEMENT,
    pub fullscreen: bool,
}

fn check(ok: i32) -> io::Result<()> {
    if ok == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

impl Manager {
    pub fn new(window: &Window) -> Result<Self> {
        let hwnd = window.get_window_handle();
        // SAFETY: this is minifb's live client on the owning UI thread.
        let style = unsafe { GetWindowLongW(hwnd, GWL_STYLE) };
        if style == 0 {
            return Err(io::Error::last_os_error().into());
        }
        Ok(Self {
            hwnd,
            style,
            fullscreen: false,
            placement: WINDOWPLACEMENT {
                length: size_of::<WINDOWPLACEMENT>() as u32,
                ..Default::default()
            },
        })
    }

    fn monitor(&self) -> Result<MONITORINFO> {
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        // SAFETY: size-initialized output, valid only for this call.
        unsafe {
            check(GetMonitorInfoW(
                MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONEAREST),
                &mut info,
            ))?;
        }
        Ok(info)
    }

    // A window manager can report a transient client larger than the
    // desktop while replacing the frame. Never allocate a backing bitmap
    // from an unchecked WM_SIZE. Use the same bounds for mouse and drawing.
    pub fn size(&self, window: &Window) -> (usize, usize) {
        let (w, h) = window.get_size();
        // SAFETY: these queries have no pointer arguments.
        let (mut width, mut height) = unsafe {
            (
                GetSystemMetrics(SM_CXVIRTUALSCREEN),
                GetSystemMetrics(SM_CYVIRTUALSCREEN),
            )
        };
        if self.fullscreen {
            if let Ok(info) = self.monitor() {
                width = info.rcMonitor.right - info.rcMonitor.left;
                height = info.rcMonitor.bottom - info.rcMonitor.top;
            }
        }
        (w.min(width.max(1) as usize), h.min(height.max(1) as usize))
    }

    pub fn resize(&self, (w, h): (usize, usize)) -> Result<()> {
        let work = self.monitor()?.rcWork;
        let mut client = RECT {
            right: w as i32,
            bottom: h as i32,
            ..Default::default()
        };
        let mut pos = RECT::default();
        // SAFETY: all geometry is local. Never enlarge past the work area.
        unsafe {
            if IsZoomed(self.hwnd) != 0 || IsIconic(self.hwnd) != 0 {
                return Ok(());
            }
            check(AdjustWindowRect(&mut client, self.style as u32, 0))?;
            check(GetWindowRect(self.hwnd, &mut pos))?;
            let width = (client.right - client.left).min(work.right - work.left);
            let height = (client.bottom - client.top).min(work.bottom - work.top);
            check(SetWindowPos(
                self.hwnd,
                null_mut(),
                pos.left.clamp(work.left, work.right - width),
                pos.top.clamp(work.top, work.bottom - height),
                width,
                height,
                SWP_NOZORDER | SWP_NOACTIVATE,
            ))?;
        }
        Ok(())
    }

    pub fn toggle(&mut self) -> Result<()> {
        let flags = SWP_FRAMECHANGED | SWP_NOZORDER | SWP_NOACTIVATE;
        // SAFETY: the manager and minifb share the same live HWND on one
        // thread. Capture placement before removing the frame, never change
        // display mode or topmost status.
        unsafe {
            if self.fullscreen {
                check(SetWindowLongW(self.hwnd, GWL_STYLE, self.style))?;
                check(SetWindowPlacement(self.hwnd, &self.placement))?;
                check(SetWindowPos(
                    self.hwnd,
                    null_mut(),
                    0,
                    0,
                    0,
                    0,
                    flags | SWP_NOMOVE | SWP_NOSIZE,
                ))?;
            } else {
                let r = self.monitor()?.rcMonitor;
                check(GetWindowPlacement(self.hwnd, &mut self.placement))?;
                if IsZoomed(self.hwnd) != 0 {
                    ShowWindow(self.hwnd, SW_RESTORE);
                }
                check(SetWindowLongW(
                    self.hwnd,
                    GWL_STYLE,
                    self.style & !(WS_OVERLAPPEDWINDOW as i32),
                ))?;
                check(SetWindowPos(
                    self.hwnd,
                    null_mut(),
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    flags,
                ))?;
            }
        }
        self.fullscreen = !self.fullscreen;
        Ok(())
    }
}

pub(super) fn button(window: &Window, button: minifb::MouseButton) -> bool {
    let code = if button == minifb::MouseButton::Left {
        VK_LBUTTON
    } else {
        VK_RBUTTON
    };
    // A release may have happened outside the client after losing focus.
    window.get_mouse_down(button) && unsafe { GetKeyState(code.into()) < 0 }
}

// minifb keeps the last frame pointer for WM_PAINT, including during modal
// resize. Own the backing memory beyond the caller's transient frame borrow.
pub(super) struct Output {
    pixels: Vec<u32>,
}
impl Output {
    pub fn new(window: &mut Window) -> Self {
        window.set_target_fps(60);
        window.update();
        Self { pixels: Vec::new() }
    }
    pub fn set_fullscreen(&mut self, _: bool) {}
    pub fn present_gl(
        &mut self,
        _: &mut Window,
        _: Viewport,
        _: coloniae_gl_present::Pixels<'_>,
    ) -> bool {
        false
    }
    pub fn drain(&mut self, window: &mut Window) {
        window.update();
    }
    pub fn begin(&mut self, _: &mut Window) {}
    pub fn submit(
        &mut self,
        window: &mut Window,
        frame: Scaled<'_>,
        (w, h): (usize, usize),
    ) -> minifb::Result<()> {
        let old = if self.pixels.len() != frame.pixels.len() {
            Some(std::mem::replace(&mut self.pixels, frame.pixels.to_vec()))
        } else {
            for span in frame.changed {
                self.pixels[span.clone()].copy_from_slice(&frame.pixels[span.clone()]);
            }
            None
        };
        let result = window.update_with_buffer(&self.pixels, w, h);
        drop(old);
        result
    }
}
