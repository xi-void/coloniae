//! Keyboard adapter for the explicit player-zero construction fixture.
//! Resolve consecutive keys against successive ticks, even on a fast keyboard.
use minifb::{Key, KeyRepeat, Window};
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
const ACTIONS: [Key; 8] = [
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
    pub fn input(&mut self, window: &Window) {
        self.pending.extend(
            window
                .get_keys_pressed(KeyRepeat::No)
                .into_iter()
                .filter(|key| DIRECTIONS.contains(key) || ACTIONS.contains(key)),
        );
    }

    fn command(
        &mut self,
        key: Key,
        sim: &Replay<'_>,
        world: &World,
        camera: &mut Camera,
    ) -> Action {
        let n = camera.center_node(world);
        let net = sim.network();
        let flag = net.flag_at(n);
        let edit = match key {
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
                    *camera = Camera::at(world, node);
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
            let net = sim.network();
            let mut center = |id| *camera = Camera::at(world, net.flag(id).unwrap().position);
            status = Some(match applied.outcome {
                Outcome::Build(Ok(Change::Placed(id))) => {
                    center(id);
                    "Flag placed  |  R land or V water".into()
                }
                Outcome::Build(Ok(Change::Built { to, .. })) => {
                    center(to);
                    "Road built".into()
                }
                Outcome::Build(Ok(Change::Preview(n))) => {
                    *camera = Camera::at(world, n);
                    let d = net.draft().unwrap();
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
