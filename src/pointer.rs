//! X11 owns the right-button gesture until release. A passive grab confines
//! motion to this game window. Normal hover and left input stay with minifb.
use minifb::Window;
use settlers2_rs::render::{HEIGHT, WIDTH};
use x11rb::{
    connection::Connection,
    protocol::{
        xproto::{ButtonIndex, ConnectionExt, EventMask, GrabMode, ModMask},
        Event,
    },
    rust_connection::RustConnection,
};
type Point = (i32, i32);
const CENTER: Point = (WIDTH as i32 / 2, HEIGHT as i32 / 2);

// Gold menu resolutions change only the physical game window. Both
// minifb samples and raw X events must pick the same logical pixel.
pub fn logical((w, h): (usize, usize), (x, y): Point) -> Point {
    (x * WIDTH as i32 / w as i32, y * HEIGHT as i32 / h as i32)
}

struct Track {
    physical: Point,
    logical: Point,
    recentre: Option<u64>,
}

impl Track {
    fn motion(&mut self, p: Point, sequence: u64) {
        // X orders synthetic motion after the warp request. Real motion
        // queued before that request still belongs to the old origin.
        if self.recentre.is_some_and(|s| sequence >= s) {
            self.physical = CENTER;
            self.recentre = None;
        }
        self.logical.0 += p.0 - self.physical.0;
        self.logical.1 += p.1 - self.physical.1;
        self.physical = p;
    }
    fn near_edge(&self) -> bool {
        let (x, y) = self.physical;
        x < 96 || y < 96 || x >= WIDTH as i32 - 96 || y >= HEIGHT as i32 - 96
    }
}

pub struct Pointer {
    connection: RustConnection,
    window: u32,
    size: (usize, usize),
    grab: bool,
    track: Option<Track>,
}

impl Pointer {
    pub fn connect(window: &Window) -> Option<Self> {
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
                if !grab {
                    eprintln!("X11 right grab unavailable, using window-limited motion");
                }
                Some(Self {
                    connection,
                    window: id,
                    size: window.get_size(),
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

    /// Drain short clicks in order, even during a slow redraw. Return false
    /// when the host should sample ordinary minifb motion instead.
    pub fn right_events(&mut self, mut sample: impl FnMut(Point, bool)) -> bool {
        if !self.grab {
            return false;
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
                    let p = logical(self.size, (i32::from(e.event_x), i32::from(e.event_y)));
                    self.track = Some(Track {
                        physical: p,
                        logical: p,
                        recentre: None,
                    });
                    used = true;
                    sample(p, true);
                }
                Event::MotionNotify(e) => {
                    if let Some(t) = &mut self.track {
                        t.motion(
                            logical(self.size, (i32::from(e.event_x), i32::from(e.event_y))),
                            seq,
                        );
                        sample(t.logical, true);
                    }
                }
                Event::ButtonRelease(e) if e.detail == 3 => {
                    if let Some(mut t) = self.track.take() {
                        t.motion(
                            logical(self.size, (i32::from(e.event_x), i32::from(e.event_y))),
                            seq,
                        );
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
                    (self.size.0 / 2) as i16,
                    (self.size.1 / 2) as i16,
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

    pub fn move_to(&self, (x, y): (i32, i32)) -> bool {
        let x = (i64::from(x) * self.size.0 as i64 + WIDTH as i64 / 2) / WIDTH as i64;
        let y = (i64::from(y) * self.size.1 as i64 + HEIGHT as i64 / 2) / HEIGHT as i64;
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
    let mut t = Track {
        physical: (999, 10),
        logical: (999, 10),
        recentre: Some(100),
    };
    assert!(t.near_edge());
    t.motion((1002, 12), 99);
    assert_eq!(t.logical, (1002, 12));
    t.motion(CENTER, 100);
    assert!(!t.near_edge());
    assert_eq!(t.logical, (1002, 12));
    t.motion((CENTER.0 + 9, CENTER.1 - 3), 100);
    assert_eq!(t.logical, (1011, 9));
    // Some X servers coalesce the synthetic event with the next real one.
    t.recentre = Some(103);
    t.motion((CENTER.0 - 8, CENTER.1 + 3), 104);
    assert_eq!(t.logical, (1003, 12));
}

#[test]
fn game_window_sizes_preserve_logical_center_and_panel_positions() {
    for size in [(640, 480), (800, 600), (WIDTH, HEIGHT)] {
        let (w, h) = (size.0 as i32, size.1 as i32);
        assert_eq!(logical(size, (w / 2, h / 2)), CENTER);
        assert_eq!(logical(size, (w / 4, 3 * h / 4)), (256, 576));
        assert_eq!(logical(size, (0, 0)), (0, 0));
    }
}
