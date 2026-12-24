//! Keyboard adapter for the explicit player-zero construction fixture.
//! Resolve consecutive keys against successive ticks, even on a fast keyboard.
use minifb::Key;
use settlers2_rs::render::Camera;
use settlers2_rs::roads::{Change, Edit, FlagId, Kind, Mode};
use settlers2_rs::sim::replay::{Command, Outcome, Replay, Stamp};
use settlers2_rs::world::{Direction, World};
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
    Key::V,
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

#[derive(Default)]
pub struct Controls {
    pending: VecDeque<Key>,
    origin: Option<FlagId>,
}

impl Controls {
    pub fn input(&mut self, key: Key) {
        if DIRECTIONS.contains(&key) || ACTIONS.contains(&key) {
            self.pending.push_back(key);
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
            Key::R | Key::V => {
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
                    *camera = Camera::at_site(world, net, node);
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
        if let Some(key) = self.pending.pop_front() {
            match self.command(key, sim, world, camera) {
                Action::Schedule(command) => {
                    let stamp = Stamp {
                        tick: sim.simulation().ticks() + 1,
                        sequence: 0,
                    };
                    sim.schedule(stamp, command).expect("one input per tick");
                }
                Action::Message(message) => status = Some(message),
            }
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
            let mut center =
                |id| *camera = Camera::at_site(world, net, net.flag(id).unwrap().position);
            status = Some(match applied.outcome {
                Outcome::Found(Ok(id)) => {
                    center(id);
                    "Site established, connect its flag".into()
                }
                Outcome::Found(Err(e)) => format!("Cannot build  |  {e:?}"),
                Outcome::Dispatch(Ok(_)) => "Board requested".into(),
                Outcome::Dispatch(Err(e)) => format!("Cannot dispatch  |  {e:?}"),
                Outcome::Build(Ok(Change::Placed(id))) => {
                    center(id);
                    "Flag placed  |  R land or V water".into()
                }
                Outcome::Build(Ok(Change::Built { to, .. })) => {
                    center(to);
                    "Road built".into()
                }
                Outcome::Build(Ok(Change::Preview(n))) => {
                    *camera = Camera::at_site(world, net, n);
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
                            .map(|id| {
                                let n = net.flag(id).unwrap().position;
                                format!("  |  next {},{}", n.x, n.y)
                            })
                            .unwrap_or_default();
                        format!("{mode:?} cost {}{next}", hop.cost)
                    } else {
                        format!("{mode:?}  |  no route within limit")
                    }
                }
                _ => unreachable!("construction commands only"),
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

pub fn timber_status(l: &settlers2_rs::logistics::Logistics, paused: bool, fast: bool) -> String {
    use settlers2_rs::logistics::{Blocker, Material, Stage};
    let e = l.economy();
    let speed = if fast { "16X" } else { "1X" };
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
        "{speed}  BUILT {}  FELLED {}  SAWN {}  HQ BOARDS {}   {phase}",
        e.built,
        e.felled,
        e.sawn,
        l.depot().stock.boards()
    )
}
