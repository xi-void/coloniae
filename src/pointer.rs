//! One-shot X11 pointer motion for Gold activity windows. minifb owns all
//! input events. This separate connection never selects or injects buttons.
use minifb::Window;
use x11rb::{protocol::xproto::ConnectionExt, rust_connection::RustConnection};

pub struct Pointer {
    connection: RustConnection,
    window: u32,
}

impl Pointer {
    pub fn connect(window: &Window) -> Option<Self> {
        // minifb 0.28 with only the X11 backend returns the XID as a pointer.
        // Never dereference it. The fixed window has one pixel per game pixel.
        let id = u32::try_from(window.get_window_handle() as usize).ok()?;
        if id == 0 {
            return None;
        }
        match x11rb::connect(None) {
            Ok((connection, _)) => Some(Self {
                connection,
                window: id,
            }),
            Err(err) => {
                eprintln!("Automatic flag cursor positioning unavailable: {err}");
                None
            }
        }
    }

    pub fn move_to(&self, (x, y): (i32, i32)) -> bool {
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
