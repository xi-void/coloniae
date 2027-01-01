//! Capture only a drag that began over the image. Keep the logical position
//! continuous across a verified physical recenter, including at fractional zoom.
use crate::display::Viewport;
use minifb::Window;
use windows_sys::Win32::{
    Foundation::{HWND, POINT},
    Graphics::Gdi::{ClientToScreen, ScreenToClient},
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};
type Point = (i32, i32);
pub struct Pointer {
    hwnd: HWND,
    view: Viewport,
    drag: Option<(Point, Point)>,
}

impl Pointer {
    pub fn connect(window: &Window, view: Viewport) -> Option<Self> {
        Some(Self {
            hwnd: window.get_window_handle(),
            view,
            drag: None,
        })
    }

    fn client(&self) -> Option<Point> {
        let mut p = POINT::default();
        // SAFETY: user32 fills a local POINT. Never steer another window.
        unsafe {
            (GetForegroundWindow() == self.hwnd
                && GetCursorPos(&mut p) != 0
                && ScreenToClient(self.hwnd, &mut p) != 0)
                .then_some((p.x, p.y))
        }
    }

    pub fn set_view(&mut self, view: Viewport) {
        if self.view != view {
            self.view = view;
            if let (Some(p), Some((prev, _))) = (self.client(), &mut self.drag) {
                *prev = p;
            }
        }
    }

    pub fn cancel(&mut self) {
        // SAFETY: release only this thread's own capture.
        if self.drag.take().is_some() && unsafe { GetCapture() == self.hwnd } {
            unsafe {
                ReleaseCapture();
            }
        }
    }

    pub fn right_events(
        &mut self,
        _: &Window,
        down: bool,
        mut sample: impl FnMut(Point, bool),
    ) -> bool {
        if !down {
            if let Some((_, logical)) = self.drag {
                self.cancel();
                sample(logical, false);
                return true;
            }
            return false;
        }
        let Some(p) = self.client() else {
            self.cancel();
            return false;
        };
        if self.drag.is_none() {
            let Some(logical) = self.view.logical(p) else {
                return false;
            };
            // SAFETY: capture is scoped to the current foreground gesture.
            unsafe {
                SetCapture(self.hwnd);
            }
            self.drag = Some((p, logical));
        }
        let (prev, mut logical) = self.drag.unwrap();
        let a = self.view.unbounded(prev);
        let b = self.view.unbounded(p);
        logical.0 += b.0 - a.0;
        logical.1 += b.1 - a.1;
        sample(logical, true);
        let edge = |x: i32, size: usize| {
            let m = (size as i32 / 4).min(96);
            x < m || x >= size as i32 - m
        };
        let center = self.view.center();
        let near = edge(p.0, self.view.window.0) || edge(p.1, self.view.window.1);
        let next = if near && self.warp(center) { center } else { p };
        self.drag = Some((next, logical));
        true
    }

    pub fn position(&self) -> Option<Point> {
        // SAFETY: query this thread's button state before refreshing the hand.
        if unsafe { GetKeyState(VK_LBUTTON.into()) < 0 || GetKeyState(VK_RBUTTON.into()) < 0 } {
            return None;
        }
        self.view.logical(self.client()?)
    }

    pub fn move_to(&self, p: Point) -> bool {
        self.client()
            .and_then(|pos| self.view.logical(pos))
            .is_some()
            && self.warp(self.view.physical(p))
    }

    fn warp(&self, (x, y): Point) -> bool {
        let mut p = POINT { x, y };
        // SAFETY: translate a local client point only while foreground.
        unsafe {
            GetForegroundWindow() == self.hwnd
                && ClientToScreen(self.hwnd, &mut p) != 0
                && SetCursorPos(p.x, p.y) != 0
                && self.client() == Some((x, y))
        }
    }
}

impl Drop for Pointer {
    fn drop(&mut self) {
        self.cancel();
    }
}
