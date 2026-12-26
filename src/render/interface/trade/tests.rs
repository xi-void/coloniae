//! Use the actual mouse dispatcher and installed controls. The campaign
//! snapshot is a private continuation of Roman IV with completed ports.
use super::*;
use crate::{
    assets::{Graphics, Map, Workers},
    logistics::{GoldStart, Stock},
    render::Renderer,
    sim::replay::{save::Save, Outcome, Stamp},
};
use std::path::PathBuf;

#[test]
fn cargo_icon_and_quantity_field_are_independent() {
    let board = StockItem::Ware(Material::Board);
    let mut editor = Editor::default();
    let leg = TradeLeg::default();
    assert_eq!(
        editor.replacement(&leg, Select(board)),
        Some((board, Some(0)))
    );
    assert_eq!(editor.replacement(&leg, Maximum(40)), None);
    editor.item = Some(board);
    assert_eq!(
        editor.replacement(&leg, Adjust(true)),
        Some((board, Some(1)))
    );
    assert_eq!(
        editor.replacement(&leg, Maximum(40)),
        Some((board, Some(40)))
    );
    assert_eq!(editor.replacement(&leg, Maximum(41)), None);
    assert_eq!(editor.replacement(&leg, Adjust(false)), None);
    assert_eq!(editor.replacement(&leg, Focus(board)), None);
}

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
    fn click(&mut self, p: Point) -> Option<TradeOrder> {
        assert!(self.sample(p, true, false).is_none());
        let command = self.sample(p, false, false)?;
        let Command::Campaign(Order::Trade(order)) = command else {
            panic!("{command:?}")
        };
        let stamp = Stamp {
            tick: self.run.simulation().ticks() + 1,
            sequence: 0,
        };
        self.run.schedule(stamp, command).unwrap();
        assert_eq!(
            self.run.step()[0].outcome,
            Outcome::Campaign(Ok(())),
            "{order:?}"
        );
        self.ui.refresh_windows(&self.run);
        Some(order)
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
    fn issue(&mut self, control: Control, order: TradeOrder) {
        assert_eq!(self.click(self.button(control)), Some(order), "{control:?}");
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

    fn workflow(&mut self) {
        let start = Node { x: 8, y: 36 };
        let before = self.run.checkpoint();
        assert!(self.click(self.ui.size.center()).is_none());
        let area = self.ui.menu().unwrap().area;
        assert_eq!((area.2, area.3), (167, 444));
        self.frame("harbor");
        assert_eq!(self.click((area.0 + 83, area.1 + 416)), None);
        assert_eq!(self.editor().page, Page::Ports { new: true });
        assert_eq!(self.editor().ports[0], Some(start));
        self.frame("ports");
        let r = self.front().area;
        let fold = (r.0 + r.2 - 9, r.1 + 9);
        assert_eq!(self.click(fold), None);
        assert!(self.front().folded);
        assert_eq!(self.click(fold), None);
        assert!(!self.front().folded);
        assert_eq!(self.front().area.3, r.3);
        let ports = self.editor().port_pair().unwrap();
        self.go(Cycle(0, true));
        assert_ne!(self.editor().ports[0], Some(start));
        self.go(Cycle(0, false));
        self.go(Cycle(1, true));
        assert_ne!(self.editor().ports[1], Some(ports[1]));
        self.go(Cycle(1, false));
        assert_eq!(self.editor().port_pair(), Some(ports));
        self.go(Port(1));
        self.go(Port(0));
        assert!(before == self.run.checkpoint());

        let id = self.run.campaign().unwrap().next_trade_id();
        self.issue(Apply, TradeOrder::Create(ports));
        self.go(Leg(0));
        let board = StockItem::Ware(Material::Board);
        let stone = StockItem::Ware(Material::Stone);
        let ore = StockItem::Ware(Material::Ore);
        let helper = StockItem::Worker(Job::Helper);
        let set = |item, value| TradeOrder::Set(id, 0, item, value);
        let pos = self.button(Select(ore));
        let area = self.front().area;
        assert_eq!(pos, (area.0 + 130, area.1 + 158));
        // A release over another inventory icon does not change either.
        assert_eq!(self.sample(pos, false, false), None);
        self.frame("hover");
        assert_eq!(self.sample(pos, true, false), None);
        self.frame("pressed");
        assert_eq!(self.sample(self.button(Select(board)), false, false), None);
        self.issue(Select(ore), set(ore, Some(0)));
        self.frame("ore");
        self.issue(Maximum(40), set(ore, Some(40)));
        self.go(Select(stone));
        self.go(Adjust(true));
        self.frame("full");
        self.issue(Adjust(false), set(ore, Some(39)));
        self.issue(Maximum(0), set(ore, Some(0)));
        self.issue(Select(ore), set(ore, None));
        self.issue(Select(board), set(board, Some(0)));
        self.issue(Maximum(10), set(board, Some(10)));
        for amount in 11..=15 {
            self.issue(Adjust(true), set(board, Some(amount)));
        }
        self.issue(Select(stone), set(stone, Some(0)));
        self.go(Focus(board));
        self.go(Maximum(40));
        self.issue(Wait(true), TradeOrder::Wait(id, 0, true));
        self.frame("mixed");
        self.go(Workers);
        self.go(AllGoods);
        self.issue(Select(helper), set(helper, Some(0)));
        self.issue(Maximum(5), set(helper, Some(5)));
        self.frame("people");
        self.go(Workers);
        self.issue(AllGoods, TradeOrder::AllGoods(id, 0, true));
        self.frame("all");
        self.issue(AllGoods, TradeOrder::AllGoods(id, 0, false));
        let c = self.run.campaign().unwrap();
        let leg = &c.trade_routes()[&id].legs[0];
        assert_eq!(leg.limit(helper), Some(5));
        assert_eq!(leg.capacity(), 5);
        assert!(leg.wait);
        self.issue(Wait(false), TradeOrder::Wait(id, 0, false));
        self.issue(Select(ore), set(ore, Some(0)));
        self.go(Leg(1));
        assert_eq!(
            self.run.campaign().unwrap().trade_routes()[&id].legs[1].capacity(),
            0
        );
        self.issue(Select(stone), TradeOrder::Set(id, 1, stone, Some(0)));
        self.issue(Wait(true), TradeOrder::Wait(id, 1, true));
        self.frame("return");
        self.go(Back);

        self.issue(Assign, TradeOrder::Assign(0, Some(id)));
        self.go(Ship(true));
        self.issue(Assign, TradeOrder::Assign(1, Some(id)));
        self.go(Assign);
        self.frame("assigned");
        self.issue(Pause, TradeOrder::Pause(id, true));
        self.frame("pause");
        self.issue(Pause, TradeOrder::Pause(id, false));
        self.go(Edit);
        self.go(Cycle(1, true));
        self.frame("edit");
        self.issue(
            Apply,
            TradeOrder::Ports(id, self.editor().port_pair().unwrap()),
        );
        self.go(New);
        let next = self.run.campaign().unwrap().next_trade_id();
        self.issue(
            Apply,
            TradeOrder::Create(self.editor().port_pair().unwrap()),
        );
        self.go(Browse(false));
        assert_eq!(self.editor().id, Some(id));
        self.go(Browse(true));
        self.issue(Assign, TradeOrder::Assign(1, Some(next)));
        self.issue(Release, TradeOrder::Assign(1, None));
        self.go(Remove);
        assert!(self.ui.confirmation_open());
        self.frame("delete");
        self.go(Back);
        assert!(!self.ui.confirmation_open());
        self.go(Remove);
        self.issue(Confirm, TradeOrder::Delete(next));
        self.go(Ship(false));
        self.go(Register);
        assert_eq!(self.front().view, View::Fleet);
        self.frame("register");
        let r = self.front().area;
        assert_eq!(self.click((r.0 + 80, r.1 + 259)), None);
        assert_eq!(self.editor().id, Some(id));
        let r = self.front().area;
        let title = (r.0 + 72, r.1 + 10);
        let end = (self.ui.size.w - 1, 0);
        for (pt, held) in [(title, true), (end, true), (end, false)] {
            assert_eq!(self.sample(pt, held, false), None);
        }
        let r = self.front().area;
        assert_eq!((r.0, r.1), (self.ui.size.w - r.2, 0));
        self.go(Leg(0));
        self.frame("drag");
        let over = self.front().area.center();
        assert!(self.sample(over, false, true).is_none());
        assert!(self.sample(over, false, false).is_none());
        assert_eq!(self.front().view, View::Fleet);
        let c = self.run.campaign().unwrap();
        assert_eq!(c.assigned_route(0), Some(id));
        assert_eq!(c.assigned_route(1), None);
        assert_eq!(c.trade_routes().len(), 1);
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
    for size in [
        Resolution::ALL[3],
        Resolution::ALL[1],
        Resolution { w: 1920, h: 1080 },
    ] {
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
