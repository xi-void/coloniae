#!/usr/bin/env python3
"""Pair ai_tournament seats. Each tool cell is made/equipped/still physical."""
import csv
import sys
from pathlib import Path

TOOLS = 'Tongs Axe Saw Pickaxe Hammer Shovel Crucible Rod Scythe Cleaver RollingPin Bow'.split()
FIELDS = ('swords shields boards meals output deliveries ready sites posts land disconnected '
          'active_mines exhausted').split()
KEY = 'case seed tick player'.split()


def read(folder, name):
    with (folder / (name + '.csv')).open(newline='') as stream:
        for row in csv.DictReader(stream):
            yield tuple(row[k] for k in KEY), row


def results(root):
    data = {}
    for summary in sorted(Path(root).rglob('summary.csv')):
        folder = summary.parent
        stock = {}
        shops = {}
        for key, row in read(folder, 'resources'):
            stock.setdefault(key, {})[row['material']] = row
        # These matches have no gifts or trade in tools or iron. A tool
        # equipped at a depot is already included in the used counter.
        for key, wares in stock.items():
            opening = stock[(*key[:2], '0', key[3])]
            for material in [*TOOLS, 'Iron']:
                item = wares[material]
                start = int(opening[material]['inventory'])
                spent = int(item['used']) + int(item['destroyed'])
                if start + int(item['produced']) - spent != int(item['inventory']):
                    raise ValueError(f'Unbalanced {material} at {key}')
                if material in TOOLS and item['used'] != item['equipped']:
                    raise ValueError(f'Unexpected use of {material} at {key}')
        for key, row in read(folder, 'buildings'):
            if row['kind'] == 'Metalworks':
                shops[key] = row['ready']
        for key, row in read(folder, 'summary'):
            if row['ai'] != '1' or key[2] not in ('0', '100000', '300000'):
                continue
            if key in data:
                raise ValueError(f'Duplicate sample {key}')
            wares = stock[key]
            tools = [wares[m] for m in TOOLS]
            counts = ['/'.join(t[k] for k in ('produced', 'equipped', 'inventory')) for t in tools]
            short = sum(int(t['ready_tool_short']) for t in tools)
            data[key] = [row['crc32'], shops[key], short, wares['Iron']['produced'],
                         wares['Iron']['used'], wares['Iron']['inventory'], wares['Coal']['inventory'],
                         *(row[k] for k in FIELDS), *counts]
    return data


def main(before, after):
    old, new = results(before), results(after)
    if not old or old.keys() != new.keys():
        raise ValueError('Missing or unmatched samples')
    out = csv.writer(sys.stdout, lineterminator='\n')
    out.writerow([*KEY, 'build', 'crc32', 'metalworks', 'ready_tool_short',
                  'iron_made', 'iron_used', 'iron_left', 'coal_left', *FIELDS, *TOOLS])
    for key in sorted(old):
        if key[2] == '0':
            if old[key] != new[key]:
                raise ValueError(f'Different opening {key}')
            continue
        if (*key[:2], '0', key[3]) not in old:
            raise ValueError(f'Missing opening {key}')
        out.writerow([*key, 'before', *old[key]])
        out.writerow([*key, 'after', *new[key]])


if __name__ == '__main__':
    main(*sys.argv[1:])
