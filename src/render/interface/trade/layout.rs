//! One geometry pass for painting and press/release hit testing.
use super::*;

impl Editor {
    pub fn buttons(&self, art: &InterfaceArt, mut add: impl FnMut(Control, Rect)) {
        if let Some(v) = &self.captain {
            self.vessel_buttons(v, art, &mut add);
        } else if !self.port_name {
            self.route_buttons(art, &mut add);
        }
        if let Some(n) = &self.naming {
            let (mid, y) = self.name_center();
            let reset = !(self.draft.is_some() && matches!(n.target, NameTarget::Route(_)));
            add(
                SaveName,
                Rect(mid - 127, y + 80, if reset { 88 } else { 125 }, 24),
            );
            if reset {
                add(ResetName, Rect(mid - 37, y + 80, 81, 24));
            }
            add(
                CancelName,
                Rect(
                    mid + if reset { 46 } else { 2 },
                    y + 80,
                    if reset { 81 } else { 125 },
                    24,
                ),
            );
        }
    }
    fn route_buttons(&self, art: &InterfaceArt, mut add: impl FnMut(Control, Rect)) {
        let Rect(x, _, w, _) = self.sidebar();
        let Rect(mx, my, mw, mh) = self.chart();
        let mut b = |a, x, y, w, h| add(a, Rect(x, y, w, h));
        let header = |b: &mut dyn FnMut(Control, i32, i32, i32, i32), list, y| {
            b(Scroll(list, false), x + w - 48, y, 23, 22);
            b(Scroll(list, true), x + w - 24, y, 23, 22);
        };
        let mut y = 26;
        let edit = self.draft.is_some();
        let normal = self.page == Page::Overview;
        if edit {
            b(NameRoute, x, y, w - 171, 23);
            b(Apply, x + w - 169, y, 87, 23);
            b(Back, x + w - 80, y, 80, 23);
        } else {
            b(New, x, y, w - 51, 23);
            header(&mut b, List::Routes, y);
        }
        y += 25;
        for (i, &id) in self
            .ids
            .iter()
            .skip(self.offset(List::Routes))
            .take(self.rows(List::Routes))
            .enumerate()
        {
            b(Route(id), x, y + i as i32 * 22, w, 21);
        }
        y += self.rows(List::Routes) as i32 * 22 + 2;
        if edit {
            for (i, a) in [Move(true), Move(false), Replace, Drop]
                .into_iter()
                .enumerate()
            {
                b(a, x + i as i32 * w / 4, y, w / 4 - 1, 22);
            }
        } else {
            let extra = (w - 306) / 4;
            let mut left = x;
            for (a, size) in [(Edit, 78), (NameRoute, 87), (Pause, 78)] {
                b(a, left, y, size + extra, 22);
                left += size + extra + 1;
            }
            b(Remove, left, y, x + w - left, 22);
        }
        y += 25;
        b(Add, x, y, w - 136, 22);
        b(Cargo, x + w - 134, y, 82, 22);
        header(&mut b, List::Stops, y);
        y += 24;
        for (j, i) in (self.offset(List::Stops)..self.total)
            .take(self.rows(List::Stops))
            .enumerate()
        {
            b(Stop(i), x, y + j as i32 * 40, w, 39);
        }
        y += self.rows(List::Stops) as i32 * 40 + 2;
        b(Assign, x, y, w - 151, 22);
        b(Release, x + w - 149, y, 97, 22);
        header(&mut b, List::Fleet, y);
        y += 24;
        for (j, &i) in self
            .ships
            .iter()
            .skip(self.offset(List::Fleet))
            .take(self.rows(List::Fleet))
            .enumerate()
        {
            b(Ship(i), x, y + j as i32 * 44, w, 43);
        }
        if normal {
            for &(n, _) in &self.ports {
                let (px, py) = self.project(n);
                let (ax, ay) = (
                    px.clamp(mx + 10, mx + mw - 11),
                    py.clamp(my + 10, my + mh - 11),
                );
                b(Harbor(n), ax - 10, ay - 10, 21, 21);
            }
            for &(i, (px, py)) in &self.markers {
                b(Vessel(i), px - 9, py - 9, 19, 19);
            }
            let y = my + mh + 3;
            if self.details.len() > self.columns() {
                b(Details(false), mx, y + 3, 25, 26);
                b(Details(true), mx + mw - 25, y + 3, 25, 26);
            }
            let y = y + 37;
            b(Rename, mx, y, mw - 121, 24);
            b(Locate, mx + mw - 119, y, 119, 24);
            b(Zoom, mx + mw - 117, y + 26, 117, 23);
            if self.selected_ship().is_some() && !edit {
                b(Register, mx, y + 26, 136, 23);
            }
        }
        let mid = mx + mw / 2;
        match self.page {
            Page::Cargo => {
                let left = mid - 146;
                b(Unload(false), left, 53, 144, 24);
                b(Unload(true), mid + 2, 53, 144, 24);
                b(Partner(false), left, 80, 26, 22);
                b(Partner(true), mid + 120, 80, 26, 22);
                let mut cell = |i, item| {
                    let (dx, dy) = stock_pos(i);
                    b(Select(item), left + dx, 111 + dy, 28, 26);
                    b(Focus(item), left + dx, 137 + dy, 28, 14);
                };
                if self.workers {
                    for (i, &(job, _)) in art.jobs.iter().enumerate() {
                        cell(i, StockItem::Worker(Job::ALL[job]));
                    }
                } else {
                    for (i, &m) in Material::ALL.iter().enumerate() {
                        cell(i, StockItem::Ware(m));
                    }
                }
                let x = mid + 5;
                b(Workers, x, 111, 140, 26);
                b(AllGoods, x, 139, 140, 24);
                b(Adjust(false), x, 192, 28, 24);
                b(Adjust(true), x + 112, 192, 28, 24);
                for (i, n) in [5, 10, 20, 40].into_iter().enumerate() {
                    b(Maximum(n), x + 35 * i as i32, 219, 35, 24);
                }
                b(Maximum(0), x, 245, 140, 24);
                b(Wait(false), x, 283, 140, 34);
                b(Wait(true), x, 319, 140, 34);
                b(Done, x, 366, 140, 26);
            }
            Page::Delete => {
                b(Confirm, mid - 145, 220, 143, 28);
                b(Back, mid + 2, 220, 143, 28);
            }
            Page::Ships => {
                b(Scroll(List::Choices, false), mx, 28, 26, 22);
                b(Scroll(List::Choices, true), mx + mw - 26, 28, 26, 22);
                for (row, &(i, _)) in self
                    .markers
                    .iter()
                    .skip(self.offset(List::Choices))
                    .take(self.rows(List::Choices))
                    .enumerate()
                {
                    b(Choose(i), mx, 54 + 38 * row as i32, mw, 37);
                }
                b(AcceptShip, mx, self.height - 66, mw - 100, 26);
                b(Back, mx + mw - 98, self.height - 66, 98, 26);
            }
            _ => {}
        }
    }

    pub fn name_center(&self) -> Point {
        (
            self.chart().center().0,
            if self.port_name { 0 } else { 164 },
        )
    }

    pub fn project(&self, n: Node) -> Point {
        let Rect(x, y, w, h) = self.chart();
        let Rect(a, b, cols, rows) =
            self.map
                .region
                .unwrap_or(Rect(0, 0, self.world.0, self.world.1));
        (
            x + (2 * (n.x - a).rem_euclid(self.world.0) + 1) * w / (2 * cols),
            y + (2 * (n.y - b).rem_euclid(self.world.1) + 1) * h / (2 * rows),
        )
    }

    pub(super) fn places<'a>(&'a self, c: &'a Campaign) -> impl Iterator<Item = Node> + 'a {
        self.ports
            .iter()
            .map(|&(p, _)| p)
            .chain(c.ships().iter().map(|v| v.position()))
    }

    /// The largest unoccupied gap is the seam. Keep the viewport fixed
    /// until a vessel or a newly completed harbor actually leaves it.
    pub(super) fn fit(&mut self, c: &Campaign) {
        fn axis(mut points: Vec<i32>, size: i32) -> (i32, i32) {
            if points.is_empty() {
                return (0, size);
            }
            points.sort_unstable();
            points.push(points[0] + size);
            let gap = points
                .windows(2)
                .max_by_key(|pair| pair[1] - pair[0])
                .unwrap();
            let span = size - (gap[1] - gap[0]) + 1;
            let extent = size.min((span + 24).max(44));
            ((gap[1] - (extent - span) / 2).rem_euclid(size), extent)
        }
        let (x, w) = axis(self.places(c).map(|p| p.x).collect(), self.world.0);
        let (y, h) = axis(self.places(c).map(|p| p.y).collect(), self.world.1);
        self.map.region = Some(Rect(x, y, w, h));
        self.map.invalidate();
    }
}
