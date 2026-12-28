//! Optional Linux/X11 presentation ABI. Keep raw pointers out of the engine.
//! One current EGL context per host thread. Destroy before the X11 window.
#![deny(unsafe_op_in_unsafe_fn)]
use libloading::Library;
use std::ffi::{c_char, c_void, CStr};
use std::ptr::{null, null_mut};

mod decals;
pub use decals::{Decal, Transform};

type Handle = *mut c_void;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

// Load just the core entry points used here. Signatures follow EGL 1.5
// (X11 native platform) and desktop OpenGL 3.3 on Linux.
macro_rules! api {
    ($name:ident, $soname:literal, $($symbol:ident($($arg:ty),*) $(-> $ret:ty)?;)+) => {
        #[allow(non_snake_case)]
        struct $name {
            $($symbol: unsafe extern "C" fn($($arg),*) $(-> $ret)?,)+
            _library: Library,
        }
        impl $name {
            fn load() -> Result<Self> {
                // SAFETY: the ABI declarations below match the named system
                // libraries. Keep the handle alive as long as any symbol.
                unsafe {
                    let library = Library::new($soname)?;
                    Ok(Self {
                        $($symbol: *library.get(concat!(stringify!($symbol), "\0").as_bytes())?,)+
                        _library: library,
                    })
                }
            }
        }
    };
}

api! { Egl, "libEGL.so.1",
    eglGetPlatformDisplay(u32,Handle,*const isize) -> Handle;
    eglInitialize(Handle,*mut i32,*mut i32) -> u32;
    eglBindAPI(u32) -> u32;
    eglChooseConfig(Handle,*const i32,*mut Handle,i32,*mut i32) -> u32;
    eglGetConfigAttrib(Handle,Handle,i32,*mut i32) -> u32;
    eglCreatePlatformWindowSurface(Handle,Handle,Handle,*const isize) -> Handle;
    eglCreateContext(Handle,Handle,Handle,*const i32) -> Handle;
    eglMakeCurrent(Handle,Handle,Handle,Handle) -> u32;
    eglGetCurrentContext() -> Handle;
    eglSwapInterval(Handle,i32) -> u32;
    eglSwapBuffers(Handle,Handle) -> u32;
    eglDestroyContext(Handle,Handle) -> u32;
    eglDestroySurface(Handle,Handle) -> u32;
    eglTerminate(Handle) -> u32;
}

api! { Gl, "libOpenGL.so.0",
    glGetString(u32) -> *const c_char;
    glGetError() -> u32;
    glCreateShader(u32) -> u32;
    glShaderSource(u32,i32,*const *const c_char,*const i32);
    glCompileShader(u32);
    glGetShaderiv(u32,u32,*mut i32);
    glCreateProgram() -> u32;
    glAttachShader(u32,u32);
    glLinkProgram(u32);
    glGetProgramiv(u32,u32,*mut i32);
    glUseProgram(u32);
    glGetUniformLocation(u32,*const c_char) -> i32;
    glUniform1i(i32,i32);
    glUniform4fv(i32,i32,*const f32);
    glBlendFunc(u32,u32);
    glEnable(u32);
    glDeleteTextures(i32,*const u32);
    glUniform4uiv(i32,i32,*const u32);
    glPixelStorei(u32,i32);
    glUniform4i(i32,i32,i32,i32,i32);
    glGenVertexArrays(i32,*mut u32);
    glBindVertexArray(u32);
    glGenTextures(i32,*mut u32);
    glBindTexture(u32,u32);
    glActiveTexture(u32);
    glTexParameteri(u32,u32,i32);
    glTexImage2D(u32,i32,i32,i32,i32,i32,u32,u32,*const c_void);
    glTexSubImage2D(u32,i32,i32,i32,i32,i32,u32,u32,*const c_void);
    glViewport(i32,i32,i32,i32);
    glDisable(u32);
    glDrawArrays(u32,i32,i32);
    glGenQueries(i32,*mut u32);
    glDeleteQueries(i32,*const u32);
    glBeginQuery(u32,u32);
    glEndQuery(u32);
    glGetQueryObjectui64v(u32,u32,*mut u64);
}

const VERTEX: &CStr = c"#version 330 core
void main() {
    vec2 p = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2);
    gl_Position = vec4(2.0 * p - 1.0, 0.0, 1.0);
}";

// Integer pixel centers exactly match Viewport::logical. Texture row zero
// is the top of the original frame. gl_FragCoord starts at bottom left.
const FRAGMENT: &CStr = c"#version 330 core
uniform sampler2D frame;
uniform ivec4 view;
uniform int indexed;
uniform uvec4 palette[64];
uniform sampler2D artist;
out vec4 color;
void main() {
    ivec2 pixel = ivec2(gl_FragCoord.xy);
    ivec2 p = ivec2(pixel.x - view.x, view.y - 1 - pixel.y);
    color = vec4(0, 0, 0, 1);
    if (all(greaterThanEqual(p, ivec2(0))) && all(lessThan(p, view.zw))) {
        ivec2 extent = textureSize(frame, 0);
        ivec2 texel = (2 * p + 1) * extent / (2 * view.zw);
        vec3 sample_rgb = texelFetch(frame, texel, 0).rgb;
        if (indexed != 0) {
            int id = int(sample_rgb.r * 255.0 + 0.5);
            uint rgb = palette[id / 4][id % 4];
            uvec3 base = uvec3((rgb >> 16u) & 255u, (rgb >> 8u) & 255u, rgb & 255u);
            if (indexed == 2) {
                uvec4 ink = uvec4(texelFetch(artist, texel, 0) * 255.0 + 0.5);
                base = ink.rgb + (base * (255u - ink.a) + 127u) / 255u;
            }
            sample_rgb = vec3(base) / 255.0;
        }
        color.rgb = sample_rgb;
    }
}";

const EGL_NONE: i32 = 0x3038;
const TEXTURE: u32 = 0x0de1;
const BGRA: u32 = 0x80e1;
const BYTE: u32 = 0x1401;

#[derive(Clone, Copy)]
pub enum Pixels<'a> {
    Rgb(&'a [u32]),
    Composed(&'a [u32], &'a [Decal]),
    Indexed(&'a [u8], &'a [u32; 256]),
    /// R8 indices beneath a premultiplied AARRGGBB texture.
    Layered(&'a [u8], &'a [u32; 256], &'a [u32]),
}

pub struct Presenter {
    egl: Egl,
    gl: Gl,
    display: Handle,
    surface: Handle,
    context: Handle,
    program: u32,
    decals: Option<decals::Compositor>,
    view: i32,
    indexed: i32,
    palette: i32,
    artist_size: (usize, usize),
    storage: (usize, usize, u32),
    renderer: String,
    timers: Vec<u32>,
    next_timer: usize,
}

fn link(g: &Gl, vertex: &CStr, fragment: &CStr) -> Result<u32> {
    // SAFETY: this private helper runs with the presenter's context
    // current. Both shader strings are terminated and live through linking.
    unsafe {
        let program = (g.glCreateProgram)();
        let mut ok = 0;
        for (kind, source) in [(0x8b31, vertex), (0x8b30, fragment)] {
            let shader = (g.glCreateShader)(kind);
            (g.glShaderSource)(shader, 1, &source.as_ptr(), null());
            (g.glCompileShader)(shader);
            (g.glGetShaderiv)(shader, 0x8b81, &mut ok);
            if ok == 0 {
                return Err("presentation shader compilation failed".into());
            }
            (g.glAttachShader)(program, shader);
        }
        (g.glLinkProgram)(program);
        (g.glGetProgramiv)(program, 0x8b82, &mut ok);
        if ok == 0 {
            return Err("presentation shader linking failed".into());
        }
        Ok(program)
    }
}

impl Presenter {
    pub fn new(window: u32, visual: u32) -> Result<Self> {
        if !cfg!(target_endian = "little") {
            return Err("unsupported RGB byte order".into());
        }
        let egl = Egl::load()?;
        let gl = Gl::load()?;
        // SAFETY: use EGL's X11 platform and default connection. Pass a
        // pointer to an Xlib Window (unsigned long), never a client pointer.
        // Attribute lists are terminated, and each array has the capacity
        // supplied to EGL. Partial construction is cleaned up by Drop.
        unsafe {
            if !(egl.eglGetCurrentContext)().is_null() {
                return Err("another GL context is current".into());
            }
            let display = (egl.eglGetPlatformDisplay)(0x31d5, null_mut(), null());
            if display.is_null() || (egl.eglInitialize)(display, null_mut(), null_mut()) == 0 {
                return Err("EGL X11 initialization failed".into());
            }
            let mut out = Self {
                egl,
                gl,
                display,
                surface: null_mut(),
                context: null_mut(),
                program: 0,
                decals: None,
                view: -1,
                indexed: -1,
                palette: -1,
                artist_size: (0, 0),
                storage: (0, 0, 0),
                renderer: String::new(),
                timers: Vec::new(),
                next_timer: 0,
            };
            let e = &out.egl;
            // EGL_WINDOW_BIT, EGL_OPENGL_BIT and an RGB888 visual.
            let attrs = [
                0x3033, 4, 0x3040, 8, 0x3024, 8, 0x3023, 8, 0x3022, 8, EGL_NONE,
            ];
            let mut configs = [null_mut(); 256];
            let mut count = 0;
            if (e.eglBindAPI)(0x30a2) == 0
                || (e.eglChooseConfig)(
                    display,
                    attrs.as_ptr(),
                    configs.as_mut_ptr(),
                    configs.len() as i32,
                    &mut count,
                ) == 0
            {
                return Err("no EGL OpenGL configuration".into());
            }
            let mut id = 0;
            let config = configs
                .into_iter()
                .take(count as usize)
                .find(|&c| {
                    (e.eglGetConfigAttrib)(display, c, 0x302e, &mut id) != 0 && id as u32 == visual
                })
                .ok_or("no EGL configuration for the client visual")?;
            let mut xid = window as usize;
            out.surface =
                (e.eglCreatePlatformWindowSurface)(display, config, (&raw mut xid).cast(), null());
            let version = [0x3098, 3, 0x30fb, 3, EGL_NONE];
            out.context = (e.eglCreateContext)(display, config, null_mut(), version.as_ptr());
            if out.surface.is_null()
                || out.context.is_null()
                || (e.eglMakeCurrent)(display, out.surface, out.surface, out.context) == 0
            {
                return Err("OpenGL 3.3 context unavailable".into());
            }
            // Start windowed. The host enables swap pacing on fullscreen entry.
            (e.eglSwapInterval)(display, 0);
            let g = &out.gl;
            let driver = (g.glGetString)(0x1f01);
            if driver.is_null() {
                return Err("no OpenGL renderer".into());
            }
            out.renderer = CStr::from_ptr(driver).to_string_lossy().into_owned();
            let program = link(g, VERTEX, FRAGMENT)?;
            out.program = program;
            (g.glUseProgram)(program);
            out.view = (g.glGetUniformLocation)(program, c"view".as_ptr());
            out.indexed = (g.glGetUniformLocation)(program, c"indexed".as_ptr());
            out.palette = (g.glGetUniformLocation)(program, c"palette[0]".as_ptr());
            let artist = (g.glGetUniformLocation)(program, c"artist".as_ptr());
            (g.glUniform1i)(artist, 1);
            // Indexed rows (including 854 pixels) have no trailing padding.
            (g.glPixelStorei)(0x0cf5, 1); // GL_UNPACK_ALIGNMENT
            let mut vao = 0;
            (g.glGenVertexArrays)(1, &mut vao);
            (g.glBindVertexArray)(vao);
            // Immutable unit bindings in this private context. Unit zero is
            // active on return. No RGBA storage is allocated for Gold.
            for unit in [1, 0] {
                (g.glActiveTexture)(0x84c0 + unit);
                let mut texture = 0;
                (g.glGenTextures)(1, &mut texture);
                (g.glBindTexture)(TEXTURE, texture);
                for param in [0x2800, 0x2801] {
                    (g.glTexParameteri)(TEXTURE, param, 0x2600);
                }
            }
            (g.glDisable)(0x0bd0); // GL_DITHER
            if out.view < 0
                || out.indexed < 0
                || out.palette < 0
                || artist < 0
                || (g.glGetError)() != 0
            {
                return Err("OpenGL presentation setup failed".into());
            }
            Ok(out)
        }
    }

    pub fn renderer(&self) -> &str {
        &self.renderer
    }

    /// Ask the current window surface to pace swaps at display refresh.
    /// Drivers can accept this request without blocking on every swap.
    pub fn set_vsync(&mut self, enabled: bool) -> bool {
        // SAFETY: this presenter owns the display and context for its lifetime.
        // Change the interval only while our context is current on this thread.
        unsafe {
            (self.egl.eglGetCurrentContext)() == self.context
                && (self.egl.eglSwapInterval)(self.display, i32::from(enabled)) != 0
        }
    }

    /// Optional benchmark range. Allocate before measuring, and only read
    /// after the final swap so that queries cannot serialize individual frames.
    pub fn time_frames(&mut self, frames: usize) {
        // Adjacent, nonoverlapping GL_TIME_ELAPSED queries for upload and draw.
        assert!(self.timers.is_empty() && frames <= i32::MAX as usize / 2);
        let frames = frames * 2;
        self.timers.resize(frames, 0);
        self.next_timer = 0;
        // SAFETY: this context owns the names and the array has frames entries.
        unsafe {
            assert_eq!((self.egl.eglGetCurrentContext)(), self.context);
            (self.gl.glGenQueries)(frames as i32, self.timers.as_mut_ptr());
        }
    }

    pub fn finish_timings(&mut self) -> (Vec<u64>, Vec<u64>) {
        let mut ns = vec![0; self.next_timer];
        // SAFETY: only completed query pairs from this context have a result.
        unsafe {
            assert_eq!((self.egl.eglGetCurrentContext)(), self.context);
            for (&id, t) in self.timers.iter().zip(&mut ns) {
                (self.gl.glGetQueryObjectui64v)(id, 0x8866, t); // GL_QUERY_RESULT
            }
            (self.gl.glDeleteQueries)(self.timers.len() as i32, self.timers.as_ptr());
        }
        self.timers.clear();
        self.next_timer = 0;
        ns.as_chunks::<2>()
            .0
            .iter()
            .map(|p| (p[0] + p[1], p[0]))
            .unzip()
    }

    pub fn show(
        &mut self,
        pixels: Pixels<'_>,
        source: (usize, usize),
        window: (usize, usize),
        origin: (i32, i32),
        extent: (usize, usize),
    ) -> bool {
        let (w, h) = source;
        let (len, ptr, storage, format, palette) = match pixels {
            Pixels::Rgb(rgb) | Pixels::Composed(rgb, _) => {
                (rgb.len(), rgb.as_ptr().cast(), 0x8058, BGRA, None)
            }
            Pixels::Indexed(ids, colors) | Pixels::Layered(ids, colors, _) => {
                (ids.len(), ids.as_ptr().cast(), 0x8229, 0x1903, Some(colors))
            } // R8 / RED
        };
        if w == 0 || h == 0 || w > 16384 || h > 16384 || w * h != len {
            return false;
        }
        let extra = match pixels {
            Pixels::Layered(_, _, ink) if ink.len() == len => Some(ink),
            Pixels::Layered(..) => return false,
            _ => None,
        };
        let (width, height) = (window.0 as i32, window.1 as i32);
        let (tw, th) = (extent.0 as i32, extent.1 as i32);
        let g = &self.gl;
        // SAFETY: the private context unpacks tight rows with no buffer
        // bound. The format is paired with the checked slice element type.
        // 64 uvec4s read exactly 256 entries. All borrows span the calls.
        unsafe {
            if (self.egl.eglGetCurrentContext)() != self.context {
                return false;
            }
            const TIME_ELAPSED: u32 = 0x88bf;
            let timer = self.timers.get(self.next_timer);
            if let Some(&id) = timer {
                (g.glBeginQuery)(TIME_ELAPSED, id);
            }
            (g.glUniform1i)(
                self.indexed,
                i32::from(palette.is_some()) + i32::from(extra.is_some()),
            );
            if let Some(colors) = palette {
                (g.glUniform4uiv)(self.palette, 64, colors.as_ptr());
            }
            if let Some(ink) = extra {
                (g.glActiveTexture)(0x84c1);
                if self.artist_size != (w, h) {
                    (g.glTexImage2D)(
                        TEXTURE,
                        0,
                        0x8058,
                        w as i32,
                        h as i32,
                        0,
                        BGRA,
                        BYTE,
                        ink.as_ptr().cast(),
                    );
                    self.artist_size = (w, h);
                } else {
                    (g.glTexSubImage2D)(
                        TEXTURE,
                        0,
                        0,
                        0,
                        w as i32,
                        h as i32,
                        BGRA,
                        BYTE,
                        ink.as_ptr().cast(),
                    );
                }
                (g.glActiveTexture)(0x84c0);
            }
            if self.storage != (w, h, format) {
                (g.glTexImage2D)(
                    TEXTURE, 0, storage, w as i32, h as i32, 0, format, BYTE, ptr,
                );
                self.storage = (w, h, format);
            } else {
                (g.glTexSubImage2D)(TEXTURE, 0, 0, 0, w as i32, h as i32, format, BYTE, ptr);
            }
            if timer.is_some() {
                (g.glEndQuery)(TIME_ELAPSED);
                (g.glBeginQuery)(TIME_ELAPSED, self.timers[self.next_timer + 1]);
            }
            (g.glViewport)(0, 0, width, height);
            (g.glUniform4i)(self.view, origin.0, height - origin.1, tw, th);
            (g.glDrawArrays)(4, 0, 3);
            if let Pixels::Composed(_, layers) = pixels {
                if self.decals.is_none() {
                    self.decals = decals::Compositor::new(g).ok();
                }
                let Some(compositor) = &mut self.decals else {
                    return false;
                };
                let ok = compositor.draw(
                    g,
                    layers,
                    [origin.0, height - origin.1, tw, th],
                    source,
                    window,
                );
                (g.glUseProgram)(self.program);
                if !ok {
                    return false;
                }
            } else if let Some(compositor) = &mut self.decals {
                compositor.clear(g);
            }
            if timer.is_some() {
                (g.glEndQuery)(TIME_ELAPSED);
                self.next_timer += 2;
            }
            (g.glGetError)() == 0 && (self.egl.eglSwapBuffers)(self.display, self.surface) != 0
        }
    }
}

impl Drop for Presenter {
    fn drop(&mut self) {
        // SAFETY: handles originate from this EGL display. No GL objects
        // are shared, so releasing the context releases all of them.
        unsafe {
            let e = &self.egl;
            if !self.context.is_null() {
                if (e.eglGetCurrentContext)() == self.context {
                    (e.eglMakeCurrent)(self.display, null_mut(), null_mut(), null_mut());
                }
                (e.eglDestroyContext)(self.display, self.context);
            }
            if !self.surface.is_null() {
                (e.eglDestroySurface)(self.display, self.surface);
            }
            (e.eglTerminate)(self.display);
        }
    }
}
