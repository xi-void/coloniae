#!/usr/bin/env python3
"""Compare fresh AI grid tournaments. Write one row per seat and sample."""
import argparse
import csv
import sys
from collections import Counter, defaultdict
from pathlib import Path

SAMPLES = (25000, 100000, 300000)
COLUMNS = (
    'crc32 ready sites build_ticks deliveries deliveries_min delivery_ticks '
    'failed_supply full_flags disconnected output boards grain meals iron '
    'swords shields active_mines land helpers flags roads mean_steps staffed_pct donkeys'
).split()


def read(folder, name):
    with (folder / (name + '.csv')).open(newline='') as source:
        yield from csv.DictReader(source)


def seat(row):
    return row['case'], row['seed'], row['player']


def key(row):
    return (*seat(row), int(row['tick']))


def percentage(n, total):
    return round(int(n) * 100 / int(total), 2) if int(total) else ''


def measure(folder, run):
    cpu = {key(r): r for r in read(folder, 'performance') if r['category'] == 'build'}
    roads = {key(r): r for r in read(folder, 'roads')}
    farms = {key(r): r['ready'] for r in read(folder, 'buildings') if r['kind'] == 'Farm'}
    events = defaultdict(list)
    for r in read(folder, 'decisions'):
        if r['event'].startswith(('ready_', 'found_', 'grid_')) or r['event'] in (
            'connected_gate', 'reconnect', 'bypass'
        ):
            events[seat(r)].append((int(r['tick']), r['event'], int(r['value'])))

    for r in read(folder, 'summary'):
        sample = key(r)
        tick = sample[-1]
        if tick not in SAMPLES or r['ai'] != '1':
            continue
        row = {k: r[k] for k in ('case', 'seed', 'tick', 'player')}
        row['run'] = run
        row.update((k, r[k]) for k in COLUMNS)
        row.update(roads[sample])
        row['farms'] = farms.get(sample, 0)
        row['aligned_pct'] = percentage(row['aligned_flags'], row['flags'])
        row['workshop_pct'] = percentage(row['aligned_workshops'], row['workshops'])
        row['four_way_pct'] = percentage(row['four_way'], row['flags'])
        land = int(row['carriers']) + int(row['unassigned'])
        row['axis_pct'] = percentage(row['axis_pairs'], land)
        if sum(int(row[k]) for k in ('one', 'two', 'three', 'four', 'longer')) != land:
            raise ValueError(f'{sample} incomplete land road histogram')
        if run == 'after' and r['case'] in ('flat', 'solo', 'retool', 'custom'):
            if int(row['two']) != land or int(row['axis_pairs']) != land:
                raise ValueError(f'{sample} expected only straight two-step land roads')
            if row['aligned_flags'] != row['flags']:
                raise ValueError(f'{sample} off-grid flag in fresh settlement')
        row['build_cpu_ms'] = round(int(cpu[sample]['cpu_ns']) / 1e6, 2)
        row['step_ticks_s'] = cpu[sample]['ticks_s']

        counts = Counter()
        durations = []
        ovens = []
        last = 0
        gate = None
        for t, name, value in events[seat(r)]:
            if t > tick:
                break
            counts[name] += 1
            if name.startswith('ready_'):
                last = t
                durations.append(value)
                if name == 'ready_Bakery':
                    ovens.append(str(value))
            elif name == 'connected_gate':
                gate = t
            elif name.startswith('found_'):
                if run == 'after' and gate != t:
                    raise ValueError(f'{sample} foundation without a connected gate at {t}')
                gate = None
            elif name == 'grid_leg' and value != 2:
                raise ValueError(f'{sample} long segment at {t}')
        row['completed'] = len(durations)
        row['max_build'] = max(durations, default=0)
        row['last_completion'] = last
        row['bakery_ticks'] = '/'.join(ovens)
        for event in ('grid_leg', 'grid_side', 'grid_corner', 'bypass', 'reconnect'):
            row[event] = counts[event]
        yield sample, row


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('before', type=Path)
    parser.add_argument('after', type=Path)
    args = parser.parse_args()
    before = dict(measure(args.before, 'before'))
    after = dict(measure(args.after, 'after'))
    if not before or before.keys() != after.keys():
        parser.error('expected matching cases, seeds, seats and sample ticks')
    writer = csv.DictWriter(sys.stdout, fieldnames=next(iter(before.values())), lineterminator='\n')
    writer.writeheader()
    for sample in sorted(before):
        writer.writerows((before[sample], after[sample]))


if __name__ == '__main__':
    main()
