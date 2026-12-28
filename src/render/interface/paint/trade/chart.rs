use super::*;
impl Desk<'_> {
    pub(super) fn sea_chart(&mut self, win: &Window, e: &Editor, run: &Replay, map: Rect) {
        let c = run.campaign().unwrap();
        let art = &self.ui.art;
        let route = e.route(c);
        self.bevel(map.offset(-2, -2, map.2 + 4, map.3 + 4), 2, true, false);
        e.map.draw(self.dst, map, run, self.gfx);
        let project = |n| {
            let (x, y) = e.project(n);
            (x + win.area.0, y + win.area.1)
        };
        let mut dot = |x: i32, y: i32, color: u8| {
            if map.contains((x, y)) {
                let k = y as usize * self.dst.stride() + x as usize;
                self.dst[k] = color;
            }
        };
        for path in &e.paths {
            for (i, pair) in path.windows(2).enumerate() {
                if !c.seen(pair[0]) || !c.seen(pair[1]) {
                    continue;
                }
                let (x, y) = project(pair[0]);
                let (a, b) = project(pair[1]);
                if !map.contains((x, y)) || !map.contains((a, b)) {
                    continue;
                }
                let (dx, dy) = (a - x, b - y);
                // Never rasterize a chord between opposite edges of the sheet.
                if dx.abs() > map.2 / 2 || dy.abs() > map.3 / 2 {
                    continue;
                }
                let len = dx.abs().max(dy.abs()).max(1);
                for k in 0..=len {
                    let (x, y) = (x + k * dx / len, y + k * dy / len);
                    dot(x + 1, y + 1, 0);
                    dot(x, y, 1);
                }
                if i % 10 == 4 || i == path.len() / 2 {
                    let (u, v) = (dx.signum(), dy.signum());
                    for j in 0..=4 {
                        for side in [-1, 1] {
                            dot(a - u * j + v * side * j, b - v * j - u * side * j, 45);
                        }
                    }
                }
            }
        }
        let mut occupied = Vec::<Rect>::new();
        for &(i, (x, y)) in &e.markers {
            let (x, y) = (win.area.0 + x, win.area.1 + y);
            let (a, b) = project(c.ships()[i].position());
            let len = (a - x).abs().max((b - y).abs()).max(1);
            for k in 0..=len {
                dot(
                    x + (a - x) * k / len,
                    y + (b - y) * k / len,
                    if e.ships.contains(&i) { 45 } else { 1 },
                );
            }
            occupied.push(Rect(x - 9, y - 9, 19, 19));
        }
        for &(p, _) in &e.ports {
            let (x, y) = project(p);
            occupied.push(Rect(x - 10, y - 10, 21, 21));
        }
        let target = e.selected_ship().and_then(|i| destination(run, i));
        for &(p, reachable) in &e.ports {
            let (x, y) = project(p);
            let x = x.clamp(map.0 + 10, map.0 + map.2 - 11);
            let y = y.clamp(map.1 + 10, map.1 + map.3 - 11);
            let index = route.and_then(|r| r.ports().position(|n| n == p));
            let active = e.focus == Some(NameTarget::Harbor(p)) || target == Some(p);
            if target == Some(p) {
                self.bevel(Rect(x - 12, y - 12, 25, 25), 0, false, true);
            }
            let r = Rect(x - 10, y - 10, 21, 21);
            self.bevel(
                r,
                if !reachable {
                    1
                } else if index.is_some() {
                    2
                } else {
                    0
                },
                false,
                active,
            );
            let text = index.map_or_else(
                || if reachable { "+".into() } else { "X".into() },
                |i| (i + 1).to_string(),
            );
            self.maritime_text(text.as_bytes(), r, if active { 45 } else { 1 });
            let name = label(art, c, NameTarget::Harbor(p));
            let w = (width(&art.font, &name) + 8).min(130);
            let mut r = Rect(0, 0, w, 17);
            for (dx, dy) in [
                (-w / 2, 11),
                (-w / 2, -28),
                (12, -9),
                (-w - 12, -9),
                (13, 11),
                (13, -28),
                (-w / 2, 29),
                (-w / 2, -46),
            ] {
                r.0 = (x + dx).clamp(map.0, map.0 + map.2 - w);
                r.1 = (y + dy).clamp(map.1, map.1 + map.3 - 17);
                if !occupied
                    .iter()
                    .any(|q| q.0 < r.0 + w && q.1 < r.1 + 17 && q.0 + q.2 > r.0 && q.1 + q.3 > r.1)
                {
                    break;
                }
            }
            occupied.push(r);
            self.tint(r, &self.gfx.panel_shade);
            self.maritime_text(&name, r, if active { 45 } else { 1 });
        }
        for &(i, (x, y)) in &e.markers {
            let (x, y) = (win.area.0 + x, win.area.1 + y);
            let active = e.selected_ship() == Some(i);
            let r = Rect(x - 9, y - 9, 19, 19);
            let assigned = e.ships.contains(&i);
            self.bevel(r, if assigned { 2 } else { 0 }, false, active);
            if let Some(shape) = &self.gfx.boats[12] {
                // A small register ship, using the original palette and silhouette.
                let scale = (shape.height as i32).max(1);
                for span in &shape.spans {
                    let row = y - 8 + (span.y + shape.hot_y) * 16 / scale;
                    for (k, &pixel) in span.pixels.iter().enumerate() {
                        let col = x + (span.x + k as i32) * 16 / scale;
                        if r.contains((col, row)) && self.dst.size.contains((col, row)) {
                            let at = row as usize * self.dst.stride() + col as usize;
                            self.dst.cover(at, 1);
                            self.dst[at] = pixel;
                        }
                    }
                }
            }
            if active {
                self.tint(r, &self.gfx.highlight);
            }
        }
    }
}
