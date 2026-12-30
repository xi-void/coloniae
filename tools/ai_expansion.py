#!/usr/bin/env python3
"""Compare ai_tournament runs starting at tick zero at a common sample tick."""
import argparse
import csv
import sys
from collections import Counter, defaultdict
from pathlib import Path

KINDS = 'Sawmill Woodcutter Forester Quarry Barracks Guardhouse Watchtower Fortress'.split()
TOTALS = (
    'ready output meals active_mines recruits land stationed civilian_plots '
    'boards_short stone_short tools_short disconnected defeated deliveries'
).split()
PEAKS = ('peak_visits', 'peak_cpu_ns')
PHASES = {'site': 'builder_here', 'input': 'worker_here'}


def read(folder, name):
    with (folder / (name + '.csv')).open(newline='') as f:
        yield from csv.DictReader(f)


def events(folder, end, rows, seats, stocked):
    active = {}
    sent = {}
    mills = Counter()
    for r in read(folder, 'decisions'):
        seat = r['case'], r['seed'], r['player']
        t = int(r['tick'])
        if seat not in seats or t > end:
            continue
        stats = rows[seat[:2]]
        event = r['event']
        at = seat, r['x'], r['y']
        if event.startswith('found_'):
            active[at] = {'start': t, 'phase': 'site'}
            # Observable growth milestone, independent of the planner's
            # private funding estimate. Include unfinished later orders.
            kind = event.removeprefix('found_')
            if mills[seat] >= 2 and kind in KINDS[4:]:
                stats['later_' + kind] += 1
            start = (t - 1) // 25000 * 25000
            if kind in KINDS[4:] and (seat, start) in stocked and (seat, start + 25000) in stocked:
                stats['stocked_' + kind] += 1
        elif event == 'removed':
            active.pop(at, None)
        elif event.startswith('ready_'):
            if event == 'ready_Sawmill':
                mills[seat] += 1
            stats['completed'] += 1
            stats['build_ticks'] += int(r['value'])
            if t > end - 25000:
                stats['last_25k'] += 1
            active[at] = {'start': t, 'phase': 'input'}

        # A first dispatch and a first arrival can be different loads.
        # Travel time only uses the same ware ID and destination at both ends.
        phase, _, action = event.partition('_')
        if phase in PHASES and action in ('sent', 'received'):
            cargo = at, phase, r['value']
            if action == 'sent':
                sent[cargo] = t
            elif cargo in sent:
                stats[phase + '_travel'] += t - sent.pop(cargo)
                stats[phase + '_loads'] += 1

        # Scripted initial sites lack a foundation event. Exclude them
        # from site timing but use their observed completion for inputs.
        if at not in active:
            continue
        site = active[at]
        phase = site['phase']
        if event == PHASES[phase]:
            site.setdefault('worker', t)
        elif event in (phase + '_sent', phase + '_received'):
            site.setdefault(action, t)
        else:
            continue
        if all(k in site for k in ('sent', 'received', 'worker')):
            stats[phase + '_pairs'] += 1
            for k in ('sent', 'received', 'worker'):
                stats[phase + '_' + k] += site[k] - site['start']
            stats[phase + '_early'] += site['received'] < site['worker']
            stats[phase + '_concurrent'] += site['sent'] < site['worker']
            del active[at]


def summarize(folder, end):
    rows = defaultdict(Counter)
    starts = set()
    seats = set()
    for r in read(folder, 'summary'):
        if r['ai'] != '1':
            continue
        key = r['case'], r['seed']
        seat = (*key, r['player'])
        stats = rows[key]
        tick = int(r['tick'])
        if tick == 0:
            starts.add(seat)
            stats['start_land'] += int(r['land'])
        if tick != end:
            continue
        if seat in seats:
            raise ValueError(f'Duplicate sample for {seat} in {folder}')
        seats.add(seat)
        stats['seats'] += 1
        for col in TOTALS:
            stats[col] += int(r[col])
        stats['quiet'] += int(r['quiet_ticks']) >= 4800 and r['defeated'] == '0'
    if not seats or seats != starts:
        raise ValueError(f'Need AI rows at both tick 0 and {end} for every seat in {folder}')

    # A sampled proxy for a well-supplied district. Require a completed
    # mill and the congested fortress + farm budget at both ends of a
    # 25k interval. This cannot identify free stock at the decision tick.
    supplies = defaultdict(Counter)
    for name in ('resources', 'buildings', 'performance'):
        for r in read(folder, name):
            key = r['case'], r['seed']
            seat = (*key, r['player'])
            tick = int(r['tick'])
            if seat not in seats or tick > end:
                continue
            if name == 'resources' and r['material'] in ('Board', 'Stone'):
                supplies[seat, tick][r['material']] = int(r['depot_stock'])
            elif name == 'buildings' and r['kind'] == 'Sawmill':
                supplies[seat, tick]['mill'] = int(r['ready'])
            if tick != end:
                continue
            stats = rows[key]
            if name == 'resources' and r['material'] in ('Board', 'Stone'):
                for col in ('produced', 'used', 'depot_stock'):
                    stats[r['material'] + '_' + col] += int(r[col])
                if r['depot_stock'] == '0':
                    stats[r['material'] + '_empty'] += 1
            elif name == 'buildings' and r['kind'] in KINDS:
                stats[r['kind']] += int(r['ready'])
            elif name == 'performance' and r['category'] == 'build':
                stats['calls'] += int(r['calls'])
                stats['cpu_ns'] += int(r['cpu_ns'])
                stats['peak_visits'] = max(stats['peak_visits'], int(r['peak_planner_visits']))
                stats['peak_cpu_ns'] = max(stats['peak_cpu_ns'], int(r['max_ns']))
    stocked = {key for key, s in supplies.items()
               if s['mill'] and s['Board'] >= 14 and s['Stone'] >= 10}
    events(folder, end, rows, seats, stocked)
    return rows, seats


def ratio(a, b):
    return round(a / b, 2) if b else ''


def output(s):
    row = {k: s[k] for k in [
        'seats', 'Board_produced', 'Board_used', 'Stone_produced', 'Stone_used',
        *KINDS, 'completed', 'last_25k', *TOTALS, 'Board_depot_stock', 'Stone_depot_stock',
        'Board_empty', 'Stone_empty', 'quiet', 'calls', 'peak_visits',
    ]}
    for prefix in ('later_', 'stocked_'):
        for kind in KINDS[4:]:
            row[prefix + kind] = s[prefix + kind]
    row['gain_per_soldier'] = ratio(s['land'] - s['start_land'], s['stationed'])
    row['mean_cpu_us'] = ratio(s['cpu_ns'], 1000 * s['calls'])
    row['peak_cpu_us'] = ratio(s['peak_cpu_ns'], 1000)
    row['mean_build'] = ratio(s['build_ticks'], s['completed'])
    for phase in PHASES:
        prefix = phase + '_'
        for k in ('pairs', 'concurrent', 'early', 'loads'):
            row[prefix + k] = s[prefix + k]
        for k in ('sent', 'received', 'worker'):
            row[prefix + k] = ratio(s[prefix + k], s[prefix + 'pairs'])
        row[prefix + 'travel'] = ratio(s[prefix + 'travel'], s[prefix + 'loads'])
    return row


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('tick', type=int)
    parser.add_argument('folders', type=Path, nargs='+')
    args = parser.parse_args()
    writer = csv.writer(sys.stdout, lineterminator='\n')
    writer.writerow(['stage', 'tick', 'case', 'seed', *output(Counter())])
    reference = None
    for folder in args.folders:
        cases, roster = summarize(folder, args.tick)
        if reference is not None and roster != reference:
            parser.error(f'Cases, seeds or seats differ in {folder}')
        reference = roster
        for (case, seed), counts in cases.items():
            writer.writerow([folder.name, args.tick, case, seed, *output(counts).values()])
        totals = sum(cases.values(), Counter())
        for metric in PEAKS:
            totals[metric] = max(s[metric] for s in cases.values())
        writer.writerow([folder.name, args.tick, 'ALL', '', *output(totals).values()])
