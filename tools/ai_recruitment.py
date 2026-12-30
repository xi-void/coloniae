#!/usr/bin/env python3
"""Pair military, construction and CPU samples by scenario, seed and seat."""
import argparse
import csv
import sys
from collections import Counter
from pathlib import Path

from ai_expansion import read

SUMMARY = (
    'defeated recruits promotions new_generals private pfc sergeant officer general '
    'helpers stationed land civilian_plots active_mines meals disconnected'
).split()
DEPOTS = 'Board Stone Grain Coal Ore Iron Gold Sword Shield Beer Coin'.split()
BUILDINGS = 'Barracks Guardhouse Watchtower Fortress Farm Brewery Smelter Armory Mint GoldMine Academy'.split()
CPU = 'build_calls build_ns build_peak_ns attack_calls attack_ns attack_peak_ns'.split()


def seat(row):
    return row['case'], row['seed'], row['player']


def collect(folder, end):
    starts, samples, checksums = {}, {}, {}
    for r in read(folder, 'summary'):
        key = seat(r)
        if int(r['tick']) == 0:
            checksums[key] = r['crc32'], r['ai']
            if r['ai'] == '1':
                starts[key] = int(r['land'])
        if int(r['tick']) == end:
            if key in samples:
                raise ValueError(f'Duplicate sample at {end} for {key} in {folder}')
            samples[key] = r
    if not starts or checksums.keys() != samples.keys():
        raise ValueError(f'Incomplete samples at 0 and {end} in {folder}')
    rows = {k: Counter({c: int(samples[k][c]) for c in SUMMARY}) for k in starts}
    for key, start in starts.items():
        rows[key]['gain'] = rows[key]['land'] - start
    seen = set()
    columns = None
    for name in ('military', 'performance', 'buildings', 'resources'):
        for r in read(folder, name):
            key = seat(r)
            if int(r['tick']) != end or key not in rows:
                continue
            row = rows[key]
            if name == 'military':
                if key in seen:
                    raise ValueError(f'Duplicate military sample for {key}')
                seen.add(key)
                columns = list(r)[4:]
                if columns[0] != 'recruits_10k':
                    raise ValueError(f'Unexpected military columns in {folder}')
                for col, value in r.items():
                    if col not in ('case', 'seed', 'tick', 'player', 'recruits_10k'):
                        row[col] = int(value)
            elif name == 'performance':
                category = r['category']
                for target, source in [('calls', 'calls'), ('ns', 'cpu_ns'), ('peak_ns', 'max_ns')]:
                    row[category + '_' + target] = int(r[source])
            elif name == 'buildings' and r['kind'] in BUILDINGS:
                row[r['kind']] = int(r['ready'])
            elif name == 'resources' and r['material'] in DEPOTS:
                item = r['material']
                if item in DEPOTS[:7]:
                    row[item + '_made'] = int(r['produced'])
                row[item + '_left'] = int(r['depot_stock'])
                row[item + '_used'] = int(r['used'])
    if seen != rows.keys():
        raise ValueError(f'Missing military samples in {folder}')
    required = [*SUMMARY, 'gain', *columns[1:], *CPU, *BUILDINGS]
    required.extend(item + '_made' for item in DEPOTS[:7])
    required.extend(item + suffix for item in DEPOTS for suffix in ('_left', '_used'))
    for key, row in rows.items():
        if set(row) != set(required):
            raise ValueError(f'Unexpected or missing fields for {key} in {folder}')
        if row['pulses'] - row['idle'] > row['recruits'] or any(
                row[item + '_used'] != row['recruits'] for item in ('Sword', 'Shield', 'Beer')):
            raise ValueError(f'Inconsistent kit consumption for {key} in {folder}')
        if row['idle'] != sum(row[c] for c in ('missing_both', 'missing_arms', 'missing_beer',
                                               'missing_helpers', 'setting_or_full')):
            raise ValueError(f'Unclassified recruitment opportunities for {key}')
    return rows, checksums, {k: v['crc32'] for k, v in samples.items()}, required


def emit(writer, stage, tick, rows, digests, columns, write_header):
    # Keep zero-AI scenarios in the evidence with their final state hash.
    if write_header:
        writer.writerow(['stage', 'tick', 'case', 'seed', 'player', 'crc32', 'seats',
                         'recruits_10k', 'gain_per_soldier', *columns])
    totals = Counter()
    for row in rows.values():
        totals.update(row)
    for k in CPU:
        if k.endswith('_peak_ns'):
            totals[k] = max(row[k] for row in rows.values())

    def output(key, crc, n, row):
        rate = round(row['recruits'] * 10000 / (n * tick), 3) if n else ''
        gain = round(row['gain'] / row['stationed'], 2) if row['stationed'] else ''
        writer.writerow([stage, tick, *key, crc, n, rate, gain, *(row[c] for c in columns)])

    for key, crc in sorted(digests.items()):
        if key in rows:
            output(key, crc, 1, rows[key])
        elif not any(k[:2] == key[:2] for k in rows):
            output((*key[:2], ''), crc, 0, Counter())
    output(('ALL', '', ''), '', len(rows), totals)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('tick', type=int)
    parser.add_argument('folders', type=Path, nargs='+')
    args = parser.parse_args()
    writer = csv.writer(sys.stdout, lineterminator='\n')
    reference = None
    for folder in args.folders:
        data, initial, final, columns = collect(folder, args.tick)
        if reference is not None and initial != reference:
            parser.error(f'Different starts, seeds or seats in {folder}')
        emit(writer, folder.name, args.tick, data, final, columns, reference is None)
        reference = initial
