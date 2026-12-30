//! Optional host diagnostic. A catalog describes the loaded adapter, not
//! the contents of arbitrary skipped records in the installed archives.
//! Record actual draws after clipping. No pointers are persisted or dereferenced.
use super::{FlagSprites, Graphics, Interface, Renderer, Shape, Surface, Workers};
use crate::assets::{
    theme::{Ornament, Panel},
    visual::{
        construction::{density, Control, SLOTS},
        hud::Role,
        vegetation, Level, Origin, GRANITE, GREENLAND,
    },
};
use std::{
    cell::Cell,
    collections::{BTreeMap, BTreeSet},
    io::{self, Write},
    rc::Rc,
};

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Coverage {
    #[default]
    Off,
    All,
    Terrain,
    Water,
    Vegetation,
    Trees,
    Fungi,
    Deadwood,
    Flowers,
    Bushes,
    Cacti,
    Reeds,
    Grasses,
    Grain,
    Granite,
    Scenery,
    Buildings,
    Workers,
    Soldiers,
    Animals,
    Ships,
    Infrastructure,
    Effects,
    Interface,
    Fonts,
    Icons,
    Cursors,
}
use Coverage as C;

impl From<crate::world::vegetation::Group> for Coverage {
    fn from(group: crate::world::vegetation::Group) -> Self {
        use crate::world::vegetation::Group;
        match group {
            Group::Trees => C::Trees,
            Group::Fungi => C::Fungi,
            Group::Deadwood => C::Deadwood,
            Group::Flowers => C::Flowers,
            Group::Bushes => C::Bushes,
            Group::Cacti => C::Cacti,
            Group::Reeds => C::Reeds,
            Group::Grasses => C::Grasses,
            Group::Grain => C::Grain,
        }
    }
}

impl Coverage {
    const FILTERS: &[Self] = &[
        C::All,
        C::Terrain,
        C::Water,
        C::Vegetation,
        C::Trees,
        C::Fungi,
        C::Deadwood,
        C::Flowers,
        C::Bushes,
        C::Cacti,
        C::Reeds,
        C::Grasses,
        C::Grain,
        C::Granite,
        C::Scenery,
        C::Buildings,
        C::Workers,
        C::Soldiers,
        C::Animals,
        C::Ships,
        C::Infrastructure,
        C::Effects,
        C::Interface,
        C::Fonts,
        C::Icons,
        C::Cursors,
    ];
    pub fn next(self) -> Self {
        Self::FILTERS
            .iter()
            .position(|&f| f == self)
            .map_or(C::All, |i| Self::FILTERS[(i + 1) % Self::FILTERS.len()])
    }
    fn matches(self, category: C) -> bool {
        self == C::All
            || self == category
            || (self == C::Vegetation
                && matches!(
                    category,
                    C::Trees
                        | C::Fungi
                        | C::Deadwood
                        | C::Flowers
                        | C::Bushes
                        | C::Cacti
                        | C::Reeds
                        | C::Grasses
                        | C::Grain
                ))
            || (self == C::Terrain && category == C::Water)
    }
}
impl std::str::FromStr for Coverage {
    type Err = &'static str;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::FILTERS
            .iter()
            .copied()
            .find(|f| format!("{f:?}").eq_ignore_ascii_case(s))
            .ok_or("unknown asset coverage category")
    }
}

struct Entry {
    category: C,
    id: String,
    source: String,
    origin: Origin,
    dependency: String,
    seen: Cell<bool>,
}

#[derive(Default)]
pub(super) struct Catalog {
    set: u8,
    entries: Vec<Entry>,
    // Addresses of immutable, owned pixel/span allocations. Rebuild on
    // asset changes. IDs in the report always come from named bindings.
    bindings: BTreeMap<usize, u32>,
    faces: [u32; 23],
    shore: u32,
    edges: [u32; 5],
    roads: [[[u32; 2]; 3]; 12],
    tiles: Vec<u32>,
    hud: BTreeMap<Role, u32>,
    ui: u32,
    palette: Vec<u8>,
    missing: BTreeMap<C, u32>,
}
impl Catalog {
    fn add(
        &mut self,
        category: C,
        id: String,
        source: String,
        origin: Origin,
        dependency: String,
    ) -> u32 {
        let slot = self.entries.len() as u32;
        self.entries.push(Entry {
            category,
            id,
            source,
            origin,
            dependency,
            seen: Cell::new(false),
        });
        slot
    }
    fn external(&mut self, category: C, id: String, path: String, origin: Origin) -> u32 {
        let deps = if origin == Origin::Gold {
            path.clone()
        } else {
            String::new()
        };
        self.add(category, id, path, origin, deps)
    }
    fn gold(&mut self, c: C, id: String, source: &str) -> u32 {
        self.add(c, id, source.to_owned(), Origin::Gold, source.to_owned())
    }
    fn shape(&mut self, c: C, source: &str, mut name: String, shape: &Shape) {
        let Some(span) = shape.spans.first() else {
            return;
        };
        if span.pixels.is_empty() {
            name.push_str(".shadow");
        }
        let id = self.gold(c, name, source);
        self.bindings.insert(shape.spans.as_ptr() as usize, id);
    }
    fn build(
        gfx: &Graphics,
        flags: Option<&FlagSprites>,
        workers: Option<&Workers>,
        ui: Option<&Interface>,
    ) -> Self {
        let mut a = Self {
            set: gfx.set,
            palette: gfx
                .palette
                .iter()
                .map(|&c| {
                    let [_, r, g, b] = c.to_be_bytes();
                    ((u16::from(r) + 2 * u16::from(g) + u16::from(b)) / 4) as u8
                })
                .collect(),
            ..Self::default()
        };
        a.add(
            C::Off,
            String::new(),
            String::new(),
            Origin::Missing,
            String::new(),
        );
        for category in [C::Scenery, C::Workers, C::Vegetation, C::Granite] {
            let id = a.add(
                category,
                "unresolved".into(),
                String::new(),
                Origin::Missing,
                "unknown".into(),
            );
            a.missing.insert(category, id);
        }
        a.ui = a.gold(C::Interface, "minimap".into(), "installed swatches");
        let page = format!("TEX{}.LBM", 5 + gfx.set);
        for raw in 0..23u8 {
            let category = if matches!(raw, 5 | 6 | 19) {
                C::Water
            } else {
                C::Terrain
            };
            let role = GREENLAND
                .iter()
                .find(|(_, id)| *id == raw)
                .filter(|_| gfx.set == 0)
                .map_or("face", |(role, _)| role);
            let name = format!("{role}.{raw:02X}");
            let id = if let Some(s) = gfx
                .pack
                .as_ref()
                .and_then(|p| p.coast)
                .filter(|_| category == C::Water)
            {
                a.add(
                    category,
                    name,
                    "profile.toml [coast]".into(),
                    s.origin,
                    String::new(),
                )
            } else if let Some(t) = gfx.pack.as_ref().and_then(|p| p.ground(raw)) {
                let base = gfx.pack.as_ref().unwrap().base(raw).unwrap();
                let mut deps = Vec::new();
                if base.origin == Origin::Gold {
                    deps.push(base.image.clone());
                }
                if base
                    .levels
                    .iter()
                    .any(|l| l.pixels.iter().any(|&v| v >> 24 < 255))
                {
                    deps.push(page.clone());
                }
                if t.origin == Origin::Gold && !std::ptr::eq(t, base) {
                    deps.push(t.image.clone());
                }
                let source = if std::ptr::eq(base, t) {
                    t.image.clone()
                } else {
                    format!("{} over {}", t.image, base.image)
                };
                // An independent detail layer cannot vouch for its substrate.
                // Raster highlighting still evaluates each contributor separately.
                let origin = if t.origin == Origin::Independent {
                    base.origin
                } else {
                    t.origin
                };
                let (source, origin) = match gfx.pack.as_ref().and_then(|p| p.lava) {
                    Some(lava) if crate::assets::visual::volcanic(raw) => (
                        format!("{source} + profile.toml [lava]"),
                        if origin == Origin::Independent {
                            lava.origin
                        } else {
                            origin
                        },
                    ),
                    _ => (source, origin),
                };
                a.add(category, name, source, origin, deps.join("+"))
            } else {
                a.gold(category, name, &page)
            };
            a.faces[raw as usize] = id;
        }
        if let Some(s) = gfx.pack.as_ref().and_then(|p| p.coast) {
            a.shore = a.add(
                C::Water,
                "greenland.shore".into(),
                "profile.toml [coast]".into(),
                s.origin,
                String::new(),
            );
        }
        for i in 0..5 {
            a.edges[i] = a.gold(
                if i == 4 { C::Water } else { C::Terrain },
                format!("edge.{i}"),
                &page,
            );
        }
        for i in [1, 2, 3, 11] {
            if let Some(roads) = gfx.pack.as_ref().and_then(|p| p.roads.as_ref()) {
                for d in 1..=3 {
                    for (piece, name) in ["strip", "junction"].into_iter().enumerate() {
                        a.roads[i][d - 1][piece] = a.external(
                            C::Infrastructure,
                            format!("road.{i}.{name}.{d}x"),
                            roads.paths[d - 1].clone(),
                            roads.origin,
                        );
                    }
                }
            } else {
                a.roads[i] = [[a.gold(C::Infrastructure, format!("road.{i}"), &page); 2]; 3];
            }
        }
        // Resolve eligible fallback pictures by the same adapter used at draw time.
        // Include mission decoration lists. Suppressed Gold cells are reserves,
        // not missing artwork, and should not count against the active profile.
        let mut reserves = BTreeMap::new();
        let mut groups = BTreeMap::new();
        let mut bind = |category, name: &str, i, word| {
            let replacement = gfx
                .pack
                .as_ref()
                .and_then(|p| p.sprite(word, 0, Default::default(), 3));
            if let Some((shadow, image)) = gfx.scenery(word, 0) {
                for (shape, hidden) in [
                    (shadow, replacement.is_some_and(|(_, own)| own)),
                    (image, replacement.is_some()),
                ] {
                    if let Some(shape) = shape {
                        reserves.insert(
                            shape.spans.as_ptr() as usize,
                            (!hidden).then(|| (category, format!("{name}.f{i}"))),
                        );
                    }
                }
            }
        };
        if gfx.set == 0 {
            for role in vegetation::roles() {
                let category = C::from(role.group);
                for (i, word) in role.objects().enumerate() {
                    bind(category, &role.name, i, word);
                }
                groups.insert(role.name, category);
            }
        }
        if let Some(pack) = &gfx.pack {
            for (base, name) in GRANITE {
                for frame in 0..6 {
                    bind(C::Granite, name, frame, base | (frame as u16 + 1));
                }
                groups.insert(name.into(), C::Granite);
            }
            for d in crate::world::scenery::DECOR {
                bind(C::Scenery, d.role, 0, d.word);
                groups.insert(d.role.into(), C::Scenery);
            }
            pack.sprite_frames(|role, image, origin, row, frame, embedded, levels| {
                let mut deps = Vec::new();
                if origin == Origin::Gold {
                    deps.push(image);
                }
                if !embedded {
                    deps.push("installed shadow if present");
                }
                if !levels[0].mask.is_empty() {
                    deps.push("team palette");
                }
                let category = groups[role];
                let id = a.add(
                    category,
                    format!("{role}.v{row}.f{frame}"),
                    image.into(),
                    origin,
                    deps.join("+"),
                );
                for level in levels {
                    a.bindings.insert(level.pixels.as_ptr() as usize, id);
                }
            });
        }
        let register = |a: &mut Self, c, source: &str, id, s: &Shape| match reserves
            .get(&(s.spans.as_ptr() as usize))
        {
            Some(Some((category, name))) => a.shape(*category, source, name.clone(), s),
            Some(None) => {}
            None => a.shape(c, source, id, s),
        };
        let kit = ui.and_then(Interface::construction);
        if let Some(kit) = kit {
            for d in 1..=3 {
                for slot in SLOTS {
                    let id = a.external(
                        C::Icons,
                        format!("map.{slot}.{d}x"),
                        kit.map_paths[d - 1].clone(),
                        kit.origin,
                    );
                    for zoom in super::Zoom::ALL.into_iter().filter(|&z| density(z) == d) {
                        let marker = kit.marker(slot, zoom).unwrap();
                        a.bindings.insert(marker.pixels.as_ptr() as usize, id);
                    }
                }
                for key in Control::ALL {
                    let category = if key.hotspot().is_some() {
                        C::Cursors
                    } else {
                        C::Icons
                    };
                    let id = a.external(
                        category,
                        format!("activity.{key:?}.{d}x"),
                        kit.control_paths[d - 1].clone(),
                        kit.origin,
                    );
                    a.hud.insert(Role::Activity(key, d), id);
                }
            }
        }
        let map = format!("MAP_{}_Z.LST", gfx.set);
        for (i, s) in gfx.shapes.iter().enumerate() {
            if kit.is_some() && SLOTS.contains(&i) {
                continue;
            }
            let c = match i {
                20..=67 => C::Icons,
                200..=499 | 532..=551 | 632..=651 if gfx.set != 0 => C::Vegetation,
                516..=527 | 616..=627 => C::Granite,
                680..=699 | 2200..=2330 => C::Infrastructure,
                700..=747 | 2500..=2545 | 3100..=3105 => C::Effects,
                900..=947 | 2350..=2383 => C::Workers,
                1600..=2073 | 2180..=2187 => C::Animals,
                3150..=3169 => C::Buildings,
                _ => C::Scenery,
            };
            if let Some(s) = s {
                register(&mut a, c, &map, format!("map.{i}"), s);
            }
        }
        for (file, list) in gfx.missions.iter().enumerate() {
            for (i, s) in list.iter().enumerate() {
                if let Some(s) = s {
                    // MIS_0000.RTX selects the tent and shadow as Roman I's HQ.
                    let category = if file == 0 && matches!(i, 6 | 7) {
                        C::Buildings
                    } else {
                        C::Scenery
                    };
                    register(
                        &mut a,
                        category,
                        &format!("MIS{file}BOBS.LST"),
                        format!("mis{file}.{i}"),
                        s,
                    );
                }
            }
        }
        for (i, s) in gfx.boats.iter().enumerate() {
            if let Some(s) = s {
                a.shape(C::Ships, "BOOT_Z.LST", format!("ship.{i}"), s);
            }
        }
        for f in flags
            .into_iter()
            .chain(workers.into_iter().flat_map(Workers::nations))
        {
            let nation = ["ROM", "VIK", "JAP", "AFR"][f.nation];
            let file = format!("{}{nation}_Z.LST", if f.set == 2 { "W" } else { "" });
            for (i, s) in f.slots.iter().enumerate() {
                if let Some(s) = s {
                    a.shape(
                        if i < 200 {
                            C::Infrastructure
                        } else {
                            C::Buildings
                        },
                        &file,
                        format!("{nation}.{i}"),
                        s,
                    );
                }
            }
        }
        if let Some(w) = workers {
            for (i, s) in w.rowing.iter().enumerate() {
                a.shape(C::Ships, "BOAT.LST", format!("row.{i}"), s);
            }
            w.artwork(|source, id, frame, soldier, s| {
                let name = if source == "ROM_BOBS" {
                    format!("work.{frame}")
                } else {
                    format!(
                        "{source}.{id}.f{}.{}",
                        frame / 2,
                        if frame % 2 == 0 { "back" } else { "body" }
                    )
                };
                a.shape(
                    if soldier { C::Soldiers } else { C::Workers },
                    source,
                    name,
                    s,
                );
            });
        }
        if let Some(ui) = ui {
            let art = &ui.art;
            if let Some(hud) = &art.theme.hud {
                for (role, name, path, origin) in hud.sources() {
                    let category = match role {
                        Role::Map | Role::Main | Role::Aid | Role::Mail | Role::Unread => C::Icons,
                        Role::Pointer | Role::Scroll => C::Cursors,
                        Role::Shell | Role::Face | Role::Amber | Role::Parchment => C::Interface,
                        r if r >= Role::Goods && r < Role::Text => C::Icons,
                        // Both caption and map text fall back to bitmap glyphs
                        // without the window skin. Keep validating the file on load.
                        Role::Reading if !hud.windows() => continue,
                        Role::Text | Role::Reading => C::Fonts,
                        _ => C::Interface,
                    };
                    let id = a.external(category, format!("hud.{name}"), path, origin);
                    a.hud.insert(role, id);
                }
            }

            let windows = art.theme.hud.as_ref().is_some_and(|h| h.windows());
            let window_icons = art
                .theme
                .hud
                .as_ref()
                .is_some_and(|h| h.window_icons(24).is_some());
            for (key, s) in &art.sprites {
                if window_icons && matches!(*key, "iocon_012" | "iocon_300" | "iocon_301") {
                    continue;
                }
                if windows && *key == "iobob_00" {
                    continue;
                }
                if key.starts_with("iocon_") {
                    a.shape(C::Icons, "IO", format!("{key}.full"), s);
                } else {
                    a.shape(C::Interface, "IO", key.to_string(), s);
                }
            }
            let stock = art
                .theme
                .hud
                .as_ref()
                .is_some_and(|h| h.stock(24).is_some());
            for (key, s) in &art.icons {
                // 18 and 90 still have separate Watch and minimap uses.
                if kit.is_some()
                    && (matches!(key, 0 | 1 | 27 | 47 | 49..=52 | 58 | 76 | 77 | 92 | 100)
                        || (window_icons && *key == 14)
                        || (stock && matches!(key, 2 | 78)))
                {
                    continue;
                }
                if window_icons
                    && !matches!(*key,
                        0..=2 | 7 | 14 | 18 | 25 | 27 | 47 | 49..=52 | 58
                        | 67..=69 | 76..=78 | 90..=92 | 100 | 161..=170
                        | 186..=189 | 195
                    )
                {
                    continue;
                }
                if stock && matches!(key, 203 | 204) {
                    continue;
                }
                if art.theme.hud.is_some() && matches!(key, 32 | 174 | 65 | 41 | 44 | 146) {
                    continue;
                }
                a.shape(C::Icons, "IO", format!("iocon_{key:03}"), s);
            }
            for (i, s) in art.portraits.iter().enumerate() {
                a.shape(C::Interface, "IO", format!("portrait.{i}"), s);
            }
            for (i, s) in art.buildings.iter().enumerate() {
                if let Some(s) = s {
                    a.shape(C::Icons, "ROM_ICON", format!("building.{i}"), s);
                }
            }
            if let Some(icons) = &art.construction_icons {
                for (i, s) in icons.slots.iter().enumerate() {
                    if let Some(s) = s {
                        a.shape(C::Icons, icons.source, format!("building.{i}"), s);
                    }
                }
            }
            for (name, font) in [
                ("small", &art.font),
                ("large", &art.large),
                ("number", &art.numbers),
            ] {
                for (i, glyph) in font.iter().enumerate() {
                    if let Some((_, s)) = glyph {
                        a.shape(C::Fonts, "RESOURCE", format!("{name}.{}", i + 32), s);
                    }
                }
            }
            for &(role, name) in Ornament::GOLD {
                if (art.theme.hud.is_some() && role <= Ornament::Pressed)
                    || (windows && role == Ornament::Scroll)
                    || (kit.is_some()
                        && matches!(
                            role,
                            Ornament::Road | Ornament::RoadPressed | Ornament::Wait
                        ))
                {
                    continue;
                }
                a.shape(
                    if role >= Ornament::Pointer {
                        C::Cursors
                    } else {
                        C::Interface
                    },
                    "RESOURCE",
                    name.into(),
                    &art.theme.image(role).shape,
                );
            }
            for &(role, name) in Panel::GOLD.iter().filter(|_| !windows) {
                let id = a.gold(
                    C::Interface,
                    name.into(),
                    if name.starts_with("back_") || name.starts_with("rahm_") {
                        "IO"
                    } else {
                        "RESOURCE"
                    },
                );
                assert_eq!(a.tiles.len(), role as usize);
                a.tiles.push(id);
            }
        }
        a
    }

    fn write(&self, out: &mut impl Write) -> io::Result<()> {
        for &category in &C::FILTERS[1..] {
            let group = || {
                self.entries.iter().skip(1).filter(|e| {
                    (e.category == category
                        || (category == C::Vegetation && category.matches(e.category)))
                        && (e.origin != Origin::Missing || e.seen.get())
                })
            };
            let total = group().count();
            let encountered = group().filter(|e| e.seen.get()).count();
            writeln!(
                out,
                "summary,{},{category:?},,,,,,{total},{encountered}",
                self.set
            )?;
            // The vegetation summary includes all subgroups, with one
            // resource row per binding under its most specific category.
            for e in group().filter(|e| e.category == category) {
                writeln!(
                    out,
                    "resource,{},{category:?},{},{},{:?},{},{},,",
                    self.set,
                    e.id,
                    e.source,
                    e.origin,
                    e.dependency,
                    e.seen.get()
                )?;
            }
        }
        Ok(())
    }
}
const HEADER: &str =
    "row,texture_set,category,logical_id,source,status,gold_dependencies,encountered,known,seen";

pub(super) struct Trace {
    catalog: Rc<Catalog>,
    pub filter: C,
    pub ids: Vec<u32>,
    current: u32,
    pub hand: Option<u32>,
}
impl Trace {
    fn new(catalog: Rc<Catalog>, filter: C, len: usize) -> Self {
        Self {
            catalog,
            filter,
            ids: vec![0; len],
            current: 0,
            hand: None,
        }
    }
    pub fn blank(&self, len: usize) -> Box<Self> {
        Box::new(Self::new(self.catalog.clone(), self.filter, len))
    }
    pub fn ground(&mut self, face: u8, strip: Option<usize>) {
        self.current = strip.map_or(self.catalog.faces[face as usize], |i| self.catalog.edges[i]);
    }
    pub fn shore(&mut self, i: usize) {
        self.mark(self.catalog.shore, i, 1);
    }
    pub fn terrain(&self) -> bool {
        self.filter.matches(C::Terrain)
    }
    pub fn ui(&self) -> u32 {
        self.catalog.ui
    }
    pub fn road(&mut self, texture: u8, density: usize, junction: bool) {
        self.current = self.catalog.roads[texture as usize][density - 1][usize::from(junction)];
    }
    pub fn road_pixel(&mut self, i: usize, color: u32) -> u32 {
        self.mark(self.current, i, 1)
            .map_or(color, |o| highlight(o, color, i))
    }
    pub fn tile(&self, panel: Panel) -> u32 {
        self.catalog
            .tiles
            .get(panel as usize)
            .copied()
            .unwrap_or(self.catalog.ui)
    }
    // HUD levels are rebuilt on interface scale changes. Their source
    // roles remain stable across those changes, including mirrored art.
    pub fn hud_source(&self, role: Role) -> u32 {
        self.catalog.hud.get(&role).copied().unwrap_or(0)
    }
    fn binding(&self, key: usize) -> u32 {
        self.catalog
            .bindings
            .get(&key)
            .copied()
            .unwrap_or_else(|| self.catalog.missing[&C::Scenery])
    }
    pub fn shape(&self, shape: &Shape) -> u32 {
        self.binding(shape.spans.as_ptr() as usize)
    }
    pub fn sprite(&self, level: &Level) -> u32 {
        self.binding(level.pixels.as_ptr() as usize)
    }
    pub fn mark(&mut self, id: u32, start: usize, len: usize) -> Option<Origin> {
        let e = &self.catalog.entries[id as usize];
        e.seen.set(true);
        // Keep the underlying hit even if the pointer's hotspot is opaque.
        if e.category != C::Cursors {
            self.ids[start..start + len].fill(id);
        } else {
            self.hand = Some(id);
        }
        self.filter.matches(e.category).then_some(e.origin)
    }
    pub fn raster(&mut self, i: usize, ink: &mut u32, painted: bool, edge: bool) {
        let Some(origin) = self.mark(self.current, i, 1) else {
            return;
        };
        if edge || !painted {
            *ink = highlight(origin, 0xff000000, i);
        } else if *ink >> 24 < 255 {
            // The Gold page contributes exactly the uncovered fraction.
            *ink = crate::assets::visual::over(*ink, 0xffff00d8);
        }
    }
    pub fn hud(&self, dst: &mut [u32], size: super::Resolution, mouse: Option<(i32, i32)>) {
        let mut counts = [0usize; 4];
        let mut unique = vec![false; self.catalog.entries.len()];
        for &id in self.ids.iter().chain(self.hand.iter()) {
            if id == 0 || std::mem::replace(&mut unique[id as usize], true) {
                continue;
            }
            let e = &self.catalog.entries[id as usize];
            if self.filter.matches(e.category) {
                counts[match e.origin {
                    Origin::Independent => 0,
                    Origin::Gold => 1,
                    Origin::Placeholder | Origin::Unverified => 2,
                    Origin::Missing => 3,
                }] += 1;
            }
        }
        let [art, gold, temp, missing] = counts;
        let line = format!(
            "{:?}   ART {art}   GOLD {gold}   TEMP {temp}   MISSING {missing}",
            self.filter
        );
        let hit = mouse
            .filter(|&p| size.contains(p))
            .map(|(x, y)| self.ids[(y * size.w + x) as usize])
            .filter(|&id| id != 0);
        let detail = hit
            .map(|id| {
                let e = &self.catalog.entries[id as usize];
                format!("{:?}  {}  {:?}  {}", e.category, e.id, e.origin, e.source)
            })
            .unwrap_or_else(|| "SHIFT F3  TOGGLE    SHIFT F4  FILTER".to_string());
        super::overlay::coverage(dst, size, &line, &detail);
    }
}

pub(super) fn highlight(origin: Origin, c: u32, i: usize) -> u32 {
    let tint = match origin {
        Origin::Independent => return c,
        Origin::Gold => 0xffff00d8,
        Origin::Placeholder | Origin::Unverified => 0xffff8400,
        Origin::Missing => {
            if i & 4 == 0 {
                0xffff2222
            } else {
                0xff68000b
            }
        }
    };
    crate::assets::visual::scale(tint, c >> 24)
}
impl Surface {
    pub fn tag(&mut self, id: u32, start: usize, len: usize, shadow: bool) {
        if let Some(t) = &mut self.trace {
            if let Some(origin) = t.mark(id, start, len) {
                let opacity = if shadow { 0x99000000 } else { 0xff000000 };
                let color = highlight(origin, opacity, start);
                let mut stripe = 0;
                if origin == Origin::Missing {
                    stripe = (start / self.size.w as usize) & 4;
                }
                for (i, p) in self.ink[start..start + len].iter_mut().enumerate() {
                    let c = if origin == Origin::Missing {
                        highlight(
                            origin,
                            opacity,
                            ((start + i) % self.size.w as usize) ^ stripe,
                        )
                    } else if origin == Origin::Gold && !shadow && !t.catalog.palette.is_empty() {
                        // Retain internal detail in overlapping opaque silhouettes.
                        let l = u32::from(t.catalog.palette[usize::from(self.pixels[start + i])]);
                        0xff000000
                            | ((148 + 107 * l / 255) << 16)
                            | ((64 * l / 255) << 8)
                            | (131 + 116 * l / 255)
                    } else {
                        color
                    };
                    *p = if shadow {
                        crate::assets::visual::over(c, *p)
                    } else {
                        c
                    };
                }
            }
        }
    }
    pub fn shape_id(&self, s: &Shape) -> u32 {
        self.trace.as_ref().map_or(0, |t| t.shape(s))
    }
    pub fn missing(&mut self, category: C, at: (i32, i32)) {
        if let Some(t) = &self.trace {
            let id = t.catalog.missing[&category];
            let (x, y) = self.grid.pixel(at);
            let left = (x - 8).max(0);
            let right = (x + 8).min(self.size.w);
            if right > left {
                for row in (y - 16).max(0)..y.min(self.size.h) {
                    self.tag(
                        id,
                        (row * self.size.w + left) as usize,
                        (right - left) as usize,
                        false,
                    );
                }
            }
        }
    }
}

impl Renderer<'_> {
    /// The terrain viewer has no interface to sample the pointer during drawing.
    pub fn coverage_cursor(&mut self, position: Option<(i32, i32)>) {
        self.probe_mouse = position;
    }
    pub fn coverage(&self) -> C {
        self.indexed.trace.as_ref().map_or(C::Off, |t| t.filter)
    }
    /// Reuse the current resource bindings when only the diagnostic filter changes.
    pub fn cycle_coverage_filter(&mut self) -> C {
        let filter = self.coverage();
        if filter == C::Off {
            return filter;
        }
        let next = filter.next();
        self.attach(next);
        next
    }
    pub fn set_coverage(
        &mut self,
        filter: C,
        flags: Option<&FlagSprites>,
        workers: Option<&Workers>,
        ui: Option<&Interface>,
    ) {
        if filter != C::Off {
            let new = Catalog::build(self.gfx, flags, workers, ui);
            if let Some(prev) = &self.catalog {
                let seen: BTreeSet<_> = prev
                    .entries
                    .iter()
                    .filter(|e| e.seen.get())
                    .map(|e| (e.category, &e.id, &e.source))
                    .collect();
                for e in &new.entries {
                    e.seen.set(seen.contains(&(e.category, &e.id, &e.source)));
                }
            }
            self.catalog = Some(Rc::new(new));
        }
        self.attach(filter);
    }
    fn attach(&mut self, filter: C) {
        self.live = None;
        self.last_view = None;
        self.tiles.clear();
        self.recent.clear();
        for s in [
            &mut self.terrain,
            &mut self.ground,
            &mut self.indexed,
            &mut self.desktop,
        ] {
            if filter == C::Off {
                s.trace = None;
                if self.gfx.pack.is_none() {
                    s.ink = Vec::new();
                }
            } else {
                s.ink.resize(s.len(), 0);
                s.trace = Some(Box::new(Trace::new(
                    self.catalog.clone().unwrap(),
                    filter,
                    s.len(),
                )));
            }
        }
    }
    pub(super) fn watch(&mut self, trace: &Trace) {
        self.catalog = Some(trace.catalog.clone());
        self.attach(trace.filter);
    }
    pub fn write_coverage(&self, out: &mut impl Write) -> io::Result<()> {
        writeln!(out, "{HEADER}")?;
        if let Some(catalog) = &self.catalog {
            catalog.write(out)?;
        }
        Ok(())
    }
    pub fn inventory(
        root: &std::path::Path,
        visuals: &crate::assets::Visuals,
        out: &mut impl Write,
    ) -> io::Result<()> {
        writeln!(out, "{HEADER}")?;
        for set in 0..3 {
            let gfx = Graphics::load(root, set)?.with_visuals(visuals);
            let flags = FlagSprites::load(root, set)?;
            let workers = Workers::load(root, &gfx, &flags)?;
            let ui = Interface::new(crate::assets::InterfaceArt::load(root, &gfx)?);
            Catalog::build(&gfx, Some(&flags), Some(&workers), Some(&ui)).write(out)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        assets::Span,
        render::{blit, Resolution},
    };
    #[test]
    fn coverage_preserves_holes_and_shadow_spans() {
        let mut catalog = Catalog::default();
        catalog.gold(C::Off, "empty".into(), "");
        let shape = Shape {
            height: 1,
            hot_y: 0,
            scales: Default::default(),
            spans: vec![
                Span {
                    x: 0,
                    y: 0,
                    len: 2,
                    pixels: vec![10, 11],
                },
                Span {
                    x: 3,
                    y: 0,
                    len: 1,
                    pixels: vec![],
                },
            ],
        };
        catalog.shape(C::Scenery, "test", "test.2".into(), &shape);
        let mut s = Surface::world(Resolution { w: 4, h: 1 }, Some([0; 4]));
        s.trace = Some(Box::new(Trace::new(Rc::new(catalog), C::All, 4)));
        s.ink.fill(0xff001122);
        blit(&mut s, &shape, 0, 0, &[0; 256]);
        assert_eq!(s.trace.as_ref().unwrap().ids, [1, 1, 0, 1]);
        assert_eq!(s.ink[2], 0xff001122);
        assert!(s.ink[0] & 0xff0000 > 0);
        assert_ne!(s.ink[3], s.ink[2]);
        assert_ne!(s.ink[3], s.ink[0]);
        assert_eq!(highlight(Origin::Gold, 0, 0), 0);
        assert_eq!(highlight(Origin::Independent, 0x80640000, 0), 0x80640000);
        assert_ne!(
            highlight(Origin::Missing, u32::MAX, 0),
            highlight(Origin::Missing, u32::MAX, 4)
        );
        assert_eq!(highlight(Origin::Placeholder, u32::MAX, 0), 0xffff8400);
    }
    #[test]
    fn coverage_filter_round_trip() {
        let mut filter = C::Off;
        for &f in C::FILTERS {
            filter = filter.next();
            assert_eq!(filter, f);
            assert_eq!(format!("{filter:?}").to_lowercase().parse(), Ok(f));
        }
        assert_eq!(filter.next(), C::All);
        assert!(C::Terrain.matches(C::Water));
        assert!(!C::Terrain.matches(C::Infrastructure));
    }
}
