//! Use the actual mouse dispatcher and installed controls. The campaign
//! snapshot is a private continuation of Roman IV with completed ports.
use super::*;
use crate::{
    assets::{Graphics, Map, Workers},
    logistics::{GoldStart, Stock},
    render::Renderer,
    sim::replay::{
        save::{Save, Scenario},
        Outcome, Stamp,
    },
};
use std::path::PathBuf;

struct Mouse<'a> {
    run: Replay<'a>,
    ui: Interface,
    camera: Camera,
    renderer: Renderer<'a>,
    flags: &'a FlagSprites,
    workers: &'a Workers,
}

impl Mouse<'_> {
    fn sample(&mut self, point: Point, left: bool, right: bool) -> Option<Command> {
        self.ui.input(
            &self.run,
            &mut self.camera,
            self.flags,
            Some(point),
            left,
            right,
        )
    }
    fn click(&mut self, p: Point) -> Option<Command> {
        assert!(self.sample(p, true, false).is_none());
        let command = self.sample(p, false, false)?;
        let stamp = Stamp {
            tick: self.run.simulation().ticks() + 1,
            sequence: 0,
        };
        self.run.schedule(stamp, command.clone()).unwrap();
        assert_eq!(
            self.run.step()[0].outcome,
            Outcome::Campaign(Ok(())),
            "{command:?}"
        );
        self.ui.refresh_windows(&self.run);
        Some(command)
    }
    fn front(&self) -> &Window {
        self.ui.desktop.front().unwrap()
    }
    fn editor(&self) -> &Editor {
        self.front().trade.as_deref().unwrap()
    }
    fn button(&self, control: Control) -> Point {
        let win = self.front();
        let mut p = None;
        win.buttons(&self.ui.art, |part, r, _, _| {
            assert!(
                self.ui.size.contains((r.0, r.1))
                    && self.ui.size.contains((r.0 + r.2 - 1, r.1 + r.3 - 1))
            );
            if part == settings::Part::Route(control) {
                p = Some(r.center())
            }
        });
        p.unwrap_or_else(|| panic!("{control:?} on {:?}", self.editor().page))
    }
    fn go(&mut self, control: Control) {
        assert_eq!(self.click(self.button(control)), None, "{control:?}");
    }
    fn frame(&mut self, name: &str) {
        let size = self.ui.size;
        let pixels = self.renderer.draw_play(
            self.camera,
            3,
            &self.run,
            self.flags,
            self.workers,
            &self.ui,
        );
        assert_eq!(pixels.len(), (size.w * size.h) as usize);
        if let Some(dir) = std::env::var_os("S2_ROUTE_FRAMES") {
            use std::io::Write;
            let dir = PathBuf::from(dir).canonicalize().unwrap();
            assert!(dir.starts_with(std::env::temp_dir()));
            let file = dir.join(format!("{}x{}-{name}.raw", size.w, size.h));
            std::fs::File::create_new(file)
                .unwrap()
                .write_all(bytemuck::cast_slice(pixels))
                .unwrap();
        }
    }

    fn portrait(&mut self, name: &str, center: Point) {
        self.sample((2, 2), false, false);
        self.frame(name);
        let ship = self.renderer.gfx.boats[12].as_ref().unwrap();
        let left = ship.spans.iter().map(|s| s.x).min().unwrap();
        let right = ship.spans.iter().map(|s| s.x + s.len as i32).max().unwrap();
        let top = ship.spans.first().unwrap().y;
        let bottom = ship.spans.last().unwrap().y + 1;
        // Check the actual indexed pixels, including the mast and keel.
        // Text, the pointer and cargo must not paint over the ship.
        let x = center.0 - (left + right + 1).div_euclid(2);
        let y = center.1 - (top + bottom).div_euclid(2);
        let frame = &self.renderer.desktop;
        for span in &ship.spans {
            let i = (y + span.y) as usize * frame.stride() + (x + span.x) as usize;
            assert_eq!(&frame[i..i + span.len], span.pixels, "{name} at {i}");
        }
    }

    fn workflow(&mut self) {
        let start = Node { x: 8, y: 36 };
        let before = self.run.checkpoint();
        assert!(self.click(self.ui.size.center()).is_none());
        let area = self.ui.menu().unwrap().area;
        assert_eq!((area.2, area.3), (167, 442));
        self.frame("harbor");
        let (x, y) = context::stock_pos(Material::Rod as usize);
        self.sample((area.0 + x + 26, area.1 + y + 35), false, false);
        self.frame("harbor-hover");
        self.click((area.0 + 83, area.1 + 416));
        assert!(self.ui.naming());
        self.go(CancelName);
        self.ui.refresh_windows(&self.run);
        self.ui.open_register(&self.run, 0);
        self.portrait("register", self.front().rect(11, 21, 230, 162).center());
        let win = self.front();
        self.click(win.rect(16, 246, 128, 26).center());
        self.go(Harbor(start));
        let ports: Vec<_> = self
            .editor()
            .ports
            .iter()
            .filter(|(p, ok)| *ok && *p != start)
            .map(|(p, _)| *p)
            .collect();
        assert!(ports.len() >= 3, "{:?}", self.editor().ports);
        self.frame("ports");
        let fold = (
            self.front().area.0 + self.front().area.2 - 9,
            self.front().area.1 + 9,
        );
        self.click(fold);
        assert!(self.front().folded);
        self.click(fold);
        assert!(!self.front().folded);
        for &p in &ports[..3] {
            self.go(Harbor(p));
        }
        assert_eq!(self.editor().total, 4);
        self.go(Move(true));
        self.go(Drop);
        assert_eq!(self.editor().total, 3);
        self.go(Stop(0));
        self.go(Cargo);
        let ore = StockItem::Ware(Material::Ore);
        let board = StockItem::Ware(Material::Board);
        let p = self.button(Select(ore));
        self.sample(p, false, false);
        self.frame("hover");
        self.sample(p, true, false);
        self.frame("pressed");
        let other = self.button(Select(board));
        self.sample(other, false, false);
        assert_eq!(self.editor().limit(ore), None);
        self.go(Select(ore));
        self.go(Adjust(true));
        assert_eq!(self.editor().limit(ore), Some(1));
        self.go(Adjust(false));
        assert_eq!(self.editor().limit(ore), None);
        self.go(Maximum(20));
        self.go(Partner(true));
        self.go(Select(ore));
        self.go(Maximum(20));
        self.go(Select(board));
        assert_eq!(self.editor().limit(board), None);
        self.go(Wait(true));
        self.frame("cargo");
        self.go(Done);
        self.go(NameRoute);
        for ch in "Erz Straße 2".chars() {
            self.ui.name_input(None, Some(ch));
        }
        self.ui.name_input(Some(Key::Left), None);
        self.ui.name_input(Some(Key::Delete), None);
        self.ui.name_input(None, Some('3'));
        self.frame("name");
        self.go(SaveName);
        assert_eq!(
            self.editor().name.as_deref(),
            Some(b"Erz Stra\xe1e 3".as_slice())
        );
        self.frame("draft");
        assert_eq!(self.run.checkpoint(), before);
        self.go(Replace);
        self.click(self.button(Apply)).unwrap();
        assert!(!self.editor().replacing);
        let id = self.editor().id.unwrap();
        self.frame("overview");
        for i in [0, 1] {
            self.go(Assign);
            self.go(Choose(i));
            if i == 0 {
                self.frame("assign");
            }
            self.click(self.button(AcceptShip)).unwrap();
            assert_eq!(self.run.campaign().unwrap().assigned_route(i), Some(id));
        }
        self.frame("ships");
        let live = self.run.checkpoint();
        self.go(Edit);
        self.go(Ship(0));
        self.go(Release);
        assert_eq!(self.run.checkpoint(), live);
        self.go(Stop(0));
        self.go(Cargo);
        self.go(Workers);
        self.frame("people");
        self.go(Done);
        self.go(Drop);
        self.go(Back);
        assert_eq!(self.run.checkpoint(), live);
        self.go(Zoom);
        assert!(self.editor().map.region.is_none());
        self.go(Zoom);
        assert!(self.editor().map.region.is_some());
        self.go(Edit);
        self.go(Stop(1));
        self.go(Cargo);
        self.go(Unload(true));
        self.go(Partner(true));
        assert_eq!(self.editor().limit(ore), Some(20));
        self.go(Unload(false));
        self.go(AllGoods);
        assert!(self.editor().all());
        self.go(Done);
        self.go(Details(true));
        assert_eq!(self.editor().detail, 1);
        self.go(Details(false));
        self.go(Replace);
        let free = self
            .editor()
            .ports
            .iter()
            .map(|&(n, _)| n)
            .find(|&n| self.editor().available(self.run.campaign().unwrap(), n))
            .unwrap();
        self.go(Harbor(free));
        assert_eq!(self.editor().draft.as_ref().unwrap().stops[1].port, free);
        self.go(Back);
        assert_eq!(self.run.checkpoint(), live);
        self.go(Remove);
        self.frame("delete");
        self.go(Back);
        assert_eq!(self.run.checkpoint(), live);
        self.go(Ship(0));
        self.click(self.button(Release)).unwrap();
        self.click(self.button(Pause)).unwrap();
        self.frame("pause");
        self.go(Remove);
        self.click(self.button(Confirm)).unwrap();
        assert!(self.run.campaign().unwrap().trade_routes().is_empty());
        // A map selection is useful even without an existing route.
        self.go(Harbor(start));
        self.run.step();
        self.ui.refresh_windows(&self.run);
        assert_eq!(self.editor().focus, Some(NameTarget::Harbor(start)));
        self.go(Rename);
        self.go(CancelName);
    }
}

#[test]
#[ignore = "requires German Gold and a private four-port Roman IV continuation"]
fn trade_routes_by_mouse_on_three_desktops() {
    let Some(path) = std::env::var_os("S2_TRADE_SAVE") else {
        eprintln!("Set S2_TRADE_SAVE to a private continuation with four ports and free ships.");
        return;
    };
    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let load = || Save::read(std::path::Path::new(&path)).unwrap();
    let save = load();
    assert_eq!(save.map(), "DATA/MAPS/MISS203.WLD");
    assert_eq!(save.mission(), Some((false, 4)));
    let mut map = Map::load(&root.join(save.map())).unwrap();
    let g = Graphics::load(&root, map.set).unwrap();
    let flags = FlagSprites::load(&root, map.set).unwrap();
    let workers = Workers::load(&root, &g, &flags).unwrap();
    let base = Replay::mission(
        &mut map.world,
        g.rules(),
        save.mission_base(&root).unwrap().unwrap(),
        GoldStart::load(&root, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    for size in Resolution::ALL {
        let run = load().resume(&base).unwrap();
        let mut mouse = Mouse {
            ui: Interface::with_resolution(InterfaceArt::load(&root, &g).unwrap(), size),
            camera: Camera::at_site(run.world(), run.network(), Node { x: 8, y: 36 })
                .with_resolution(size),
            renderer: Renderer::with_resolution(run.world(), &g, size),
            run,
            flags: &flags,
            workers: &workers,
        };
        mouse.workflow();
    }
}

#[test]
#[ignore = "requires German Gold and a private developed v12 Roman IV save"]
fn developed_archipelago_keeps_v12_voyages_and_resumes_a_third_service() {
    let Some(file) = std::env::var_os("S2_ARCHIPELAGO_SAVE") else {
        eprintln!("Set S2_ARCHIPELAGO_SAVE for a developed Roman IV continuation");
        return;
    };
    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let bytes = std::fs::read(file).unwrap();
    assert_eq!(&bytes[8..10], &12u16.to_le_bytes());
    let save = Save::decode(&bytes).unwrap();
    assert_eq!(save.map(), "DATA/MAPS/MISS203.WLD");
    assert_eq!(bytes, save.encode().unwrap());
    let mut map = Map::load(&root.join(save.map())).unwrap();
    let g = Graphics::load(&root, map.set).unwrap();
    let flags = FlagSprites::load(&root, map.set).unwrap();
    let workers = Workers::load(&root, &g, &flags).unwrap();
    let base = Replay::mission(
        &mut map.world,
        g.rules(),
        save.mission_base(&root).unwrap().unwrap(),
        GoldStart::load(&root, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    let mut run = save.resume(&base).unwrap();
    let ports: Vec<_> = harbors(&run).collect();
    let c = run.campaign().unwrap();
    eprintln!(
        "Roman IV tick={} ports={ports:?} ships={} routes={}",
        run.simulation().ticks(),
        c.ships().len(),
        c.trade_routes().len()
    );
    assert!(ports.len() >= 4 && c.ships().len() >= 3 && c.trade_routes().len() >= 2);
    assert!(c.trade_routes().values().all(|r| r.stops.len() == 2));
    let mut orders = Vec::new();
    let id = c.next_trade_id();
    let mut r = TradeRoute::default();
    for &p in &ports {
        r.add(p);
    }
    r.stops[0].set(3, StockItem::Ware(Material::Board), Some(8));
    r.stops[1].set(4, StockItem::Ware(Material::Fish), Some(5));
    orders.push(MaritimeOrder::Apply {
        id,
        plan: r,
        name: Some(b"Baustoffversorgung".to_vec()),
    });
    for (i, p) in ports.iter().take(5).enumerate() {
        orders.push(MaritimeOrder::Rename(
            NameTarget::Harbor(*p),
            [
                b"Ostia".as_slice(),
                b"Alexandria",
                b"Eiseninsel",
                b"Kohleinsel",
                b"Nordhafen",
            ][i]
                .to_vec(),
        ));
    }
    let ship = (0..c.ships().len())
        .find(|&i| c.assigned_route(i).is_none() && !c.ships()[i].expedition)
        .or_else(|| {
            (0..c.ships().len()).find(|&i| {
                c.assigned_route(i).is_some_and(|id| {
                    (0..c.ships().len())
                        .filter(|&j| c.assigned_route(j) == Some(id))
                        .count()
                        > 1
                })
            })
        })
        .unwrap();
    orders.push(MaritimeOrder::Rename(
        NameTarget::Ship(ship),
        b"Minerva".to_vec(),
    ));
    orders.push(MaritimeOrder::Assign {
        ship,
        expected: c.assigned_route(ship),
        route: Some(id),
    });
    for (n, order) in orders.into_iter().enumerate() {
        run.schedule(
            Stamp {
                tick: run.simulation().ticks() + 1,
                sequence: n as u32,
            },
            Command::Maritime(Box::new(order)),
        )
        .unwrap();
    }
    let snapshot = |run: &Replay| {
        Save::capture(run, "DATA/MAPS/MISS203.WLD", Scenario::Settlement)
            .unwrap()
            .encode()
            .unwrap()
    };
    let bytes = snapshot(&run);
    assert_eq!(&bytes[8..10], &13u16.to_le_bytes());
    let mut twin = Save::decode(&bytes).unwrap().resume(&base).unwrap();
    let events = run.step();
    assert_eq!(events, twin.step());
    for ev in events {
        assert_eq!(ev.outcome, Outcome::Campaign(Ok(())));
    }
    let size = Resolution::ALL[3];
    let mut m = Mouse {
        ui: Interface::with_resolution(InterfaceArt::load(&root, &g).unwrap(), size),
        camera: Camera::at_site(run.world(), run.network(), ports[0]).with_resolution(size),
        renderer: Renderer::with_resolution(run.world(), &g, size),
        run,
        flags: &flags,
        workers: &workers,
    };
    m.ui.open_trade(&m.run, None, Some(ship));
    assert_eq!(m.editor().id, Some(id));
    m.frame("archipelago");
    m.go(Edit);
    m.go(Drop);
    m.go(Back);
    m.frame("cancelled");
    assert_eq!(twin.checkpoint(), m.run.checkpoint());
    for t in 0..1024 {
        if t == 315 {
            twin = Save::decode(&snapshot(&m.run))
                .unwrap()
                .resume(&base)
                .unwrap();
        }
        assert_eq!(m.run.step(), twin.step());
    }
    assert_eq!(twin.checkpoint(), m.run.checkpoint());
}

#[test]
#[ignore = "requires German Gold and a three-service Roman IV copy"]
fn one_off_on_three_service_roman_iv() {
    let Some(file) = std::env::var_os("S2_DIRECT_SAVE") else {
        eprintln!("Set S2_DIRECT_SAVE to a private three-route continuation.");
        return;
    };
    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let bytes = std::fs::read(file).unwrap();
    let save = Save::decode(&bytes).unwrap();
    assert_eq!(save.map(), "DATA/MAPS/MISS203.WLD");
    assert_eq!(bytes, save.encode().unwrap());
    let mut map = Map::load(&root.join(save.map())).unwrap();
    let g = Graphics::load(&root, map.set).unwrap();
    let flags = FlagSprites::load(&root, map.set).unwrap();
    let workers = Workers::load(&root, &g, &flags).unwrap();
    let mut base = Replay::mission(
        &mut map.world,
        g.rules(),
        save.mission_base(&root).unwrap().unwrap(),
        GoldStart::load(&root, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    base.initialize_reserve();
    let run = save.resume(&base).unwrap();
    let c = run.campaign().unwrap();
    let plans = c.trade_routes().clone();
    assert_eq!(plans.len(), 3);
    let ship = (0..c.ships().len())
        .find(|&i| {
            c.manifest(i).is_empty()
                && c.assigned_route(i).is_some_and(|id| {
                    (0..c.ships().len()).any(|j| j != i && c.assigned_route(j) == Some(id))
                })
        })
        .unwrap();
    let route = c.assigned_route(ship).unwrap();
    let size = Resolution::ALL[3];
    let mut m = Mouse {
        ui: Interface::with_resolution(InterfaceArt::load(&root, &g).unwrap(), size),
        camera: Camera::at_site(run.world(), run.network(), c.ships()[ship].position())
            .with_resolution(size),
        renderer: Renderer::with_resolution(run.world(), &g, size),
        run,
        flags: &flags,
        workers: &workers,
    };
    let home = Node { x: 8, y: 36 };
    let second = Node { x: 39, y: 35 };
    let third = Node { x: 40, y: 46 };
    let dock = |run: &Replay, p| run.logistics().unwrap().depot_at(p).unwrap().flag;
    let snapshot = |run: &Replay| {
        Save::capture(run, "DATA/MAPS/MISS203.WLD", Scenario::Settlement)
            .unwrap()
            .encode()
            .unwrap()
    };
    let sail = |m: &mut Mouse<'_>, p| {
        let mut twin = Save::decode(&snapshot(&m.run))
            .unwrap()
            .resume(&base)
            .unwrap();
        let mut arrived = false;
        for k in 0..2500 {
            if k == 49 || k == 199 {
                twin = Save::decode(&snapshot(&m.run))
                    .unwrap()
                    .resume(&base)
                    .unwrap();
            }
            assert_eq!(m.run.step(), twin.step());
            let c = m.run.campaign().unwrap();
            if c.moored(m.run.network(), m.run.logistics().unwrap(), ship) == Some(dock(&m.run, p))
            {
                arrived = true;
                break;
            }
        }
        assert!(arrived, "did not arrive at {p:?}");
        assert!(twin.checkpoint() == m.run.checkpoint());
        let c = m.run.campaign().unwrap();
        assert_eq!(c.trade_routes(), &plans);
        assert!(plans
            .keys()
            .all(|&id| (0..c.ships().len()).any(|j| c.assigned_route(j) == Some(id))));
        m.ui.refresh_windows(&m.run);
    };
    use ShipPage::{Discharge, Hold, Load, Routes};
    let stone = StockItem::Ware(Material::Stone);
    let tool = StockItem::Ware(Material::Axe);
    let builder = StockItem::Worker(Job::Builder);
    m.click(size.center());
    assert_eq!(m.front().view, View::Vessel);
    assert_eq!(m.editor().selected_ship(), Some(ship));
    m.frame("assigned");
    m.go(Direct(ShipPage::Source));
    assert!(m.editor().route(m.run.campaign().unwrap()).is_none());
    m.go(Back);
    assert_eq!(m.editor().id, Some(route));
    m.go(Ship(if ship == 0 { 1 } else { ship - 1 }));
    m.go(Ship(ship));
    m.click(m.button(Release)).unwrap();
    m.go(Rename);
    for ch in "Minerva".chars() {
        m.ui.name_input(None, Some(ch));
    }
    m.click(m.button(SaveName)).unwrap();
    assert!(m.ui.dismiss());
    m.camera = Camera::at_site(m.run.world(), m.run.network(), home).with_resolution(size);
    m.click(size.center());
    let area = m.ui.menu().unwrap().area;
    m.click((area.0 + 83, area.1 + 416));
    for ch in "Südhafen".chars() {
        m.ui.name_input(None, Some(ch));
    }
    m.frame("name-port");
    m.click(m.button(SaveName)).unwrap();
    assert_eq!(
        m.run
            .campaign()
            .unwrap()
            .maritime_name(NameTarget::Harbor(home)),
        Some(b"S\x81dhafen".as_slice())
    );
    m.frame("named-port");
    m.ui.open_register(&m.run, ship);
    m.click(m.front().rect(146, 246, 94, 26).center());
    m.go(Services);
    for (p, name) in [(second, "Eiseninsel"), (third, "Neu-Rom")] {
        m.go(Harbor(p));
        m.go(Rename);
        for ch in name.chars() {
            m.ui.name_input(None, Some(ch));
        }
        m.click(m.button(SaveName)).unwrap();
    }
    m.go(Rename);
    m.click(m.button(ResetName)).unwrap();
    assert_eq!(
        m.run
            .campaign()
            .unwrap()
            .maritime_name(NameTarget::Harbor(third)),
        None
    );
    m.go(Rename);
    for ch in "Neu-Rom".chars() {
        m.ui.name_input(None, Some(ch));
    }
    m.click(m.button(SaveName)).unwrap();
    assert!(m.ui.dismiss());
    m.go(Direct(ShipPage::Source));
    m.go(Harbor(home));
    m.go(Choose(ship));
    m.click(m.button(Summon)).unwrap();
    sail(&mut m, home);
    // Stock the source by normal road dispatch. No edit to the private
    // snapshot, no synthetic stock and no temporary service.
    let hq = m.run.logistics().unwrap().depot().flag;
    for (sequence, item) in [tool, builder].into_iter().enumerate() {
        m.run
            .schedule(
                Stamp {
                    tick: m.run.simulation().ticks() + 1,
                    sequence: sequence as u32,
                },
                Command::Manage(crate::logistics::Manage::Storage(
                    hq,
                    item,
                    crate::logistics::Policy::Export,
                )),
            )
            .unwrap();
    }
    for _ in 0..5000 {
        m.run.step();
        let l = m.run.logistics().unwrap();
        if [tool, builder].iter().all(|&k| {
            m.run
                .campaign()
                .unwrap()
                .dock_stock(l, dock(&m.run, home), k)
                >= 2
        }) {
            break;
        }
    }
    let stock = |r: &Replay, p, k| {
        r.campaign()
            .unwrap()
            .dock_stock(r.logistics().unwrap(), dock(r, p), k)
    };
    eprintln!(
        "Roman IV manual readiness tick={} stone={} axes={} builders={}",
        m.run.simulation().ticks(),
        stock(&m.run, home, stone),
        stock(&m.run, home, tool),
        stock(&m.run, home, builder)
    );
    assert!(stock(&m.run, home, tool) >= 2 && stock(&m.run, home, builder) >= 2);
    m.ui.refresh_windows(&m.run);
    m.portrait("deck", m.front().rect(65, 87, 230, 81).center());
    let ready = snapshot(&m.run);
    assert_eq!(ready[8..10], 14u16.to_le_bytes());
    for res in Resolution::ALL {
        let run = Save::decode(&ready).unwrap().resume(&base).unwrap();
        let mut short = Mouse {
            ui: Interface::with_resolution(InterfaceArt::load(&root, &g).unwrap(), res),
            camera: Camera::at_site(run.world(), run.network(), home).with_resolution(res),
            renderer: Renderer::with_resolution(run.world(), &g, res),
            run,
            flags: &flags,
            workers: &workers,
        };
        short.ui.open_vessel(&short.run, ship);
        short.go(Direct(Load));
        short.go(Select(stone));
        short.go(Maximum(40));
        short.go(Clear);
        short.go(AllGoods);
        assert_eq!(short.editor().captain.as_ref().unwrap().amount(), 40);
        short.go(Back);
        short.go(Direct(ShipPage::Map));
        short.go(Harbor(second));
        short.go(Back);
        short.portrait("idle-ship", short.front().rect(65, 87, 230, 81).center());
        assert!(short.run.checkpoint() == m.run.checkpoint());
        short.go(Direct(Load));
        short.go(Select(stone));
        short.go(Maximum(40));
        short.click(short.button(Apply)).unwrap();
        assert_eq!(short.run.campaign().unwrap().manifest(ship).len(), 40);
        short.go(Register);
        short.portrait(
            "full-register",
            short.front().rect(11, 21, 230, 134).center(),
        );
    }
    m.go(Direct(ShipPage::Source));
    m.go(Harbor(home));
    assert_eq!(m.editor().selected_ship(), Some(ship));
    m.frame("shipping");
    m.go(Direct(Load));
    m.go(Select(stone));
    m.go(Maximum(20));
    m.go(Adjust(false));
    m.go(Adjust(true));
    m.go(Select(tool));
    m.go(Adjust(true));
    m.frame("loading");
    m.go(Workers);
    m.go(Select(builder));
    m.go(Adjust(true));
    m.frame("professions");
    m.go(Apply);
    m.go(Harbor(second));
    m.go(Auto(false));
    m.frame("course");
    assert_eq!(snapshot(&m.run), ready);
    let start_stone = stock(&m.run, home, stone);
    let second_stone = stock(&m.run, second, stone);
    let third_stone = stock(&m.run, third, stone);
    m.click(m.button(Apply)).unwrap();
    assert_eq!(stock(&m.run, home, stone), start_stone - 20);
    assert_eq!(m.run.campaign().unwrap().manifest(ship).len(), 24);
    m.frame("underway");
    m.go(Register);
    m.portrait("loaded-register", m.front().rect(11, 21, 230, 148).center());
    assert!(m.ui.dismiss());
    let at_sea = snapshot(&m.run);
    m.go(Direct(ShipPage::Map));
    assert!(!m.editor().captain.as_ref().unwrap().automatic);
    m.go(Harbor(third));
    m.go(Back);
    assert_eq!(snapshot(&m.run), at_sea);
    m.go(Direct(Hold));
    m.frame("mixed");
    m.go(Back);
    sail(&mut m, second);
    assert_eq!(m.run.campaign().unwrap().manifest(ship).len(), 24);
    m.go(Direct(Discharge));
    m.go(AllGoods);
    assert_eq!(m.editor().captain.as_ref().unwrap().amount(), 24);
    m.go(Clear);
    m.go(Select(stone));
    m.go(Maximum(10));
    m.go(Select(tool));
    m.go(Workers);
    m.go(Select(builder));
    m.go(Workers);
    m.go(Focus(stone));
    m.frame("unloading");
    m.click(m.button(Apply)).unwrap();
    assert_eq!(m.run.campaign().unwrap().manifest(ship).len(), 12);
    assert_eq!(stock(&m.run, second, stone), second_stone + 10);
    m.go(Direct(ShipPage::Map));
    m.go(Harbor(third));
    m.click(m.button(Apply)).unwrap();
    sail(&mut m, third);
    assert!(m.run.campaign().unwrap().manifest(ship).is_empty());
    assert_eq!(stock(&m.run, third, stone), third_stone + 10);
    assert_eq!(stock(&m.run, third, tool), 1);
    assert_eq!(stock(&m.run, third, builder), 1);
    m.go(Direct(ShipPage::Map));
    m.go(Harbor(home));
    m.click(m.button(Apply)).unwrap();
    sail(&mut m, home);
    m.go(Direct(Routes));
    m.go(Route(route));
    m.frame("rejoin");
    m.click(m.button(Apply)).unwrap();
    let c = m.run.campaign().unwrap();
    assert_eq!(c.assigned_route(ship), Some(route));
    assert!(!c.manual_ship(ship));
    assert_eq!(c.trade_routes(), &plans);
    eprintln!(
        "Roman IV returned to route {route} tick={}",
        m.run.simulation().ticks()
    );
}
