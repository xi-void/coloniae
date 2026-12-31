#!/usr/bin/env python3
"""Compare the M016.8b and siege tournament observers, including peaceful seats."""
import argparse
import csv
import sys
from collections import defaultdict
from pathlib import Path

from ai_sustain import measure, read, seat

FIELDS = """crc32 first_site first_shot sites completed guns ammunition shots accurate
siege_kills allied_kills destroyed_posts holds coordinated after_hit attacks
failed_attacks repeated captured retained linked retaken bombarded by_former_owner
other_lost waves fallen lost_general
recruits new_generals general defeated land posts meals boards deliveries
disconnected stone_produced stone_used stone_stored stone_short_samples
build_ns attack_calls attack_ns attack_peak_ns""".split()


def siege(folder, end, traced):
    starts, _, rows = measure(folder, end)
    for r in read(folder, 'summary'):
        tick = int(r['tick'])
        row = rows[seat(r)]
        if 0 < tick <= end:
            row['stone_short_samples'] += int(r['stone_short']) > 0
        if tick == end:
            row['siege_kills'] = int(r['siege_kills'])
    for r in read(folder, 'buildings'):
        if int(r['tick']) == end and r['kind'] == 'Catapult':
            rows[seat(r)]['guns'] = int(r['ready'])
    for r in read(folder, 'resources'):
        if int(r['tick']) == end and r['material'] == 'Stone':
            rows[seat(r)].update(stone_produced=int(r['produced']), stone_used=int(r['used']),
                                 stone_stored=int(r['depot_stock']))

    # Order across seats to avoid crediting a hit after a post has been
    # removed, rebuilt or taken by a third party at the same coordinate.
    games = defaultdict(list)
    for r in read(folder, 'decisions'):
        e, t = r['event'], int(r['tick'])
        if t <= end and e in ('recruited', 'ready_Guardhouse', 'ready_Barracks',
                              'ready_Watchtower', 'ready_Fortress', 'follow_up',
                              'found_Catapult', 'ready_Catapult', 'input_received',
                              'shot', 'siege_kill', 'siege_destroyed', 'siege_assault',
                              'attack', 'no_capture', 'capture', 'removed'):
            key = seat(r)
            games[key[:2]].append((t, e, (r['x'], r['y']), key, int(r['value'])))
    for events in games.values():
        guns, holds, hits, held = set(), set(), {}, {}
        owners = {}
        # A destruction and the owner's removal may be in opposite
        # seat streams. Attribute the cause before generic cleanup.
        for tick, event, at, player, value in sorted(events, key=lambda x: (x[0], x[1] == 'removed')):
            row = rows[player]
            target = player, at
            if event == 'recruited' or (event.startswith('ready_') and event != 'ready_Catapult'):
                # Recruitment identifies an opening HQ without a construction event.
                owners[at] = player
            elif event in ('attack', 'follow_up'):
                if at not in owners:
                    raise ValueError(f'No owner trace for order at {player}, {tick}, {at}')
                if owners[at] == player or int(starts[player][2]) & (1 << int(owners[at][2])):
                    raise ValueError(f'Protected target at {player}, {tick}, {at}')
                if event == 'attack':
                    holds.discard(target)
            elif event == 'found_Catapult':
                row['sites'] += 1
                row.setdefault('first_site', tick)
            elif event == 'ready_Catapult':
                guns.add(target)
                row['completed'] += 1
            elif event == 'input_received' and target in guns:
                row['ammunition'] += 1
            elif event == 'shot':
                row.setdefault('first_shot', tick)
                row['shots'] += 1
                row['accurate'] += value
            elif event == 'siege_kill':
                row['observed'] += 1
                row['allied_kills'] += bool(int(starts[player][2]) & (1 << value))
                hits.setdefault(at, {})[player] = (tick, value)
            elif event == 'siege_destroyed':
                row['destroyed_posts'] += 1
                hits.pop(at, None)
                if at in held:
                    victim, former = held.pop(at)
                    if int(victim[2]) != value:
                        raise ValueError(f'Wrong siege victim at {victim}, {tick}, {at}')
                    rows[victim]['bombarded'] += 1
                    rows[victim]['by_former_owner'] += int(player[2]) == former
            elif event == 'siege_assault':
                holds.add(target)
                row['holds'] += 1
            elif event == 'no_capture':
                holds.discard(target)
            elif event == 'removed':
                guns.discard(target)
                hits.pop(at, None)
                if owners.get(at) == player:
                    del owners[at]
                if at in held and held[at][0] == player:
                    del held[at]
                    row['other_lost'] += 1
            elif event == 'capture':
                owners[at] = player
                if at in held:
                    rows[held[at][0]]['retaken'] += 1
                held[at] = player, value
                row['coordinated'] += target in holds
                holds.discard(target)
                last = hits.pop(at, {}).get(player)
                if last and last[1] == value and 0 < tick - last[0] <= 3600:
                    row['after_hit'] += 1
    for key, row in rows.items():
        if row['captured'] != sum(row[k] for k in ('retained', 'retaken', 'bombarded', 'other_lost')):
            raise ValueError(f'Unmatched territorial losses at {key}')
        if traced and row['siege_kills'] != row['observed']:
            raise ValueError(f'Unmatched siege casualties at {key}')
        if row['accurate'] > row['shots'] or row['shots'] > row['ammunition']:
            raise ValueError(f'Unfunded shot at {key}')
        if row['sent'] and any(row['lost_' + r] for r in ('private', 'pfc', 'sergeant', 'officer')):
            raise ValueError(f'Lower rank attacking at {key}')
        for field in ('first_site', 'first_shot'):
            row.setdefault(field, '')
        if not traced and (row['guns'] or row['completed']):
            for field in ('shots', 'accurate', 'allied_kills', 'destroyed_posts'):
                row[field] = ''
    return starts, rows


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('tick', type=int)
    parser.add_argument('baseline', type=Path)
    parser.add_argument('candidate', type=Path)
    args = parser.parse_args()
    base, before = siege(args.baseline, args.tick, False)
    start, after = siege(args.candidate, args.tick, True)
    if base != start:
        raise ValueError('Different starting seats, alliances or saves')
    out = csv.writer(sys.stdout, lineterminator='\n')
    out.writerow(['case', 'seed', 'seat', 'tick', 'ai', 'stage', *FIELDS])
    for key in sorted(base):
        for stage, row in (('8b', before[key]), ('8c', after[key])):
            out.writerow([*key, args.tick, base[key][0], stage, *(row[f] for f in FIELDS)])


if __name__ == '__main__':
    main()
