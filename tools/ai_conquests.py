#!/usr/bin/env python3
"""Reconstruct bombardment losses in the open-map Free Play tournament.

Read only the observer. Never pass these histories or future events to a player.
Use S2_AI_SIEGE_TRACE=1 for launch, column, land and garrison details.
"""
import argparse
import csv
import sys
from collections import Counter, defaultdict
from dataclasses import dataclass, field
from pathlib import Path
from statistics import median

# Dimensions of the four standard extended competitive cases.
SIZES = dict(teams=(112, 128), ffa=(112, 128), duel=(144, 112), islands=(224, 192))
RADII = dict(Guardhouse=10, Barracks=9, Watchtower=11, Fortress=12)
EVENTS = set("""attack follow_up capture siege_destroyed removed road_cut reconnected
ready_column recruited found_Catapult ready_Catapult input_received shot siege_kill
sortie_fallen defender_fallen hit_rank area post choice launch""".split())


def games(folders):
    events = defaultdict(list)
    for folder in folders:
        with (folder / 'decisions.csv').open() as stream:
            for case, seed, t, p, name, x, y, value in csv.reader(stream):
                if case not in SIZES:
                    continue
                event, *detail = name.split(':')
                if event in EVENTS or event.removeprefix('ready_') in RADII:
                    events[case, seed].append((int(t), int(p), event, (int(x), int(y)),
                                              int(value), tuple(map(int, detail))))
    for game, rows in sorted(events.items()):
        # Seat streams can put the same-tick removal before its cause.
        yield game, sorted(rows, key=lambda row: (row[0], row[2] == 'removed'))


def direct(a, b):
    r = b[1] - a[1]
    q = b[0] - a[0] - b[1] // 2 + a[1] // 2
    return max(abs(q), abs(r), abs(q + r))


def covers(size, gun, post):
    w, h = size
    return any(direct(gun, (post[0] + x, post[1] + y)) <= 12
               for x in (-w, 0, w) for y in (-h, 0, h))


def point(at):
    return '/'.join(map(str, at))


def series(items):
    return ' '.join(map(str, items))


@dataclass
class Gun:
    at: tuple
    order: int
    ready: int = 0
    receipts: list = field(default_factory=list)
    shots: list = field(default_factory=list)


def histories(game, rows):
    size = SIZES[game[0]]
    guns, opening, held, posts = {}, {}, {}, {}
    actions, choices, areas = defaultdict(list), defaultdict(dict), defaultdict(list)
    delta, launch, targets = {}, {}, {}
    opportunities = defaultdict(list)
    removed = {}
    losses = []
    for t, p, e, at, v, detail in rows:
        key = p, at
        actions[p, e].append((t, at, v, detail))
        if e == 'recruited':
            posts[at] = p, 10
        elif e == 'ready_column' and at in posts:
            # Include competing completed posts even when unstaffed. This
            # conservative distance proxy does not predict exact borders.
            owner, radius = posts[at]
            for (other, pos), gun in guns.items():
                strength = radius - direct(at, pos)
                if owner != other or strength < 0:
                    continue
                best = max((r - direct(n, pos) for n, (s, r) in posts.items()
                            if s == owner and n != at), default=0)
                opportunities[p, gun.order, pos].append((t, at, strength > max(0, best)))
        elif e == 'found_Catapult':
            guns[key] = Gun(at, t)
        elif e == 'ready_Catapult':
            guns[key].ready = t
        elif e == 'input_received' and key in guns and guns[key].ready:
            guns[key].receipts.append(t)
        elif e == 'shot':
            targets[p, t] = at
        elif e == 'launch':
            gun = guns[p, detail]
            # The observer emits a launch immediately after each shot.
            # A kill alone cannot disambiguate coincident landings.
            gun.shots.append((t, targets.pop((p, t))))
            if (p, t + 69, at) in launch:
                raise ValueError(f'Ambiguous landing at {game} {t + 69} {at}')
            launch[p, t + 69, at] = gun
        elif e == 'area':
            prior = areas[p][-1][1] if areas[p] else 0
            delta[t, p] = v - prior
            areas[p].append((t, v))
        elif e == 'choice':
            choices[p, t][at] = detail
        elif e.removeprefix('ready_') in RADII:
            posts[at] = p, RADII[e.removeprefix('ready_')]
        elif e == 'attack':
            coverage = [(side, gun.at, bool(gun.ready)) for (side, _), gun in guns.items()
                        if covers(size, gun.at, at)]
            opening[key] = t, coverage, v
        elif e == 'capture':
            posts[at] = p, posts[at][1]
            held[at] = p, v, t, opening[key]
        elif e == 'removed':
            if key in guns:
                removed[t, p] = guns.pop(key)
            if posts.get(at, (None,))[0] == p:
                del posts[at]
            if at in held and held[at][0] == p:
                del held[at]
        elif e == 'siege_destroyed' and at in held:
            side, former, won, order = held.pop(at)
            assert side == v
            if launch and (p, t, at) not in launch:
                raise ValueError(f'No launch for lethal impact at {game} {t} {at}')
            losses.append((at, side, former, won, order, t, p, launch.get((p, t, at))))
    for at, side, former, won, (start, coverage, sent), end, shooter, gun in losses:
        def events(e, player=side, begin=won, until=end, position=at):
            return [(t, n, v, d) for t, n, v, d in actions[player, e]
                    if begin <= t <= until and (position is None or n == position)]

        def times(e, **kwargs):
            return [t for t, *_ in events(e, **kwargs)]

        exposure = max((80 if ready else 40 for p, _, ready in coverage if p == former),
                       default=0)
        ready = events('ready_column', begin=start, until=start, position=None)
        options = choices[side, start]
        life = end - won
        further = events('attack', position=None)
        taken = events('capture', begin=won + 1, position=None)
        local = [(t, n) for t, n, v, _ in taken if v == former and direct(n, at) < 18]
        cuts = times('road_cut', player=former, begin=won, until=won, position=None)
        razed = events('removed', player=former, begin=won, until=won, position=None)
        linked = times('reconnected')
        hits = times('siege_kill', player=shooter)
        row = dict(case=game[0], seed=game[1], seat=side, former=former, post=point(at),
                   dispatch=start, capture=won, lethal=end, lifetime=life, shooter=shooter,
                   exposure=exposure, coverage=series(f'{p}@{point(n)}-{int(r)}'
                                                      for p, n, r in coverage if p != side),
                   alternatives=series(f'{point(n)}={v}' for _, n, v, _ in ready if n != at),
                   sent=sent + sum(v for _, _, v, _ in events('follow_up', begin=start, until=won)),
                   sortie_losses=len(times('sortie_fallen', begin=start, until=won)),
                   hits=series(hits), first_link=next(iter(linked), ''),
                   cut_at_loss=bool(times('road_cut') and
                                    (not linked or times('road_cut')[-1] > linked[-1])),
                   enemy_cuts=len(cuts), enemy_removals=len(razed),
                   next_opening=next((t for t, *_ in actions[side, 'attack'] if t > won), ''),
                   openings=len(further), nearby_gains=series(f'{t}@{point(n)}' for t, n in local))
        if (won, former) in removed:
            row['neutralized'] = point(removed[won, former].at)
        else:
            row['neutralized'] = ''
        if gun is not None:
            # Work backwards from an actual landing, never a guess from range.
            flags, force, risk = options[at]
            if risk != exposure or not any(t == end - 69 for t, _ in gun.shots):
                raise ValueError(f'Inconsistent coverage or shot at {game} {start} {at}')
            if not gun.receipts or not gun.order <= gun.ready <= gun.receipts[0] <= gun.shots[0][0]:
                raise ValueError(f'Unfunded gun at {game} {gun.at}')
            state = events('post')
            if not state or state[0][0] != won:
                raise ValueError(f'Missing garrison at {game} {won} {at}')
            soldiers = [v for _, _, v, _ in state]
            _, _, spare, capacity = state[0][3]
            ranks = [v for _, _, v, _ in events('hit_rank')]
            if len(ranks) != len(hits):
                raise ValueError(f'Unmatched siege casualty at {game} {won} {at}')
            shots = [t for t, aim in gun.shots if won <= t < end and aim == at]
            levers = [f'{t}@{point(n)}' + ('*' if strongest else '')
                      for t, n, strongest in opportunities[side, gun.order, gun.at]
                      if start <= t < end and n != at]
            row.update(pennants=flags, force=force,
                       ranked=series(f'{point(n)}={f}/{m}/{r}' for n, (f, m, r) in options.items()
                                     if n != at),
                       gun=point(gun.at), order=gun.order, completion=gun.ready,
                       deliveries=series(t for t in gun.receipts if t <= end),
                       first_fire=gun.shots[0][0], aimed=series(shots), lethal_launch=end - 69,
                       levers=series(levers), capacity=capacity, initial=soldiers[0],
                       peak=max(soldiers), peak_commit=max(d[0] for _, _, _, d in state),
                       spare=spare, local_spare=max(d[1] for _, _, _, d in state),
                       defender_losses=len(times('defender_fallen', begin=start, until=won)),
                       generals_hit=ranks.count(4), gained=delta.get((won, side), 0),
                       lost=-delta.get((end, side), 0))
        yield row


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('folders', nargs='+', type=Path)
    args = parser.parse_args()
    losses = [r for key, rows in games(args.folders) for r in histories(key, rows)]
    if not losses:
        return
    writer = csv.DictWriter(sys.stdout, fieldnames=list(losses[0]), lineterminator='\n')
    writer.writeheader()
    writer.writerows(losses)
    ages = [r['lifetime'] for r in losses]
    print(len(ages), Counter(r['exposure'] for r in losses),
          sum(r['shooter'] == r['former'] for r in losses), median(ages),
          sum(t <= 3600 for t in ages), file=sys.stderr)


if __name__ == '__main__':
    main()
