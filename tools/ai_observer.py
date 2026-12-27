#!/usr/bin/env python3
"""Read-only live or recorded M016 tournament viewer. Requires GTK 3 and PyGObject."""
import argparse
import csv
from collections import defaultdict
from pathlib import Path

import gi

gi.require_version("Gtk", "3.0")
gi.require_foreign("cairo")
from gi.repository import GLib, Gtk  # noqa: E402

COLORS = ("#00699d", "#bf4907", "#127256", "#8443a5", "#876600", "#3354cc", "#a42c57")
METRICS = {
    "Output": "output", "Buildings": "ready", "Staffed jobs": "staffed_jobs",
    "Land": "land", "Troop strength": "strength", "Deliveries": "deliveries",
    "Attacks": "attacks", "Quiet ticks": "quiet_ticks", "Search nodes": "nodes",
}


def follow(path):
    """The report appends unquoted ASCII records. Wait for a complete line."""
    fields = None
    with path.open(encoding="ascii") as source:
        while True:
            pos = source.tell()
            line = source.readline()
            if not line.endswith("\n"):
                source.seek(pos)
                yield None
                continue
            row = next(csv.reader([line]))
            if fields is None:
                fields = row
            else:
                yield dict(zip(fields, row, strict=True))


def ink(ctx, hex_color):
    ctx.set_source_rgb(*(int(hex_color[i:i + 2], 16) / 255 for i in (1, 3, 5)))


def label(ctx, x, y, text, size=13, color="#193245"):
    ink(ctx, color)
    ctx.set_font_size(size)
    ctx.move_to(x, y)
    ctx.show_text(str(text))


class Observer(Gtk.Window):
    def __init__(self, path):
        super().__init__(title="M016  ·  Settlement observer")
        self.set_default_size(1020, 650)
        self.set_size_request(930, 600)
        self.connect("destroy", Gtk.main_quit)
        self.summary = follow(path)
        events = path.with_name("decisions.csv")
        self.events = follow(events) if events.is_file() else ()
        self.samples = defaultdict(lambda: defaultdict(dict))
        self.changes = defaultdict(list)

        box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=8, margin=14)
        self.add(box)
        bar = Gtk.Box(spacing=10)
        box.pack_start(bar, False, False, 0)
        self.games = Gtk.ComboBoxText()
        self.metric = Gtk.ComboBoxText()
        for name in METRICS:
            self.metric.append_text(name)
        self.metric.set_active(0)
        self.live = Gtk.CheckButton(label="Follow latest")
        self.live.set_active(True)
        self.play = Gtk.ToggleButton(label="Play")
        self.play.set_sensitive(False)
        for item in (self.games, self.metric, self.play, self.live):
            bar.add(item)
        self.status = Gtk.Label(label="Waiting for samples")
        bar.pack_end(self.status, False, False, 0)
        self.canvas = Gtk.DrawingArea()
        self.canvas.connect("draw", self.draw_report)
        box.pack_start(self.canvas, True, True, 0)
        self.scrub = Gtk.Scale.new_with_range(Gtk.Orientation.HORIZONTAL, 0, 1, 1)
        self.scrub.set_sensitive(False)
        self.scrub.set_draw_value(False)
        self.scrub.set_round_digits(0)
        box.pack_end(self.scrub, False, False, 0)
        self.scrub.connect("value-changed", lambda _: self.canvas.queue_draw())
        self.metric.connect("changed", lambda _: self.canvas.queue_draw())
        self.games.connect("changed", self.select)
        self.live.connect("toggled", self.select)
        self.play.connect("toggled", self.start_playback)
        self.pump()
        GLib.timeout_add(800, self.pump)

    def start_playback(self, button):
        if button.get_active():
            self.live.set_active(False)
            if self.scrub.get_value() >= len(self.ticks) - 1:
                self.scrub.set_value(0)

    def select(self, *_):
        game = self.games.get_active_text()
        if game:
            self.ticks = sorted(self.samples[game])
            self.scrub.set_range(0, max(1, len(self.ticks) - 1))
            self.scrub.set_sensitive(len(self.ticks) > 1 and not self.live.get_active())
            self.play.set_sensitive(len(self.ticks) > 1)
            if self.live.get_active():
                self.play.set_active(False)
                self.scrub.set_value(len(self.ticks) - 1)
            self.canvas.queue_draw()

    def pump(self):
        changed = False
        for stream in (self.events, self.summary):
            for row in stream:
                if row is None:
                    break
                changed = True
                game = f"{row['case']}  ·  seed {row['seed']}"
                if stream is self.events:
                    if row["x"]:
                        self.changes[game].append(row)
                else:
                    new = game not in self.samples
                    self.samples[game][int(row["tick"])][int(row["player"])] = row
                    if new:
                        self.games.append_text(game)
                        if self.live.get_active() or self.games.get_active() < 0:
                            self.games.set_active(len(self.samples) - 1)
        if changed:
            self.select()
        if self.play.get_active():
            self.scrub.set_value(self.scrub.get_value() + 1)
            if self.scrub.get_value() == len(self.ticks) - 1:
                self.play.set_active(False)
        return True

    def draw_report(self, area, ctx):
        ctx.set_source_rgb(1, 1, 1)
        ctx.paint()
        game = self.games.get_active_text()
        if not game:
            return
        tick = self.ticks[min(int(self.scrub.get_value()), len(self.ticks) - 1)]
        rows = self.samples[game][tick]
        self.status.set_text(f"Tick {tick:,}    ·    {tick / 480:.1f} game minutes")
        width, height = area.get_allocated_width(), area.get_allocated_height()
        ctx.select_font_face("Sans")
        columns = ["ready", "sites", "workers", "output", "deliveries", "land",
                   "strength", "attacks", "lost", "quiet_ticks"]
        label(ctx, 22, 30, "Seat")
        for j, name in enumerate(columns):
            label(ctx, 130 + j * (width - 140) / 10, 30, name)
        for i, row in sorted(rows.items()):
            y = 55 + i * 24
            mode = "out" if row["defeated"] == "1" else ("AI" if row["ai"] == "1" else "control")
            label(ctx, 22, y, f"P{i}  {mode}", 14, COLORS[i])
            for j, name in enumerate(columns):
                label(ctx, 130 + j * (width - 140) / 10, y, row[name], 14, COLORS[i])

        y = 72 + 24 * len(rows)
        split = width * .54
        bottom = height - 42
        field = METRICS[self.metric.get_active_text()]
        samples = self.samples[game]
        peak = max(1, *(int(r[field]) for table in samples.values() for r in table.values()))
        label(ctx, 22, y, self.metric.get_active_text(), 17)
        left = 78
        top = y + 32
        span = split - left - 32
        for part in range(5):
            h = bottom - (bottom - top) * part / 4
            label(ctx, 22, h + 4, f"{peak * part / 4:.1f}", 11)
            ink(ctx, "#dce6ee")
            ctx.rectangle(left, h, span, 1)
            ctx.fill()
        for t in dict.fromkeys((self.ticks[0], self.ticks[-1])):
            x = left + span * (t - self.ticks[0]) / max(1, self.ticks[-1] - self.ticks[0])
            label(ctx, x - 12, bottom + 21, t, 11)
        for i in rows:
            ink(ctx, COLORS[i])
            ctx.new_path()
            ctx.set_line_width(2)
            for t in self.ticks:
                if t > tick or i not in samples[t]:
                    continue
                x = left + span * (t - self.ticks[0]) / max(1, self.ticks[-1] - self.ticks[0])
                v = int(samples[t][i][field])
                h = bottom - (bottom - top) * v / peak
                ctx.line_to(x, h)
            ctx.stroke()
            ctx.arc(x, h, 3, 0, 6.284)
            ctx.fill()
        label(ctx, split + 20, y, "Recorded projects", 17)
        changes = self.changes[game]
        if not changes:
            label(ctx, split + 20, top + 8, "No coordinate events in this recording")
            return
        points = {}
        # Events flush by seat. Restore time order across players.
        for r in sorted(changes, key=lambda a: int(a["tick"])):
            if int(r["tick"]) > tick:
                break
            pos = (int(r["x"]), int(r["y"]))
            kind = r["event"]
            if kind in ("removed", "hq_destroyed"):
                points.pop(pos, None)
            elif kind.startswith(("found_", "ready_")) or kind == "capture":
                points[pos] = (int(r["player"]), kind.startswith("found_"))
        xs = [int(r["x"]) for r in changes]
        ys = [int(r["y"]) for r in changes]
        x0, y0 = min(xs), min(ys)
        scale = min((width - split - 60) / (max(xs) - x0 + 1), (bottom - top) / (max(ys) - y0 + 1))
        for (x, v), (i, pending) in points.items():
            ink(ctx, COLORS[i])
            ctx.new_path()
            ctx.arc(split + 26 + (x - x0 + .5 * (v % 2)) * scale, top + (v - y0) * scale, 3, 0, 6.284)
            if pending:
                ctx.stroke()
            else:
                ctx.fill()
        label(ctx, split + 20, bottom + 21, "Open circle = site     Filled = ready or captured     Raw coordinates", 11)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("summary", type=Path, help="summary.csv or M016_1_AI_BASELINE.csv")
    viewer = Observer(parser.parse_args().summary)
    viewer.show_all()
    Gtk.main()
