//! A playable network on a supplied Gold map. Only player commands are
//! scheduled. All transport, staffing, construction and work happen in play.
use super::{BuildingKind::*, Direction::*, Edit, Material, Node, Priority};
use crate::sim::replay::{Command, Replay, Stamp};

pub const ECONOMY_MAP: &str = "DATA/MAPS3/AKARTE07.WLD";

pub fn schedule_economy(run: &mut Replay<'_>) -> Result<(), &'static str> {
    if run.simulation().ticks() != 0
        || run
            .logistics()
            .is_none_or(|l| l.depot().position != (Node { x: 12, y: 51 }))
    {
        return Err("select a fresh AKARTE07 settlement");
    }
    let mut commands = Vec::new();
    for (x, y, dir, steps, kind) in [
        (13, 52, East, 3, Some(Mill)),
        (16, 52, East, 3, Some(Farm)),
        (13, 52, SouthWest, 3, Some(Well)),
        (11, 55, East, 3, Some(Bakery)),
        (11, 55, SouthWest, 2, Some(Smelter)),
        (10, 57, West, 2, Some(IronMine)),
        (13, 52, West, 3, Some(Metalworks)),
        (10, 52, SouthWest, 3, None),
        (8, 55, West, 2, Some(CoalMine)),
        (16, 52, NorthEast, 3, Some(PigFarm)),
        (17, 49, West, 3, Some(Slaughterhouse)),
        (14, 49, West, 4, Some(Farm)),
        (14, 55, East, 2, Some(Sawmill)),
    ] {
        let mut at = Node { x, y };
        commands.push(Command::BeginLand { player: 0, at });
        for _ in 0..steps {
            at = run.world().neighbour(at, dir);
            commands.push(Command::Build {
                player: 0,
                edit: Edit::Step(dir),
            });
        }
        commands.push(Command::Build {
            player: 0,
            edit: Edit::Finish,
        });
        if let Some(kind) = kind {
            commands.push(Command::Found {
                player: 0,
                at: run.world().neighbour(at, NorthWest),
                kind,
            });
        }
    }
    // Two clicks on the grain + button for pigs. Equal weights let
    // both branches compete for the limited local harvest by distance
    // and current stock. A fresh --play game keeps every Gold default.
    for _ in 0..2 {
        commands.push(Command::Adjust {
            player: 0,
            which: Priority::Input(PigFarm, Material::Grain),
            up: true,
        });
    }
    for (i, c) in commands.into_iter().enumerate() {
        run.schedule(
            Stamp {
                tick: 1,
                sequence: 100 + i as u32,
            },
            c,
        )
        .map_err(|_| "economy scenario needs a fresh replay")?;
    }
    Ok(())
}
