#!/usr/bin/env python3
"""Record the opening GIF of the docs from a real run of the workbench.

    python3 scripts/hero_gif.py          # writes docs/images/hero.gif

Every frame is a real tmux pane, drawn by scripts/screenshots.py. The run on
screen is the standalone example, in Docker. Frames get their display time
here, so the loop plays at reading speed however long the run itself took.

Needs Docker with a local ubuntu:24.04, tmux, rsvg-convert and ffmpeg.
"""
from __future__ import annotations

import argparse
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import time
from typing import Optional

import screenshots as shots

RECIPE = 'examples/standalone/theseus.toml'
LIVE_FRAMES = 40
LIVE_SECONDS = 0.15


def thin(frames: list, limit: int) -> list:
    """At most ``limit`` frames, evenly spread, always with the first and last."""
    if len(frames) <= limit:
        return list(frames)
    return [frames[round(i * (len(frames) - 1) / (limit - 1))] for i in range(limit)]


def concat_list(frames: list) -> str:
    """Playlist for ffmpeg's concat demuxer, which ignores the last duration."""
    lines = ["file '%s'\nduration %s\n" % (name, seconds) for name, seconds in frames]
    return ''.join(lines) + "file '%s'\n" % frames[-1][0]


def record(tmux: shots.Tmux, binary: pathlib.Path) -> list:
    """Play the scenes; return (ANSI text, seconds on screen) per frame."""
    frames: list = []

    def show(seconds: float) -> None:
        frames.append((tmux.capture(ansi=True), seconds))

    def press(key: str, seconds: float) -> None:
        before = tmux.capture()
        tmux.keys(key)
        tmux.wait_for(lambda s: s != before, 'a reaction to ' + key, 10)
        show(seconds)

    tmux.start('hero', [str(binary), '--no-animation', 'run', '--recipe', RECIPE],
               shots.COLUMNS, shots.ROWS, shots.ENV)
    try:
        tmux.wait_for(shots.contains('WILL RUN'), 'recipe preview', 30)
        show(2.6)
        tmux.keys('r')
        live: list = []
        following = 1
        deadline = time.monotonic() + 300
        while 'Finished |' not in tmux.capture():
            if time.monotonic() > deadline or tmux.pane_dead():
                raise shots.SceneError('the run did not finish:\n' + tmux.capture())
            frame = tmux.capture(ansi=True)
            if 'WILL RUN' not in frame and (not live or frame != live[-1]):
                live.append(frame)
            started = re.search(r'SCENARIOS\s+(\d+)', tmux.capture())
            if started and int(started[1]) > following:
                following += 1
                tmux.keys('Down')  # watch the scenario that just started
            time.sleep(0.05)
        frames += [(frame, LIVE_SECONDS) for frame in thin(live, LIVE_FRAMES)]
        tmux.wait_for(shots.contains('Finished |'), 'finished run', 10)
        show(2.0)
        # Back a scenario, then its stages, then what one of them left behind.
        press('Up', 0.8)
        press('Tab', 0.6)
        for _ in range(3):
            press('Down', 0.4)
        press('Tab', 0.7)
        press('Right', 0.9)
        press('Right', 1.2)
        for _ in range(3):
            press('Down', 0.4)
        show(2.4)
    finally:
        tmux.kill()
    return frames


def encode(frames: list, out: pathlib.Path) -> None:
    with tempfile.TemporaryDirectory(prefix='theseus-hero-') as name:
        work = pathlib.Path(name)
        listed = []
        for i, (ansi, seconds) in enumerate(frames):
            rows = shots.parse_ansi(ansi)
            leaked = shots.find_private(shots.plain_text(rows))
            if leaked:
                raise shots.SceneError('frame %d contains private value(s) %s' % (i, leaked))
            svg = work / ('%03d.svg' % i)
            svg.write_text(shots.render_svg(rows, shots.COLUMNS, shots.ROWS, 'Theseus'), encoding='utf-8')
            png = svg.with_suffix('.png')
            subprocess.run(['rsvg-convert', '-o', str(png), str(svg)], check=True)
            listed.append((png.name, seconds))
        (work / 'frames.txt').write_text(concat_list(listed), encoding='utf-8')
        # Flat colours: a small palette without dithering stays sharp and small.
        subprocess.run(['ffmpeg', '-y', '-loglevel', 'error', '-f', 'concat', '-safe', '0',
                        '-i', str(work / 'frames.txt'), '-vf',
                        'split[a][b];[a]palettegen=max_colors=64:stats_mode=full[p];'
                        '[b][p]paletteuse=dither=none:diff_mode=rectangle',
                        '-fps_mode', 'vfr', '-loop', '0', str(out)], check=True)


def main(argv: Optional[list] = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('--binary', type=pathlib.Path, help='theseus binary (default: cargo build --release)')
    parser.add_argument('--out', type=pathlib.Path, default=shots.ROOT / 'docs' / 'images' / 'hero.gif')
    args = parser.parse_args(argv)
    missing = [tool for tool in ('docker', 'tmux', 'rsvg-convert', 'ffmpeg') if shutil.which(tool) is None]
    if missing:
        print('error: not on PATH: %s' % ', '.join(missing), file=sys.stderr)
        return 2
    binary = args.binary.resolve() if args.binary else shots.build_binary()
    tmux = shots.open_tmux(shots.prepare_demo(None))
    try:
        frames = record(tmux, binary)
        tmux.shutdown()
        encode(frames, args.out)
    except (shots.SceneError, subprocess.CalledProcessError) as err:
        print('error: %s' % err, file=sys.stderr)
        return 1
    finally:
        tmux.shutdown()
    print('wrote %s (%d frames, %.1f s, %.1f KB)' % (
        args.out, len(frames), sum(seconds for _, seconds in frames), args.out.stat().st_size / 1024))
    return 0


if __name__ == '__main__':
    sys.exit(main())
