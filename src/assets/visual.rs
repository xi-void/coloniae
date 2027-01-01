//! Schema 1 resolves *only* artwork. No script, rule, map or save access.
//! The private adapter translates Gold object states into named art roles.
use super::{invalid, Result};
use crate::world::{scenery, Node, SMALL_STONES};
pub(crate) mod construction;
pub(crate) mod hud;
mod pixels;
pub(crate) mod vegetation;
pub(crate) use pixels::Image;
pub(crate) use pixels::{over, scale, shade, Level, Texture};
#[cfg(target_os = "linux")]
use rustix::fs::{openat2, Mode, OFlags, ResolveFlags};
use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::Read,
    path::Path,
    sync::Arc,
};

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum VisualProfile {
    #[default]
    Gold,
    Cozy,
}

impl std::str::FromStr for VisualProfile {
    type Err = &'static str;
    fn from_str(name: &str) -> std::result::Result<Self, Self::Err> {
        match name {
            "gold" => Ok(Self::Gold),
            "cozy" => Ok(Self::Cozy),
            _ => Err("expected --visual-profile gold or cozy"),
        }
    }
}

/// Frozen until the player makes another explicit choice in the launcher.
#[derive(Clone, Default)]
pub struct Visuals {
    sets: Option<[Option<Arc<Pack>>; 3]>,
    pub(crate) hud: Option<Arc<hud::Art>>,
}

impl Visuals {
    pub fn load(profile: VisualProfile, directory: &Path) -> Result<Self> {
        match profile {
            VisualProfile::Gold => Ok(Self::default()),
            VisualProfile::Cozy => Pack::load(directory)
                .map_err(|e| invalid(format!("Cozy pack {}: {e}", directory.display()))),
        }
    }

    pub fn profile(&self) -> VisualProfile {
        if self.sets.is_some() {
            VisualProfile::Cozy
        } else {
            VisualProfile::Gold
        }
    }

    pub(super) fn for_set(&self, set: u8) -> Option<Arc<Pack>> {
        self.sets.as_ref()?.get(usize::from(set))?.clone()
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    hud: Option<hud::Spec>,
    roads: Option<construction::RoadSpec>,
    lava: Option<Lava>,
    coast: Option<Coast>,
    schema: u32,
    id: String,
    #[serde(default)]
    resource: Vec<Resource>,
    #[serde(default = "shadow")]
    shadow: [u8; 4],
}

/// Optional colors for the molten channels and the surrounding ledges.
#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Lava {
    pub shadow: [u8; 3],
    pub basalt: [u8; 3],
    pub rim: [u8; 3],
    pub ember: [u8; 3],
    pub molten: [u8; 3],
    pub amber: [u8; 3],
    pub gold: [u8; 3],
    pub origin: Origin,
}

pub(crate) fn volcanic(raw: u8) -> bool {
    matches!(raw, 0x10 | 0x14..=0x16)
}

/// Optional external swatches for the procedural Greenland coast.
#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Coast {
    pub sand: [u8; 3],
    pub stone: [u8; 3],
    pub ice: [u8; 3],
    pub shallows: [u8; 3],
    pub lagoon: [u8; 3],
    pub sea: [u8; 3],
    pub deep: [u8; 3],
    pub foam: [u8; 3],
    pub origin: Origin,
}

/// Artist attestations apply to external files only. Installed sources
/// and edge masks always retain their own origin.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Origin {
    #[default]
    Unverified,
    Independent,
    Placeholder,
    Gold,
    #[serde(skip)]
    Missing,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Resource {
    id: String,
    image: String,
    #[serde(default)]
    origin: Origin,
    anchor: Option<[i32; 2]>,
    #[serde(default = "one")]
    frames: usize,
    #[serde(default = "one")]
    variants: usize,
    size: Option<[usize; 2]>,
    density: Option<usize>,
    span: Option<usize>,
    underlay: Option<String>,
    player_mask: Option<String>,
    #[serde(default)]
    embedded_shadow: bool,
    light: Option<[u8; 3]>,
}

fn one() -> usize {
    1
}

pub(crate) const WIDTH: usize = 224;
pub(crate) const HEIGHT: usize = 112;
const MAX_INPUT: usize = 16 * 1024 * 1024;
const MAX_PIXELS: usize = 16 * 1024 * 1024;
// Independently bound size= enlargement and optional team planes at all zooms.
const MAX_SPRITE_SAMPLES: usize = 16 * 1024 * 1024;

pub(crate) fn shadow() -> [u8; 4] {
    [58, 49, 88, 98]
}

// A resource addresses a raw face in the selected texture set. The
// gameplay Ground and the installed texture index are both many-to-one.
pub(crate) const FLOWER_MEADOW: u8 = 0x0f;
pub(crate) const GREENLAND: [(&str, u8); 20] = [
    ("greenland.bedrock", 0x01),
    ("greenland.snow", 0x02),
    ("greenland.marsh", 0x03),
    ("greenland.scree", 0x0b),
    ("greenland.slate", 0x0c),
    ("greenland.terrace", 0x0d),
    ("greenland.lava", 0x10),
    ("greenland.void", 0x11),
    ("greenland.upland", 0x12),
    ("greenland.basalt", 0x14),
    ("greenland.cinder", 0x15),
    ("greenland.magma", 0x16),
    ("greenland.savannah", 0x00),
    ("greenland.desert", 0x04),
    ("greenland.sand", 0x07),
    ("greenland.meadow1", 0x08),
    ("greenland.meadow2", 0x09),
    ("greenland.meadow3", 0x0a),
    ("greenland.steppe", 0x0e),
    ("greenland.flower_meadow", FLOWER_MEADOW),
];

fn terrain_id(name: &str) -> Option<u8> {
    // Schema 1 originally called the first meadow "greenland.meadow".
    let name = match name {
        "greenland.meadow" => "greenland.meadow1",
        other => other,
    };
    GREENLAND
        .iter()
        .find(|(role, _)| *role == name)
        .map(|&(_, id)| id)
}

// Keep the original schema-1 spire ID bound to CD (the double summit).
pub(crate) const GRANITE: [(u16, &str); 2] =
    [(0xcc00, "granite.single"), (0xcd00, "granite.spire")];

#[derive(Default)]
pub(crate) struct Pack {
    pub roads: Option<construction::Roads>,
    pub lava: Option<Lava>,
    pub coast: Option<Coast>,
    pub shadow: [u8; 4],
    terrain: [Option<Arc<Texture>>; 23],
    underlays: [Option<u8>; 23],
    plants: BTreeMap<u16, Strip>,
    granite: BTreeMap<u16, Strip>,
    scenery: BTreeMap<u16, Strip>,
}

// Equivalent terrain declarations share both the six cached levels and
// their blend identity. Sprite inputs are dropped as each strip completes.
type Tiles<'a> = BTreeMap<(&'a str, usize, usize, [u8; 3], usize), Arc<Texture>>;

struct Strip {
    origin: Origin,
    image: String,
    frames: usize,
    variants: usize,
    embedded_shadow: bool,
    cells: Vec<Vec<Level>>,
}

impl Pack {
    pub(crate) fn sprite_frames(
        &self,
        mut register: impl FnMut(&str, &str, Origin, usize, usize, bool, &[Level]),
    ) {
        for (role, strip) in vegetation::roles()
            .filter_map(|r| self.plants.get(&r.word).map(|s| (r.name, s)))
            .chain(
                GRANITE
                    .into_iter()
                    .filter_map(|(word, name)| self.granite.get(&word).map(|s| (name.into(), s))),
            )
            .chain(
                scenery::DECOR
                    .into_iter()
                    .filter_map(|d| self.scenery.get(&d.word).map(|s| (d.role.into(), s))),
            )
        {
            for (i, levels) in strip.cells.iter().enumerate() {
                register(
                    &role,
                    &strip.image,
                    strip.origin,
                    i / strip.frames,
                    i % strip.frames,
                    strip.embedded_shadow,
                    levels,
                );
            }
        }
    }

    pub fn animated_trees(&self) -> bool {
        self.plants
            .iter()
            .any(|(&id, s)| id & 0xfc38 == 0xc430 && s.frames > 1)
    }

    fn empty(&self) -> bool {
        self.roads.is_none()
            && self.coast.is_none()
            && self.terrain.iter().all(Option::is_none)
            && self.plants.is_empty()
            && self.granite.is_empty()
            && self.scenery.is_empty()
    }
    pub fn ground(&self, ground: u8) -> Option<&Texture> {
        self.terrain.get(usize::from(ground))?.as_deref()
    }

    /// Only the substrate participates in transitions. A detail layer
    /// stays inside the face that selected it, even at a shared vertex.
    pub fn detail(&self, face: u8) -> Option<&Texture> {
        self.underlays.get(usize::from(face))?.as_ref()?;
        self.ground(face)
    }

    pub fn base(&self, face: u8) -> Option<&Texture> {
        self.ground(self.underlays.get(usize::from(face))?.unwrap_or(face))
    }

    /// The canonical node is identical for every wrapped copy. No mutable
    /// phase, random stream, object ID allocation or animation clock.
    pub fn sprite(
        &self,
        object: u16,
        phase: u8,
        node: Node,
        zoom: usize,
    ) -> Option<(&Level, bool)> {
        let hash =
            (node.x as u32).wrapping_mul(0x9e3779b9) ^ (node.y as u32).wrapping_mul(0x85ebca6b);
        let (strip, frame) = if object & 0xfc00 == 0xcc00 {
            let amount = object & 7;
            if !(1..=6).contains(&amount) {
                return None;
            }
            (
                self.granite.get(&(object & 0xff00))?,
                usize::from(amount - 1),
            )
        } else if let Some(d) = scenery::decode(object) {
            (self.scenery.get(&d.word)?, 0)
        } else {
            let (word, frame) = vegetation::cell(object, phase, hash)?;
            let s = self.plants.get(&word)?;
            (
                s,
                if word & 0xfc38 == 0xc430 {
                    frame * s.frames / 8
                } else {
                    frame
                },
            )
        };
        let row = (hash >> 12) as usize % strip.variants;
        Some((
            strip.cells.get(row * strip.frames + frame)?.get(zoom)?,
            strip.embedded_shadow,
        ))
    }

    fn load(dir: &Path) -> Result<Visuals> {
        let root = directory(dir)?;
        let bytes = read(&root, "profile.toml", 16 * 1024)?;
        let text = std::str::from_utf8(&bytes).map_err(|_| invalid("expected UTF-8 manifest"))?;
        let manifest: Manifest =
            toml::from_str(text).map_err(|e| invalid(format!("profile.toml: {e}")))?;
        if manifest.schema != 1 || manifest.id != "cozy" {
            return Err(invalid(
                "unsupported manifest version or id, expected schema 1 and id cozy",
            ));
        }
        let mut origins = BTreeMap::new();
        let mut ids = BTreeSet::new();
        let mut tiles = Tiles::new();
        let mut budget = MAX_PIXELS;
        let mut sprite_budget = MAX_SPRITE_SAMPLES;
        // Granite and small scenery are set-specific. All sets share the
        // manifest's path, provenance and allocation limits.
        let mut packs: [Self; 3] = std::array::from_fn(|_| Self {
            shadow: manifest.shadow,
            ..Default::default()
        });
        packs[0].coast = manifest.coast;
        packs[0].lava = manifest.lava;
        for r in &manifest.resource {
            for file in std::iter::once(&r.image).chain(&r.player_mask) {
                if origins
                    .insert(file.as_str(), r.origin)
                    .is_some_and(|prev| prev != r.origin)
                {
                    return Err(invalid(format!("conflicting origins for {file}")));
                }
            }
            if !ids.insert(&r.id) {
                return Err(invalid(format!("conflicting resource {}", r.id)));
            }
            let set = match r.id.split_once('.') {
                Some(("greenland", _)) => 0,
                Some(("wasteland", _)) => 1,
                Some(("winterland", _)) => 2,
                _ => return Err(invalid(format!("unknown visual resource {}", r.id))),
            };
            packs[set]
                .install(&root, r, &mut budget, &mut sprite_budget, &mut tiles)
                .map_err(|e| invalid(format!("{} ({}): {e}", r.id, r.image)))?;
        }
        packs[0].roads = manifest.roads.map(|spec| spec.load(&root)).transpose()?;
        let pack = &packs[0];
        for id in pack.underlays.iter().flatten() {
            if pack.ground(*id).is_none() || pack.detail(*id).is_some() {
                return Err(invalid(format!(
                    "missing or layered underlay for face {id:#04x}"
                )));
            }
        }
        if pack.lava.is_some() && !(0..23).any(|g| volcanic(g) && pack.ground(g).is_some()) {
            return Err(invalid("lava colors require a Greenland lava material"));
        }
        let hud = manifest
            .hud
            .map(|spec| hud::Art::load(&root, spec))
            .transpose()?;
        let check_source = |path: &str, origin| {
            if origins.get(path).is_some_and(|&prev| prev != origin) {
                return Err(invalid(format!("conflicting origins for {path}")));
            }
            Ok(())
        };
        if let Some(roads) = &pack.roads {
            for path in &roads.paths {
                check_source(path, roads.origin)?;
            }
        }
        if let Some(art) = &hud {
            for (_, _, path, origin) in art.sources() {
                check_source(&path, origin)?;
            }
            if let Some(kit) = &art.construction {
                for path in kit.map_paths.iter().chain(&kit.control_paths) {
                    check_source(path, kit.origin)?;
                }
            }
        }
        Ok(Visuals {
            sets: Some(packs.map(|p| (!p.empty()).then(|| Arc::new(p)))),
            hud: hud.map(Arc::new),
        })
    }
    fn install<'a>(
        &mut self,
        root: &Directory,
        r: &'a Resource,
        budget: &mut usize,
        sprite_budget: &mut usize,
        tiles: &mut Tiles<'a>,
    ) -> Result<()> {
        let id = r.id.as_str();
        let terrain = terrain_id(id);
        let role = id.split_once('.').map_or("", |(_, role)| role);
        let granite = GRANITE.into_iter().find(|&(_, name)| name == role);
        let decor = scenery::DECOR.into_iter().find(|d| d.role == role);
        if decor.is_some_and(|d| d.word == SMALL_STONES) && r.variants != 1 {
            return Err(invalid("stone.chips requires one fixed variant"));
        }
        let plant = id
            .strip_prefix("greenland.")
            .and_then(|name| vegetation::roles().find(|role| role.name == name));
        let expected = match &plant {
            Some(role) if role.animated() && (1..=8).contains(&r.frames) => r.frames,
            Some(role) if role.animated() => return Err(invalid("expected 1–8 mature frames")),
            Some(role) => role.count,
            None if terrain.is_some() => 0,
            None if granite.is_some() => 6,
            None if decor.is_some() => 1,
            None => return Err(invalid("unknown visual resource")),
        };
        if !(1..=4).contains(&r.variants) || r.frames != expected.max(1) {
            return Err(invalid(format!(
                "expected {} frames and 1–4 variants",
                expected.max(1)
            )));
        }
        if let Some(face) = terrain {
            if let Some(name) = &r.underlay {
                let base = terrain_id(name)
                    .ok_or_else(|| invalid(format!("unknown terrain underlay {name}")))?;
                if base == FLOWER_MEADOW {
                    return Err(invalid(
                        "flower meadow cannot contribute to other faces as an underlay",
                    ));
                }
                self.underlays[usize::from(face)] = Some(base);
            }
            let slot = &mut self.terrain[usize::from(face)];
            if slot.is_some() {
                return Err(invalid(format!("conflicting resource {id}")));
            }
            if r.anchor.is_some()
                || r.player_mask.is_some()
                || r.embedded_shadow
                || r.size.is_some()
            {
                return Err(invalid("unexpected sprite fields on terrain"));
            }
            let key = (
                r.image.as_str(),
                r.density.unwrap_or(1),
                r.variants,
                r.light.unwrap_or([40, 34, 14]),
                r.span.unwrap_or(1),
            );
            let tex = if let Some(tile) = tiles.get(&key) {
                Arc::clone(tile)
            } else {
                let tile = Arc::new(Image::open(root, &r.image, budget)?.terrain(r, key.3)?);
                tiles.insert(key, Arc::clone(&tile));
                tile
            };
            *slot = Some(tex);
        } else {
            if r.span.is_some() || r.underlay.is_some() {
                return Err(invalid("unexpected terrain fields on sprite"));
            }
            let source = Image::open(root, &r.image, budget)?;
            let mask = r
                .player_mask
                .as_ref()
                .map(|name| Image::open(root, name, budget))
                .transpose()?;
            let strip = source.frames(r, mask.as_ref(), sprite_budget)?;
            if let Some(role) = plant {
                self.plants.insert(role.word, strip);
            } else if let Some((word, _)) = granite {
                self.granite.insert(word, strip);
            } else if let Some(d) = decor {
                self.scenery.insert(d.word, strip);
            }
        }
        Ok(())
    }
}

#[cfg(target_os = "linux")]
pub(crate) type Directory = File;
#[cfg(windows)]
pub(crate) type Directory = std::path::PathBuf;

#[cfg(windows)]
pub(crate) fn directory(dir: &Path) -> Result<Directory> {
    dir.canonicalize()
}

#[cfg(target_os = "linux")]
pub(crate) fn directory(dir: &Path) -> Result<Directory> {
    Ok(File::from(rustix::fs::open(
        dir,
        OFlags::RDONLY | OFlags::CLOEXEC | OFlags::DIRECTORY,
        Mode::empty(),
    )?))
}

pub(crate) fn read(root: &Directory, name: &str, limit: usize) -> Result<Vec<u8>> {
    if name.len() > 180
        || name.split('/').any(|p| {
            p.is_empty()
                || p.starts_with('.')
                || !p
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"-_.".contains(&b))
        })
    {
        return Err(invalid("expected a lowercase relative pack path"));
    }
    // Resolve atomically beneath the opened directory, even if a component
    // is exchanged during loading. Never block waiting for a FIFO writer.
    #[cfg(target_os = "linux")]
    let file = {
        let fd = openat2(
            root,
            name,
            OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NONBLOCK,
            Mode::empty(),
            ResolveFlags::BENEATH | ResolveFlags::NO_SYMLINKS,
        )
        .map_err(|e| invalid(format!("{name}: {e}")))?;
        File::from(fd)
    };
    #[cfg(windows)]
    let file = {
        use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
        // Check every component, including junctions. Open the final entry
        // itself so a substituted link cannot redirect the file read.
        let mut path = root.clone();
        for part in name.split('/') {
            path.push(part);
            let meta = path
                .symlink_metadata()
                .map_err(|e| invalid(format!("{name}: {e}")))?;
            if meta.file_attributes() & 0x400 != 0 {
                return Err(invalid(format!("{name}: reparse point in pack")));
            }
        }
        let file = File::options()
            .read(true)
            .custom_flags(0x0020_0000)
            .open(&path)?;
        if !path.canonicalize()?.starts_with(root) {
            return Err(invalid("pack file outside directory"));
        }
        file
    };
    if !file.metadata()?.is_file() {
        return Err(invalid("expected a regular file"));
    }
    let mut bytes = Vec::new();
    file.take(limit as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(invalid(format!("{name} exceeds {limit} bytes")));
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests;
