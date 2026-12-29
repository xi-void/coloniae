#!/usr/bin/env python3
"""Join complete M016 tournament ledgers into cumulative and interval rows.

Run with an output directory from ai_tournament. Redirect stdout to a new
CSV outside the checkout. The observer never supplies information to play.
"""
import argparse
import csv
import sys
from collections import Counter, defaultdict
from pathlib import Path

MATERIALS = ("Coal", "Ore", "Gold", "Iron", "Sword", "Shield", "Beer", "Coin")
RANKS = ("pfc", "sergeant", "officer", "general")
SAMPLES = ("classes", "requested", "full", "occupied", "incoming", "no_coin", "vacant", "passes",
           "academy_advances", "graduates", "coin_receipts", "general_arrivals",
           "frontier_generals", "replaced", "promotion_events", "unsheltered", "four_advances")


def read(directory, name):
    with (directory / (name + ".csv")).open(newline="") as src:
        for row in csv.DictReader(src):
            if None in row or None in row.values():
                raise ValueError(f"malformed {name} row")
            yield (row["case"], row["seed"], row["player"]), int(row["tick"]), row


def fraction(n, d):
    return f"{n / d:.6f}" if d else ""


def events_until(events, tick, totals):
    while events and events[-1][0] <= tick:
        _, action, n = events.pop()
        if action == "promotion":
            totals["promotion_events"] += 1
            totals["to_" + RANKS[n - 1]] += 1
        elif action == "general_arrival":
            totals["general_arrivals"] += 1
            totals["frontier_generals"] += n > 0
        elif action == "coin_received":
            totals["coin_receipts"] += 1
        elif action == "recruited":
            filled = min(totals["short"], n)
            totals["short"] -= filled
            totals["replaced"] += filled
        elif action == "casualty":
            totals["short"] += n
        elif action == "soldier_unsheltered":
            totals["unsheltered"] += 1
        elif action == "class":
            # Two four-bit counts, coin stock bit and the requested target.
            here, assigned, target = n & 15, (n >> 4) & 15, n >> 9
            if not here <= assigned <= target <= 12:
                raise ValueError("invalid class occupancy")
            totals["classes"] += 1
            totals["occupied"] += here
            totals["incoming"] += assigned - here
            totals["requested"] += target
            totals["full"] += here == 12
            totals["vacant"] += target - assigned
            totals["no_coin"] += here > 0 and not (n & 256)
        elif action == "academy_pass":
            if not 1 <= n <= 15:
                raise ValueError("invalid promotion mask")
            totals["passes"] += 1
            totals["four_advances"] += n == 15
            totals["academy_advances"] += n.bit_count()
            totals["graduates"] += bool(n & 8)


def report(directory):
    stock = defaultdict(Counter)
    goods = defaultdict(Counter)
    schools = Counter()
    events = defaultdict(list)
    for key, t, row in read(directory, "resources"):
        m = row["material"]
        if not t:
            stock[key][m] = int(row["inventory"])
        if m in MATERIALS:
            goods[key, t][m.lower()] = int(row["produced"])
            if m == "Coin":
                goods[key, t]["coins_used"] = int(row["used"])
                if "destroyed" in row:
                    goods[key, t]["coins_destroyed"] = int(row["destroyed"])
    for key, t, row in read(directory, "buildings"):
        if row["kind"] == "Academy":
            schools[key, t] = int(row["ready"])
    for key, t, row in read(directory, "decisions"):
        if row["event"] in ("promotion", "general_arrival", "coin_received",
                            "recruited", "casualty", "class", "academy_pass",
                            "soldier_unsheltered"):
            events[key].append((t, row["event"], int(row["value"])))
    for entries in events.values():
        entries.reverse()

    counts = defaultdict(Counter)
    previous = {}
    for key, t, row in read(directory, "summary"):
        if row["ai"] != "1":
            continue
        if key not in previous and t != 0:
            raise ValueError(f"need complete prefix for {key}")
        if key in previous and t <= previous[key][0]:
            raise ValueError(f"non-increasing samples at {key}, {t}")
        totals = counts[key]
        events_until(events[key], t, totals)
        totals.update({k: 0 for k in SAMPLES})
        for rank in RANKS:
            totals["to_" + rank] += 0
        for field in ("recruits", "promotions", "new_generals", "fallen"):
            totals[field] = int(row[field])
        for material, amount in goods[key, t].items():
            totals[material] = amount
        if totals["to_general"] != totals["new_generals"] or totals["promotion_events"] != totals["promotions"]:
            raise ValueError(f"incomplete promotion ledger at {key}, {t}")
        if totals["coins_used"] > totals["promotions"] or totals["promotions"] > 4 * totals["coins_used"]:
            raise ValueError(f"coin accounting at {key}, {t}")
        if totals["occupied"] + totals["incoming"] + totals["vacant"] != totals["requested"]:
            raise ValueError(f"unbalanced occupancy at {key}, {t}")
        if totals["graduates"] > totals["passes"] or totals["passes"] > totals["coins_used"]:
            raise ValueError(f"inconsistent Academy output at {key}, {t}")
        if t and row["generals_min"] != f'{480 * totals["new_generals"] / t:.3f}':
            raise ValueError(f"inconsistent cumulative GPM at {key}, {t}")
        initial = stock[key]
        # Conservative lower bounds for closed economies. Charge each
        # starting ingredient to a different finished unit if possible.
        totals["fresh_kits_min"] = max(0, totals["recruits"] - sum(initial[m] for m in ("Sword", "Shield", "Beer")))
        totals["mined_coins_min"] = max(0, totals["coins_used"] - sum(initial[m] for m in ("Coin", "Coal", "Gold")))
        for scope, start, base in [("total", 0, Counter()), ("interval", *previous.get(key, (0, Counter())))]:
            if scope == "interval" and not t:
                continue
            delta = {k: totals[k] - base[k] for k in totals if k != "short"}
            elapsed = t - start
            coins = delta["coins_used"]
            generals = delta["new_generals"]
            yield dict(case=key[0], seed=key[1], player=key[2], scope=scope,
                       start=start, tick=t, academies=schools[key, t],
                       first_general=row["first_general"], **delta,
                       gpm=fraction(480 * generals, elapsed),
                       promotions_per_coin=fraction(delta["promotions"], coins),
                       generals_per_coin=fraction(generals, coins),
                       academy_generals_per_coin=fraction(delta["graduates"], delta["passes"]),
                       academy_promotions_per_coin=fraction(delta["academy_advances"], delta["passes"]),
                       utilization=fraction(delta["occupied"], 12 * delta["classes"]),
                       target_utilization=fraction(delta["occupied"], delta["requested"]),
                       replacement_per_min=fraction(480 * delta["replaced"], elapsed),
                       uncovered=totals["short"])
        previous[key] = t, totals.copy()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    writer = None
    for result in report(parser.parse_args().directory):
        if writer is None:
            writer = csv.DictWriter(sys.stdout, fieldnames=result, lineterminator="\n")
            writer.writeheader()
        writer.writerow(result)
