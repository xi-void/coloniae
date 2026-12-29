use super::{Result, Window};
use x11rb::{
    connection::Connection,
    protocol::xproto::{
        AtomEnum, ClientMessageEvent, ConfigureWindowAux, ConnectionExt, EventMask, PropMode,
    },
    rust_connection::RustConnection,
    wrapper::ConnectionExt as _,
};

pub(super) struct Manager {
    conn: RustConnection,
    client: u32,
    root: u32,
    state: u32,
    atom: u32,
    managed: bool,
    pub fullscreen: bool,
    restore: Option<ConfigureWindowAux>,
}
impl Manager {
    pub fn new(win: &Window) -> Result<Self> {
        let client = u32::try_from(win.get_window_handle() as usize)?;
        let (conn, screen) = x11rb::connect(None)?;
        let root = conn.setup().roots[screen].root;
        // ICCCM instance and class. Keep the desktop identity stable as
        // the launcher and individual maps change the window title.
        conn.change_property8(
            PropMode::REPLACE,
            client,
            AtomEnum::WM_CLASS,
            AtomEnum::STRING,
            b"coloniae\0coloniae\0",
        )?
        .check()?;
        let intern =
            |name: &[u8]| -> Result<u32> { Ok(conn.intern_atom(false, name)?.reply()?.atom) };
        let atom = intern(b"_NET_WM_STATE_FULLSCREEN")?;
        let state = intern(b"_NET_WM_STATE")?;
        let supported = intern(b"_NET_SUPPORTED")?;
        let caps = conn
            .get_property(false, root, supported, AtomEnum::ATOM, 0, 4096)?
            .reply()?;
        let managed = caps
            .value32()
            .is_some_and(|mut list| list.any(|a| a == atom));
        Ok(Self {
            conn,
            client,
            root,
            state,
            atom,
            managed,
            fullscreen: false,
            restore: None,
        })
    }
    pub fn resize(&self, (w, h): (usize, usize)) -> Result<()> {
        self.conn
            .configure_window(
                self.client,
                &ConfigureWindowAux::new().width(w as u32).height(h as u32),
            )?
            .check()?;
        Ok(())
    }
    pub fn toggle(&mut self) -> Result<()> {
        let enter = !self.fullscreen;
        if self.managed {
            // The WM handles frame extents, the active monitor and restoration
            // of both normal and maximized windows. Never switch RandR modes.
            let event = ClientMessageEvent::new(
                32,
                self.client,
                self.state,
                [u32::from(enter), self.atom, 0, 1, 0],
            );
            self.conn
                .send_event(
                    false,
                    self.root,
                    EventMask::SUBSTRUCTURE_NOTIFY | EventMask::SUBSTRUCTURE_REDIRECT,
                    event,
                )?
                .check()?;
        } else {
            // Bare X servers (including Xvfb) have no EWMH window manager.
            let geometry = |w| -> Result<_> { Ok(self.conn.get_geometry(w)?.reply()?) };
            let target = if enter {
                let old = geometry(self.client)?;
                self.restore = Some(
                    ConfigureWindowAux::new()
                        .x(i32::from(old.x))
                        .y(i32::from(old.y))
                        .width(u32::from(old.width))
                        .height(u32::from(old.height)),
                );
                let desktop = geometry(self.root)?;
                ConfigureWindowAux::new()
                    .x(0)
                    .y(0)
                    .width(u32::from(desktop.width))
                    .height(u32::from(desktop.height))
            } else {
                self.restore.take().ok_or("missing X11 window geometry")?
            };
            self.conn.configure_window(self.client, &target)?.check()?;
        }
        self.fullscreen = enter;
        Ok(())
    }
}
