//! Optional FluidSynth 2.x system ABI. No audio driver or file player is
//! created here. SDL requests interleaved frames from this synth.
use super::{config::Preferences, xmi::Message, RATE};
use libloading::Library;
use std::{
    ffi::{c_char, c_int, c_void, CString},
    fs::File,
    io::Read,
    path::PathBuf,
};
type Ptr = *mut c_void;
type Three = unsafe extern "C" fn(Ptr, c_int, c_int, c_int) -> c_int;
type Two = unsafe extern "C" fn(Ptr, c_int, c_int) -> c_int;
type Delete = unsafe extern "C" fn(Ptr);
type Render = unsafe extern "C" fn(Ptr, c_int, Ptr, c_int, c_int, Ptr, c_int, c_int) -> c_int;

pub(super) struct Synth {
    settings: Ptr,
    synth: Ptr,
    note: Three,
    off: Two,
    control: Three,
    program: Two,
    pitch: Two,
    reset: unsafe extern "C" fn(Ptr) -> c_int,
    render: Render,
    delete_synth: Delete,
    delete_settings: Delete,
}

fn bank(p: &Preferences) -> Result<CString, String> {
    let path = if p.soundfont.as_os_str().is_empty() {
        #[cfg(windows)]
        return Err("select a SoundFont in config.toml".into());
        #[cfg(unix)]
        PathBuf::from("/usr/share/sounds/sf2/default-GM.sf2")
    } else if let Ok(tail) = p.soundfont.strip_prefix("~") {
        PathBuf::from(
            std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
                .ok_or("no HOME for SoundFont path")?,
        )
        .join(tail)
    } else {
        p.soundfont.clone()
    };
    if !path.is_absolute() {
        return Err("soundfont must be an absolute SF2 path".into());
    }
    if !path.is_file() {
        return Err(format!("Missing SF2 file {}", path.display()));
    }
    let mut header = [0; 12];
    File::open(&path)
        .and_then(|mut f| f.read_exact(&mut header))
        .map_err(|e| format!("cannot read SF2 {} ({e})", path.display()))?;
    if &header[..4] != b"RIFF" || &header[8..] != b"sfbk" {
        return Err(format!("invalid SF2 header in {}", path.display()));
    }
    CString::new(path.as_os_str().as_encoded_bytes()).map_err(|e| e.to_string())
}
impl Synth {
    pub fn open(p: &Preferences) -> Result<Self, String> {
        let file = bank(p)?;
        // SAFETY: resolve the ABI of libfluidsynth.so.3 only. Resolve all
        // symbols before allocation and retain the handle until both objects
        // have been destroyed. No pointers to game data cross this boundary.
        unsafe {
            // libinstpatch registers GObject classes process-wide. Unloading
            // the library leaves those registrations behind and breaks the
            // second load. Keep the module resident, never the synth or bank.
            static LIB: std::sync::OnceLock<Result<Library, String>> = std::sync::OnceLock::new();
            let lib = LIB
                .get_or_init(|| {
                    #[cfg(windows)]
                    let name = crate::windows::library("libfluidsynth-3.dll")?;
                    #[cfg(unix)]
                    let name = "libfluidsynth.so.3";
                    Library::new(name).map_err(|e| e.to_string())
                })
                .as_ref()
                .map_err(Clone::clone)?;
            macro_rules! sym {
                ($name:literal,$ty:ty) => {
                    *lib.get::<$ty>($name).map_err(|e| e.to_string())?
                };
            }
            let settings = sym!(b"new_fluid_settings", unsafe extern "C" fn() -> Ptr);
            let number = sym!(
                b"fluid_settings_setnum",
                unsafe extern "C" fn(Ptr, *const c_char, f64) -> c_int
            );
            let integer = sym!(
                b"fluid_settings_setint",
                unsafe extern "C" fn(Ptr, *const c_char, c_int) -> c_int
            );
            let synth = sym!(b"new_fluid_synth", unsafe extern "C" fn(Ptr) -> Ptr);
            let load = sym!(
                b"fluid_synth_sfload",
                unsafe extern "C" fn(Ptr, *const c_char, c_int) -> c_int
            );
            let mut s = Self {
                settings: std::ptr::null_mut(),
                synth: std::ptr::null_mut(),
                note: sym!(b"fluid_synth_noteon", Three),
                off: sym!(b"fluid_synth_noteoff", Two),
                control: sym!(b"fluid_synth_cc", Three),
                program: sym!(b"fluid_synth_program_change", Two),
                pitch: sym!(b"fluid_synth_pitch_bend", Two),
                reset: sym!(
                    b"fluid_synth_system_reset",
                    unsafe extern "C" fn(Ptr) -> c_int
                ),
                render: sym!(b"fluid_synth_write_s16", Render),
                delete_synth: sym!(b"delete_fluid_synth", Delete),
                delete_settings: sym!(b"delete_fluid_settings", Delete),
            };
            s.settings = settings();
            if s.settings.is_null() {
                return Err("FluidSynth settings allocation failed".into());
            }
            if number(s.settings, c"synth.sample-rate".as_ptr(), RATE.into()) != 0
                || number(s.settings, c"synth.gain".as_ptr(), p.gain) != 0
                || integer(s.settings, c"synth.reverb.active".as_ptr(), p.reverb.into()) != 0
                || integer(s.settings, c"synth.chorus.active".as_ptr(), p.chorus.into()) != 0
            {
                return Err("FluidSynth rejected audio settings".into());
            }
            s.synth = synth(s.settings);
            if s.synth.is_null() {
                return Err("FluidSynth initialization failed".into());
            }
            if load(s.synth, file.as_ptr(), 1) < 0 {
                return Err(format!(
                    "FluidSynth rejected SoundFont {}",
                    file.to_string_lossy()
                ));
            }
            Ok(s)
        }
    }
    pub fn send(&mut self, event: Message) {
        let s = self.synth;
        // SAFETY: all messages have bounded channels and data. A Synth
        // only exists with a live handle and exactly one mutable owner.
        unsafe {
            match event {
                Message::Reset => (self.reset)(s),
                Message::Note(ch, k, v) => (self.note)(s, ch.into(), k.into(), v.into()),
                Message::Off(ch, k) => (self.off)(s, ch.into(), k.into()),
                Message::Program(ch, v) => (self.program)(s, ch.into(), v.into()),
                // Miles reserves bank 127 for drums. FluidSynth already maps
                // channel ten to GM percussion at the base bank.
                Message::Controller(9, 0, 127) => (self.control)(s, 9, 0, 0),
                Message::Controller(ch, k, v) => (self.control)(s, ch.into(), k.into(), v.into()),
                Message::Pitch(ch, v) => (self.pitch)(s, ch.into(), v.into()),
            };
        }
    }
    pub fn fill(&mut self, out: &mut [i16]) {
        let ptr = out.as_mut_ptr().cast();
        // SAFETY: alternate words are L/R in the same 2*n word buffer.
        unsafe {
            (self.render)(self.synth, (out.len() / 2) as i32, ptr, 0, 2, ptr, 1, 2);
        }
    }
}
impl Drop for Synth {
    fn drop(&mut self) {
        // SAFETY: each successful allocation is released exactly once, in reverse order.
        unsafe {
            if !self.synth.is_null() {
                (self.delete_synth)(self.synth);
            }
            if !self.settings.is_null() {
                (self.delete_settings)(self.settings);
            }
        }
    }
}
