"""Checks the points in app/assets/body.bin against the proportions of the WHO standard.

The standard divides each part of the body into a fixed number of cun. A point
that is "3 of 13 cun up the shin" must lie at that share of the way on both
models. This finds slips and misplaced points. It cannot tell whether the
landmarks themselves sit right on a living person.

    python tools/body/check.py          # everything over the limit
    python tools/body/check.py --all    # every measurement
"""

import heapq
import struct
import sys
from collections import defaultdict
from pathlib import Path

import numpy as np

ASSETS = Path(__file__).resolve().parents[2] / "app/assets"
LIMIT_CUN = 0.5

raw = (ASSETS / "body.bin").read_bytes()
vertices, triangles = struct.unpack_from("<HH", raw)
start = 4 + triangles * 6 + vertices * 6 * 2 + vertices * 2
table = np.frombuffer(raw, "<i2", 361 * 6, start).reshape(361, 2, 3) / 10
codes = [line.split("\t")[0] for line in (ASSETS / "points.tsv").read_text().splitlines()]
TRIANGLES = np.frombuffer(raw, "<u2", triangles * 3, 4).reshape(-1, 3).astype(int)
SKIN = {sex: np.frombuffer(raw, "<i2", vertices * 3, 4 + triangles * 6 + k * vertices * 6).reshape(-1, 3) / 10
        for k, sex in enumerate(("man", "woman"))}
MODELS = {sex: dict(zip(codes, table[:, k])) for k, sex in enumerate(("man", "woman"))}

# from, to, cun between them, {point: cun from the first}
ALONG = [
    ("PC7", "PC3", 12, {"PC6": 2, "PC5": 3, "PC4": 5}),
    ("LU9", "LU5", 12, {"LU8": 1, "LU7": 1.5, "LU6": 7}),
    ("HT7", "HT3", 12, {"HT6": 0.5, "HT5": 1, "HT4": 1.5}),
    ("LI5", "LI11", 12, {"LI6": 3, "LI7": 5, "LI8": 8, "LI9": 9, "LI10": 10}),
    ("TE4", "TE10", 13, {"TE5": 2, "TE6": 3, "TE7": 3, "TE8": 4, "TE9": 7}),
    ("SI5", "SI8", 12, {"SI6": 1, "SI7": 5}),
    ("HT3", "HT1", 9, {"HT2": 3}),
    ("ST35", "ST41", 16, {"ST36": 3, "ST37": 6, "ST38": 8, "ST39": 9, "ST40": 8}),
    ("BL40", "BL60", 16, {"BL55": 2, "BL56": 5, "BL57": 8, "BL58": 9, "BL59": 13}),
    ("BL60", "BL40", 16, {"GB35": 7, "GB36": 7, "GB37": 5, "GB38": 4, "GB39": 3}),
    ("KI3", "SP9", 13, {"SP6": 3, "SP7": 6, "SP8": 10, "LR5": 5, "LR6": 7, "KI7": 2, "KI8": 2, "KI9": 5}),
    ("BL36", "BL40", 14, {"BL37": 6, "BL38": 13}),
    ("CV8", "CV2", 5, {"CV7": 1, "CV6": 1.5, "CV5": 2, "CV4": 3, "CV3": 4}
        | {f"ST{25 + i}": i for i in range(6)} | {f"KI{16 - i}": i for i in range(6)}
        | {"SP15": 0, "SP14": 1.3, "SP13": 4.3, "GB27": 3, "GB26": 0}),
    ("CV8", "CV16", 8, {f"CV{8 + i}": i for i in range(1, 8)}
        | {f"ST{25 - i}": i for i in range(1, 7)} | {f"KI{15 + i}": i for i in range(2, 7)} | {"SP16": 3}),
]
# Distance from the midline in cun; the nipples are 8 cun apart.
ASIDE = {f"KI{i}": 0.5 for i in range(11, 22)} | {f"KI{i}": 2 for i in range(22, 28)}
ASIDE |= {f"ST{i}": 2 for i in range(19, 31)} | {f"ST{i}": 4 for i in range(12, 19)}
ASIDE |= {f"SP{i}": 4 for i in range(13, 17)} | {f"SP{i}": 6 for i in range(17, 21)}
ASIDE |= {"LU1": 6, "LU2": 6, "LR14": 4, "GB24": 4, "PC1": 5}
# Points of one level on the back: the midline, 1.5 cun, 3 cun.
LEVELS = [("GV13", "BL11", None), ("GV12", "BL13", "BL42"), ("GV11", "BL15", "BL44"), ("GV10", "BL16", "BL45"),
          ("GV9", "BL17", "BL46"), ("GV8", "BL18", "BL47"), ("GV7", "BL19", "BL48"), ("GV6", "BL20", "BL49"),
          ("GV5", "BL22", "BL51"), ("GV4", "BL23", "BL52"), ("GV3", "BL25", None), (None, "BL12", "BL41"),
          (None, "BL14", "BL43"), (None, "BL21", "BL50"), (None, "BL28", "BL53"), (None, "BL30", "BL54")]
# Along the curve of the head, cun from the front hairline.
HEAD = {"GV24": 0.5, "GV23": 1, "GV22": 2, "GV21": 3.5, "GV20": 5, "GV19": 6.5, "GV18": 8, "GV17": 9.5, "GV16": 11}


def around(skin, point):
    """Way over the skin from the front midline to a point, at the point's height: a tape measure."""
    y = point[1] + 1e-4
    above = skin[TRIANGLES][:, :, 1] > y
    crossed = above.any(1) & ~above.all(1)
    ways, places = defaultdict(list), {}
    for t in TRIANGLES[crossed]:
        ends = []
        for i, j in ((t[0], t[1]), (t[1], t[2]), (t[2], t[0])):
            a, b = skin[i], skin[j]
            if (a[1] > y) != (b[1] > y):
                key = (min(i, j), max(i, j))
                places[key] = a + (b - a) * (y - a[1]) / (b[1] - a[1])
                ends.append(key)
        step = np.linalg.norm(places[ends[0]] - places[ends[1]])
        ways[ends[0]].append((step, ends[1]))
        ways[ends[1]].append((step, ends[0]))
    first = min((k for k in places if places[k][2] > 0), key=lambda k: abs(places[k][0]) - places[k][2] / 1000)
    last = min(places, key=lambda k: np.linalg.norm(places[k] - point))
    best, queue = {}, [(0.0, first)]
    while queue:
        d, k = heapq.heappop(queue)
        if k in best:
            continue
        best[k] = d
        if k == last:
            return d
        for step, other in ways[k]:
            heapq.heappush(queue, (d + step, other))
    return np.nan


def measure(p, skin):
    """(point, what is measured, error in cun, one cun in mm)"""
    for a, b, total, points in ALONG:
        axis = p[b] - p[a]
        for code, cun in points.items():
            yield code, f"{a}–{b}", (p[code] - p[a]) @ axis / (axis @ axis) * total - cun, np.linalg.norm(axis) / total
    side = around(skin, p["ST17"]) / 4
    for code, cun in ASIDE.items():
        yield code, "from the midline", around(skin, p[code]) / side - cun, side
    back = np.mean([p[c][0] for _, _, c in LEVELS if c]) / 3
    for middle, inner, outer in LEVELS:
        yield inner, "from the spine", p[inner][0] / back - 1.5, back
        if outer:
            yield outer, "from the spine", p[outer][0] / back - 3, back
            yield outer, f"level of {inner}", (p[outer][1] - p[inner][1]) / back, back
        if middle:
            yield inner, f"level of {middle}", (p[inner][1] - p[middle][1]) / back, back
    yield "GV20", "above the ears", (p["GV20"][2] - p["TE20"][2]) / back, back
    names = list(HEAD)
    steps = [np.linalg.norm(p[b] - p[a]) for a, b in zip(names, names[1:])]
    cun = sum(steps) / (HEAD[names[-1]] - HEAD[names[0]])
    for name, at in zip(names[1:], np.cumsum(steps)):
        yield name, "along the head", at / cun + HEAD[names[0]] - HEAD[name], cun


if __name__ == "__main__":
    measured = set()
    for sex, p in MODELS.items():
        rows = list(measure(p, SKIN[sex]))
        measured |= {r[0] for r in rows}
        off = [r for r in rows if abs(r[2]) > LIMIT_CUN]
        errors = np.array([abs(r[2] * r[3]) for r in rows])
        print(f"{sex}: {len(rows)} measurements, {len(off)} over {LIMIT_CUN} cun, median {np.median(errors):.1f} mm, worst {errors.max():.1f} mm")
        for code, what, error, cun in rows if "--all" in sys.argv else off:
            print(f"  {code:5} {what:18} {error:+.2f} cun {error * cun:+.0f} mm")
    print(f"{len(measured)} of {len(codes)} points have a proportion that can be measured")
