#!/usr/bin/env python3
"""Pair the two M016.8 siege tournaments, including passive controls."""
import argparse
import csv
import sys
from collections import defaultdict
from pathlib import Path

from ai_siege import FIELDS, read, seat, siege

EXTRA = """sent pending hq_razed retargeted neutralized foundations
isolated repaired repaired_3600 repair_ticks last_opening last_shot quiet_tail
bombarded_ages held_ages early linked_on_loss land_delta cuts_on_loss removed_on_loss
stationed available vacancies quiet_ticks active_mines""".split()


def measure(folder, end):
    starts, rows = siege(folder, end, True)
    games = defaultdict(list)
    ages, survivors = defaultdict(list), defaultdict(list)
    for r in read(folder, 'summary'):
        if int(r['tick']) == 0:
            row = rows[seat(r)]
            row['land_delta'] = row['land'] - int(r['land'])
    for r in read(folder, 'decisions'):
        t, e = int(r['tick']), r['event']
        if t <= end and e in ('attack', 'shot', 'capture', 'removed', 'siege_destroyed',
                              'road_cut', 'reconnected', 'cut_removed',
                              'found_Catapult', 'ready_Catapult'):
            key = seat(r)
            games[key[:2]].append((t, e, (r['x'], r['y']), key, r['value']))

    for events in games.values():
        guns, held, opened, cut = {}, {}, set(), set()
        # The losing seat can precede the victor in the stream. Establish
        # causes first. Do not count later abandonment as conquest.
        winners = {}
        for t, e, _, player, owner in events:
            if e == 'capture' and winners.setdefault((t, owner), player) != player:
                raise ValueError(f'Ambiguous territorial change at {player}, {t}')
        for t, e, at, player, v in sorted(events, key=lambda a: (a[0], a[1] in ('removed', 'cut_removed'))):
            key = player, at
            row = rows[player]
            if e == 'attack':
                row['last_opening'] = t
                row['retargeted'] += key in opened
                opened.add(key)
            elif e == 'shot':
                row['last_shot'] = t
            elif e == 'found_Catapult':
                guns[key] = False
            elif e == 'ready_Catapult':
                guns[key] = True
            elif e == 'road_cut':
                cut.add(key)
            elif e in ('reconnected', 'cut_removed'):
                cut.discard(key)
            elif e == 'capture':
                held[at] = player, t
            elif e == 'siege_destroyed' and at in held:
                victim, won = held.pop(at)
                result = rows[victim]
                ages[victim].append(t - won)
                result['early'] += t - won <= 3600
                result['linked_on_loss'] += (victim, at) not in cut
            elif e == 'removed':
                if key in guns:
                    ready = guns.pop(key)
                    winner = winners.get((t, player[2]))
                    if winner:
                        rows[winner]['neutralized' if ready else 'foundations'] += 1
                if at in held and held[at][0] == player:
                    del held[at]
        for player, won in held.values():
            survivors[player].append(end - won)
    for player, row in rows.items():
        if len(ages[player]) != row['bombarded'] or len(survivors[player]) != row['retained']:
            raise ValueError(f'Unmatched occupation at {player}')
        row['bombarded_ages'] = ' '.join(map(str, sorted(ages[player])))
        row['held_ages'] = ' '.join(map(str, sorted(survivors[player])))
        row['isolated'] = row['retained'] - row['linked']
        row['quiet_tail'] = end - max(row['last_opening'], row['last_shot'])
    return starts, rows


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('tick', type=int)
    parser.add_argument('baseline', type=Path)
    parser.add_argument('candidate', type=Path)
    args = parser.parse_args()
    base, before = measure(args.baseline, args.tick)
    start, after = measure(args.candidate, args.tick)
    if base != start:
        raise ValueError('Different starting seats, alliances or saves')
    out = csv.writer(sys.stdout, lineterminator='\n')
    fields = FIELDS + EXTRA
    out.writerow(['case', 'seed', 'seat', 'tick', 'ai', 'stage', *fields])
    for key in sorted(base):
        for stage, row in (('8c', before[key]), ('8d', after[key])):
            out.writerow([*key, args.tick, base[key][0], stage, *(row[f] for f in fields)])


if __name__ == '__main__':
    main()
