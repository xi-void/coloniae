//! X11 upload and input cadence. The game still draws the original hand into
//! the logical frame. Nothing here selects or advances simulation work.
use super::{
    viewport::{Scaled, Viewport},
    Result, Window,
};
use rustix::fs::{memfd_create, MemfdFlags};
use std::fs::File;
use std::os::unix::fs::FileExt;
use std::time::{Duration, Instant};
use x11rb::{
    connection::Connection,
    protocol::{
        shm::ConnectionExt as _,
        xproto::{ConnectionExt as _, CreateGCAux, ImageFormat, ImageOrder, VisualClass},
    },
    rust_connection::RustConnection,
};

const FRAME: Duration = Duration::from_nanos(1_000_000_000 / 60);

#[derive(Default)]
struct FrameClock {
    next: Option<Instant>,
    vsync: bool,
}

impl FrameClock {
    fn delay(&self, now: Instant) -> Duration {
        let remaining = self.next.unwrap_or(now).saturating_duration_since(now);
        if self.vsync {
            // Allow the driver to fill its swap queue. Forcing a sleep before
            // each poll here would compete with the wait at swap. Still cap
            // sustained throughput on fast displays and nonblocking drivers.
            remaining.saturating_sub(FRAME * 3)
        } else {
            remaining
        }
    }

    fn wait(&mut self) {
        let delay = self.delay(Instant::now());
        if !delay.is_zero() {
            std::thread::sleep(delay);
        }
        self.started(Instant::now());
    }

    fn started(&mut self, now: Instant) {
        // Retain the cadence when a synchronized swap returns early. Never
        // accumulate missed display intervals across a stall or a pause.
        let base = if self.vsync {
            now.max(self.next.unwrap_or(now))
        } else {
            now
        };
        self.next = Some(base + FRAME);
    }
}

pub(super) struct Output {
    pub(super) gpu: Option<coloniae_gl_present::Presenter>,
    shared: Option<Shared>,
    clock: FrameClock,
}

impl Output {
    pub(super) fn new(window: &mut Window) -> Self {
        let requested = std::env::var("S2_PRESENT").unwrap_or_default();
        let log = std::env::var_os("S2_TIMING").is_some();
        let gpu = if requested == "cpu" {
            None
        } else {
            match Self::opengl(window, requested == "gl") {
                Ok(gl) => Some(gl),
                Err(err) => {
                    if log || requested == "gl" {
                        eprintln!("OpenGL unavailable: {err}");
                    }
                    None
                }
            }
        };
        // The shared path allocates a backing file only if used.
        let shared = Shared::connect(window).ok();
        if log {
            if let Some(gl) = &gpu {
                eprintln!("X11 presentation: OpenGL / {}", gl.renderer());
            } else {
                eprintln!(
                    "X11 presentation: {}",
                    if shared.is_some() {
                        "MIT-SHM"
                    } else {
                        "XPutImage"
                    }
                );
            }
        }
        // minifb normally queries the pointer after XPutImage and then sleeps.
        // Direct outputs have their own clock and must not also sleep here.
        window.set_target_fps(if gpu.is_some() || shared.is_some() {
            0
        } else {
            60
        });
        Self {
            gpu,
            shared,
            clock: FrameClock::default(),
        }
    }

    pub(super) fn set_fullscreen(&mut self, enabled: bool) {
        let accepted = self.gpu.as_mut().is_some_and(|gl| gl.set_vsync(enabled));
        self.clock = FrameClock {
            next: None,
            vsync: enabled && accepted,
        };
        if self.gpu.is_some() && std::env::var_os("S2_TIMING").is_some() {
            eprintln!(
                "EGL swap interval {} accepted={accepted}",
                u8::from(enabled)
            );
        }
    }

    fn opengl(window: &Window, explicit: bool) -> Result<coloniae_gl_present::Presenter> {
        let client = u32::try_from(window.get_window_handle() as usize)?;
        let (conn, _) = x11rb::connect(None)?;
        if !explicit && !conn.query_extension(b"DRI3")?.reply()?.present {
            return Err("server lacks DRI3".into());
        }
        let visual = conn.get_window_attributes(client)?.reply()?.visual;
        let gl = coloniae_gl_present::Presenter::new(client, visual)?;
        let driver = gl.renderer().to_ascii_lowercase();
        if !explicit
            && ["llvmpipe", "softpipe", "swrast", "software rasterizer"]
                .iter()
                .any(|name| driver.contains(name))
        {
            return Err("software GL driver".into());
        }
        Ok(gl)
    }

    /// The caller falls through to the CPU scaler on the very same frame.
    pub(super) fn present_gl(
        &mut self,
        window: &mut Window,
        view: Viewport,
        frame: coloniae_gl_present::Pixels<'_>,
    ) -> bool {
        let Some(gl) = &mut self.gpu else {
            return false;
        };
        // Cap synchronized submissions, not the start of CPU work. A slow
        // poll or paint can use the time left before the submission deadline.
        // Swap backpressure still counts toward the next interval.
        if self.clock.vsync {
            self.clock.wait();
        }
        if gl.show(frame, view.source, view.window, view.origin, view.extent) {
            return true;
        }
        eprintln!("OpenGL presentation failed, using CPU scaling");
        self.gpu = None;
        self.clock = FrameClock::default();
        if self.shared.is_none() {
            window.set_target_fps(60);
        }
        false
    }

    pub(super) fn begin(&mut self, window: &mut Window) {
        if self.gpu.is_some() || self.shared.is_some() {
            if !self.clock.vsync {
                self.clock.wait();
            }
            window.update();
        }
    }

    // The launcher needs to wait for held controls to be released even
    // when it is no longer presenting. Both paths remain rate limited.
    pub(super) fn drain(&mut self, window: &mut Window) {
        if self.gpu.is_some() || self.shared.is_some() {
            self.clock.wait();
        }
        window.update();
    }

    pub(super) fn submit(
        &mut self,
        window: &mut Window,
        frame: Scaled<'_>,
        (w, h): (usize, usize),
    ) -> minifb::Result<()> {
        if let Some(shared) = &mut self.shared {
            match shared.put(&frame, w, h) {
                Ok(()) => return Ok(()),
                Err(err) => {
                    // Includes local servers without fd passing. Close the
                    // connection and release its GC and segment on fallback.
                    eprintln!("X11 shared image unavailable, using XPutImage: {err}");
                    self.shared = None;
                    window.set_target_fps(60);
                }
            }
        }
        window.update_with_buffer(frame.pixels, w, h)
    }
}

#[test]
fn swap_pacing_does_not_add_a_second_refresh_wait() {
    let start = Instant::now();
    let mut clock = FrameClock {
        vsync: true,
        next: None,
    };
    for i in 0..180 {
        let now = start + FRAME * i;
        assert!(clock.delay(now).is_zero());
        clock.started(now);
    }
    // A long interruption discards display deadlines, independent of
    // elapsed simulation time. It cannot grant an unbounded burst.
    let stalled = start + Duration::from_secs(60);
    for i in 0u32..120 {
        let ready = stalled + FRAME * i.saturating_sub(3);
        assert!(clock.delay(ready).is_zero());
        clock.started(ready);
        if i >= 3 {
            assert_eq!(clock.delay(ready), FRAME);
        }
    }
}

#[test]
fn host_pacing_waits_before_polling_and_restarts_after_a_stall() {
    let start = Instant::now();
    let mut clock = FrameClock::default();
    assert!(clock.delay(start).is_zero());
    clock.started(start);
    assert_eq!(clock.delay(start + FRAME / 2), FRAME / 2);
    let late = start + FRAME * 10;
    assert!(clock.delay(late).is_zero());
    clock.started(late);
    assert_eq!(clock.delay(late), FRAME);
}

struct Shared {
    conn: RustConnection,
    client: u32,
    gc: u32,
    buffer: Option<(u32, File, usize)>,
}

impl Shared {
    fn connect(window: &Window) -> Result<Self> {
        let client = u32::try_from(window.get_window_handle() as usize)?;
        let (conn, screen) = x11rb::connect(None)?;
        let version = conn.shm_query_version()?.reply()?;
        let setup = conn.setup();
        let visual = conn.get_window_attributes(client)?.reply()?.visual;
        let rgb = setup.roots[screen]
            .allowed_depths
            .iter()
            .filter(|d| d.depth == 24)
            .flat_map(|d| &d.visuals)
            .any(|v| {
                v.visual_id == visual
                    && v.class == VisualClass::TRUE_COLOR
                    && (v.red_mask, v.green_mask, v.blue_mask) == (0xff0000, 0xff00, 0xff)
            });
        if (version.major_version, version.minor_version) < (1, 2)
            || !cfg!(target_endian = "little")
            || setup.image_byte_order != ImageOrder::LSB_FIRST
            || !rgb
            || !setup
                .pixmap_formats
                .iter()
                .any(|f| f.depth == 24 && f.bits_per_pixel == 32)
        {
            return Err("unsupported shared X11 format".into());
        }
        let gc = conn.generate_id()?;
        conn.create_gc(gc, client, &CreateGCAux::new())?.check()?;
        Ok(Self {
            conn,
            client,
            gc,
            buffer: None,
        })
    }

    fn put(&mut self, frame: &Scaled<'_>, width: usize, height: usize) -> Result<()> {
        let (w, h) = (u16::try_from(width)?, u16::try_from(height)?);
        assert_eq!(width * height, frame.pixels.len());
        let size = std::mem::size_of_val(frame.pixels);
        let allocate = self
            .buffer
            .as_ref()
            .is_none_or(|(_, _, capacity)| *capacity < size);
        if allocate {
            let segment = self.conn.generate_id()?;
            let file = File::from(memfd_create("coloniae-frame", MemfdFlags::CLOEXEC)?);
            file.set_len(size as u64)?;
            self.conn
                .shm_attach_fd(segment, file.try_clone()?, true)?
                .check()?;
            if let Some((old, _, _)) = self.buffer.replace((segment, file, size)) {
                self.conn.shm_detach(old)?.check()?;
            }
        }
        let (segment, file, _) = self.buffer.as_ref().unwrap();
        if allocate {
            file.write_all_at(bytemuck::cast_slice(frame.pixels), 0)?;
        } else {
            for span in frame.changed {
                let offset = (span.start * std::mem::size_of::<u32>()) as u64;
                file.write_all_at(bytemuck::cast_slice(&frame.pixels[span.clone()]), offset)?;
            }
        }
        // This round trip fences server reads before the next write. It
        // does not imply compositor completion, vblank or physical scanout.
        self.conn
            .shm_put_image(
                self.client,
                self.gc,
                w,
                h,
                0,
                0,
                w,
                h,
                0,
                0,
                24,
                ImageFormat::Z_PIXMAP.into(),
                false,
                *segment,
                0,
            )?
            .check()?;
        Ok(())
    }
}
