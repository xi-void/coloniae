//! The five Gold economic windows share the normal window stack. Only
//! stock and building views need a current count. Graphs read saved rows.
use super::super::settings::Window;
use super::*;
use crate::logistics::{BuildingKind, History, Job, Material, StockItem};

pub(super) fn available(run: &Replay, kind: BuildingKind) -> bool {
    run.campaign()
        .is_none_or(|c| c.is_free() || c.permits(kind))
}

fn chart_y(value: u32, max: u32) -> i32 {
    let factor = 1_600_000u64.checked_div(u64::from(max)).unwrap_or_default();
    118 - (factor * u64::from(value.min(max)) / 20_000) as i32
}

impl Desk<'_> {
    pub(super) fn statistics(&mut self, win: &Window, run: &Replay) -> bool {
        use View::*;
        let s = &self.ui.desktop;
        let art = &self.ui.art;
        let charts = &art.charts;
        let graphs = &s.graphs;
        let view = win.view;
        let tip = match view {
            General | Production => {
                self.chart(win, run);
                None
            }
            Inventory => Some(win.rect(12, 306, 143, 12)),
            Buildings => Some(win.rect(12, 336, 163, 12)),
            Productivity => Some(win.rect(12, 340, 222, 16)),
            _ => return false,
        };
        let mut totals = None;
        if matches!(view, Inventory | Buildings) {
            let at = run.simulation().ticks();
            let mut last = graphs.totals.borrow_mut();
            if last.as_ref().is_none_or(|(t, _)| *t != at) {
                *last = Some((at, run.overview()));
            }
            totals = Some(std::cell::RefMut::map(last, |cache| {
                &mut cache.as_mut().expect("populated above").1
            }));
        }
        win.buttons(art, |part, r, icon, _| {
            let (down, over) = s.state(view, part);
            if let Part::Inspect(i) = part {
                if view == Inventory {
                    let totals = totals.as_deref().expect("overview window");
                    let (item, number) = if win.page == 0 {
                        (StockItem::Ware(Material::ALL[i]), totals.wares[i])
                    } else {
                        let key = art.jobs[i].0;
                        (StockItem::Worker(Job::ALL[key]), totals.workers[key])
                    };
                    let pos = (r.0 + 11, r.1 + 14);
                    self.slot(2298, pos);
                    self.stock_icon(item, pos);
                    self.slot(2299, (pos.0, pos.1 + 18));
                    if self.stock_count(number, pos.0, pos.1) {
                        return;
                    }
                    self.caption(
                        number.to_string().as_bytes(),
                        win.area,
                        true,
                        Some((pos.0 + 12, pos.1 + 15, if number == 0 { 136 } else { 1 })),
                    );
                    return;
                }
                let kind = if view == Buildings {
                    charts.houses[charts.houses.len() - 1 - i]
                } else {
                    charts.producers[i]
                };
                let k = kind as usize;
                let visible = available(run, kind);
                let center = (r.0 + if view == Buildings { 16 } else { 15 }, r.1 + 16);
                if visible {
                    if let Some(pic) = &art.buildings[art.catalogue[k].picture] {
                        self.sprite(pic, center);
                    }
                } else {
                    self.sprite(&art.icons[&170], center);
                }
                if view == Buildings {
                    let totals = totals.as_deref().expect("overview window");
                    let count = format!("{}/{}", totals.buildings[k], totals.sites[k]);
                    let x = r.0 + 5;
                    let width = settings::text_width(&art.numbers, count.as_bytes());
                    self.caption(
                        count.as_bytes(),
                        win.area,
                        true,
                        Some((x + width, r.1 + 32, 1)),
                    );
                } else if visible {
                    let rate = run.logistics().unwrap().productivity_rates()[k];
                    let gauge = r.offset(33, 12, 70, 12);
                    self.productivity_bar(gauge, rate);
                }
                return;
            }
            let selected = match part {
                Part::Metric(i) => self.skin().is_some() && graphs.metric == i,
                Part::Product(i) => graphs.products & (1 << i) != 0,
                Part::Period(i) => graphs.period[usize::from(view == Production)] == i,
                _ => false,
            };
            self.choice_button(r, 0, down, over, selected);
            if let Part::Product(i) = part {
                self.swatch(r.offset(0, -5, 30, 4), charts.groups[i].1);
            }
            if self.settings_icon(view, part, None, r, down) {
                return;
            }
            match part {
                Part::Product(i) => {
                    let material = charts.groups[i].0;
                    match i {
                        3 | 12 => {
                            self.sprite(&art.icons[&if i == 3 { 62 } else { 93 }], r.center())
                        }
                        _ => self.slot(art.wares[material], r.center()),
                    }
                }
                Part::Period(i) => {
                    self.button_label(&art.labels[&(310 + i)], r, down);
                }
                _ => self.sprite(&art.icons[&icon], r.center()),
            }
        });
        if let Some(rect) = tip {
            self.tip_line(rect, run, false);
        }
        true
    }

    fn swatch(&mut self, Rect(x, y, w, h): Rect, color: u8) {
        for row in y..y + h {
            let start = row as usize * self.dst.stride() + x as usize;
            self.dst.cover(start, w as usize);
            self.dst[start..start + w as usize].fill(color);
        }
    }

    fn portrait_row(&mut self, win: &Window, run: &Replay) {
        let session = run.campaign();
        let count = session.map_or(1, |c| 1 + c.opponents().count()) as u8;
        let color = |p| 129 + 4 * session.map_or(p, |c| c.color_slot(p));
        for p in 0..count {
            let id = session.map_or(0, |c| c.cast(p));
            let x = 126 - i32::from(count) * 33 / 2 + 33 * i32::from(p);
            let r = win.rect(x, 21, 33, 46);
            if let Some(pic) = self.ui.art.portraits.get(usize::from(id)) {
                self.clipped_sprite(pic, r, r.center(), 128);
            }
            let mut mark = 1;
            for other in 0..count {
                if other != p && session.is_some_and(|c| c.allied(p, other)) {
                    self.swatch(r.offset(mark, 1, 4, 6), color(other));
                    mark += 5;
                }
            }
            let tag = r.offset(0, 46, 33, 12);
            self.swatch(tag, color(p));
            // The player strip uses indexed team colours. Preserve
            // the contrasting bitmap edge on these tiny swatches.
            let name: &[u8] = if p == 0 { b"#1" } else { b"Comp" };
            self.bitmap_caption(name, tag, true, None, None, None);
        }
    }

    fn chart(&mut self, win: &Window, run: &Replay) {
        let graphs = &self.ui.desktop.graphs;
        let art = &self.ui.art;
        let general = win.view == View::General;
        let scale = graphs.period[usize::from(!general)];
        let metric = graphs.metric;
        let home = run.logistics().unwrap().history();
        let area = win.rect(11, if general { 84 } else { 24 }, 230, 162);
        let Rect(x, y, _, _) = area;
        if self.skin().is_some() {
            self.paper(area);
        } else {
            self.sprite(&art.sprites["iobob_00"], (x + 115, y + 80));
        }
        if general {
            self.portrait_row(win, run);
            let name = &art.labels[&(520 + metric)];
            // TEXT_OUT ignores codes after BF in the centering calculation.
            // Keep the observed Gold chart origin (e.g. Größe), while the
            // glyph pass still paints every character at its real advance.
            let gold_width: i32 = name
                .iter()
                .filter(|&&b| (32..=191).contains(&b))
                .filter_map(|&b| art.font[(b - 32) as usize].as_ref().map(|g| g.0))
                .sum();
            let right =
                x + 115 + gold_width / 2 - gold_width + settings::text_width(&art.font, name);
            self.caption(name, area, false, Some((right, y + 20, 26)));
        }
        let series = || {
            let players = std::iter::once(home)
                .chain(
                    run.campaign()
                        .into_iter()
                        .flat_map(|c| c.opponents().map(|l| l.history())),
                )
                .enumerate()
                .map(|(p, h)| {
                    let slot = run.campaign().map_or(0, |c| c.color_slot(p as u8));
                    (h, metric, 128 + 4 * slot)
                })
                .take(if general { 7 } else { 0 });
            let products = art
                .charts
                .groups
                .iter()
                .enumerate()
                .filter(move |(i, _)| !general && graphs.products & (1 << i) != 0)
                .map(|(i, &(_, color))| (home, i, color));
            players.chain(products)
        };
        let value = |h: &History, i: usize, ago: usize| {
            let row = h.row(scale, ago);
            if general {
                row.values[i]
            } else {
                row.wares[i]
            }
        };
        let max = if general && metric == 6 {
            100
        } else {
            series()
                .flat_map(|(h, i, _)| (0..40).map(move |age| value(h, i, age)))
                .max()
                .unwrap_or_default()
        };
        self.swatch(Rect(x + 25, y + 120, 179, 1), 26);
        self.swatch(Rect(x + 203, y + 40, 1, 84), 26);
        for dy in [40, 80] {
            self.swatch(Rect(x + 200, y + dy, 7, 1), 26);
        }
        let (steps, minutes) = [(5, 3), (6, 10), (4, 60), (4, 240)][scale];
        for i in 0..=steps {
            let tx = x + 25 + i * (17800 / steps) / 100;
            let name = ((i - steps) * minutes).to_string();
            let width = settings::text_width(&art.font, name.as_bytes());
            self.caption(
                name.as_bytes(),
                area,
                false,
                Some((tx + (width + 1) / 2, y + 124, 26)),
            );
            if i < steps {
                self.swatch(Rect(tx, y + 121, 1, 2), 26);
            }
        }
        self.caption(
            max.to_string().as_bytes(),
            area,
            false,
            Some((x + 199, y + 38, 26)),
        );
        for (history, index, color) in series() {
            let point = |i: usize| {
                (
                    x + 25 + i as i32 * 456 / 100,
                    y + chart_y(value(history, index, 39 - i), max),
                )
            };
            for i in 1..40 {
                self.stroke(point(i - 1), point(i), color);
            }
        }
    }

    // One integral line and a second pass displaced down by one pixel.
    fn stroke(&mut self, (mut x, mut y): Point, (end, row): Point, color: u8) {
        let dx = end - x;
        let dy = -(row - y).abs();
        let dir = (row - y).signum();
        let mut error = dx + dy;
        let stride = self.dst.stride();
        loop {
            let p = y as usize * stride + x as usize;
            self.dst.cover(p, 1);
            self.dst.cover(p + stride, 1);
            self.dst[p] = color;
            self.dst[p + stride] = color;
            if (x, y) == (end, row) {
                break;
            }
            let delta = 2 * error;
            if delta >= dy {
                error += dy;
                x += 1;
            }
            if delta <= dx {
                error += dx;
                y += dir;
            }
        }
    }
}
