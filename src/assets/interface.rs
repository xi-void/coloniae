//! Named records from the German desktop and icon archives.
use super::{invalid, locale::Catalog, read, shapes, Graphics, Language, Reader, Result, Shape};
use std::collections::BTreeMap;
use std::path::Path;

pub(crate) mod theme;
pub(crate) struct Tile {
    pub w: usize,
    pub pixels: Vec<u8>,
}

pub(crate) type Glyphs = Vec<Option<(i32, Shape)>>;

/// Presentation metadata, indexed by Gold building type (not picture number).
pub(crate) struct CatalogueEntry {
    pub picture: usize,
    pub size: crate::world::Size,
    pub military: bool,
    pub locked: bool,
    pub outputs: [u8; 2],
    pub inputs: [u8; 4],
}

// Keep the catalogue picture numbers, including gaps. A missing national
// icon can be drawn from the corresponding national map building.
pub(crate) struct ConstructionIcons {
    pub nation: usize,
    pub source: &'static str,
    pub slots: Vec<Option<Shape>>,
}

impl ConstructionIcons {
    fn select<'a>(
        local: Option<&'a Self>,
        shared: &'a [Option<Shape>],
        nation: usize,
        picture: usize,
    ) -> Option<&'a Shape> {
        if nation == 0 || picture == super::academy::PICTURE {
            return shared.get(picture)?.as_ref();
        }
        local
            .filter(|i| i.nation == nation)?
            .slots
            .get(picture)?
            .as_ref()
    }

    fn load(root: &Path, nation: usize) -> Result<Option<Self>> {
        let source = match nation {
            0 => return Ok(None),
            1 => "VIK_ICON",
            2 => "JAP_ICON",
            3 => "AFR_ICON",
            _ => return Err(invalid("unknown building icon nation")),
        };
        let data = match read(&root.join(format!("DATA/MBOB/{source}.LST"))) {
            Ok(data) => data,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e),
        };
        Ok(Some(Self {
            nation,
            source,
            slots: shapes::pictures(&data, 50)?,
        }))
    }
}

pub struct InterfaceArt {
    pub(crate) language: Language,
    pub(crate) catalog: Catalog,
    diaries: Vec<Vec<Vec<u8>>>,
    pub(crate) original: Language,
    pub(crate) charts: Charts,
    pub(crate) portraits: Vec<Shape>,
    pub(crate) cast_width: i32,
    pub(crate) catalogue: Vec<CatalogueEntry>,
    pub(crate) sprites: BTreeMap<&'static str, Shape>,
    pub(crate) theme: theme::Theme,
    pub(crate) icons: BTreeMap<u8, Shape>,
    pub(crate) font: Glyphs,
    pub(crate) large: Glyphs,
    pub(crate) labels: BTreeMap<usize, Vec<u8>>,
    pub(crate) tabs: Vec<(u8, usize, Vec<usize>)>,
    pub(crate) tools: Vec<[u8; 2]>,
    pub(crate) documents: [Vec<Vec<u8>>; 2],
    pub(crate) help: Vec<Vec<Vec<u8>>>,
    pub(crate) numbers: Glyphs,
    pub(crate) garrisons: [Vec<u8>; 10],
    pub(crate) buildings: Vec<Option<Shape>>,
    pub(crate) construction_icons: Option<ConstructionIcons>,
    pub(crate) wares: [usize; 31],
    pub(crate) jobs: [(usize, usize); 30],
}

/// Layout and color selectors in the German 1.51 data segment.
/// Read the edition's own rows, alongside the existing job order.
pub(crate) struct Charts {
    pub houses: Vec<crate::logistics::BuildingKind>,
    pub producers: Vec<crate::logistics::BuildingKind>,
    pub groups: [(usize, u8); 14],
}

impl Charts {
    fn read(exe: &[u8]) -> Result<Self> {
        use crate::logistics::BuildingKind;
        let order = |start: usize, n: usize| -> Result<Vec<BuildingKind>> {
            let mut list = Vec::with_capacity(n);
            for &id in &exe[start..start + n] {
                let kind = BuildingKind::ALL
                    .into_iter()
                    .find(|k| *k as u8 == id && !list.contains(k))
                    .ok_or_else(|| invalid("invalid statistics building order"))?;
                list.push(kind);
            }
            Ok(list)
        };
        let mut houses = order(0x1ce094, 31)?;
        houses.insert(0, BuildingKind::Academy);
        let producers = order(0x1cb480, 20)?;
        let mut groups = [(0, 0); 14];
        for (i, g) in groups.iter_mut().enumerate() {
            let base = 0x1cb554 + 13 * i;
            let good = usize::from(Reader(&exe[base..]).word()?);
            if good >= 31 {
                return Err(invalid("invalid graph product"));
            }
            *g = (good, exe[base + 2]);
        }
        Ok(Self {
            houses,
            producers,
            groups,
        })
    }
}

struct Archive {
    bytes: Vec<u8>,
    records: BTreeMap<String, (usize, usize, u16)>,
}

impl Archive {
    fn load(root: &Path, name: &str) -> Result<Self> {
        Self::parse(
            &read(&root.join(format!("{name}.IDX")))?,
            read(&root.join(format!("{name}.DAT")))?,
        )
    }

    fn parse(index: &[u8], bytes: Vec<u8>) -> Result<Self> {
        let mut r = Reader(index);
        let count = r.length()?;
        if count == 0 || count > 1024 || r.0.len() != count * 28 {
            return Err(invalid("invalid desktop index length"));
        }
        let mut records = BTreeMap::new();
        let mut end = bytes.len();
        for row in r.0.rchunks_exact(28) {
            let mut item = Reader(row);
            let name = item.take(16)?.split(|&b| b == 0).next().unwrap();
            let name = std::str::from_utf8(name)
                .map_err(|_| invalid("invalid desktop name"))?
                .to_ascii_lowercase();
            let start = item.length()?;
            item.take(6)?;
            let kind = item.word()?;
            if start + 2 > end
                || name.is_empty()
                || records.insert(name, (start, end, kind)).is_some()
            {
                return Err(invalid("invalid desktop record"));
            }
            end = start;
        }
        Ok(Self { bytes, records })
    }

    fn record(&self, name: &str, tag: u16) -> Result<Reader<'_>> {
        let &(start, end, kind) = self
            .records
            .get(name)
            .ok_or_else(|| invalid(format!("missing desktop record {name}")))?;
        if kind != tag {
            return Err(invalid("unexpected desktop type"));
        }
        let mut r = Reader(&self.bytes[start..end]);
        r.tag(tag)?;
        Ok(r)
    }

    fn tile(&self, name: &str) -> Result<Tile> {
        let mut r = self.record(name, 14)?;
        let pixels = r.memory()?;
        r.take(4)?;
        let w = usize::from(r.word()?);
        let h = usize::from(r.word()?);
        if w == 0 || h == 0 || w * h != pixels.len() {
            return Err(invalid("bad tile dimensions"));
        }
        Ok(Tile {
            w,
            pixels: pixels.to_vec(),
        })
    }

    fn sprite(&self, name: &str) -> Result<Shape> {
        Ok(bitmap(&mut self.record(name, 2)?, false)?.1)
    }

    fn font(&self, name: &str) -> Result<Glyphs> {
        let mut r = self.record(name, 3)?;
        r.take(2)?;
        let mut glyphs = Vec::new();
        for _ in 32..=255 {
            glyphs.push(match r.word()? {
                0 => None,
                4 => Some(bitmap(&mut r, true)?),
                _ => return Err(invalid("unknown glyph type")),
            });
        }
        Ok(glyphs)
    }
}

fn bitmap(r: &mut Reader<'_>, glyph: bool) -> Result<(i32, Shape)> {
    let x = i32::from(r.word()? as i16);
    let y = i32::from(r.word()? as i16);
    r.take(4)?;
    let w = usize::from(r.word()?);
    let h = usize::from(r.word()?);
    let bytes = r.memory()?;
    if !(1..=1024).contains(&w) || !(1..=768).contains(&h) {
        return Err(invalid("bad desktop bitmap dimensions"));
    }
    let shape = if glyph {
        shapes::decode_flag(bytes, w, h, x, y)?
    } else {
        shapes::decode(bytes, w, h, x, y, false)?
    };
    Ok((w as i32, shape))
}

impl InterfaceArt {
    pub(crate) fn construction_icon(&self, nation: usize, picture: usize) -> Option<&Shape> {
        ConstructionIcons::select(
            self.construction_icons.as_ref(),
            &self.buildings,
            nation,
            picture,
        )
    }

    pub(crate) fn tr(&self, key: &str) -> &[u8] {
        self.catalog.get(key)
    }
    pub(crate) fn briefing<'a>(
        &'a self,
        c: &'a crate::logistics::campaign::Campaign,
    ) -> Option<(&'a [u8], &'a [u8])> {
        if c.native_key().is_some() {
            return c.briefing();
        }
        let i = c.briefing_index()?;
        if let Some(entries) = self.diaries.get(c.chapter() as usize) {
            if let (Some(a), Some(b)) = (entries.get(i), entries.get(i + 1)) {
                return Some((a, b));
            }
        }
        c.briefing()
    }
    pub(crate) fn load_startup(&mut self, root: &Path) -> Result<()> {
        let io = Archive::load(root, "DATA/IO/IO")?;
        for id in ["iobob_03", "iobob_04"] {
            self.sprites.insert(id, io.sprite(id)?);
        }
        for id in [14, 22] {
            self.icons.insert(id, io.sprite(&format!("iocon_{id:03}"))?);
        }
        let source = self.language.source(root);
        let original = self.original;
        let bytes = read(&source.join(format!("DATA/TXT/ONGAME.{}", original.ext())))?;
        let game = texts_from(&bytes, 600)?;
        let names = read(&source.join(format!("DATA/TXT/NAMES.{}", original.ext())))?;
        let people = texts_from(&names, 300)?;
        for id in (if original == Language::En { 340 } else { 341 }..=357)
            .chain([359, 382, 383, 384, 385, 386, 387, 389, 390, 391, 393])
            .chain(394..=409)
            .chain(418..=432)
            .chain(573..=583)
            .chain(212..=214)
        {
            let text = game[id];
            if text.is_empty() || text.len() > 256 {
                return Err(invalid(format!("bad setup label {id}")));
            }
            self.labels.insert(id, text.to_vec());
        }
        for id in [170, 172].into_iter().chain(250..262) {
            self.labels.insert(65536 + id, people[id].to_vec());
        }
        Ok(())
    }

    pub fn load(root: &Path, gfx: &Graphics) -> Result<Self> {
        Self::localized(root, gfx, Language::installed(root))
    }
    pub fn localized(root: &Path, gfx: &Graphics, language: Language) -> Result<Self> {
        Self::for_player(root, gfx, language, None)
    }
    pub fn for_player(
        root: &Path,
        gfx: &Graphics,
        language: Language,
        player: Option<&crate::logistics::campaign::Campaign>,
    ) -> Result<Self> {
        let exe = super::records(root)?;
        let nation = player
            .map(|c| super::free::cast_record(&exe, c.cast(0)).map(|rec| rec.0))
            .transpose()?;
        let source = language.source(root);
        let original = Language::installed(&source);
        let mut diaries = vec![Vec::new(); 11];
        if source != root {
            for (chapter, entry) in diaries.iter_mut().enumerate().skip(1) {
                let data =
                    read(&source.join(format!("DATA/TXT/MISS_{chapter:03}.{}", original.ext())))?;
                *entry = texts_from(&data, if chapter <= 2 { 120 } else { 50 })?
                    .into_iter()
                    .map(Vec::from)
                    .collect();
            }
        }
        let desk = Archive::load(root, "DATA/RESOURCE")?;
        let io = Archive::load(root, "DATA/IO/IO")?;
        let mut sprites = BTreeMap::new();
        let theme_nation = nation.map(|n| n.to_string());
        let mut theme = theme::Theme::load(&desk, &io, theme_nation.as_deref())?;
        if let Some(hud) = &gfx.hud {
            theme.id = "cozy.sakura".into();
            theme.hud = Some(hud.clone());
        }
        let (cast_width, cast) = bitmap(&mut io.record("cast_01", 2)?, false)?;
        if cast_width > 440 {
            return Err(invalid("oversized diary portrait"));
        }
        sprites.insert("cast_01", cast);
        sprites.insert("cast_14", io.sprite("cast_14")?);
        sprites.insert("iobob_00", io.sprite("iobob_00")?);
        // Post uses the full military figure. The options icon below
        // is separately cropped for its much smaller button.
        sprites.insert("iocon_012", io.sprite("iocon_012")?);
        sprites.insert("iocon_300", io.sprite("iocon_300")?);
        sprites.insert("iocon_301", io.sprite("iocon_301")?);
        let mut icons = BTreeMap::new();
        for id in [10, 25, 41, 67, 68, 69, 88, 91, 156, 171, 172] {
            icons.insert(id, io.sprite(&format!("iocon_{id:03}"))?);
        }
        for id in [12, 14, 15, 16, 20, 21, 22, 29, 30, 61, 96, 97, 98, 99] {
            icons.insert(id, io.sprite(&format!("iocon_{id:03}"))?);
        }
        for id in [
            0, 1, 2, 3, 5, 14, 18, 19, 27, 32, 44, 47, 49, 50, 51, 52, 58, 78, 89, 90, 146, 161,
            162, 178, 193, 194, 205, 65, 66, 76, 77, 92, 100, 114, 115, 116, 117, 118, 119, 120,
            121, 148, 157, 173, 174, 180, 196, 7, 13, 62, 84, 85, 86, 87, 93, 101, 102, 103, 104,
            105, 106, 107, 108, 109, 110, 111, 112, 158, 160, 195, 163, 164, 165, 166, 167, 168,
            169, 179, 186, 187, 188, 189, 191, 192, 197, 198, 200, 201, 203, 204,
        ] {
            icons.insert(id, io.sprite(&format!("iocon_{id:03}"))?);
        }
        for id in (149..=155).chain([88, 170, 199]) {
            icons.insert(id, io.sprite(&format!("iocon_{id:03}"))?);
        }
        // The small options settler overhangs its 16-pixel ICON. Gold clips
        // this sprite at the control, before drawing the adjacent label.
        icons
            .get_mut(&12)
            .unwrap()
            .spans
            .retain(|span| (-8..8).contains(&span.y));
        let mut buildings = shapes::pictures(&read(&root.join("DATA/MBOB/ROM_ICON.LST"))?, 50)?;
        let portraits = (0..12)
            .map(|id| {
                let (_, _, name) = super::free::cast_record(&exe, id)?;
                io.sprite(name)
            })
            .collect::<Result<Vec<_>>>()?;
        crate::world::WorldRules::parse(&exe)?;
        let texts = read(&source.join(format!("DATA/TXT/ONGAME.{}", original.ext())))?;
        let names = read(&source.join(format!("DATA/TXT/NAMES.{}", original.ext())))?;
        let game = texts_from(&texts, 600)?;
        let names = texts_from(&names, 300)?;
        let mut labels = BTreeMap::new();
        let mut label = |id: usize| -> Result<usize> {
            let value = if id >= 65536 {
                names.get(id - 65536)
            } else {
                game.get(id)
            };
            let value = value
                .filter(|s| !s.is_empty())
                .ok_or_else(|| invalid("missing Gold label"))?;
            labels.insert(id, value.to_vec());
            Ok(id)
        };
        for id in [
            0, 1, 2, 3, 125, 128, 129, 155, 172, 181, 182, 188, 190, 221, 223, 251, 314, 315,
        ] {
            label(id)?;
        }
        // SAVEWIN title, cancellation, empty entry, autosave heading and choices.
        for id in [
            144, 145, 180, 194, 195, 217, 316, 555, 556, 557, 558, 559, 560,
        ] {
            label(id)?;
        }
        for id in [
            273, 156, 157, 158, 206, 207, 208, 219, 230, 231, 234, 235, 239, 240, 241, 242, 243,
            245, 246, 248, 252, 254, 255, 257, 258, 259, 502, 503, 505, 553, 139, 140, 142, 143,
            147, 148, 174, 175, 183, 184, 185, 187, 205, 260, 504, 543,
        ] {
            label(id)?;
        }
        for id in [179]
            .into_iter()
            .chain(450..=454)
            .chain(456..=470)
            .chain(473..=474)
            .chain(476..=495)
        {
            label(id)?;
        }
        for id in (261..=272)
            .chain(561..=565)
            .chain(544..=551)
            .chain(510..=519)
            .chain(520..=542)
            .chain([552])
            .chain(65736..65775)
            .chain(310..=313)
            .chain([146, 178])
            .chain([176, 189, 197, 236, 500, 501])
            .chain(65716..65730)
        {
            label(id)?;
        }
        let mut icon = |r: &mut Reader<'_>| -> Result<u8> {
            let raw = r.take(8)?;
            let id = std::str::from_utf8(&raw[..5])
                .ok()
                .and_then(|s| s.strip_prefix("io"))
                .and_then(|s| s.parse::<u8>().ok())
                .ok_or_else(|| invalid("bad button name"))?;
            icons.insert(id, io.sprite(&format!("iocon_{id:03}"))?);
            Ok(id)
        };
        // pageDefs and toolDefs contain the edition's icon names, text
        // IDs and row counts. Geometry is defined by the window routines.
        let mut tabs = Vec::new();
        for (i, group) in crate::logistics::PriorityGroup::GOODS
            .into_iter()
            .enumerate()
        {
            let mut r = Reader(&exe[0x1cd98b + 36 * i..]);
            let image = icon(&mut r)?;
            r.tag(11500 + i as u16)?;
            let caption = label(r.length()?)?;
            r.tag(group.rows().len() as u16)?;
            let rows = group
                .rows()
                .iter()
                .map(|_| label(r.length()?))
                .collect::<Result<_>>()?;
            tabs.push((image, caption, rows));
        }
        let mut tools = Vec::new();
        let mut r = Reader(&exe[0x1cdae1..]);
        for m in crate::logistics::Material::TOOLS {
            label(65536 + m as usize)?;
            let plus = icon(&mut r)?;
            tools.push([icon(&mut r)?, plus]);
        }
        for id in (0..31).chain(50..82).chain(120..150) {
            label(65536 + id)?;
        }
        let mut help = vec![help_lines(&source, 1006)?, help_lines(&source, 1005)?];
        let mut catalogue = Vec::new();
        for id in 0..32 {
            use crate::world::Size;
            let row = &exe[0x1cb60c + id * 27..][..27];
            let picture = usize::from(Reader(&row[1..]).word()?);
            if id != 24 && !matches!(buildings.get(picture), Some(Some(_))) {
                return Err(invalid(format!("missing Roman icon for type {id}")));
            }
            let size = match row[22] {
                1 => Size::Small,
                2 => Size::Medium,
                3 => Size::Mine,
                4 => Size::Large,
                _ => return Err(invalid("invalid Gold size class")),
            };
            let inputs = row[8..12].try_into().unwrap();
            let outputs = [row[4], row[5]];
            if row[8..12]
                .iter()
                .chain(&outputs)
                .any(|&v| v >= 31 && v != 255)
            {
                return Err(invalid("invalid building ware"));
            }
            catalogue.push(CatalogueEntry {
                picture,
                size,
                military: row[0] == 3,
                locked: row[23..25] != [0, 0],
                outputs,
                inputs,
            });
            help.push(help_lines(&source, id as u16)?);
        }
        let picture = super::academy::PICTURE;
        buildings.resize_with(picture, || None);
        buildings.push(Some(super::academy::sprite(
            &gfx.palette,
            super::academy::View::Icon,
        )?));
        catalogue.push(CatalogueEntry {
            picture,
            size: crate::world::Size::Large,
            military: false,
            locked: false,
            inputs: [crate::logistics::Material::Coin as u8, 255, 255, 255],
            outputs: [255; 2],
        });
        let name: &[u8] = match language {
            Language::De => b"Milit\x84rakademie",
            Language::En => b"Military Academy",
        };
        labels.insert(
            65536 + 50 + crate::logistics::BuildingKind::Academy as usize,
            name.to_vec(),
        );
        help.push(match language {
            Language::De => vec![
                b"Zw\x94lf Soldaten k\x94nnen hier".to_vec(),
                b"ausgebildet werden. Eine".to_vec(),
                b"M\x81nze bef\x94rdert je einen".to_vec(),
                b"Soldaten pro Rang. Gener\x84le".to_vec(),
                b"kehren ins Lager zur\x81ck.".to_vec(),
            ],
            Language::En => vec![
                b"Twelve soldiers can train".to_vec(),
                b"here. One coin promotes".to_vec(),
                b"one soldier of each rank.".to_vec(),
                b"Generals return to a".to_vec(),
                b"warehouse.".to_vec(),
            ],
        });
        for topic in [1001, 1003, 1008, 1007, 1010] {
            help.push(help_lines(&source, topic)?);
        }
        help.push(help_lines(&source, 1009)?);
        help.push(help_lines(&source, 1002)?);
        help.push(help_lines(&source, 1004)?);
        let mut wares = [0; 31];
        for (i, slot) in wares.iter_mut().enumerate() {
            *slot = 2200 + usize::from(Reader(&exe[0x1cb4ba + i * 5..]).word()?);
            if *slot >= 2298 || gfx.shape(*slot).is_none() {
                return Err(invalid("invalid inventory icon"));
            }
        }
        let mut jobs = [(0, 0); 30];
        let mut seen = [false; 30];
        for (i, item) in jobs.iter_mut().enumerate() {
            let job = usize::from(exe[0x1cb498 + i]);
            if job >= 30 || seen[job] {
                return Err(invalid("invalid occupation order"));
            }
            seen[job] = true;
            let slot = 2300 + usize::from(exe[0x1cb971 + job * 8]);
            if slot >= 2330 || gfx.shape(slot).is_none() {
                return Err(invalid("invalid occupation icon"));
            }
            *item = (job, slot);
        }
        for slot in (20..=22)
            .chain(40..=45)
            .chain(50..=55)
            .chain(60..=67)
            .chain([2298, 2299])
        {
            if gfx.shape(slot).is_none() {
                return Err(invalid(format!("missing marker {slot}")));
            }
        }
        // The original four garrisons hold up to nine soldiers. Expand
        // the DOS format once, keeping the installed byte encoding.
        let plural = &labels[&551];
        let digit = plural
            .windows(2)
            .position(|w| w == b"%d")
            .ok_or_else(|| invalid("invalid Gold garrison label"))?;
        let garrisons = std::array::from_fn(|count| {
            if count == 1 {
                labels[&550].clone()
            } else {
                [
                    &plural[..digit],
                    &[b'0' + count as u8],
                    &plural[digit + 2..],
                ]
                .concat()
            }
        });
        Ok(Self {
            language,
            original,
            diaries,
            catalog: Catalog::load(language)?,
            portraits,
            garrisons,
            catalogue,
            sprites,
            cast_width,
            theme,
            icons,
            buildings,
            construction_icons: ConstructionIcons::load(root, usize::from(nation.unwrap_or(0)))?,
            labels,
            tabs,
            tools,
            documents: [
                document(&source, &format!("DATA/TXT2/KEYS.{}", original.ext())),
                document(&source, "README.TXT"),
            ],
            help,
            wares,
            jobs,
            font: desk.font("font11")?,
            large: desk.font("font14")?,
            numbers: desk.font("font09")?,
            charts: Charts::read(&exe)?,
        })
    }
}

// Gold TEXTARRAY offsets refer to the start of the nested memory block.
// Keep the original DOS bytes. They index the supplied fonts directly.
pub(super) fn texts_from(bytes: &[u8], count: usize) -> Result<Vec<&[u8]>> {
    let mut r = Reader(bytes);
    r.tag(64999)?;
    r.tag(count as u16)?;
    let memory = r.memory()?;
    let mut table = Reader(memory);
    let mut entries = Vec::with_capacity(count);
    for _ in 0..count {
        let offset = table.length()?;
        if offset == 0 {
            entries.push(&memory[..0]);
            continue;
        }
        let text = memory
            .get(offset..)
            .filter(|_| offset >= count * 4)
            .ok_or_else(|| invalid("text outside Gold text array"))?;
        let end = text
            .iter()
            .position(|&b| b == 0)
            .ok_or_else(|| invalid("unterminated Gold text"))?;
        entries.push(&text[..end]);
    }
    Ok(entries)
}

fn help_lines(root: &Path, id: u16) -> Result<Vec<Vec<u8>>> {
    let bytes = read(&root.join(format!(
        "DATA/ONLINE/HELP{id:04}.{}",
        Language::installed(root).ext()
    )))?;
    let limit = if id < 32 { 32 } else { 33 };
    let mut lines = Vec::new();
    let mut line = Vec::new();
    for word in bytes
        .split(|b| b.is_ascii_whitespace() || *b == 26)
        .filter(|s| !s.is_empty())
    {
        if word.len() > limit || lines.len() > 40 {
            return Err(invalid("unexpected Gold help layout"));
        }
        if line.len() + 1 + word.len() > limit && !line.is_empty() {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(b' ');
        }
        line.extend_from_slice(word);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    Ok(lines)
}

// TEXTLIST has a fixed cell width. Preserve embedded blank lines and DOS
// character codes. An absent optional document must not prevent startup.
fn document(root: &Path, file: &str) -> Vec<Vec<u8>> {
    let Ok(data) = read(&root.join(file)) else {
        return Vec::new();
    };
    let mut lines = Vec::new();
    let data = &data[..data.len().min(128 * 1024)];
    for raw in data
        .split(|&v| v == 0 || v == 26)
        .next()
        .unwrap_or_default()
        .split(|&v| v == 10)
    {
        let mut line = raw.strip_suffix(b"\r").unwrap_or(raw);
        while line.len() > 48 {
            let at = line[..=48]
                .iter()
                .rposition(|&b| b == b' ')
                .filter(|&i| i > 0)
                .unwrap_or(48);
            lines.push(line[..at].to_vec());
            line = &line[at..];
            while line.first() == Some(&b' ') {
                line = &line[1..];
            }
        }
        lines.push(line.to_vec());
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn construction_uses_local_pictures_and_only_shares_the_academy() {
        let icon = |pixel| shapes::decode(&[2, 0, 1, pixel, 0, 255], 1, 1, 0, 0, false).unwrap();
        let academy = crate::assets::academy::PICTURE;
        let mut shared = vec![Some(icon(10)), Some(icon(11))];
        shared.resize_with(academy, || None);
        shared.push(Some(icon(42)));
        for nation in 1..=3 {
            let local = ConstructionIcons {
                nation,
                source: "fixture",
                slots: vec![Some(icon(20)), None],
            };
            let select = |owner, picture| {
                ConstructionIcons::select(Some(&local), &shared, owner, picture)
                    .map(|s| s.spans[0].pixels[0])
            };
            assert_eq!(select(0, 0), Some(10));
            assert_eq!(select(nation, 0), Some(20));
            assert_eq!(select(nation, academy), Some(42));
            assert_eq!(select(nation, 1), None);
            assert_eq!(select(nation % 3 + 1, 0), None);
            assert!(ConstructionIcons::select(None, &shared, nation, 0).is_none());
        }
    }

    #[test]
    fn bounded_records() {
        let mut row = [0; 32];
        row[0] = 1;
        row[4] = b'a';
        row[30] = 14;
        assert!(Archive::parse(&row[..31], vec![]).is_err());
        assert!(Archive::parse(&row, vec![14]).is_err());
        let a = Archive::parse(&row, vec![14, 0, 1, 0, 255, 255, 255, 255]).unwrap();
        assert!(a.sprite("a").is_err());
        assert!(a.tile("a").is_err());
        assert!(a.tile("b").is_err());
    }
}
