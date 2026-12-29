#!/usr/bin/env python3
"""tools/readme_art.py: writes the header, badges and chart of the README to
assets/readme, each for light and dark pages. When a fact changes, edit it here
and run this again. The times are from the table for four cores in docs/PORT.md."""
from pathlib import Path

OUT = Path(__file__).resolve().parent.parent / "assets" / "readme"
MONO = "ui-monospace,SFMono-Regular,Menlo,Consolas,monospace"
SANS = "system-ui,-apple-system,sans-serif"
THEMES = {
    "light": dict(back="#fafbfc", line="#d0d7de", text="#1f2328", soft="#57606a", fill="#eaeef2", own="#0f766e", bar="#afb8c1"),
    "dark": dict(back="#161b22", line="#30363d", text="#e6edf3", soft="#848d97", fill="#21262d", own="#2dd4bf", bar="#484f58"),
}
# name, label, message, light, dark
BADGES = [
    ("license", "license", "MinerU (Apache-2.0+)", "#0969DA", "#58A6FF"),
    ("port", "port of", "MinerU 4.5.6", "#0F766E", "#2DD4BF"),
    ("python", "python needed", "none", "#1A7F37", "#3FB950"),
    ("platform", "tested on", "Linux, macOS, Windows", "#8250DF", "#A371F7"),
]
# pages, then for flash and for basic: seconds in Python, seconds here
TIMES = [
    ("SP 800-37, 183 pages", (48.3, 20.3), (214.2, 142.9)),
    ("Census, 62 pages", (110.9, 22.1), (195.3, 143.7)),
    ("NACA 1135, 12 scans", (25.5, 20.3), (112.0, 100.6)),
    ("ResNet, 12 pages", (7.0, 1.1), (28.1, 19.8)),
    ("Ten one-page files", (8.1, 5.0), (53.0, 47.8)),
]


def svg(width, height, label, body):
    return (
        f'<svg width="{width}" height="{height}" viewBox="0 0 {width} {height}" xmlns="http://www.w3.org/2000/svg" '
        f'role="img" aria-label="{label}">\n{body}\n</svg>\n'
    )


def text(x, y, size, fill, words, font=SANS, more=""):
    return f'<text x="{x}" y="{y}" font-family="{font}" font-size="{size}" fill="{fill}"{more}>{words}</text>'


def header(t):
    parts = [
        f'<rect x="1" y="1" width="798" height="138" rx="12" fill="{t["back"]}" stroke="{t["line"]}"/>',
        text(44, 70, 42, t["text"], "mineru-rs", MONO, ' font-weight="700"'),
        text(46, 104, 15, t["soft"], "Documents to Markdown, without Python"),
        # a page with a formula and a table, and its Markdown
        f'<rect x="486" y="24" width="82" height="92" rx="5" fill="{t["fill"]}" stroke="{t["line"]}" stroke-width="1.5"/>',
        f'<rect x="498" y="36" width="42" height="7" rx="2" fill="{t["soft"]}"/>',
        f'<rect x="498" y="50" width="58" height="3" rx="1.5" fill="{t["bar"]}"/>',
        text(527, 71, 14, t["soft"], "a² + b²", "Georgia,serif", ' font-style="italic" text-anchor="middle"'),
        f'<path d="M498 80h58v26h-58zM498 88.7h58M498 97.4h58M517 80v26M537 80v26" fill="none" stroke="{t["bar"]}" stroke-width="1.5"/>',
        f'<path d="M586 70h26m-8-8 8 8-8 8" fill="none" stroke="{t["own"]}" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"/>',
        f'<rect x="630" y="24" width="126" height="92" rx="5" fill="{t["fill"]}" stroke="{t["line"]}" stroke-width="1.5"/>',
        text(642, 45, 12, t["own"], "# Title", MONO, ' font-weight="700"'),
        text(642, 66, 11, t["soft"], "$a^2 + b^2$", MONO),
        *(text(642, y, 11, t["soft"], words, MONO) for y, words in [(84, "| a | b |"), (96, "|---|---|"), (108, "| 1 | 2 |")]),
    ]
    return svg(800, 140, "mineru-rs: documents to Markdown, without Python", "\n".join(parts))


def badge(label, message, color, t):
    advance = 6.7  # of 11px monospace
    start = 24 + len(label) * advance + 8
    width = round(start + len(message) * advance + 10)
    parts = [
        f'<rect x="0.5" y="0.5" width="{width - 1}" height="21" rx="10.5" fill="none" stroke="{t["line"]}"/>',
        f'<circle cx="13.5" cy="11" r="3.5" fill="{color}"/>',
        text(24, 15, 11, t["soft"], label, MONO),
        text(round(start, 1), 15, 11, color, message, MONO, ' font-weight="600"'),
    ]
    return svg(width, 22, f"{label}: {message}", "\n".join(parts))


def chart(t):
    scale = 215 / 214.2  # the same in both columns
    parts = [
        f'<rect x="1" y="1" width="798" height="{84 + 46 * len(TIMES)}" rx="12" fill="{t["back"]}" stroke="{t["line"]}"/>',
        text(24, 32, 14, t["text"], "Seconds to convert, four cores, no graphics card", more=' font-weight="600"'),
        f'<rect x="562" y="22" width="11" height="11" rx="2" fill="{t["bar"]}"/>',
        text(579, 32, 13, t["soft"], "MinerU (Python)"),
        f'<rect x="690" y="22" width="11" height="11" rx="2" fill="{t["own"]}"/>',
        text(707, 32, 13, t["soft"], "mineru-rs"),
    ]
    for column, tier in enumerate(["flash", "basic"]):
        left = [188, 500][column]
        parts.append(text(left, 60, 13, t["soft"], tier, MONO, ' font-weight="600"'))
        for i, row in enumerate(TIMES):
            y = 76 + 46 * i
            if column == 0:
                parts.append(text(left - 12, y + 20, 13, t["text"], row[0], more=' text-anchor="end"'))
            python, rust = row[1 + column]
            for top, seconds, fill, ink in [(y, python, t["bar"], t["soft"]), (y + 16, rust, t["own"], t["text"])]:
                width = round(seconds * scale, 1)
                parts.append(f'<rect x="{left}" y="{top}" width="{width}" height="13" rx="{min(3, width / 2)}" fill="{fill}"/>')
                parts.append(text(round(left + width + 7, 1), top + 11, 12, ink, seconds))
    label = "; ".join(f"{name}: flash {f[0]} seconds in Python, {f[1]} here, basic {b[0]} and {b[1]}" for name, f, b in TIMES)
    return svg(800, 86 + 46 * len(TIMES), label, "\n".join(parts))


OUT.mkdir(parents=True, exist_ok=True)
for theme, t in THEMES.items():
    (OUT / f"header-{theme}.svg").write_text(header(t))
    (OUT / f"times-{theme}.svg").write_text(chart(t))
    for name, label, message, light, dark in BADGES:
        (OUT / f"{name}-{theme}.svg").write_text(badge(label, message, light if theme == "light" else dark, t))
