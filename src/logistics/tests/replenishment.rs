//! Opt-in observation of private Roman IV save #31. No fixture or trace
//! files are written. Sample at tick boundaries, outside the measured step.
use super::*;
use crate::{
    assets::Map,
    sim::replay::save::{Save, Scenario},
};
use std::{env, path::PathBuf};
use Material::{Coal, Ore};

const METALS: [Material; 2] = [Ore, Coal];
const PORT: Node = Node { x: 8, y: 36 };
const PLANT: Node = Node { x: 24, y: 22 };

fn thread_ns() -> u64 {
    use rustix::time::{clock_gettime, ClockId};
    let now = clock_gettime(ClockId::ThreadCPUTime);
    now.tv_sec as u64 * 1_000_000_000 + now.tv_nsec as u64
}

#[derive(Default, Debug)]
struct Input {
    stock: u64,
    inbound: u64,
    peak: u8,
    missing: u64,
    empty_with_supply: u64,
    demand: u64,
    supply: u64,
    held: u64,
    other_target: u64,
    gate_busy: u64,
    queued: u64,
    full: u64,
    orders: usize,
    sent: usize,
    delivered: usize,
    latency: u64,
    transport: u64,
    wait: u64,
    gate_delay: u64,
    cancelled: usize,
    per_source: BTreeMap<FlagId, usize>,
}

struct Tracking {
    created: u64,
    left: Option<u64>,
    item: usize,
    state: (Location, Option<WorkerId>),
}

#[test]
#[ignore = "requires German Gold and a private copy of Roman IV #31"]
fn roman_iv_input_trace() {
    let Some(file) = env::var_os("S2_INPUT_SAVE") else {
        return;
    };
    let root = PathBuf::from(env::var_os("S2_DATA").unwrap());
    let bytes = std::fs::read(file).unwrap();
    let save = Save::decode(&bytes).unwrap();
    assert_eq!(save.map(), "DATA/MAPS/MISS203.WLD");
    assert_eq!(&bytes[14..18], &0xab58276du32.to_le_bytes());
    let mut map = Map::load(&root.join(save.map())).unwrap();
    let rules = WorldRules::load(&root).unwrap();
    let mut base = Replay::mission(
        &mut map.world,
        &rules,
        save.mission_base(&root).unwrap().unwrap(),
        GoldStart::load(&root, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    base.initialize_reserve();
    let mut run = save.resume(&base).unwrap();
    let mut twin = Save::decode(&bytes).unwrap().resume(&base).unwrap();
    let start = run.simulation().ticks();
    assert_eq!(start, 69972);
    let ticks = env::var("S2_INPUT_TICKS").map_or(10_000, |n| n.parse::<u64>().unwrap());
    let verbose = env::var_os("S2_INPUT_TRACE").is_some();
    let l = run.logistics().unwrap();
    let f = l.building_at(PLANT).unwrap().flag;
    let sources = [l.depot_at(PORT).unwrap().flag, l.depot.flag];
    let baseline = l.counts();
    let iron = l.production_stats().produced[Material::Iron as usize];
    let mut items = [Input::default(), Input::default()];
    let produced = l.production_stats().produced.iter().sum::<u64>();
    // Age open places FIFO, clipping demand already open at the save boundary.
    let mut pending = METALS.map(|m| {
        let b = l.building(f).unwrap();
        let j = m as usize;
        VecDeque::from(vec![
            start;
            usize::from(
                b.kind.capacity(m) - b.stock[j] - b.inbound[j]
            )
        ])
    });
    let mut full_flags = 0;
    let mut peak_inbound = 0;
    let existing: BTreeSet<_> = l.wares.keys().copied().collect();
    let mut tracked = BTreeMap::<WareId, Tracking>::new();
    let mut active = l.building(f).unwrap().started.is_some();
    let (mut working, mut cycles, mut productivity, mut peak_queue, mut total_queue, mut cpu) =
        (0u64, 0, 0u64, 0, 0usize, 0u64);
    let mut starts = Vec::new();
    for b in l.buildings().filter(|b| b.kind == BuildingKind::Smelter) {
        eprintln!(
            "plant {:?} {:?} stock/inbound={:?} prod={} blocker={:?}",
            b.flag,
            b.position,
            METALS.map(|m| (b.stock[m as usize], b.inbound[m as usize])),
            b.productivity,
            b.blocked
        );
        for d in l.depots() {
            eprintln!(
                "source {:?} {:?} free={:?} cost={:?}",
                d.flag,
                d.position,
                METALS.map(|m| l.stock_left(d, m)),
                run.network()
                    .freight(d.flag, b.flag, l.load())
                    .map(|r| r.cost)
            );
        }
    }
    for step in 1..=ticks {
        for r in [&mut run, &mut twin] {
            if r.campaign().unwrap().diary().is_some() {
                r.schedule(
                    Stamp {
                        tick: start + step,
                        sequence: u32::MAX,
                    },
                    Command::Campaign(campaign::Order::Continue),
                )
                .unwrap();
            }
        }
        let begin = thread_ns();
        let outcomes = run.step();
        cpu += thread_ns() - begin;
        assert_eq!(outcomes, twin.step());
        let tick = start + step;
        let l = run.logistics().unwrap();
        let b = l.building(f).unwrap();
        let trace = verbose && step <= 10_000;
        let pulse = run.simulation().frame().is_multiple_of(16);
        let busy = b.started.is_some();
        if active && !busy {
            cycles += 1;
        }
        if !active && busy {
            starts.push(tick);
        }
        active = busy;
        working += u64::from(active);
        productivity += u64::from(b.productivity);
        full_flags += l
            .slots
            .values()
            .filter(|slots| slots.iter().all(Option::is_some))
            .count();
        peak_inbound = peak_inbound.max(b.inbound.iter().sum::<u8>());
        peak_queue = peak_queue.max(l.requests.len());
        total_queue += l.requests.len();
        for (i, &m) in METALS.iter().enumerate() {
            let input = &mut items[i];
            let j = m as usize;
            let source = sources[i];
            let d = l.store(source);
            let stock = d.stock.wares[j] as usize;
            let free = l.stock_left(d, m);
            let demand = l.works.consumers[j].contains(&f);
            let miss = b.blocked == Some(Blocker::Missing(m));
            input.stock += u64::from(b.stock[j]);
            input.inbound += u64::from(b.inbound[j]);
            input.peak = input.peak.max(b.inbound[j]);
            assert!(b.inbound[j] + b.stock[j] <= b.kind.capacity(m));
            input.missing += u64::from(miss);
            input.empty_with_supply += u64::from(miss && free > 0);
            input.demand += u64::from(demand);
            input.supply += free as u64;
            input.held += (stock - free) as u64;
            input.gate_busy += u64::from(l.exit_busy(source));
            input.full += u64::from(l.full(source));
            let mut queue = 0;
            let mut other = 0;
            for id in &l.requests {
                let w = &l.wares[id];
                if w.source == source {
                    queue += 1;
                    other += u64::from(w.material == m && w.target != f);
                }
            }
            input.queued += queue;
            input.other_target += other;
            if trace && pulse {
                let best = l.supply(run.network(), f, m);
                let cost = best
                    .and_then(|s| run.network().freight(s, f, l.load()))
                    .map(|r| r.cost);
                eprintln!("pulse {tick} phase={} {m:?} stock={} due={} demand={demand} free={free} held={} other={other} queue={queue} gate={:?} full={} supplier={best:?} cost={cost:?} blocked={:?} start={:?}",run.simulation().frame(),b.stock[j],b.inbound[j],stock-free,d.gate,l.full(source),b.blocked,b.started);
            }
        }
        for (&id, w) in &l.wares {
            if w.target != f
                || !w.to_building
                || !l.controls_store(w.source)
                || !METALS.contains(&w.material)
            {
                continue;
            }
            let state = (w.location, w.claimed_by);
            let track = tracked.entry(id).or_insert_with(|| {
                let item = usize::from(w.material == Coal);
                if !existing.contains(&id) {
                    items[item].orders += 1;
                    items[item].wait += tick - pending[item].pop_front().unwrap_or(tick);
                    *items[item].per_source.entry(w.source).or_default() += 1;
                }
                if trace {
                    eprintln!(
                        "order {tick} {id:?} {:?} {:?} {state:?}",
                        w.material, w.source
                    );
                }
                Tracking {
                    created: tick,
                    left: None,
                    item,
                    state,
                }
            });
            if state != track.state {
                if trace {
                    eprintln!("move {tick} {id:?} {state:?}");
                }
                track.state = state;
            }
            if track.left.is_none() && w.location != Location::Reserved {
                track.left = Some(tick);
                if !existing.contains(&id) {
                    items[track.item].sent += 1;
                    items[track.item].gate_delay += tick - track.created;
                }
            }
        }
        for (&m, places) in METALS.iter().zip(&mut pending) {
            let j = m as usize;
            let open = usize::from(b.kind.capacity(m) - b.stock[j] - b.inbound[j]);
            // Other coverage, e.g. a direct producer, also retires a place.
            while places.len() > open {
                places.pop_front();
            }
            places.resize(open, tick);
        }
        tracked.retain(|id, t| {
            if l.wares.get(id).is_some_and(|w| w.target == f) {
                return true;
            }
            if !existing.contains(id) && (l.wares.contains_key(id) || t.left.is_none()) {
                items[t.item].cancelled += 1;
            } else if !existing.contains(id) {
                let input = &mut items[t.item];
                if let Some(sent) = t.left {
                    input.delivered += 1;
                    input.latency += tick - t.created;
                    input.transport += tick - sent;
                    if trace {
                        eprintln!(
                            "arrival {tick} {id:?} latency={} road={}",
                            tick - t.created,
                            tick - sent
                        );
                    }
                }
            }
            false
        });
        if step == 1 || step % 5000 == 0 || step == ticks {
            assert!(run.checkpoint() == twin.checkpoint());
            let bytes = Save::capture(&run, "DATA/MAPS/MISS203.WLD", Scenario::Settlement)
                .unwrap()
                .encode()
                .unwrap();
            twin = Save::decode(&bytes).unwrap().resume(&base).unwrap();
            assert!(run.checkpoint() == twin.checkpoint());
        }
        if step == 10_000 || step == ticks {
            let counts = l.counts();
            eprintln!(
                "network full_flag_ticks={full_flags} peak_inbound={peak_inbound} produced={}",
                l.production_stats().produced.iter().sum::<u64>() - produced
            );
            eprintln!("summary steps={step} cycles={cycles} active={working} productivity_sum={productivity} iron={} dispatch={} delivered={} blocked={} queue_sum={total_queue} peak_queue={peak_queue} cpu_ns_per_step={} starts={starts:?}",l.production_stats().produced[Material::Iron as usize]-iron,counts.dispatched-baseline.dispatched,counts.delivered-baseline.delivered,counts.blocked-baseline.blocked,cpu/step);
            for (m, stats) in METALS.iter().zip(&items) {
                eprintln!("{m:?} {stats:?}");
            }
        }
    }
}
