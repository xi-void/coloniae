//! Check an external book and every HQ placement without starting a desktop,
//! running commands, or touching the player's progress.
use coloniae::{
    assets::{native::Book, Map},
    logistics::{GoldStart, Stock},
    sim::replay::Replay,
    world::WorldRules,
};
use std::{env, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let gold = PathBuf::from(env::var_os("S2_DATA").ok_or("set S2_DATA to the Gold installation")?);
    let path = PathBuf::from(env::args_os().nth(1).ok_or("supply a campaign directory")?);
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or("expected a campaign folder name")?;
    let book = Book::open(path.parent().unwrap(), name)?;
    let rules = WorldRules::load(&gold)?;
    let stock = GoldStart::load(&gold, Stock::Normal)?;
    for row in book.choices(|_| false) {
        let id = row.key.mission;
        if !row.implemented {
            println!("{name}/{id}  placeholder");
            continue;
        }
        let mission = book.load(&gold, &id)?;
        let mut map = Map::load(&path.join(mission.path()))?;
        let players = mission.players();
        Replay::mission(&mut map.world, &rules, mission, stock.clone(), 1234)
            .map_err(|why| format!("{name}/{id}: {why}"))?;
        println!(
            "{name}/{id}  {} x {}  {players} players",
            map.world.width(),
            map.world.height()
        );
    }
    Ok(())
}
