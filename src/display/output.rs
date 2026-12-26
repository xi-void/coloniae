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

pub(super) struct Output {
    gpu: Option<s2_gl_present::Presenter>,
    shared: Option<Shared>,
    previous: Option<Instant>,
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
        // On either direct path we can wait *before* polling instead.
        window.set_target_fps(if gpu.is_some() || shared.is_some() {
            0
        } else {
            60
        });
        Self {
            gpu,
            shared,
            previous: None,
        }
    }

    fn opengl(window: &Window, explicit: bool) -> Result<s2_gl_present::Presenter> {
        let client = u32::try_from(window.get_window_handle() as usize)?;
        let (conn, _) = x11rb::connect(None)?;
        if !explicit && !conn.query_extension(b"DRI3")?.reply()?.present {
            return Err("server lacks DRI3".into());
        }
        let visual = conn.get_window_attributes(client)?.reply()?.visual;
        let gl = s2_gl_present::Presenter::new(client, visual)?;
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
        frame: s2_gl_present::Pixels<'_>,
    ) -> bool {
        let Some(gl) = &mut self.gpu else {
            return false;
        };
        if gl.show(frame, view.source, view.window, view.origin, view.extent) {
            return true;
        }
        eprintln!("OpenGL presentation failed, using CPU scaling");
        self.gpu = None;
        if self.shared.is_none() {
            window.set_target_fps(60);
        }
        false
    }

    pub(super) fn begin(&mut self, window: &mut Window) {
        if self.gpu.is_some() || self.shared.is_some() {
            if let Some(last) = self.previous {
                if let Some(delay) = FRAME.checked_sub(last.elapsed()) {
                    std::thread::sleep(delay);
                }
            }
            self.previous = Some(Instant::now());
            window.update();
        }
    }

    // The launcher needs to wait for held controls to be released even
    // when it is no longer presenting. Both paths remain rate limited.
    pub(super) fn drain(&mut self, window: &mut Window) {
        if self.gpu.is_some() || self.shared.is_some() {
            self.begin(window);
        } else {
            window.update();
        }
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
            let file = File::from(memfd_create("settlers2-frame", MemfdFlags::CLOEXEC)?);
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
