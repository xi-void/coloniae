//! X11 owns the right-button gesture until release. A passive grab confines
//! motion to this game window when available. XFWM may reserve it, in
//! which case use the normal X11 button grab received through minifb.
use super::display::Viewport;
use minifb::Window;
use x11rb::{
    connection::Connection,
    protocol::{
        xproto::{ButtonIndex, ConnectionExt, EventMask, GrabMode, ModMask},
        Event,
    },
    rust_connection::RustConnection,
};
type Point = (i32, i32);
struct Track {
    physical: Point,
    view: Viewport,
    logical: Point,
    recentre: Option<u64>,
    rebase: Option<u16>,
}

impl Track {
    fn motion(&mut self, p: Point, sequence: u64) {
        if let Some(seq) = self.rebase {
            if (sequence as u16).wrapping_sub(seq) > i16::MAX as u16 {
                return;
            }
            self.rebase = None;
        }
        // X orders synthetic motion after the warp request. Real motion
        // queued before that request still belongs to the old origin.
        if self.recentre.is_some_and(|s| sequence >= s) {
            self.physical = self.view.center();
            self.recentre = None;
        }
        let prev = self.view.unbounded(self.physical);
        let next = self.view.unbounded(p);
        self.logical.0 += next.0 - prev.0;
        self.logical.1 += next.1 - prev.1;
        self.physical = p;
    }
    fn near_edge(&self) -> bool {
        let (x, y) = self.physical;
        let (w, h) = self.view.window;
        let edge = |p: i32, len: usize| {
            let margin = (len as i32 / 4).min(96);
            p < margin || p >= len as i32 - margin
        };
        edge(x, w) || edge(y, h)
    }
}

pub struct Pointer {
    connection: RustConnection,
    window: u32,
    view: Viewport,
    grab: bool,
    track: Option<Track>,
}

impl Pointer {
    pub fn connect(window: &Window, view: Viewport) -> Option<Self> {
        // minifb 0.28 with only the X11 backend returns the XID as a pointer.
        // Never dereference it.
        let id = u32::try_from(window.get_window_handle() as usize).ok()?;
        if id == 0 {
            return None;
        }
        match x11rb::connect(None) {
            Ok((connection, _)) => {
                let grab = connection
                    .grab_button(
                        false,
                        id,
                        EventMask::BUTTON_PRESS
                            | EventMask::BUTTON_RELEASE
                            | EventMask::POINTER_MOTION,
                        GrabMode::ASYNC,
                        GrabMode::ASYNC,
                        id,
                        x11rb::NONE,
                        ButtonIndex::M3,
                        ModMask::ANY,
                    )
                    .is_ok_and(|r| r.check().is_ok());
                Some(Self {
                    connection,
                    window: id,
                    view,
                    grab,
                    track: None,
                })
            }
            Err(err) => {
                eprintln!("Automatic flag cursor positioning unavailable: {err}");
                None
            }
        }
    }

    pub fn set_view(&mut self, view: Viewport) {
        if self.view != view {
            self.view = view;
            if let Some(t) = &mut self.track {
                // A resize can move the client origin under a held pointer.
                // Discard any queued pre-resize delta, retaining the grab.
                t.view = view;
                t.recentre = None;
                if let Some(reply) = self
                    .connection
                    .query_pointer(self.window)
                    .ok()
                    .and_then(|c| c.reply().ok())
                {
                    t.physical = (reply.win_x.into(), reply.win_y.into());
                    t.rebase = self.grab.then_some(reply.sequence);
                }
            }
        }
    }
    // With an implicit X11 grab minifb still reports motion outside the
    // image. Rebase only at a physical edge, after a confirmed warp.
    fn sampled_right(
        &mut self,
        window: &Window,
        down: bool,
        mut sample: impl FnMut(Point, bool),
    ) -> bool {
        if !down {
            if let Some(t) = self.track.take() {
                sample(t.logical, false);
                return true;
            }
            return false;
        }
        let Some((x, y)) = window.get_mouse_pos(minifb::MouseMode::Pass) else {
            return false;
        };
        let physical = (x as i32, y as i32);
        if self.track.is_none() {
            let Some(logical) = self.view.logical(physical) else {
                return false;
            };
            self.track = Some(Track {
                view: self.view,
                physical,
                logical,
                recentre: None,
                rebase: None,
            });
        }
        let t = self.track.as_mut().unwrap();
        t.motion(physical, 0);
        sample(t.logical, true);
        let center = self.view.center();
        if t.near_edge() && self.warp(center) {
            self.track.as_mut().unwrap().physical = center;
        }
        true
    }

    /// Abandon a captured gesture without replaying motion, warping an
    /// unfocused window or synthesizing a click on return.
    pub fn cancel(&mut self) {
        self.track = None;
        if self.grab {
            while let Ok(Some(_)) = self.connection.poll_for_event() {}
        }
    }

    /// Drain short clicks in order, even during a slow redraw. Return false
    /// when the host should sample ordinary minifb motion instead.
    pub fn right_events(
        &mut self,
        window: &Window,
        down: bool,
        mut sample: impl FnMut(Point, bool),
    ) -> bool {
        if !self.grab {
            return self.sampled_right(window, down, sample);
        }
        let mut used = self.track.is_some();
        loop {
            let (event, seq) = match self.connection.poll_for_event_with_sequence() {
                Ok(Some(e)) => e,
                Ok(None) => break,
                Err(_) => {
                    self.grab = false;
                    self.track = None;
                    return false;
                }
            };
            match event {
                Event::ButtonPress(e) if e.detail == 3 => {
                    let physical = (i32::from(e.event_x), i32::from(e.event_y));
                    let Some(p) = self.view.logical(physical) else {
                        continue;
                    };
                    self.track = Some(Track {
                        physical,
                        view: self.view,
                        rebase: None,
                        logical: p,
                        recentre: None,
                    });
                    used = true;
                    sample(p, true);
                }
                Event::MotionNotify(e) => {
                    if let Some(t) = &mut self.track {
                        t.motion((i32::from(e.event_x), i32::from(e.event_y)), seq);
                        sample(t.logical, true);
                    }
                }
                Event::ButtonRelease(e) if e.detail == 3 => {
                    if let Some(mut t) = self.track.take() {
                        t.motion((i32::from(e.event_x), i32::from(e.event_y)), seq);
                        sample(t.logical, true);
                        sample(t.logical, false);
                    }
                }
                _ => {}
            }
        }
        if let Some(t) = &mut self.track {
            if t.near_edge() && t.recentre.is_none() {
                let w = self.window;
                if let Ok(cookie) = self.connection.warp_pointer(
                    w,
                    w,
                    0,
                    0,
                    0,
                    0,
                    self.view.center().0 as i16,
                    self.view.center().1 as i16,
                ) {
                    let seq = cookie.sequence_number();
                    if cookie.check().is_ok() {
                        t.recentre = Some(seq);
                    }
                }
            }
        }
        used
    }

    /// Refresh only the visible software hand. Leave the input event queue
    /// and the press/release sample used for hit testing untouched.
    pub fn position(&self) -> Option<Point> {
        let p = self
            .connection
            .query_pointer(self.window)
            .ok()?
            .reply()
            .ok()?;
        if !p.same_screen
            || p.mask.intersects(
                x11rb::protocol::xproto::KeyButMask::BUTTON1
                    | x11rb::protocol::xproto::KeyButMask::BUTTON3,
            )
        {
            return None;
        }
        self.view.logical((p.win_x.into(), p.win_y.into()))
    }

    pub fn move_to(&self, p: Point) -> bool {
        self.warp(self.view.physical(p))
    }

    fn warp(&self, (x, y): Point) -> bool {
        let (Ok(x), Ok(y)) = (i16::try_from(x), i16::try_from(y)) else {
            return false;
        };
        let w = self.window;
        // The server checks the source window at execution time. Never pull
        // the cursor back from another window if it already left the game.
        let request = self.connection.warp_pointer(w, w, 0, 0, 0, 0, x, y);
        let Ok(request) = request else {
            return false;
        };
        if request.check().is_err() {
            return false;
        }
        // Compositors may ignore or constrain motion. Only move the software
        // hand immediately when the server confirms the requested position.
        let Ok(query) = self.connection.query_pointer(w) else {
            return false;
        };
        query
            .reply()
            .is_ok_and(|p| p.same_screen && (p.win_x, p.win_y) == (x, y))
    }
}

#[test]
fn x11_recentre_excludes_feedback_but_keeps_queued_motion() {
    let view = Viewport::new(Default::default(), (1024, 768), Default::default());
    let center = view.center();
    let mut t = Track {
        view,
        rebase: None,
        physical: (999, 10),
        logical: (999, 10),
        recentre: Some(100),
    };
    assert!(t.near_edge());
    t.motion((1002, 12), 99);
    assert_eq!(t.logical, (1002, 12));
    t.motion(center, 100);
    assert!(!t.near_edge());
    assert_eq!(t.logical, (1002, 12));
    t.motion((center.0 + 9, center.1 - 3), 100);
    assert_eq!(t.logical, (1011, 9));
    // Some X servers coalesce the synthetic event with the next real one.
    t.recentre = Some(103);
    t.motion((center.0 - 8, center.1 + 3), 104);
    assert_eq!(t.logical, (1003, 12));
}

#[test]
fn scaled_drag_accumulates_subpixel_motion_and_rebases_after_resize() {
    let view = Viewport::new(
        settlers2_rs::render::Resolution::ALL[3],
        (1920, 1080),
        Default::default(),
    );
    let origin = (1900, 510);
    let mut t = Track {
        view,
        physical: origin,
        logical: view.logical(origin).unwrap(),
        recentre: None,
        rebase: None,
    };
    for x in 1901..1911 {
        t.motion((x, 510), 2);
    }
    assert_eq!(t.logical, view.unbounded((1910, 510)));
    assert!(t.near_edge());
    let anchor = t.logical;
    t.recentre = Some(3);
    t.motion(view.center(), 3);
    assert_eq!(t.logical, anchor);
    t.motion((969, 531), 4);
    assert_eq!(t.logical, (anchor.0 + 4, anchor.1 - 4));
    let end = t.logical;
    t.rebase = Some(6);
    t.motion((0, 0), 5);
    assert_eq!(t.logical, end);
    t.motion((969, 531), 6);
    assert_eq!(t.logical, end);
}
