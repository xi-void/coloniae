//! Indexed resampling of immutable artwork. Store runs relative to the hotspot,
//! never a composited background, palette, construction cut or player colour.
use super::{Shape, Span, Zoom};

impl Shape {
    // A construction cut applies to source rows. When it crosses a
    // reduction footprint, recompute just that one row without hidden
    // texels. All rows below it can use the shared, uncut variant.
    pub(super) fn revealed(&self, zoom: Zoom, percent: usize) -> (Vec<Span>, &[Span]) {
        let rows = self.height * percent / 100;
        if rows == 0 {
            return (Vec::new(), &[]);
        }
        let first = (self.height - rows) as i32 - self.hot_y;
        let y = zoom.scale(first);
        let spans = self.at_zoom(zoom);
        if zoom.scale(first - 1) != y {
            return (Vec::new(), &spans[spans.partition_point(|s| s.y < y)..]);
        }
        let start = self.spans.partition_point(|s| s.y < first);
        let end = self.spans.partition_point(|s| zoom.scale(s.y) <= y);
        let edge = if start < end {
            reduce(&self.spans[start..end], zoom)
        } else {
            Vec::new()
        };
        (edge, &spans[spans.partition_point(|s| s.y <= y)..])
    }

    pub(super) fn at_zoom(&self, zoom: Zoom) -> &[Span] {
        if zoom == Zoom::ORIGINAL || self.spans.is_empty() {
            return &self.spans;
        }
        #[cfg(test)]
        super::probe::count("scaled");
        let slots = self.scales.get_or_init(Box::default);
        let index = Zoom::ALL.iter().position(|&z| z == zoom).unwrap();
        slots[index].get_or_init(|| {
            #[cfg(test)]
            let _variant = super::probe::time("variant");
            let spans = if zoom.quarters() < 4 {
                reduce(&self.spans, zoom)
            } else {
                enlarge(&self.spans, zoom)
            };
            #[cfg(test)]
            CACHE_BYTES.set(
                CACHE_BYTES.get()
                    + spans.len() * size_of::<Span>()
                    + spans.iter().map(|s| s.pixels.capacity()).sum::<usize>(),
            );
            spans.into_boxed_slice()
        })
    }
}

#[cfg(test)]
thread_local! {
    pub(super) static CACHE_BYTES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

// All source pixels in the same footprint compete for a single index. Use
// the nearest covered texel, preferring the four player colours. This keeps
// isolated flecks, ropes and poles without inventing a mixed palette entry.
// Merge adjacent spans so a shadow remaps each destination at most once.
fn reduce(src: &[Span], zoom: Zoom) -> Vec<Span> {
    let q = zoom.quarters();
    let left = zoom.scale(src.iter().map(|s| s.x).min().unwrap());
    let right = zoom.scale(src.iter().map(|s| s.x + s.len as i32 - 1).max().unwrap());
    let mut row = vec![None; (right - left + 1) as usize];
    let mut out = Vec::new();
    let mut first = 0;
    while first < src.len() {
        let y = zoom.scale(src[first].y);
        row.fill(None);
        while first < src.len() && zoom.scale(src[first].y) == y {
            let span = &src[first];
            first += 1;
            let dy = span.y * q - y * 4;
            for i in 0..span.len {
                let x = span.x + i as i32;
                let col = zoom.scale(x);
                let pixel = span.pixels.get(i).copied();
                let dx = x * q - col * 4;
                let ordinary = !pixel.is_some_and(|v| (128..132).contains(&v));
                let score = (ordinary, dx * dx + dy * dy);
                let best = &mut row[(col - left) as usize];
                if best.is_none_or(|(old, _)| score < old) {
                    *best = Some((score, pixel));
                }
            }
        }
        let mut i = 0;
        while i < row.len() {
            let Some((_, pixel)) = row[i] else {
                i += 1;
                continue;
            };
            let start = i;
            let mut pixels = Vec::new();
            while let Some(Some((_, value))) = row.get(i) {
                if value.is_some() != pixel.is_some() {
                    break;
                }
                pixels.extend(*value);
                i += 1;
            }
            out.push(Span {
                x: left + start as i32,
                y,
                len: i - start,
                pixels,
            });
        }
    }
    out
}

fn enlarge(src: &[Span], zoom: Zoom) -> Vec<Span> {
    let mut out = Vec::with_capacity(src.len() * 2);
    for s in src {
        let x = zoom.scale(s.x);
        let len = (zoom.scale(s.x + s.len as i32) - x) as usize;
        let mut pixels = Vec::new();
        if !s.pixels.is_empty() {
            pixels.reserve_exact(len);
            for (i, &v) in s.pixels.iter().enumerate() {
                let end = zoom.scale(s.x + i as i32 + 1);
                pixels.resize((end - x) as usize, v);
            }
        }
        for y in zoom.scale(s.y)..zoom.scale(s.y + 1) {
            out.push(Span {
                x,
                y,
                len,
                pixels: pixels.clone(),
            });
        }
    }
    out
}
