use super::*;
use crate::{schedule_economy, GoldStart, Map, Pacer, Stock, WorldRules, ECONOMY_MAP};
use config::Preferences;
use settlers2_rs::sim::replay::save::{Save, Scenario};
use std::{env, fs};

fn root() -> PathBuf {
    PathBuf::from(env::var_os("S2_DATA").unwrap())
}

#[test]
fn preferences_round_trip_and_bad_files_are_preserved() {
    let dir = env::temp_dir().join(format!("settlers2-config-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let game = dir.join("game");
    fs::create_dir(&game).unwrap();
    let f = dir.join("cfg/config.toml");
    let mut c = Config::load(&f).unwrap();
    assert_eq!(c.audio.midi_backend, "opl2");
    c.audio.midi_backend = "fluidsynth".into();
    c.audio.soundfont = dir.join("missing.sf2");
    assert!(fluid::Synth::open(&c.audio).is_err());
    fs::write(&c.audio.soundfont, b"invalid format").unwrap();
    assert!(fluid::Synth::open(&c.audio).is_err());
    let a = AudioSettings {
        effects: false,
        track: 12,
        fx_volume: 13,
        music_volume: 22,
    };
    c.audio.apply(a);
    c.display.resolution = 1;
    c.write(&f, &game).unwrap();
    assert_eq!(Config::load(&f).unwrap(), c);
    assert_eq!(c.audio.controls(), a);
    c.audio.apply(AudioSettings { track: 0, ..a });
    assert_eq!(c.audio.track, 12);
    assert!(!c.audio.music_enabled);
    assert!(c.write(&game.join("config.toml"), &game).is_err());
    for text in [
        "[",
        "[audio]\ngain = nan",
        "[audio]\ntrack = 0",
        "[audio]\neffects_volume = 128",
    ] {
        fs::write(&f, text).unwrap();
        assert!(Config::load(&f).is_err());
        assert_eq!(fs::read_to_string(&f).unwrap(), text);
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
#[ignore = "requires German Gold game files"]
fn music_is_independent_of_speed_pause_save_and_replay() {
    let dir = root();
    let rules = WorldRules::load(&dir).unwrap();
    let mut map = Map::load(&dir.join(ECONOMY_MAP)).unwrap();
    let stock = GoldStart::load(&dir, Stock::Normal).unwrap();
    let base = Replay::with_hq(&mut map.world, &rules, map.start.unwrap(), stock, 1234).unwrap();
    let initial = Save::capture(&base, ECONOMY_MAP, Scenario::Economy)
        .unwrap()
        .encode()
        .unwrap();
    let mut expected = None;
    let mut waveform = None;
    for speed in [1, 2, 4, 8, 16] {
        let mut run = Save::decode(&initial).unwrap().resume(&base).unwrap();
        schedule_economy(&mut run).unwrap();
        let mut mixer = Mixer::load(&dir, &Preferences::default());
        let mut pacer = Pacer::default();
        let mut block = [0; 1024];
        let mut hash = crc32fast::Hasher::new();
        for pump in 0..64 {
            let mut count = pacer.advance(Duration::from_millis(125 * speed));
            while count > 0 {
                for _ in 0..count {
                    run.step();
                }
                count = pacer.advance(Duration::ZERO);
            }
            mixer.fill(&mut block);
            for v in block {
                hash.update(&v.to_le_bytes());
            }
            if pump == 31 {
                let save = Save::capture(&run, ECONOMY_MAP, Scenario::Economy)
                    .unwrap()
                    .encode()
                    .unwrap();
                // While paused the output clock is still live.
                mixer.fill(&mut block);
                assert_eq!(
                    save,
                    Save::capture(&run, ECONOMY_MAP, Scenario::Economy)
                        .unwrap()
                        .encode()
                        .unwrap()
                );
                run = Save::decode(&save).unwrap().resume(&base).unwrap();
                mixer.configure(AudioSettings::default(), true);
            }
        }
        let crc = hash.finalize();
        assert_eq!(*waveform.get_or_insert(crc), crc);
        assert_eq!(run.simulation().ticks(), 64 * speed);
        while run.simulation().ticks() < 1024 {
            run.step();
        }
        let bytes = Save::capture(&run, ECONOMY_MAP, Scenario::Economy)
            .unwrap()
            .encode()
            .unwrap();
        assert_eq!(expected.get_or_insert_with(|| bytes.clone()), &bytes);
    }
    let mut silent = Save::decode(&initial).unwrap().resume(&base).unwrap();
    schedule_economy(&mut silent).unwrap();
    for _ in 0..1024 {
        silent.step();
    }
    assert_eq!(
        Save::capture(&silent, ECONOMY_MAP, Scenario::Economy)
            .unwrap()
            .encode()
            .unwrap(),
        expected.unwrap()
    );
}

#[test]
#[ignore = "requires German Gold game files"]
fn render_installed_tracks_and_switch_backends() {
    let root = root();
    let sf = env::var_os("S2_SOUNDFONT").map(PathBuf::from);
    for backend in ["opl2", "opl3", "fluidsynth", "none", "fluidsynth"] {
        if backend == "fluidsynth" && sf.is_none() {
            eprintln!("Set S2_SOUNDFONT to exercise FluidSynth");
            continue;
        }
        let p = Preferences {
            midi_backend: backend.into(),
            soundfont: sf.clone().unwrap_or_default(),
            ..Preferences::default()
        };
        let mut m = Mixer::load(&root, &p);
        assert_eq!(m.using_fluid(), backend == "fluidsynth");
        let mut block = [0; 1024];
        let mut start = None;
        let begin = Instant::now();
        let mut peak = 0;
        let mut energy = 0.;
        let mut stereo = false;
        for i in 0..500 {
            m.fill(&mut block);
            if i == 40 {
                start = Some(block);
            }
            stereo |= block.as_chunks::<2>().0.iter().any(|[l, r]| l != r);
            for v in block {
                peak = peak.max(v.unsigned_abs());
                energy += f64::from(v).powi(2);
            }
        }
        eprintln!(
            "{backend} 256000 frames {:?} peak {peak} rms {:.2} stereo {stereo}",
            begin.elapsed(),
            (energy / 512000.).sqrt()
        );
        if backend == "none" {
            assert_eq!(peak, 0);
            continue;
        }
        assert!(peak > 0);
        if backend == "opl2" {
            assert!(!stereo);
        }
        for track in [4, 14, 0, 1] {
            m.configure(
                AudioSettings {
                    track,
                    ..p.controls()
                },
                false,
            );
            for _ in 0..41 {
                m.fill(&mut block);
            }
            if track == 0 {
                assert_eq!(block, [0; 1024]);
            }
            if track == 1 && backend.starts_with("opl") {
                assert_eq!(block, start.unwrap());
            }
        }
        m.configure(
            AudioSettings {
                music_volume: 0,
                ..p.controls()
            },
            false,
        );
        m.fill(&mut block);
        assert_eq!(block, [0; 1024]);
    }
}

#[test]
fn scale_does_not_select_an_installation_language() {
    use settlers2_rs::{assets::Language, render::UiScale};
    let mut host = Audio::with_config(Path::new(""), true, None);
    host.set_ui_scale(UiScale::Large);
    assert_eq!(host.display().language, None);
    host.set_language(Language::En);
    assert_eq!(host.display().ui_scale, UiScale::Large);
    host.set_ui_scale(UiScale::Original);
    assert_eq!(host.display().language, Some(Language::En));
}

#[test]
fn cozy_default_does_not_overwrite_explicit_language_or_the_gold_default() {
    use settlers2_rs::assets::{Language, VisualProfile};
    let mut host = Audio::with_config(Path::new(""), true, None);
    assert_eq!(host.language_for(VisualProfile::Cozy), Language::En);
    assert_eq!(host.language(), Language::De);
    host.follow_profile(VisualProfile::Cozy);
    assert_eq!(host.language(), Language::En);
    assert!(host.display().language.is_none());
    host.follow_profile(VisualProfile::Gold);
    assert_eq!(host.language(), Language::De);
    host.set_language(Language::De);
    host.follow_profile(VisualProfile::Cozy);
    assert_eq!(host.language(), Language::De);
    host.set_language(Language::En);
    host.follow_profile(VisualProfile::Gold);
    assert_eq!(host.language(), Language::En);
}
