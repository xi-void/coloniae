#!/usr/bin/env python3
"""Compare mine lifecycles and HQ losses by matched ai_tournament seat."""

import argparse
import csv
import sys
from collections import Counter
from dataclasses import dataclass, field
from pathlib import Path

from ai_expansion import read

POSTS = ('Barracks', 'Guardhouse', 'Watchtower', 'Fortress')


@dataclass
class Site:
    kind: str
    start: int
    seen: set = field(default_factory=set)


@dataclass
class District:
    counts: Counter = field(default_factory=Counter)
    sites: dict = field(default_factory=dict)
    mines: set = field(default_factory=set)
    first: dict = field(default_factory=dict)
    previous: int = 0

    def advance(self, tick):
        if tick < self.previous:
            raise ValueError('Out-of-order construction events')
        # A construction slot is held from the order to completion or loss.
        # Scripted initial sites have no order event and aren't counted here.
        if len(self.sites) >= 3:
            dt = tick - self.previous
            self.counts['full_ticks'] += dt
            if any(s.kind in ('Fortress', 'Watchtower') for s in self.sites.values()):
                self.counts['full_with_large'] += dt
            if all(s.kind in POSTS for s in self.sites.values()):
                self.counts['full_posts'] += dt
        self.previous = tick

    def event(self, row):
        tick = int(row['tick'])
        event = row['event']
        at = row['x'], row['y']
        c = self.counts
        if event.startswith(('found_', 'ready_')) or event == 'removed':
            self.advance(tick)
            if event.startswith('found_'):
                k = event[6:]
                self.sites[at] = Site(k, tick)
                if k.endswith('Mine'):
                    c['ordered'] += 1
                return
            site = self.sites.pop(at, None)
            if event == 'removed':
                if site and site.kind.endswith('Mine'):
                    c['lost_sites'] += 1
                if at in self.mines:
                    c['lost_unspent'] += 1
                    self.mines.remove(at)
            elif event.endswith('Mine'):
                c['completed'] += 1
                self.mines.add(at)
                self.first.setdefault('first_mine', tick)
                if site:
                    c['build_ticks'] += tick - site.start
            elif event in ('ready_Sawmill', 'ready_Farm', 'ready_Brewery'):
                self.first.setdefault('first_' + event[6:].lower(), tick)
            return
        if event == 'mine_exhausted':
            if at not in self.mines:
                raise ValueError(f'No mine completion for depletion at {at} on tick {tick}')
            self.mines.remove(at)
            c['depletions'] += 1
        elif event in ('survey', 'geologist', 'sign', 'mined', 'mineral_received', 'reconnect'):
            c[event] += 1
            if event == 'survey':
                self.first.setdefault('first_survey', tick)
                c['survey_full'] += len(self.sites) >= 3
        elif event in ('site_sent', 'site_received') and at in self.sites:
            site = self.sites[at]
            if site.kind.endswith('Mine') and event not in site.seen:
                site.seen.add(event)
                c[event] += 1
                c[event + '_ticks'] += tick - site.start


def districts(path, tick):
    starts = set()
    seats = {}
    for row in read(path, 'summary'):
        if row['ai'] != '1':
            continue
        key = row['case'], row['seed'], row['player']
        if int(row['tick']) == 0:
            if key in starts:
                raise ValueError(f'Duplicate start for {key} in {path}')
            starts.add(key)
        elif int(row['tick']) == tick:
            if key in seats:
                raise ValueError(f'Duplicate seat {key} in {path}')
            d = seats[key] = District()
            for field_name in ('defeated', 'depots', 'active_mines', 'exhausted', 'disconnected',
                               'boards_short', 'stone_short', 'food', 'meals', 'recruits',
                               'fallen', 'land', 'stationed', 'civilian_plots'):
                d.counts[field_name] = int(row[field_name])
    if not seats or seats.keys() != starts:
        raise ValueError(f'Need summaries at tick zero and {tick} for every AI seat in {path}')
    for row in read(path, 'decisions'):
        if int(row['tick']) > tick:
            continue
        if row['event'] == 'hq_destroyed':
            # Attack events belong to the issuer. Value identifies the victim.
            key = row['case'], row['seed'], row['value']
            if key in seats:
                seats[key].first['hq_lost'] = int(row['tick'])
        else:
            key = row['case'], row['seed'], row['player']
            if key in seats:
                seats[key].event(row)
    for key, d in seats.items():
        d.advance(tick)
        c = d.counts
        c['unfinished'] = sum(s.kind.endswith('Mine') for s in d.sites.values())
        c['unstaffed'] = len(d.mines) - c['active_mines']
        if c['unstaffed'] < 0 or c['ordered'] != c['completed'] + c['lost_sites'] + c['unfinished']:
            raise ValueError(f'Incomplete mine event history for {key} in {path}')
    return seats


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('tick', type=int)
    parser.add_argument('folders', type=Path, nargs='+')
    args = parser.parse_args()
    cols = ('defeated depots active_mines ordered completed lost_sites unfinished lost_unspent '
            'depletions exhausted unstaffed survey survey_full geologist sign mined mineral_received '
            'build_ticks site_sent site_sent_ticks site_received site_received_ticks '
            'full_ticks full_with_large full_posts disconnected reconnect boards_short stone_short '
            'food meals recruits fallen land stationed civilian_plots').split()
    times = ['first_survey', 'first_mine', 'first_sawmill', 'first_farm', 'first_brewery', 'hq_lost']
    writer = csv.writer(sys.stdout, lineterminator='\n')
    writer.writerow(['stage', 'tick', 'case', 'seed', 'player', *times, *cols])
    roster = None
    for folder in args.folders:
        data = districts(folder, args.tick)
        if roster is not None and roster != data.keys():
            parser.error(f'Seats differ in {folder}')
        roster = data.keys()
        for key, d in sorted(data.items()):
            writer.writerow([folder.name, args.tick, *key, *(d.first.get(t) for t in times),
                             *(d.counts[col] for col in cols)])


if __name__ == '__main__':
    main()
