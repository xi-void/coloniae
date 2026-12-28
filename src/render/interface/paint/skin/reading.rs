//! Optional reading face. The display face and installed bitmap metrics stay separate.
use super::*;

type Style = (i32, i32, i32, u32, bool); // width, height, em size, colour, shared baseline
type Texts = BTreeMap<Vec<u8>, Rc<Level>>;

#[derive(Default)]
pub(super) struct Lines {
    styles: BTreeMap<Style, Texts>,
    count: usize,
}

impl Lines {
    // Look up DOS text by borrowed bytes. Only misses allocate or decode.
    fn get(&mut self, text: &[u8], style: Style, render: impl FnOnce(&str) -> Level) -> Rc<Level> {
        if let Some(image) = self.styles.get(&style).and_then(|lines| lines.get(text)) {
            return Rc::clone(image);
        }
        if self.count >= 384 {
            self.styles.clear();
            self.count = 0;
        }
        let image = Rc::new(render(&crate::assets::locale::decode(text)));
        self.styles
            .entry(style)
            .or_default()
            .insert(text.to_vec(), Rc::clone(&image));
        self.count += 1;
        image
    }
}

// Expand the glyph alpha once on cache fill. A dark edge keeps names
// legible on snow, sand and slate without covering the map with panels.
fn outlined(text: Level, radius: usize) -> Level {
    let w = text.w + radius * 2;
    let h = text.pixels.len() / text.w + radius * 2;
    let mut pixels = vec![0_u32; w * h];
    for (i, &color) in text.pixels.iter().enumerate() {
        let a = color >> 24;
        if a == 0 {
            continue;
        }
        let x = i % text.w;
        let y = i / text.w;
        for row in y..=y + 2 * radius {
            for dx in 0..=2 * radius {
                let p = &mut pixels[row * w + x + dx];
                *p = (*p).max(a);
            }
        }
    }
    for p in &mut pixels {
        *p = scale(0xff081225, *p);
    }
    for (i, &color) in text.pixels.iter().enumerate() {
        let index = (i / text.w + radius) * w + i % text.w + radius;
        pixels[index] = over(color, pixels[index]);
    }
    Level {
        w,
        pixels,
        mask: vec![],
        anchor: [0; 2],
    }
}

fn label_size(height: i32, reference: i32) -> i32 {
    ((15 * height + reference) / (2 * reference)).clamp(12, 24)
}

// Leave room for both outlines and a gap between adjacent workshops.
// At overview zoom keep a readable minimum instead of dropping a label.
fn map_fit(preferred: i32, zoom: crate::render::Zoom) -> (i32, i32) {
    use crate::render::camera::STEP_X;
    let size = preferred.min(zoom.scale(24).max(12));
    let width = (zoom.scale(2 * STEP_X) - 8).clamp(STEP_X, size * 10);
    (size, width)
}

#[test]
fn label_geometry_and_outline() {
    use crate::render::Zoom;
    assert_eq!(map_fit(17, Zoom::ORIGINAL), (17, 104));
    assert_eq!(map_fit(24, Zoom::ALL[0]), (12, 56));
    assert_eq!(map_fit(24, Zoom::ALL[5]), (24, 216));
    assert_eq!(label_size(1080, 480), 17);
    assert_eq!(label_size(480, 480), 12);
    assert_eq!(label_size(2160, 320), 24);
    let dot = Level {
        w: 1,
        pixels: vec![IVORY],
        mask: vec![],
        anchor: [0; 2],
    };
    let shape = outlined(dot, 2);
    assert_eq!(shape.w, 5);
    assert_eq!(shape.pixels.len(), 25);
    assert_eq!(shape.pixels[12], IVORY);
    assert_eq!(shape.pixels[0], 0xff081225);
}

impl<'a> Desk<'a> {
    pub(in crate::render::interface::paint) fn reading_font(&self) -> Option<&'a fontdue::Font> {
        self.ui.art.theme.hud.as_ref()?.reading_font.as_ref()
    }

    // Keep headings on the display face. Compact UI type is opt-in.
    pub(in crate::render::interface::paint) fn reading(
        &mut self,
        text: &[u8],
        r: Rect,
        px: i32,
        color: u32,
    ) -> bool {
        self.read_line(text, r, px, color, true)
    }

    // Stock counts and gauges center the digits in their existing cells.
    pub(in crate::render::interface::paint) fn reading_number(
        &mut self,
        text: &[u8],
        r: Rect,
        color: u32,
    ) -> bool {
        self.read_line(text, r, 11, color, false)
    }

    fn read_line(&mut self, text: &[u8], r: Rect, px: i32, color: u32, caption: bool) -> bool {
        let Some(skin) = self.skin() else {
            return false;
        };
        let Some(font) = self.reading_font() else {
            return false;
        };
        let area = self.ui.layout.physical(r);
        let width = area.2 - 4;
        if text.is_empty() || width < 3 || area.3 < 3 {
            return true;
        }
        let size = ((px * self.ui.layout.world.h + self.ui.size.h / 2) / self.ui.size.h)
            .clamp(1, area.3 - 1);
        // Selected period, route and track buttons can be amber even
        // without a press. Inspect the logical face before queuing text.
        let (x, y) = r.center();
        let amber = self.dst.size.contains((x, y))
            && self
                .dst
                .ink
                .get(y as usize * self.dst.stride() + x as usize)
                .is_some_and(|p| {
                    let [_, red, green, blue] = p.to_be_bytes();
                    red > 145 && green > 68 && blue < 100
                });
        let color = if amber { INK } else { color };
        let style = (width, area.3, size, color, caption);
        let image = skin.reading.borrow_mut().get(text, style, |value| {
            let mut px = size;
            let height = caption.then_some(area.3);
            loop {
                let line = raster_text(font, value, width, px, color, 2, height);
                if line.pixels.len() / line.w <= area.3 as usize || px == 1 {
                    break line;
                }
                px -= 1;
            }
        });
        self.detail(Role::Reading, image, area);
        true
    }

    pub(in crate::render::interface::paint) fn stock_count(
        &mut self,
        number: u32,
        x: i32,
        y: i32,
    ) -> bool {
        if self.reading_font().is_none() {
            return false;
        }
        let color = if number == 0 { 0xffff9489 } else { IVORY };
        self.reading_number(
            number.to_string().as_bytes(),
            Rect(x - 12, y + 13, 24, 11),
            color,
        )
    }

    // The node is already in physical pixels, including wrap and magnification.
    // Paint in the object pass so actors, windows and the cursor stay above it.
    pub(in crate::render::interface::paint) fn world_label(
        &mut self,
        text: &[u8],
        (x, y): Point,
        name: bool,
        color: u32,
    ) -> bool {
        let Some(skin) = self.skin() else {
            return false;
        };
        let Some(font) = self.reading_font() else {
            return false;
        };
        if text.is_empty() {
            return true;
        }
        let world = self.ui.layout.world;
        // Opening a tall window may temporarily shrink the desktop.
        let reference = self.ui.ui_scale().reference(world, (0, 0));
        let (base, width) = map_fit(label_size(world.h, reference.h), self.dst.grid.zoom);
        let px = if name { base } else { base - 2 };
        let cy = y - base - 7 - if name { base + 1 } else { 0 };
        let image = skin
            .map_labels
            .borrow_mut()
            .get(text, (width, 0, px, color, false), |value| {
                let line = raster_text(font, value, width, px, color, 2, None);
                outlined(line, if px >= 14 { 2 } else { 1 })
            });
        let w = image.w as i32;
        let h = (image.pixels.len() / image.w) as i32;
        let (left, top) = (x - w / 2, cy - h / 2);
        if self.dst.ink.is_empty() {
            self.dst.ink.resize(self.dst.len(), 0);
        }
        // Use the Gold map inset, including during partial pans at a seam.
        sakura::draw_inset(self.dst, Role::Reading, &image, (left, top), 12);
        true
    }
}
