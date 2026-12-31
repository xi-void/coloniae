#!/usr/bin/env python3
"""Pair ai_tournament results by starting game and seat, including inactive seats."""
import argparse
import csv
import sys
from collections import Counter, defaultdict
from pathlib import Path

from ai_offense import collect, read, seat

RANKS = 'private pfc sergeant officer general'.split()
SAMPLES = (25000, 50000, 75000, 100000, 150000, 200000, 250000, 300000)
FIELDS = """crc32 first_attack first_general attacks sent failed_attacks repeated
captured retained linked repaired repaired_3600 repair_ticks hq_razed pending
waves wave_sent wave_won wave_failed wave_pending wave_held
fallen recruits promotions new_generals academy_generals general missing_generals
land posts stationed available held vacancies defeated ready meals boards
deliveries disconnected active_mines gold coins quiet_ticks cuts_on_loss removed_on_loss
build_ns attack_calls attack_ns attack_peak_ns""".split()


def measure(folder, end):
    starts, hashes, rows = collect(folder, end)
    opening = {}
    for r in read(folder, 'summary'):
        key = seat(r)
        t = int(r['tick'])
        if t == 0:
            opening[key] = int(r['general'])
        if t in SAMPLES:
            rows[key][f'strength_{t}'] = int(r['strength'])
        if t == end:
            row = rows[key]
            for field in ('crc32', 'first_attack', 'first_general'):
                row[field] = r[field]
            row.update({k: int(r[k]) for k in ('posts', 'ready', 'general', 'new_generals',
                                               'promotions', 'gold')})
            # The difference includes any noncombat removals too.
            row['missing_generals'] = opening[key] + row['new_generals'] - row['general']
    for r in read(folder, 'military'):
        if int(r['tick']) == end:
            rows[seat(r)]['coins'] = int(r['coins'])

    # Each observation belongs to one seat. Combine the streams in tick
    # order to distinguish a recapture from demolition of an unrelated post.
    events = defaultdict(list)
    for r in read(folder, 'decisions'):
        t, e = int(r['tick']), r['event']
        if t > end:
            continue
        key = seat(r)
        value = int(r['value'])
        if e == 'sortie_fallen':
            rows[key]['lost_' + RANKS[value]] += 1
        elif e in ('ready_column', 'short_generals'):
            rows[key][e] += 1
        elif e == 'academy_pass' and value & 8:
            rows[key]['academy_generals'] += 1
        elif e in ('follow_up', 'capture', 'no_capture', 'hq_destroyed', 'removed',
                   'road_cut', 'reconnected', 'cut_removed'):
            events[key[:2]].append((t, e, (r['x'], r['y']), key, value))

    for game in events.values():
        held, failed, waves, cuts = {}, set(), set(), set()
        for tick, event, at, player, value in sorted(game, key=lambda x: x[0]):
            battle = player, at
            row = rows[player]
            if event == 'road_cut':
                cuts.add(battle)
            elif event in ('reconnected', 'cut_removed'):
                cuts.discard(battle)
                # Count the initial access loss once per capture. A later
                # enemy cut can take a previously repaired post offline again.
                if event == 'reconnected' and at in held:
                    owner, _, start = held[at]
                    if owner == player and start == tick - value:
                        row['repaired'] += 1
                        row['repaired_3600'] += value <= 3600
                        row['repair_ticks'] += value
            elif event == 'removed':
                if at in held and held[at][0] == player:
                    del held[at]
            elif event == 'follow_up':
                if battle in waves:
                    raise ValueError(f'Duplicate follow-up at {battle}')
                waves.add(battle)
                row['waves'] += 1
                row['wave_sent'] += value
                row['sent'] += value
            elif event == 'no_capture':
                row['repeated'] += battle in failed
                failed.add(battle)
                row['wave_failed'] += battle in waves
                waves.discard(battle)
            elif event in ('capture', 'hq_destroyed'):
                failed.discard(battle)
                if event == 'capture':
                    held[at] = player, battle in waves, tick
                row['wave_won'] += battle in waves
                waves.discard(battle)
        for at, (player, wave, _) in held.items():
            rows[player]['retained'] += 1
            rows[player]['linked'] += (player, at) not in cuts
            rows[player]['wave_held'] += wave
        for player, _ in waves:
            rows[player]['wave_pending'] += 1
    for key, row in rows.items():
        if row['waves'] != row['wave_won'] + row['wave_failed'] + row['wave_pending']:
            raise ValueError(f'Unresolved follow-up at {key}')
        if row['retained'] > row['captured'] or row['wave_held'] > row['retained']:
            raise ValueError(f'Invalid retained posts at {key}')
        if row['repaired'] > row['captured'] or row['academy_generals'] > row['new_generals']:
            raise ValueError(f'Inconsistent access or training records at {key}')
    return starts, hashes, rows


def add_trace(log, end, rows, hashes):
    """Read an instrumented pre-M016.8b replay after checking endpoint identity."""
    replay = log.with_suffix('')
    traced = {seat(r): r['crc32'] for r in read(replay, 'summary') if int(r['tick']) == end}
    if not traced or any(hashes.get(k) != h for k, h in traced.items()):
        raise ValueError('Rank trace diverged from baseline')
    losses = Counter()
    seen = set()
    with log.open() as stream:
        for line in stream:
            if line.startswith('fall '):
                _, tick, side, _, _, _, loser, rank = line.split()
                if int(tick) <= end and side == loser:
                    losses[side, RANKS[int(rank)]] += 1
            elif f' ticks=0..{end} ' in line:
                game = tuple(line.split()[0].split(','))
                if game in seen:
                    raise ValueError(f'Duplicate trace for {game}')
                seen.add(game)
                for (side, rank), count in losses.items():
                    rows[(*game, side)]['lost_' + rank] = count
                losses.clear()
    if losses or seen != {k[:2] for k in traced}:
        raise ValueError('Incomplete trace')
    return traced


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('tick', type=int)
    parser.add_argument('baseline', type=Path)
    parser.add_argument('candidate', type=Path)
    parser.add_argument('--baseline-trace', type=Path, help='Pre-doctrine fall log beside its CSV folder')
    args = parser.parse_args()
    base, hashes, before = measure(args.baseline, args.tick)
    start, _, after = measure(args.candidate, args.tick)
    if base != start:
        raise ValueError('Unmatched initial checkpoints or seat configurations')
    out = csv.writer(sys.stdout, lineterminator='\n')
    fields = FIELDS + [f'strength_{t}' for t in SAMPLES if t <= args.tick]
    traced = add_trace(args.baseline_trace, args.tick, before, hashes) if args.baseline_trace else {}
    readiness = ['ready_column', 'short_generals']
    losses = ['lost_' + r for r in RANKS]
    out.writerow(['case', 'seed', 'seat', 'tick', 'ai', 'stage', *fields, *readiness, *losses])
    for key in sorted(base):
        for stage, row in (('8a', before[key]), ('8b', after[key])):
            if stage == '8b' and any(row[f] for f in losses[:-1]):
                raise ValueError(f'Lower-rank offensive casualty at {key}')
            if any(f not in row for f in fields if f.startswith('strength_')):
                raise ValueError(f'Missing sample for {key}')
            ranks = stage == '8b' or key in traced or not row['attacks']
            out.writerow([*key, args.tick, base[key][0], stage, *(row[f] for f in fields),
                          *(row[f] if stage == '8b' else '' for f in readiness),
                          *(row[f] if ranks else '' for f in losses)])


if __name__ == '__main__':
    main()
