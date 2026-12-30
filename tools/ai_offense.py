#!/usr/bin/env python3
"""Compare two complete ai_tournament runs, including their passive seats."""
import argparse
import csv
import sys
from collections import Counter
from itertools import zip_longest
from pathlib import Path

from ai_expansion import read

SUMMARY = ('attacks captured hq_razed failed_attacks pending fallen land stationed '
           'recruits defeated depots disconnected deliveries meals boards active_mines quiet_ticks').split()
MILITARY = 'available held unfilled vacancies'.split()
EVENTS = 'sent multi cuts_on_loss removed_on_loss scouts new_scouts revealed'.split()
ECONOMY = 'bows_used destroyed'.split()
CPU = 'build_ns attack_calls attack_ns attack_peak_ns'.split()
COLUMNS = SUMMARY + MILITARY + EVENTS + ECONOMY + CPU


def seat(row):
    return row['case'], row['seed'], row['player']


def collect(folder, end):
    starts, samples, rows = {}, {}, {}
    for r in read(folder, 'summary'):
        key = seat(r)
        if int(r['tick']) == 0:
            if key in starts:
                raise ValueError(f'Duplicate start for {key}')
            starts[key] = r['ai'], r['cast'], r['allies'], r['crc32']
        if int(r['tick']) == end:
            if key in samples or r['allies'] != starts[key][2]:
                raise ValueError(f'Duplicate sample or treaty change for {key}')
            samples[key] = r['crc32']
            rows[key] = Counter({k: int(r[k]) for k in SUMMARY})
    if not starts or starts.keys() != samples.keys():
        raise ValueError(f'Incomplete samples at 0 and {end} in {folder}')
    ledgers = set()
    for name in ('military', 'performance', 'resources'):
        for r in read(folder, name):
            if int(r['tick']) != end:
                continue
            key = seat(r)
            entry = (key, name, r.get('category'), r.get('material'))
            if entry in ledgers:
                raise ValueError(f'Duplicate ledger for {entry}')
            ledgers.add(entry)
            row = rows[key]
            if name == 'military':
                row.update({k: int(r[k]) for k in MILITARY})
            elif name == 'performance':
                row[r['category'] + '_ns'] = int(r['cpu_ns'])
                if r['category'] == 'attack':
                    row['attack_calls'] = int(r['calls'])
                    row['attack_peak_ns'] = int(r['max_ns'])
            else:
                row['destroyed'] += int(r['destroyed'])
                if r['material'] == 'Bow':
                    row['bows_used'] = int(r['used'])

    # Events are buffered separately by side. Match the victim and tick
    # after reading all sides, even if the victim appeared first.
    losses, effects, orders = set(), Counter(), Counter()
    for r in read(folder, 'decisions'):
        if int(r['tick']) > end:
            continue
        key = seat(r)
        row = rows[key]
        tick, event, value = r['tick'], r['event'], int(r['value'])
        if event == 'attack':
            orders[key] += 1
            row['sent'] += value
            row['multi'] += value > 1
        elif event in ('capture', 'hq_destroyed'):
            if int(starts[key][2]) & (1 << value):
                raise ValueError(f'Protected target at {key} {tick}')
            losses.add(((*key[:2], str(value)), tick))
        elif event == 'road_cut':
            effects[key, tick, 'cuts_on_loss'] += 1
        elif event == 'removed' and value:
            effects[key, tick, 'removed_on_loss'] += 1
        elif event == 'scout':
            row['scouts'] += 1
            row['new_scouts'] += value
        elif event == 'scout_sight':
            row['revealed'] += value
    for (key, tick, column), count in effects.items():
        if (key, tick) in losses:
            rows[key][column] += count
    for key, row in rows.items():
        if not set(MILITARY + CPU + ECONOMY) <= row.keys():
            raise ValueError(f'Missing ledger for {key}')
        if orders[key] != row['attacks'] or row['new_scouts'] > row['bows_used']:
            raise ValueError(f'Inconsistent departures for {key}')
        if row['attacks'] != sum(row[k] for k in ('captured', 'hq_razed', 'failed_attacks', 'pending')):
            raise ValueError(f'Unresolved attack count for {key}')
    return starts, samples, rows


def verify_continuation(plain, restored):
    """Compare every observer sample, skipping only the cold path cache."""
    for name in ('summary', 'military', 'resources', 'buildings', 'decisions'):
        for i, (a, b) in enumerate(zip_longest(read(plain, name), read(restored, name)), 1):
            if a is None or b is None:
                raise ValueError(f'Unequal {name} row counts at {i}')
            if name == 'summary':
                for field in ('paths', 'misses', 'nodes'):
                    del a[field], b[field]
            if a != b:
                raise ValueError(f'{name} row {i} diverged at {seat(a)}, tick {a["tick"]}')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('tick', type=int)
    parser.add_argument('baseline', type=Path)
    parser.add_argument('candidate', type=Path)
    parser.add_argument('--group', default='matched', help='Label to distinguish repeated seeds and variants')
    parser.add_argument('--continuation', action='store_true',
                        help='Require uninterrupted and reloaded runs to agree at every sample')
    args = parser.parse_args()
    base = collect(args.baseline, args.tick)
    candidate = collect(args.candidate, args.tick)
    if base[0] != candidate[0]:
        raise ValueError('Different initial states or seats')
    labels = ('base', 'revised')
    if args.continuation:
        verify_continuation(args.baseline, args.candidate)
        labels = ('uninterrupted', 'reloaded')
    writer = csv.writer(sys.stdout, lineterminator='\n')
    writer.writerow(['group', 'stage', 'tick', 'case', 'seed', 'player', 'ai', 'crc32', *COLUMNS])
    for label, (starts, samples, rows) in zip(labels, (base, candidate)):
        total = Counter()
        for key, row in sorted(rows.items()):
            ai = int(starts[key][0])
            writer.writerow([args.group, label, args.tick, *key, ai, samples[key], *(row[k] for k in COLUMNS)])
            if ai:
                total.update(row)
        total['attack_peak_ns'] = max(r['attack_peak_ns'] for r in rows.values())
        total['quiet_ticks'] = max((r['quiet_ticks'] for k, r in rows.items() if starts[k][0] == '1'), default=0)
        writer.writerow([args.group, label, args.tick, 'ALL', '', '', '', '', *(total[k] for k in COLUMNS)])


if __name__ == '__main__':
    main()
