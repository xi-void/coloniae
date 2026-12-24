//! Runtime selection. Each renderer consumes the same timestamp-free MIDI
//! messages and produces exactly the span requested by the sequencer.
use super::{config::Preferences, fluid::Synth, opl::Fm, xmi::Message};
use std::path::Path;

pub(super) enum Backend {
    Fluid(Synth),
    Fm(Box<Fm>),
}
impl Backend {
    pub fn load(root: &Path, p: &Preferences) -> Option<Self> {
        let open = |name: &str| match name {
            "opl2" | "opl3" => Fm::open(root, name == "opl3").map(Box::new).map(Self::Fm),
            "fluidsynth" => Synth::open(p).map(Self::Fluid),
            _ => Err(format!("unknown MIDI backend {name:?}")),
        };
        let name = p.midi_backend.as_str();
        if name == "none" {
            return None;
        }
        let fallback = match name {
            "opl3" => ["opl2", "fluidsynth"],
            "opl2" => ["opl3", "fluidsynth"],
            _ => ["opl2", "opl3"],
        };
        for candidate in [name, fallback[0], fallback[1]] {
            match open(candidate) {
                Ok(synth) => {
                    eprintln!("Music backend: {candidate}");
                    return Some(synth);
                }
                Err(e) => eprintln!("Cannot use {candidate}: {e}"),
            }
        }
        eprintln!("No MIDI renderer available. Music disabled.");
        None
    }
    pub fn send(&mut self, message: Message) {
        match self {
            Self::Fluid(s) => s.send(message),
            Self::Fm(s) => s.send(message),
        }
    }
    pub fn fill(&mut self, out: &mut [i16]) {
        match self {
            Self::Fluid(s) => s.fill(out),
            Self::Fm(s) => s.fill(out),
        }
    }
}
