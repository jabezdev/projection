#!/usr/bin/env python3
"""Rebuild the offline demo slides with rsvg-convert and copy existing demo media."""
from pathlib import Path
from html import escape
import shutil
import subprocess

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / 'desktop/crates/app/assets/demo'
OUT.mkdir(parents=True, exist_ok=True)
SLIDES = {
    'welcome': ('Welcome', ["We're glad you're here.", 'Sunday Service']),
    'logo': ('Demo Church', ['Gather. Worship. Serve.']),
    'offering': ('A grateful heart', ['Thank you for supporting the work of the church.', 'Each gift helps us serve our community.']),
    'special-number': ('Special Number', ['A moment of worship']),
    'message-title': ('The Good Shepherd', ['Psalm 23:1–6']),
    'message-provides': ('God provides', ['He restores our souls.', 'Psalm 23:1–3']),
    'message-presence': ('God is with us', ['We do not walk alone.', 'Psalm 23:4']),
    'message-goodness': ('Goodness follows us', ['We can trust the Shepherd with tomorrow.', 'Psalm 23:5–6']),
    'outreach': ('Serving our community', ['Pray for a neighbour.', 'Meet a practical need.', 'Encourage someone this week.']),
    'closing': ('Go in peace', ['Carry hope into your week.', 'See you next Sunday.']),
}
for name, (title, lines) in SLIDES.items():
    text = ''.join(f'<text x="150" y="{575 + n * 76}" font-size="44" fill="#c7d5d2">{escape(line)}</text>' for n, line in enumerate(lines))
    svg = f'''<svg xmlns="http://www.w3.org/2000/svg" width="1920" height="1080" viewBox="0 0 1920 1080">
<rect width="1920" height="1080" fill="#142326"/>
<circle cx="1740" cy="200" r="480" fill="none" stroke="#294448" stroke-width="2"/>
<circle cx="1740" cy="200" r="360" fill="none" stroke="#294448" stroke-width="2"/>
<g font-family="Liberation Sans, sans-serif"><text x="150" y="440" font-size="112" font-weight="bold" fill="#f3f5ed">{escape(title)}</text>{text}
<text x="150" y="980" font-size="26" fill="#819d9a">Demo Sunday Service</text></g></svg>'''
    subprocess.run(['rsvg-convert', '--format=png', '--output', str(OUT / f'{name}.png')], input=svg.encode(), check=True)
for filename in ['countdown.mp4', 'worship-loop.mp4', 'offering-music.mp3']:
    shutil.copyfile(ROOT / 'desktop/crates/app/frontend/demo' / filename, OUT / filename)
print(f'Created {len(SLIDES)} slides and 3 media samples in {OUT}')
