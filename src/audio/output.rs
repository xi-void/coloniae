//! Optional SDL2 output. The driver owns the callback schedule. It sees
//! only the mixer and never needs an X11, filesystem or gameplay object.
use super::{AudioSettings, Mixer, RATE};
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc,
};

// One bit per installed cue and one current settings word. No queuing,
// locks or playback latency in a simulation tick, even on a stalled device.
#[derive(Default)]
struct Pending {
    sounds: AtomicU64,
    controls: AtomicU64,
}
const RESTART: u64 = 1 << 32;
impl Pending {
    fn configure(&self, a: AudioSettings, restart: bool) {
        if restart || !a.effects {
            self.sounds.store(0, Ordering::Relaxed);
        }
        let word = u64::from(u32::from_le_bytes([
            a.track,
            a.effects.into(),
            a.music_volume,
            a.fx_volume,
        ])) | (1 << 33);
        let _ = self
            .controls
            .update(Ordering::Release, Ordering::Relaxed, |prev| {
                word | if restart { RESTART } else { prev & RESTART }
            });
    }
    fn cue(&self, id: u8) {
        if (1..=64).contains(&id) {
            self.sounds.fetch_or(1 << (id - 1), Ordering::Relaxed);
        }
    }
    fn apply(&self, m: &mut Mixer) {
        let word = self.controls.swap(0, Ordering::Acquire);
        if word != 0 {
            let [track, fx, music_volume, fx_volume] = (word as u32).to_le_bytes();
            m.configure(
                AudioSettings {
                    track,
                    effects: fx != 0,
                    music_volume,
                    fx_volume,
                },
                word & RESTART != 0,
            );
        }
        let mut bits = self.sounds.swap(0, Ordering::Relaxed);
        while bits != 0 {
            m.cue(bits.trailing_zeros() as u8 + 1);
            bits &= bits - 1;
        }
    }
}
struct Callback {
    mixer: Mixer,
    pending: Arc<Pending>,
}

use libloading::Library;
use std::{
    ffi::{c_char, c_int, c_void, CStr},
    ptr,
    time::Instant,
};

#[repr(C)]
struct Spec {
    freq: c_int,
    format: u16,
    channels: u8,
    silence: u8,
    samples: u16,
    padding: u16,
    size: u32,
    callback: unsafe extern "C" fn(*mut c_void, *mut u8, c_int),
    userdata: *mut c_void,
}
type Operation = unsafe extern "C" fn(u32);
type Open = unsafe extern "C" fn(*const c_char, c_int, *const Spec, *mut Spec, c_int) -> u32;

pub(super) struct Device {
    id: u32,
    callback: *mut Callback,
    pending: Arc<Pending>,
    lock: Operation,
    unlock: Operation,
    close: Operation,
    quit: Operation,
    status: unsafe extern "C" fn(u32) -> c_int,
    _lib: Library,
}

unsafe extern "C" fn render(data: *mut c_void, buffer: *mut u8, len: c_int) {
    if len <= 0 || len % 4 != 0 {
        return;
    }
    // SAFETY: the exact-format open below guarantees aligned stereo S16.
    // SDL serializes callbacks with LockAudioDevice and joins on close.
    let callback = unsafe { &mut *data.cast::<Callback>() };
    let m = &mut callback.mixer;
    let out = unsafe { std::slice::from_raw_parts_mut(buffer.cast::<i16>(), len as usize / 2) };
    let start = Instant::now();
    callback.pending.apply(m);
    m.fill(out);
    m.stats.observe(start, out);
}
impl Device {
    pub fn open(load: impl FnOnce() -> Mixer) -> Result<Self, String> {
        // SAFETY: use only the SDL2 audio ABI. Load every symbol before
        // initialization. Mixer lives at a stable address until close.
        unsafe {
            #[cfg(windows)]
            let name = crate::windows::library("SDL2.dll")?;
            #[cfg(unix)]
            let name = "libSDL2-2.0.so.0";
            let lib = Library::new(name).map_err(|e| e.to_string())?;
            macro_rules! sym {
                ($name:literal,$ty:ty) => {
                    *lib.get::<$ty>($name).map_err(|e| e.to_string())?
                };
            }
            let init = sym!(b"SDL_InitSubSystem", unsafe extern "C" fn(u32) -> c_int);
            let start = sym!(b"SDL_PauseAudioDevice", unsafe extern "C" fn(u32, c_int));
            let open = sym!(b"SDL_OpenAudioDevice", Open);
            let error = sym!(b"SDL_GetError", unsafe extern "C" fn() -> *const c_char);
            let quit = sym!(b"SDL_QuitSubSystem", Operation);
            let lock = sym!(b"SDL_LockAudioDevice", Operation);
            let unlock = sym!(b"SDL_UnlockAudioDevice", Operation);
            let close = sym!(b"SDL_CloseAudioDevice", Operation);
            let status = sym!(
                b"SDL_GetAudioDeviceStatus",
                unsafe extern "C" fn(u32) -> c_int
            );
            if init(0x10) != 0 {
                return Err(CStr::from_ptr(error()).to_string_lossy().into_owned());
            }
            let raw = Box::into_raw(Box::new(std::mem::MaybeUninit::<Callback>::uninit()));
            let spec = Spec {
                freq: RATE as i32,
                format: 0x8010,
                channels: 2,
                silence: 0,
                samples: 512,
                padding: 0,
                size: 0,
                callback: render,
                userdata: raw.cast(),
            };
            let id = open(ptr::null(), 0, &spec, ptr::null_mut(), 0);
            if id == 0 {
                let msg = CStr::from_ptr(error()).to_string_lossy().into_owned();
                drop(Box::from_raw(raw));
                quit(0x10);
                return Err(msg);
            }
            let mixer = load();
            let pending = Arc::new(Pending::default());
            raw.write(std::mem::MaybeUninit::new(Callback {
                mixer,
                pending: pending.clone(),
            }));
            start(id, 0);
            Ok(Self {
                id,
                callback: raw.cast(),
                pending,
                lock,
                unlock,
                close,
                quit,
                status,
                _lib: lib,
            })
        }
    }
    pub fn live(&self) -> bool {
        // SAFETY: open device and loaded library for this lifetime.
        unsafe { (self.status)(self.id) == 1 }
    }
    pub fn cue(&self, id: u8) {
        self.pending.cue(id);
    }
    pub fn configure(&self, a: AudioSettings, restart: bool) {
        self.pending.configure(a, restart);
    }
    // Explicit config reload only. Prepare before locking and drop after unlocking.
    pub fn replace(&mut self, mut replacement: Mixer) {
        struct Guard(u32, Operation);
        impl Drop for Guard {
            fn drop(&mut self) {
                // SAFETY: paired with the successful lock below.
                unsafe { (self.1)(self.0) }
            }
        }
        // SAFETY: no callback may use the mixer until the guard drops.
        unsafe {
            (self.lock)(self.id);
            let _guard = Guard(self.id, self.unlock);
            self.pending.sounds.store(0, Ordering::Relaxed);
            self.pending.controls.store(0, Ordering::Relaxed);
            std::mem::swap(&mut (*self.callback).mixer, &mut replacement);
        }
    }
}
impl Drop for Device {
    fn drop(&mut self) {
        // SAFETY: SDL_CloseAudioDevice waits for the last callback.
        unsafe {
            (self.close)(self.id);
            let cb = Box::from_raw(self.callback);
            let mixer = &cb.mixer;
            if std::env::var_os("S2_AUDIO_STATS").is_some() {
                eprintln!(
                    "Audio {:?}, loops={} effects={} suppressed={}",
                    mixer.stats, mixer.clock.cycles, mixer.played, mixer.suppressed
                );
            }
            drop(cb);
            (self.quit)(0x10);
        }
    }
}

#[derive(Default, Debug)]
pub(super) struct Stats {
    frames: u64,
    nonzero: u64,
    late: u64,
    peak_us: u128,
}
impl Stats {
    fn observe(&mut self, start: Instant, out: &[i16]) {
        let us = start.elapsed().as_micros();
        let frames = out.len() as u64 / 2;
        self.frames += frames;
        self.nonzero += u64::from(out.iter().any(|&v| v != 0));
        self.peak_us = self.peak_us.max(us);
        self.late += u64::from(us * u128::from(RATE) > u128::from(frames) * 1_000_000);
    }
}

#[test]
fn rapid_controls_are_bounded_and_reset_survives_later_volume_change() {
    let queue = Pending::default();
    for _ in 0..1024 {
        queue.cue(64);
        queue.cue(1);
    }
    assert_eq!(queue.sounds.load(Ordering::Relaxed), 1 | (1 << 63));
    queue.configure(AudioSettings::default(), true);
    queue.configure(
        AudioSettings {
            music_volume: 51,
            ..AudioSettings::default()
        },
        false,
    );
    assert_eq!(queue.sounds.load(Ordering::Relaxed), 0);
    assert_ne!(queue.controls.load(Ordering::Relaxed) & RESTART, 0);
}
