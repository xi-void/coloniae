//! Host input for player zero. Resolve keys relative to consecutive ticks,
//! but keep pointer edits anchored to the draft the player saw.
use minifb::Key;
use settlers2_rs::render::Camera;
use settlers2_rs::roads::{Change, Edit, FlagId, Kind, Mode};
use settlers2_rs::sim::replay::{Command, Outcome, Replay, Stamp};
use settlers2_rs::world::{Direction, Node, World};
use std::collections::VecDeque;

const DIRECTIONS: [Key; 6] = [
    Key::Key1,
    Key::Key2,
    Key::Key3,
    Key::Key4,
    Key::Key5,
    Key::Key6,
];
const ACTIONS: [Key; 11] = [
    Key::C,
    Key::M,
    Key::B,
    Key::F,
    Key::R,
    Key::F6,
    Key::Backspace,
    Key::X,
    Key::Delete,
    Key::T,
    Key::G,
];

enum Action {
    Schedule(Command),
    Message(String),
}

fn follow_site(camera: &mut Camera, world: &World, run: &Replay<'_>, at: Node) {
    *camera = Camera::at_site(world, run.network(), at)
        .with_resolution(camera.resolution())
        .with_zoom(camera.zoom());
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct DraftAnchor {
    from: FlagId,
    kind: Kind,
    tip: Node,
}

impl DraftAnchor {
    fn current(run: &Replay<'_>) -> Option<Self> {
        run.network().draft().map(|d| Self {
            from: d.from,
            kind: d.kind,
            tip: d.tip(),
        })
    }
}

enum Input {
    Key(Key),
    Mouse(Command, Option<DraftAnchor>),
    Cancel(FlagId, Kind),
}

#[derive(Default)]
pub struct Controls {
    pending: VecDeque<Input>,
    origin: Option<FlagId>,
}

impl Controls {
    pub fn input(&mut self, key: Key) {
        if DIRECTIONS.contains(&key) || ACTIONS.contains(&key) {
            self.pending.push_back(Input::Key(key));
        }
    }

    pub fn mouse(&mut self, command: Command, run: &Replay<'_>) {
        let anchor = match command {
            Command::Build {
                edit: Edit::Cancel, ..
            } => {
                // Cancellation belongs to the whole draft. Withdraw pending
                // mouse steps and destinations, leaving stamped orders alone.
                if let Some(d) = run.network().draft() {
                    self.pending
                        .retain(|input| !matches!(input, Input::Mouse(_, Some(_))));
                    if !self.cancel_pending() {
                        self.pending.push_back(Input::Cancel(d.from, d.kind));
                    }
                }
                return;
            }
            // A queued waypoint or flag belongs to the visible tip.
            Command::RoadTo { .. }
            | Command::Build {
                edit: Edit::Step(_) | Edit::Finish,
                ..
            } => {
                if self.cancel_pending() {
                    return;
                }
                let Some(anchor) = DraftAnchor::current(run) else {
                    return;
                };
                Some(anchor)
            }
            _ => None,
        };
        self.pending.push_back(Input::Mouse(command, anchor));
    }

    pub fn has_inputs(&self) -> bool {
        !self.pending.is_empty()
    }

    pub fn cancel_pending(&self) -> bool {
        self.pending
            .iter()
            .any(|input| matches!(input, Input::Key(Key::X) | Input::Cancel(..)))
    }

    pub fn cancel_draft(&mut self) {
        if !self.cancel_pending() {
            self.input(Key::X);
        }
    }

    fn command(
        &mut self,
        key: Key,
        sim: &Replay<'_>,
        world: &World,
        camera: &mut Camera,
    ) -> Action {
        let net = sim.network();
        let n = camera.selected(world, net);
        let flag = net.flag_at(n);
        let edit = match key {
            Key::C | Key::M => {
                use settlers2_rs::logistics::BuildingKind;
                return Action::Schedule(Command::Found {
                    player: 0,
                    at: n,
                    kind: if key == Key::C {
                        BuildingKind::Woodcutter
                    } else {
                        BuildingKind::Sawmill
                    },
                });
            }
            Key::B => return Action::Schedule(Command::DispatchBoard { player: 0, to: n }),
            Key::F if net.draft().is_some() => Edit::Finish,
            Key::F => Edit::Place(n),
            Key::R | Key::F6 => {
                let Some(id) = flag else {
                    return Action::Message("Select a flag".into());
                };
                Edit::Begin(
                    id,
                    if key == Key::R {
                        Kind::Land
                    } else {
                        Kind::Water
                    },
                )
            }
            Key::Backspace => Edit::Undo,
            Key::X if net.draft().is_none() => {
                self.origin = None;
                return Action::Message("Selection cleared".into());
            }
            Key::X => Edit::Cancel,
            Key::Delete => {
                if let Some(id) = flag {
                    Edit::RemoveFlag(id)
                } else if let Some(id) = net.road_at(n) {
                    Edit::RemoveRoad(id)
                } else {
                    return Action::Message("Select a flag or road".into());
                }
            }
            Key::T | Key::G => {
                let Some(to) = flag else {
                    return Action::Message("Select a flag".into());
                };
                if let Some(from) = self.origin.take() {
                    let mode = if key == Key::T {
                        Mode::Walk
                    } else {
                        Mode::Ware
                    };
                    return Action::Schedule(Command::Route { from, to, mode });
                }
                self.origin = Some(to);
                return Action::Message(format!(
                    "From {},{}  |  T walk or G ware at destination",
                    n.x, n.y
                ));
            }
            _ => {
                let dir = Direction::ALL[DIRECTIONS.iter().position(|&k| k == key).unwrap()];
                if net.draft().is_none() {
                    let node = world.neighbour(n, dir);
                    follow_site(camera, world, sim, node);
                    return Action::Message(format!("At {},{}", node.x, node.y));
                }
                Edit::Step(dir)
            }
        };
        Action::Schedule(Command::Build { player: 0, edit })
    }

    pub fn tick(
        &mut self,
        sim: &mut Replay<'_>,
        world: &World,
        camera: &mut Camera,
    ) -> Option<String> {
        let mut status = None;
        let mut follow = true;
        let stamp = Stamp {
            tick: sim.simulation().ticks() + 1,
            sequence: 0,
        };
        // A restored script may already own the player slot. Leave local
        // input queued until it can be applied without replacing an order.
        while !sim.scheduled(stamp) {
            let Some(input) = self.pending.pop_front() else {
                break;
            };
            let action = match input {
                Input::Key(key) => self.command(key, sim, world, camera),
                Input::Cancel(from, kind) => {
                    if sim.network().draft().map(|d| (d.from, d.kind)) != Some((from, kind)) {
                        continue;
                    }
                    Action::Schedule(Command::Build {
                        player: 0,
                        edit: Edit::Cancel,
                    })
                }
                Input::Mouse(cmd, anchor) => {
                    // Discard stale intent before stamping. A fresh click behind
                    // it can still take this tick's one command slot.
                    if anchor.is_some() && anchor != DraftAnchor::current(sim) {
                        continue;
                    }
                    follow = false;
                    Action::Schedule(cmd)
                }
            };
            match action {
                Action::Schedule(command) => {
                    sim.schedule(stamp, command).expect("one input per tick");
                }
                Action::Message(message) => status = Some(message),
            }
            break;
        }
        for applied in sim.step() {
            if applied.stamp.sequence == 100
                && matches!(
                    applied.outcome,
                    Outcome::Build(Ok(_)) | Outcome::Dispatch(Ok(_)) | Outcome::Found(Ok(_))
                )
            {
                continue;
            }
            let net = sim.network();
            let mut center = |id| {
                if let Some(flag) = net.flag(id).filter(|_| follow) {
                    follow_site(camera, world, sim, flag.position);
                }
            };
            status = Some(match applied.outcome {
                Outcome::PrioritiesReset(true) => "Priorities reset".into(),
                Outcome::PrioritiesReset(false) => "Invalid player".into(),
                Outcome::Adjusted(Some(v)) => format!("Priority {v}%"),
                Outcome::Adjusted(None) => "Invalid priority".into(),
                Outcome::Found(Ok(id)) => {
                    center(id);
                    "Site established, connect its flag".into()
                }
                Outcome::Found(Err(e)) => format!("Cannot build  |  {e:?}"),
                Outcome::Dispatch(Ok(_)) => "Board requested".into(),
                Outcome::Dispatch(Err(e)) => format!("Cannot dispatch  |  {e:?}"),
                Outcome::Build(Ok(Change::Placed(id))) => {
                    center(id);
                    "Flag placed  |  R land or F6 water".into()
                }
                Outcome::Build(Ok(Change::Built { to, .. })) => {
                    center(to);
                    "Road built".into()
                }
                Outcome::Build(Ok(Change::Preview(n))) => {
                    if follow {
                        follow_site(camera, world, sim, n);
                    }
                    let Some(d) = net.draft() else { continue };
                    format!(
                        "{:?}  |  {} step{}  |  1-6 extend, F finish, X cancel",
                        d.kind,
                        d.steps.len(),
                        if d.steps.len() == 1 { "" } else { "s" }
                    )
                }
                Outcome::Build(Ok(Change::Cancelled)) => "Draft cancelled".into(),
                Outcome::Build(Ok(Change::Removed)) => {
                    self.origin = self.origin.filter(|id| net.flag(*id).is_some());
                    "Removed".into()
                }
                Outcome::Build(Err(e)) | Outcome::Route(Err(e)) => format!("Rejected  |  {e:?}"),
                Outcome::Route(Ok(result)) => {
                    let Command::Route { mode, .. } = applied.command else {
                        unreachable!()
                    };
                    if let Some(hop) = result {
                        let next = hop
                            .next
                            .and_then(|id| net.flag(id))
                            .map(|flag| {
                                let n = flag.position;
                                format!("  |  next {},{}", n.x, n.y)
                            })
                            .unwrap_or_default();
                        format!("{mode:?} cost {}{next}", hop.cost)
                    } else {
                        format!("{mode:?}  |  no route within limit")
                    }
                }
                Outcome::Campaign(result) => result.map_or_else(str::to_string, |_| "OK".into()),
                Outcome::Draw(_) | Outcome::Site(_) | Outcome::RoadStep(_) => continue,
            });
        }
        status
    }
}

pub fn status(l: &settlers2_rs::logistics::Logistics, paused: bool, demo: bool) -> String {
    use settlers2_rs::logistics::{Duty, Location, Wait};
    let c = l.counts();
    let d = l.depot();
    let serving = l
        .workers()
        .filter(|w| matches!(w.duty, Duty::Serve(_)))
        .count();
    let phase = if paused {
        if l.tick() == 0 && demo {
            "ENTER TO START DELIVERY"
        } else {
            "PAUSED   SPACE TO RESUME"
        }
    } else if l.workers().any(|w| w.waiting == Some(Wait::RemovedRoad)) {
        "ROAD REMOVED"
    } else if l.workers().any(|w| w.waiting == Some(Wait::FullFlag))
        || l.dispatch_wait == Some(Wait::FullFlag)
    {
        "FLAG FULL"
    } else if l.recruitment_wait == Some(Wait::NoHelper) {
        "NO HELPER"
    } else if l.recruitment_wait == Some(Wait::Disconnected)
        || l.dispatch_wait == Some(Wait::Disconnected)
    {
        "NO ROUTE"
    } else if let Some((id, b)) = l.boards().find(|(_, b)| b.delivered.is_none()) {
        if l.stalled(240).any(|s| s == id) {
            "STALLED"
        } else {
            match b.location {
                Location::Reserved => "BOARD RESERVED",
                Location::Carried(w) if l.workers().any(|a| a.id == w && a.porter()) => {
                    "PORTER LEAVING HQ"
                }
                Location::Carried(_) => "CARRIER IN TRANSIT",
                Location::Flag { flag, .. } if flag == d.flag => "BOARD AT HQ FLAG",
                Location::Flag { .. } => "BOARD AT JUNCTION",
            }
        }
    } else if c.delivered > 0 {
        "DELIVERED"
    } else if l.workers().any(|w| matches!(w.duty, Duty::Recruit(_))) {
        "HELPER WALKING TO WORK"
    } else if l.unstaffed() > 0 {
        "RECRUITING"
    } else if demo {
        "PREPARING ROUTE"
    } else {
        "B TO REQUEST A BOARD"
    };
    format!(
        "HQ  {} HELPERS  {} BOARDS   {} CARRIERS   {} ARRIVED   {}",
        d.stock.helpers(),
        d.stock.boards(),
        serving,
        c.delivered,
        phase
    )
}

pub fn economy_status(l: &settlers2_rs::logistics::Logistics) -> String {
    use settlers2_rs::logistics::Material::*;
    let p = l.production_stats();
    let made = |m| p.produced[m as usize];
    format!(
        "BUILT {}  FOOD {}  MINED {}  IRON {}  TOOLS {}  STORED {}  |  F4 PRIORITIES",
        l.economy().built,
        made(Fish) + made(Bread) + made(Ham),
        p.extracted,
        made(Iron),
        p.tools,
        p.stored[16..=27].iter().sum::<u64>()
    )
}

pub fn timber_status(l: &settlers2_rs::logistics::Logistics, paused: bool) -> String {
    use settlers2_rs::logistics::{Blocker, Material, Stage};
    let e = l.economy();
    let phase = if paused {
        if l.tick() == 0 {
            "ENTER TO START   TAB FOR SPEED"
        } else {
            "PAUSED   SPACE TO RESUME"
        }
    } else if l.workers().any(|w| {
        w.waiting.is_some_and(|s| {
            matches!(
                s,
                settlers2_rs::logistics::Wait::RemovedRoad
                    | settlers2_rs::logistics::Wait::Disconnected
            )
        })
    }) || l.buildings().any(|b| b.blocked == Some(Blocker::NoPath))
    {
        "ROAD DISCONNECTED"
    } else if l
        .buildings()
        .any(|b| matches!(b.blocked, Some(Blocker::NoWorker(_))))
    {
        "NEED WORKER OR TOOL"
    } else if l
        .buildings()
        .any(|b| matches!(b.blocked, Some(Blocker::FullFlag | Blocker::NoDestination)))
    {
        "OUTPUT BLOCKED"
    } else if l.buildings().any(|b| b.stage == Stage::Leveling) {
        "LEVELING SITE"
    } else if l.buildings().any(|b| b.stage == Stage::Construction) {
        "CONSTRUCTION"
    } else if l.buildings().any(|b| b.blocked == Some(Blocker::NoTrees)) {
        "NO TREES IN RANGE"
    } else if e.fresh_stored > 0 {
        "NEW BOARD IN HQ"
    } else if e.fresh_sawn > 0 {
        "BOARD TO HQ"
    } else if l
        .buildings()
        .any(|b| b.started.is_some() && b.kind == settlers2_rs::logistics::BuildingKind::Sawmill)
    {
        "SAWING"
    } else if l
        .buildings()
        .any(|b| b.blocked == Some(Blocker::Missing(Material::Log)))
    {
        "WAITING FOR LOG"
    } else {
        "STAFFING"
    };
    format!(
        "BUILT {}  FELLED {}  SAWN {}  HQ BOARDS {}   {phase}",
        e.built,
        e.felled,
        e.sawn,
        l.depot().stock.boards()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use settlers2_rs::assets::{FlagSprites, Graphics, InterfaceArt, Map};
    use settlers2_rs::logistics::{GoldStart, Stock};
    use settlers2_rs::render::{Aid, Interface};

    fn clicks(
        ui: &mut Interface,
        c: &mut Camera,
        flags: &FlagSprites,
        run: &Replay,
        points: &[(i32, i32)],
    ) -> Option<Command> {
        let mut cmd = None;
        for &p in points {
            assert!(cmd.is_none());
            let down = ui.input(run, c, flags, Some(p), true, false);
            assert!(ui.input(run, c, flags, Some(p), true, false).is_none());
            let up = ui.input(run, c, flags, Some(p), false, false);
            assert!(down.is_none() || up.is_none());
            cmd = down.or(up);
        }
        cmd
    }

    // Model both a successful X11 move and a compositor ignoring the request.
    // The opening press, held frames, motion and release must all be inert.
    fn open_menu(
        ui: &mut Interface,
        camera: &mut Camera,
        flags: &FlagSprites,
        run: &Replay,
        site: (i32, i32),
        accept: bool,
    ) -> Option<(i32, i32)> {
        let before = run.checkpoint();
        assert_eq!(ui.input(run, camera, flags, Some(site), true, false), None);
        let mut target = None;
        ui.reposition_pointer(|p| {
            target = Some(p);
            accept
        });
        let at = if accept { target.unwrap_or(site) } else { site };
        for down in [true, false, false] {
            ui.reposition_pointer(|_| panic!("duplicate move"));
            assert_eq!(ui.input(run, camera, flags, Some(at), down, false), None);
        }
        assert!(run.checkpoint() == before);
        target
    }

    #[test]
    #[ignore = "requires German Gold game files"]
    fn flag_menu_moves_once_and_needs_its_own_click() {
        let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
        let mut m = Map::load(&root.join("DATA/MAPS/MISS200.WLD")).unwrap();
        let gfx = Graphics::load(&root, m.set).unwrap();
        let flags = FlagSprites::load(&root, m.set).unwrap();
        let mut ui = Interface::new(InterfaceArt::load(&root, &gfx).unwrap());
        let mut run = Replay::with_hq(
            &mut m.world,
            gfx.rules(),
            m.start.unwrap(),
            GoldStart::load(&root, Stock::Normal).unwrap(),
            1234,
        )
        .unwrap();
        let w = run.world();
        let mut c = Camera::at(w, Node { x: 33, y: 39 });
        let mut controls = Controls::default();
        for (site, focus, node, accept) in [
            ((456, 440), (597, 474), Node { x: 32, y: 41 }, true),
            ((624, 440), (693, 478), Node { x: 35, y: 41 }, false),
        ] {
            let button = (site.0 + 141, site.1 + 34);
            let select_flag = |ui: &mut Interface, c: &mut Camera, run: &Replay| {
                // A buildable site starts on the size tab. A flag-only site
                // targets the placement button directly.
                if focus != button {
                    assert_eq!(
                        clicks(ui, c, &flags, run, &[(site.0 + 105, site.1 - 6)]),
                        None
                    );
                    ui.reposition_pointer(|_| panic!("tab change moved cursor"));
                }
            };
            assert_eq!(
                open_menu(&mut ui, &mut c, &flags, &run, site, true),
                Some(focus)
            );
            assert_eq!(ui.selection(), Some(node));
            select_flag(&mut ui, &mut c, &run);
            // Releasing off the button cancels. Returning later does nothing.
            for (p, down) in [(button, true), (site, true), (site, false), (button, false)] {
                assert_eq!(ui.input(&run, &mut c, &flags, Some(p), down, false), None);
            }
            assert!(ui.dismiss());
            let mut restored = None;
            ui.reposition_pointer(|p| {
                restored = Some(p);
                true
            });
            assert_eq!(restored, Some(site));
            ui.reposition_pointer(|_| panic!("duplicate restore"));
            assert_eq!(
                open_menu(&mut ui, &mut c, &flags, &run, site, accept),
                Some(focus)
            );
            select_flag(&mut ui, &mut c, &run);
            assert_eq!(
                ui.input(&run, &mut c, &flags, Some(button), true, false),
                None
            );
            if !accept {
                // A manual press may leave and re-enter before release.
                for p in [site, button] {
                    assert_eq!(ui.input(&run, &mut c, &flags, Some(p), true, false), None);
                }
            }
            let cmd = ui
                .input(&run, &mut c, &flags, Some(button), false, false)
                .unwrap();
            assert_eq!(
                cmd,
                Command::Build {
                    player: 0,
                    edit: Edit::Place(node)
                }
            );
            controls.mouse(cmd, &run);
            assert!(run.network().flag_at(node).is_none());
            assert_eq!(
                ui.input(&run, &mut c, &flags, Some(button), false, false),
                None
            );
            controls.tick(&mut run, w, &mut c);
            assert!(run.network().flag_at(node).is_some());
            // The same node now opens an existing flag's actions.
            assert_eq!(
                open_menu(&mut ui, &mut c, &flags, &run, site, true),
                Some((site.0 + 73, site.1 + 34))
            );
            assert!(ui.dismiss());
        }
        assert_eq!(run.network().counts(), (3, 0));
        assert_eq!(run.simulation().ticks(), 2);
    }

    #[test]
    #[ignore = "requires German Gold game files"]
    fn pointer_and_keyboard_build_identical_timber_economies() {
        use Key::*;
        let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
        let load = || Map::load(&root.join("DATA/MAPS/MISS200.WLD")).unwrap();
        let (mut a, mut b) = (load(), load());
        let gfx = Graphics::load(&root, a.set).unwrap();
        let flags = FlagSprites::load(&root, a.set).unwrap();
        let mut ui = Interface::new(InterfaceArt::load(&root, &gfx).unwrap());
        let start = GoldStart::load(&root, Stock::Normal).unwrap();
        let mut mouse = Replay::with_hq(
            &mut a.world,
            gfx.rules(),
            a.start.unwrap(),
            start.clone(),
            1234,
        )
        .unwrap();
        let mut keys =
            Replay::with_hq(&mut b.world, gfx.rules(), b.start.unwrap(), start, 1234).unwrap();
        let w = mouse.world();
        let wk = keys.world();
        let home = Camera::at(w, Node { x: 33, y: 39 });
        let overview = home
            .with_resolution(settlers2_rs::render::Resolution::ALL[3])
            .with_zoom(settlers2_rs::render::Zoom::ALL[1]);
        let (mut cm, mut ck) = (home, overview);
        let (mut pointer, mut keyboard) = (Controls::default(), Controls::default());
        let hut = Node { x: 32, y: 40 };
        let mill = Node { x: 35, y: 40 };
        assert_eq!(Aid::at(mouse.network(), hut), Some(Aid::Small));
        assert!(clicks(&mut ui, &mut cm, &flags, &mouse, &[(100, 100)]).is_none());
        assert_eq!(ui.selection(), None);
        let sequence: &[(Key, &[(i32, i32)])] = &[
            (R, &[(512, 384), (653, 418)]),
            (Key3, &[(484, 412)]),
            (Key3, &[(456, 440)]),
            (F, &[(456, 440), (525, 430)]),
            (Key5, &[]),
            (C, &[(428, 412), (497, 490)]),
            (R, &[(456, 440), (529, 474)]),
            (Key1, &[(512, 440)]),
            (Key1, &[(568, 440)]),
            (Key1, &[(624, 440)]),
            (F, &[(624, 440), (693, 430)]),
            (Key5, &[]),
            (M, &[(596, 412), (701, 450), (665, 490)]),
        ];
        for &(key, points) in sequence {
            let before = mouse.checkpoint();
            if !points.is_empty() {
                let cmd = clicks(&mut ui, &mut cm, &flags, &mouse, points)
                    .unwrap_or_else(|| panic!("missing {key:?}"));
                pointer.mouse(cmd, &mouse);
            }
            assert!(before == mouse.checkpoint());
            keyboard.input(key);
            pointer.tick(&mut mouse, w, &mut cm);
            keyboard.tick(&mut keys, wk, &mut ck);
            assert_eq!(home, cm);
            assert_eq!(overview.zoom(), ck.zoom());
            assert_eq!(overview.resolution(), ck.resolution());
            assert!(mouse.checkpoint() == keys.checkpoint(), "after {key:?}");
        }
        assert_eq!(mouse.network().counts(), (3, 2));
        for n in [hut, mill] {
            assert!(mouse.logistics().unwrap().building_at(n).is_some());
            assert_eq!(Aid::at(mouse.network(), n), None);
        }
        for _ in 0..3600 {
            mouse.step();
            keys.step();
        }
        assert!(mouse.checkpoint() == keys.checkpoint());
    }

    #[test]
    #[ignore = "requires German Gold game files"]
    fn fast_pointer_steps_keep_the_clicked_destination() {
        let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
        let mut m = Map::load(&root.join("DATA/MAPS/MISS200.WLD")).unwrap();
        let gfx = Graphics::load(&root, m.set).unwrap();
        let flags = FlagSprites::load(&root, m.set).unwrap();
        let mut ui = Interface::new(InterfaceArt::load(&root, &gfx).unwrap());
        let mut run = Replay::with_hq(
            &mut m.world,
            gfx.rules(),
            m.start.unwrap(),
            GoldStart::load(&root, Stock::Normal).unwrap(),
            1234,
        )
        .unwrap();
        let w = run.world();
        let mut c = Camera::at(w, Node { x: 33, y: 39 });
        let mut controls = Controls::default();
        let cmd = clicks(&mut ui, &mut c, &flags, &run, &[(512, 384), (653, 418)]).unwrap();
        controls.mouse(cmd, &run);
        controls.tick(&mut run, w, &mut c);
        let first = Node { x: 33, y: 40 };
        let second = Node { x: 32, y: 41 };

        // Two separate press/release pairs before the next 125 ms tick.
        for _ in 0..2 {
            let cmd = clicks(&mut ui, &mut c, &flags, &run, &[(484, 412)]).unwrap();
            controls.mouse(cmd, &run);
        }
        for _ in 0..2 {
            controls.tick(&mut run, w, &mut c);
            assert_eq!(run.network().draft().unwrap().tip(), first);
        }

        // A one-step draft has only a cancel action.
        assert_eq!(
            open_menu(&mut ui, &mut c, &flags, &run, (484, 412), true),
            Some((553, 402))
        );
        assert!(ui.dismiss());

        // The same direction from the new tip must still work immediately.
        let cmd = clicks(&mut ui, &mut c, &flags, &run, &[(456, 440)]).unwrap();
        controls.mouse(cmd, &run);
        controls.tick(&mut run, w, &mut c);
        assert_eq!(run.network().draft().unwrap().tip(), second);

        // A double-click on the back marker must undo just one segment.
        // Leave the stale second click queued, then issue a fresh click.
        for _ in 0..2 {
            let cmd = clicks(&mut ui, &mut c, &flags, &run, &[(484, 412)]).unwrap();
            controls.mouse(cmd, &run);
        }
        controls.tick(&mut run, w, &mut c);
        assert_eq!(run.network().draft().unwrap().tip(), first);
        let cmd = clicks(&mut ui, &mut c, &flags, &run, &[(456, 440)]).unwrap();
        controls.mouse(cmd, &run);
        controls.tick(&mut run, w, &mut c);
        assert_eq!(run.network().draft().unwrap().tip(), second);
        let target = open_menu(&mut ui, &mut c, &flags, &run, (456, 440), true);
        assert_eq!(target, Some((525, 430)));
        let cmd = clicks(&mut ui, &mut c, &flags, &run, &[target.unwrap()]).unwrap();
        assert_eq!(
            cmd,
            Command::Build {
                player: 0,
                edit: Edit::Finish
            }
        );
        controls.mouse(cmd, &run);
        controls.tick(&mut run, w, &mut c);
        assert!(run.network().flag_at(second).is_some());
        assert_eq!(run.network().counts(), (2, 1));
    }

    #[test]
    #[ignore = "requires German Gold game files"]
    fn distant_flag_and_waypoint_clicks_survive_replay_and_native_saves() {
        use settlers2_rs::sim::replay::save::{Save, Scenario};
        let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
        let name = "DATA/MAPS/MISS200.WLD";
        let gfx = Graphics::load(&root, 0).unwrap();
        let flags = FlagSprites::load(&root, 0).unwrap();
        for campaign in [false, true] {
            let mut m = Map::load(&root.join(name)).unwrap();
            let stock = GoldStart::load(&root, Stock::Normal).unwrap();
            let mut ui = Interface::new(InterfaceArt::load(&root, &gfx).unwrap());
            let mut run = if campaign {
                let mission = settlers2_rs::assets::Mission::load(&root, 1).unwrap();
                Replay::mission(&mut m.world, gfx.rules(), mission, stock, 1234).unwrap()
            } else {
                Replay::with_hq(&mut m.world, gfx.rules(), m.start.unwrap(), stock, 1234).unwrap()
            };
            let w = run.world();
            let gate = run.logistics().unwrap().depot().flag;
            let home = Camera::at(w, run.network().flag(gate).unwrap().position);
            let mut camera = home;
            let mut controls = Controls::default();
            let snapshot = |run: &Replay<'_>| {
                Save::capture(run, name, Scenario::Settlement)
                    .unwrap()
                    .encode()
                    .unwrap()
            };
            // Gold places the map HQ before the Roman script. Both fresh
            // sessions must start this route at the same entrance.
            assert_eq!(
                run.network().flag(gate).unwrap().position,
                Node { x: 33, y: 39 }
            );
            let at = Node { x: 29, y: 40 };
            let site = home.screen(w, run.network(), at);
            let begin = [(512, 384), (653, 418)];
            for points in [&[site, (site.0 + 141, site.1 + 34)], &begin] {
                let cmd = clicks(&mut ui, &mut camera, &flags, &run, points).unwrap();
                controls.mouse(cmd, &run);
                controls.tick(&mut run, w, &mut camera);
            }
            let goal = run.network().flag_at(at).unwrap();
            let before = run.checkpoint();
            let cmd = Command::RoadTo { player: 0, at };
            // Same-tick destination, origin, repeat, destination. Only the
            // cancellation should reach the replay in this branch.
            let mut rapid = Save::decode(&snapshot(&run)).unwrap().resume(&run).unwrap();
            let cancel = Command::Build {
                player: 0,
                edit: Edit::Cancel,
            };
            for input in [cmd.clone(), cancel.clone(), cancel.clone(), cmd.clone()] {
                controls.mouse(input, &rapid);
            }
            assert_eq!(
                controls.tick(&mut rapid, w, &mut camera).as_deref(),
                Some("Draft cancelled")
            );
            assert!(!controls.has_inputs());
            assert!(rapid.network().draft().is_none());
            assert_eq!(rapid.network().counts(), (2, 0));
            assert_eq!(rapid.network().revision(), run.network().revision());

            // The cloth itself projects over a different terrain node.
            let cloth = (site.0 + 5, site.1 - 24);
            assert_ne!(camera.pick(w, run.network(), cloth), at);
            for p in [cloth, site] {
                assert_eq!(
                    clicks(&mut ui, &mut camera, &flags, &run, &[p]),
                    Some(cmd.clone())
                );
                controls.mouse(cmd.clone(), &run);
            }
            assert!(run.checkpoint() == before);
            // Persist the same future order and open draft, then compare the
            // player queue against a headless continuation after each tick.
            let mut pending = Save::decode(&snapshot(&run)).unwrap().resume(&run).unwrap();
            pending
                .schedule(
                    Stamp {
                        tick: 3,
                        sequence: 0,
                    },
                    cmd,
                )
                .unwrap();
            let legacy_version: u16 = if campaign { 2 } else { 1 };
            let moving = run.logistics().unwrap().wildlife().next().is_some();
            let ordinary_version = if moving { 6 } else { legacy_version };
            let future_version: u16 = if moving { 6 } else { 3 };
            let mut future = snapshot(&pending);
            assert_eq!(&future[8..10], &future_version.to_le_bytes());
            let mut loaded = Save::decode(&future).unwrap().resume(&run).unwrap();
            future[8..10].copy_from_slice(&legacy_version.to_le_bytes());
            assert!(Save::decode(&future).is_err());
            for _ in 0..2 {
                controls.tick(&mut run, w, &mut camera);
                assert_eq!(pending.step(), loaded.step());
                assert!(run.checkpoint() == loaded.checkpoint());
            }
            assert!(!controls.has_inputs());
            assert_eq!(camera, home);
            assert!(run.network().draft().is_none());
            assert_eq!(run.network().counts(), (2, 1));
            let road = run
                .network()
                .flag(goal)
                .unwrap()
                .exits
                .into_iter()
                .flatten()
                .next()
                .unwrap();
            let steps = &run.network().road(road).unwrap().steps;
            println!("MISS200 destination {at:?} via {steps:?}");
            let mut expected = [Direction::West; 5];
            expected[0] = Direction::SouthWest;
            assert_eq!(*steps, expected);
            assert_eq!(&snapshot(&run)[8..10], &ordinary_version.to_le_bytes());
            assert_eq!(run.logistics().unwrap().unstaffed(), 1);
            let mut loaded = Save::decode(&snapshot(&run)).unwrap().resume(&run).unwrap();
            for _ in 0..500 {
                assert_eq!(run.step(), loaded.step());
            }
            assert!(run.checkpoint() == loaded.checkpoint());
            assert_eq!(run.logistics().unwrap().counts().recruited, 1);

            // Acknowledge the first chapter's diary before continuing.
            if campaign {
                controls.mouse(
                    Command::Campaign(settlers2_rs::logistics::campaign::Order::Continue),
                    &run,
                );
                controls.tick(&mut run, w, &mut camera);
            }
            // A second road may be drawn freely to a waypoint, then cancelled.
            let start = clicks(&mut ui, &mut camera, &flags, &run, &begin).unwrap();
            controls.mouse(start, &run);
            controls.tick(&mut run, w, &mut camera);
            let p = (652, 307);
            let waypoint = camera.pick(w, run.network(), p);
            for _ in 0..2 {
                let cmd = clicks(&mut ui, &mut camera, &flags, &run, &[p]).unwrap();
                assert_eq!(
                    cmd,
                    Command::RoadTo {
                        player: 0,
                        at: waypoint
                    }
                );
                controls.mouse(cmd, &run);
            }
            controls.tick(&mut run, w, &mut camera);
            let draft = run.network().draft().unwrap();
            println!("MISS200 waypoint {waypoint:?} via {:?}", draft.steps);
            assert_eq!(draft.tip(), waypoint);
            assert_eq!(draft.steps.len(), 4);
            // Cancel via the gate itself, including its overhanging cloth.
            // A second waypoint click is still queued but unstamped.
            let revision = run.network().revision();
            let draft_origin = draft.nodes[0];
            let segment = run.network().road(road).unwrap().clone();
            let at = (517, 360);
            assert_eq!(
                clicks(&mut ui, &mut camera, &flags, &run, &[at]),
                Some(cancel.clone())
            );
            assert_eq!(ui.selection(), None);
            controls.mouse(cancel.clone(), &run);
            let mut pending = Save::decode(&snapshot(&run)).unwrap().resume(&run).unwrap();
            pending
                .schedule(
                    Stamp {
                        tick: run.simulation().ticks() + 1,
                        sequence: 0,
                    },
                    cancel,
                )
                .unwrap();
            let future = snapshot(&pending);
            // The 500-tick journey crossed two short chart boundaries.
            // Retain those samples alongside the pending cancellation.
            assert!(!run.logistics().unwrap().history().is_empty());
            assert_eq!(&future[8..10], &8u16.to_le_bytes());
            let mut loaded = Save::decode(&future).unwrap().resume(&run).unwrap();
            assert_eq!(
                controls.tick(&mut run, w, &mut camera).as_deref(),
                Some("Draft cancelled")
            );
            assert_eq!(pending.step(), loaded.step());
            assert!(run.checkpoint() == loaded.checkpoint());
            assert!(!controls.has_inputs());
            assert!(run.network().draft().is_none());
            assert_eq!(run.network().revision(), revision);
            assert_eq!(run.network().road(road), Some(&segment));
            assert_eq!(run.network().flag_at(draft_origin), Some(gate));
            assert_eq!(run.network().counts(), (2, 1));
        }
    }

    #[test]
    #[ignore = "requires German Gold game files"]
    fn restored_orders_precede_land_and_water_drafts_at_all_rates() {
        use settlers2_rs::sim::replay::save::{Save, Scenario};
        use settlers2_rs::sim::Pacer;
        let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
        let name = "DATA/MAPS/MISS200.WLD";
        let mut m = Map::load(&root.join(name)).unwrap();
        let gfx = Graphics::load(&root, m.set).unwrap();
        let flags = FlagSprites::load(&root, m.set).unwrap();
        let mut ui = Interface::new(InterfaceArt::load(&root, &gfx).unwrap());
        let mut base = Replay::with_hq(
            &mut m.world,
            gfx.rules(),
            m.start.unwrap(),
            GoldStart::load(&root, Stock::Normal).unwrap(),
            1234,
        )
        .unwrap();
        let w = base.world();
        let coast = (0..w.height())
            .flat_map(|y| (0..w.width()).map(move |x| Node { x, y }))
            .find(|&n| {
                if w.owner(n) != Some(0) || !base.network().queries().terrain(n).any_swim() {
                    return false;
                }
                base.schedule(
                    Stamp {
                        tick: base.simulation().ticks() + 1,
                        sequence: 0,
                    },
                    Command::Build {
                        player: 0,
                        edit: Edit::Place(n),
                    },
                )
                .unwrap();
                matches!(
                    base.step()[0].outcome,
                    Outcome::Build(Ok(Change::Placed(_)))
                )
            })
            .expect("coastal flag");
        base.schedule(
            Stamp {
                tick: base.simulation().ticks() + 1,
                sequence: 0,
            },
            Command::DrawForTest,
        )
        .unwrap();
        let snapshot = |run: &Replay<'_>| {
            Save::capture(run, name, Scenario::Settlement)
                .unwrap()
                .encode()
                .unwrap()
        };
        let first = snapshot(&base);
        for (key, kind) in [(Key::R, Kind::Land), (Key::F6, Kind::Water)] {
            let mut reference = None;
            let mut rate = crate::Speed::Normal;
            for _ in 0..5 {
                let mut run = Save::decode(&first).unwrap().resume(&base).unwrap();
                let mut camera = Camera::at(w, coast);
                let mut controls = Controls::default();
                controls.input(key);
                let mut clock = Pacer::default();
                for i in 0..3 {
                    let elapsed = settlers2_rs::sim::TICK / rate.factor();
                    clock.accrue(elapsed * rate.factor());
                    crate::pump(&mut clock, || {
                        controls.tick(&mut run, w, &mut camera);
                    });
                    match i {
                        0 => assert!(controls.has_inputs() && run.network().draft().is_none()),
                        1 => {
                            assert_eq!(run.network().draft().unwrap().kind, kind);
                            run = Save::decode(&snapshot(&run))
                                .unwrap()
                                .resume(&base)
                                .unwrap();
                            ui.after_load();
                            let cmd =
                                clicks(&mut ui, &mut camera, &flags, &run, &[(512, 384)]).unwrap();
                            assert_eq!(
                                cmd,
                                Command::Build {
                                    player: 0,
                                    edit: Edit::Cancel
                                }
                            );
                            controls.mouse(cmd, &run);
                        }
                        _ => assert!(run.network().draft().is_none()),
                    }
                }
                let bytes = snapshot(&run);
                assert_eq!(&bytes, reference.get_or_insert_with(|| bytes.clone()));
                rate.toggle(false);
            }
        }
    }

    #[test]
    #[ignore = "requires German Gold game files"]
    fn origin_press_clears_empty_and_manual_drafts_even_while_paused() {
        use settlers2_rs::assets::Workers;
        use settlers2_rs::render::Renderer;
        use settlers2_rs::sim::replay::save::{Save, Scenario};

        let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
        let name = "DATA/MAPS/MISS200.WLD";
        let gfx = Graphics::load(&root, 0).unwrap();
        let flags = FlagSprites::load(&root, 0).unwrap();
        let workers = Workers::load(&root, &gfx, &flags).unwrap();
        let mut m = Map::load(&root.join(name)).unwrap();
        let stock = GoldStart::load(&root, Stock::Normal).unwrap();
        let mut run =
            Replay::with_hq(&mut m.world, gfx.rules(), m.start.unwrap(), stock, 1234).unwrap();
        let mut idle = Save::capture(&run, name, Scenario::Settlement)
            .unwrap()
            .resume(&run)
            .unwrap();
        let w = run.world();
        let mut camera = Camera::at(w, Node { x: 33, y: 39 });
        let mut renderer = Renderer::new(w, &gfx);
        let mut controls = Controls::default();
        let mut ui = Interface::new(InterfaceArt::load(&root, &gfx).unwrap());
        ui.set_rate(8);
        let origin = (512, 384);
        for steps in 0..=2 {
            // A real intervening terrain press ends the last double-click burst.
            if steps > 0 {
                assert!(clicks(&mut ui, &mut camera, &flags, &run, &[(484, 356)]).is_none());
                ui.dismiss();
            }
            let begin = clicks(&mut ui, &mut camera, &flags, &run, &[origin, (653, 418)]).unwrap();
            controls.mouse(begin, &run);
            controls.tick(&mut run, w, &mut camera);
            idle.step();
            // The HQ behind the gate is an invalid step, never a cancel.
            assert!(clicks(&mut ui, &mut camera, &flags, &run, &[(484, 356)]).is_none());
            assert!(run.network().draft().unwrap().steps.is_empty());
            for p in [(484, 412), (456, 440)].into_iter().take(steps) {
                let cmd = clicks(&mut ui, &mut camera, &flags, &run, &[p]).unwrap();
                controls.mouse(cmd, &run);
                controls.tick(&mut run, w, &mut camera);
                idle.step();
            }
            assert_eq!(run.network().draft().unwrap().steps.len(), steps);
            let mut paused = false;
            assert!(crate::play_key(Key::P, true, &mut paused, &mut controls));
            let frozen = run.checkpoint();
            let cmd = clicks(&mut ui, &mut camera, &flags, &run, &[origin]).unwrap();
            assert_eq!(
                cmd,
                Command::Build {
                    player: 0,
                    edit: Edit::Cancel
                }
            );
            controls.mouse(cmd, &run);
            ui.set_cancel_pending(controls.cancel_pending());
            assert!(clicks(&mut ui, &mut camera, &flags, &run, &[origin, origin]).is_none());
            assert_eq!(ui.selection(), None);
            ui.reposition_pointer(|_| panic!("unexpected cursor move"));
            // The paused frame must already equal a normal selection frame
            // at the same tick, camera, mouse position and palette phase.
            let frame = renderer
                .draw_play(camera, 3, &run, &flags, &workers, &ui)
                .to_vec();
            assert!(frame == renderer.draw_play(camera, 3, &idle, &flags, &workers, &ui));
            assert!(paused && run.checkpoint() == frozen);
            assert!(crate::play_key(Key::P, true, &mut paused, &mut controls));
            assert_eq!(
                controls.tick(&mut run, w, &mut camera).as_deref(),
                Some("Draft cancelled")
            );
            idle.step();
            ui.set_cancel_pending(controls.cancel_pending());
            assert!(!paused && !controls.has_inputs());
            assert!(run.network().draft().is_none());
            assert!(run.checkpoint() == idle.checkpoint());
        }
    }

    #[test]
    #[ignore = "requires German Gold game files"]
    fn paused_cancellation_runs_once_on_resume() {
        let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
        let mut m = Map::load(&root.join("DATA/MAPS/MISS200.WLD")).unwrap();
        let rules = settlers2_rs::world::WorldRules::load(&root).unwrap();
        let mut run = Replay::with_hq(
            &mut m.world,
            &rules,
            m.start.unwrap(),
            GoldStart::load(&root, Stock::Normal).unwrap(),
            1234,
        )
        .unwrap();
        let w = run.world();
        let home = Camera::at(w, Node { x: 33, y: 39 });
        let mut c = home;
        let mut controls = Controls::default();
        controls.input(Key::R);
        controls.tick(&mut run, w, &mut c);
        assert!(run.network().draft().is_some());
        let before = run.checkpoint();
        let mut paused = false;
        for key in [Key::P, Key::Escape, Key::Escape, Key::X] {
            assert!(crate::play_key(key, true, &mut paused, &mut controls));
            assert!(paused);
        }
        controls.mouse(
            Command::Build {
                player: 0,
                edit: Edit::Cancel,
            },
            &run,
        );
        assert!(run.checkpoint() == before);
        assert!(controls.cancel_pending());
        assert!(crate::play_key(Key::P, true, &mut paused, &mut controls));
        assert!(!paused);
        assert_eq!(
            controls.tick(&mut run, w, &mut c).as_deref(),
            Some("Draft cancelled")
        );
        assert!(run.network().draft().is_none());
        assert!(!controls.cancel_pending());
        assert_eq!(run.simulation().ticks(), 2);
        assert!(controls.tick(&mut run, w, &mut c).is_none());
        assert_eq!(run.network().counts(), (1, 0));
    }

    #[test]
    #[ignore = "requires German Gold game files"]
    fn invalid_step_cancel_and_gold_removal_buttons() {
        let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
        let mut m = Map::load(&root.join("DATA/MAPS/MISS200.WLD")).unwrap();
        let gfx = Graphics::load(&root, m.set).unwrap();
        let flags = FlagSprites::load(&root, m.set).unwrap();
        let mut ui = Interface::new(InterfaceArt::load(&root, &gfx).unwrap());
        let mut run = Replay::with_hq(
            &mut m.world,
            gfx.rules(),
            m.start.unwrap(),
            GoldStart::load(&root, Stock::Normal).unwrap(),
            1234,
        )
        .unwrap();
        let w = run.world();
        let mut c = Camera::at(w, Node { x: 33, y: 39 });
        let mut controls = Controls::default();
        let mut issue = |run: &mut Replay, points: &[(i32, i32)], expected: Option<Edit>| {
            let command = clicks(&mut ui, &mut c, &flags, run, points);
            assert_eq!(
                command,
                expected.map(|edit| Command::Build { player: 0, edit })
            );
            if let Some(cmd) = command {
                controls.mouse(cmd, run);
                controls.tick(run, w, &mut c);
            }
        };
        let begin = Edit::Begin(run.logistics().unwrap().depot().flag, Kind::Land);
        issue(&mut run, &[(512, 384), (653, 418)], Some(begin));
        issue(&mut run, &[(484, 356)], None);
        assert!(run.network().draft().unwrap().steps.is_empty());
        // The non-origin tip still opens the Gold cancellation button.
        issue(
            &mut run,
            &[(484, 412)],
            Some(Edit::Step(Direction::SouthWest)),
        );
        issue(&mut run, &[(484, 412), (553, 402)], Some(Edit::Cancel));
        assert!(run.network().draft().is_none());
        issue(&mut run, &[(512, 384), (653, 418)], Some(begin));
        issue(
            &mut run,
            &[(484, 412)],
            Some(Edit::Step(Direction::SouthWest)),
        );
        issue(
            &mut run,
            &[(456, 440)],
            Some(Edit::Step(Direction::SouthWest)),
        );
        issue(&mut run, &[(456, 440), (525, 430)], Some(Edit::Finish));
        let f = run.network().flag_at(Node { x: 32, y: 41 }).unwrap();
        let middle = Node { x: 33, y: 40 };
        let r = run.network().road_at(middle).unwrap();
        issue(&mut run, &[(484, 412), (553, 406)], None);
        assert_eq!(run.network().counts(), (2, 1));
        issue(&mut run, &[(625, 446)], Some(Edit::RemoveRoad(r)));
        assert_eq!(run.network().counts(), (2, 0));
        issue(&mut run, &[(456, 440), (525, 434)], None);
        assert!(run.network().flag(f).is_some());
        issue(&mut run, &[(574, 474)], Some(Edit::RemoveFlag(f)));
        assert_eq!(run.network().counts(), (1, 0));
        assert!(Aid::at(run.network(), Node { x: 32, y: 41 }).is_some());
    }
}
