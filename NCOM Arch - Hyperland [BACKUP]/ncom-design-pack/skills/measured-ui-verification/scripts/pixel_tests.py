#!/usr/bin/env python3
"""Pixel-test judge for ncom-files glass folders, from MEASURED-SPEC.md (2026-12-11).
Usage: pixel_tests.py <frame.png|jpg> [boxes.json]
Exit 0 = all tests pass, 1 = any fail. Prints PASS/FAIL per test with measured numbers.
Boxes are normalized (x0,y0,x1,y1) per folder card; defaults match the kotlin5 frame (1366x768).
For a new frame at a different layout, pass a boxes.json with the same keys.
"""
import json, sys, colorsys
from PIL import Image
import statistics

DEFAULT_BOXES = {
  # measured off ncom-files-kotlin5.jpg, 1366x768
  "Pictures":  [0.039, 0.211, 0.335, 0.552],
  "Downloads": [0.354, 0.211, 0.650, 0.552],
  "Documents": [0.669, 0.211, 0.965, 0.552],
}
COUNTS = {"Pictures": 3, "Downloads": 5, "Documents": 0}

def median_rgb(img, box, fx0, fy0, fx1, fy1):
    W,H = img.size
    x0,y0,x1,y1 = box
    px0,py0 = int((x0+(x1-x0)*fx0)*W), int((y0+(y1-y0)*fy0)*H)
    px1,py1 = int((x0+(x1-x0)*fx1)*W), int((y0+(y1-y0)*fy1)*H)
    crop = img.crop((px0,py0,max(px1,px0+1),max(py1,py0+1))).convert("RGB")
    rs,gs,bs = [],[],[]
    for r,g,b in crop.getdata():
        rs.append(r); gs.append(g); bs.append(b)
    return (int(statistics.median(rs)), int(statistics.median(gs)), int(statistics.median(bs)))

def sat(rgb):
    r,g,b = [c/255 for c in rgb]
    return colorsys.rgb_to_hsv(r,g,b)[1]

def row_profile(img, box, fx0=0.1, fx1=0.9):
    """Mean luminance per row across the card's middle band."""
    W,H = img.size
    x0,y0,x1,y1 = box
    px0,px1 = int((x0+(x1-x0)*fx0)*W), int((x0+(x1-x0)*fx1)*W)
    py0,py1 = int(y0*H), int(y1*H)
    crop = img.crop((px0,py0,px1,py1)).convert("L")
    w,h = crop.size
    data = list(crop.getdata())
    return [sum(data[r*w:(r+1)*w])/w for r in range(h)]

def main():
    path = sys.argv[1]
    boxes = DEFAULT_BOXES
    if len(sys.argv) > 2:
        boxes = json.load(open(sys.argv[2]))
    img = Image.open(path)
    results = []

    # T1 hue bleed: Pictures sun (orange) must warm the frost under it
    sun = median_rgb(img, boxes["Pictures"], 0.38, 0.06, 0.62, 0.22)
    front = median_rgb(img, boxes["Pictures"], 0.38, 0.55, 0.62, 0.72)
    ok = (sun[0]-sun[2] > 50) and (front[0]-front[2] > 0)
    results.append(("T1 hue-bleed Pictures (front R>B under orange sun)", ok,
                    f"sun={sun} front={front} front R-B={front[0]-front[2]}"))

    # T2 neutral Downloads: white paper behind -> near-neutral frost, no fixed blue wash
    dfront = median_rgb(img, boxes["Downloads"], 0.38, 0.55, 0.62, 0.72)
    ok = abs(dfront[0]-dfront[2]) <= 20 and sat(dfront) < 0.20
    results.append(("T2 neutral Downloads (no fixed blue tint)", ok,
                    f"front={dfront} |R-B|={abs(dfront[0]-dfront[2])} sat={sat(dfront):.2f}"))

    # T3 hairline / white-card edge: a straight 1px line (local extremum vs
    # rows +-3, same sign both sides) at one consistent y across >50% of a
    # card's columns, in the 28-48% height band. A natural horizon is a step,
    # not an extremum that returns, so it does not trigger this.
    from collections import Counter
    hairline = False; worst = 0.0; worst_desc = ""
    gray = img.convert("L")
    W,H = img.size
    for name, box in boxes.items():
        x0,y0,x1,y1 = box
        c = gray.crop((int((x0+(x1-x0)*0.08)*W), int(y0*H), int((x0+(x1-x0)*0.92)*W), int(y1*H)))
        w,h = c.size; px = c.load(); hits = Counter()
        for x in range(w):
            col = [px[x,y] for y in range(h)]
            for i in range(int(h*0.28), int(h*0.48)):
                d1 = col[i]-col[i-3]; d2 = col[i]-col[i+3]
                if d1*d2 > 0 and min(abs(d1), abs(d2)) > 10:
                    hits[i//2] += 1; break
        if hits:
            row, n = hits.most_common(1)[0]
            frac = n/w
            if frac > worst:
                worst = frac; worst_desc = f"{name} y={row*2/h:.2f}"
            if frac > 0.50:
                hairline = True
    results.append(("T3 no hairline / white-card straight edge", not hairline,
                    f"strongest line coverage = {worst:.0%} of columns ({worst_desc}); fail if >50%"))

    # T4 hard folder silhouette: concentrated front-edge step on the left,
    # and the tab edge on the right sitting higher (shoulder rises to the tab)
    def edge_in(fx0, fx1):
        prof = row_profile(img, boxes["Pictures"], fx0=fx0, fx1=fx1)
        h = len(prof); best = (0.0, 0.0)
        for i in range(int(h*0.34), int(h*0.60)-3):
            s = abs(prof[i+3]-prof[i])
            if s > best[1]: best = (i/h, s)
        return best
    ly, ls = edge_in(0.05, 0.15)
    ry, rs = edge_in(0.85, 0.95)
    ok = ls > 20 and rs > 20 and ry < ly - 0.05
    results.append(("T4 hard folder silhouette (edge step>20 both sides, tab rises >5%)", ok,
                    f"left edge y={ly:.2f} step={ls:.1f}; right edge y={ry:.2f} step={rs:.1f}"))

    # T5 empty folder honesty: Documents has 0 items -> no white papers above the front
    paper = median_rgb(img, boxes["Documents"], 0.20, 0.10, 0.80, 0.30)
    lum = 0.299*paper[0]+0.587*paper[1]+0.114*paper[2]
    ok = lum < 170
    results.append(("T5 empty Documents shows no papers (zone lum<170)", ok,
                    f"paper-zone median={paper} lum={lum:.0f}"))

    # T6 hue zones inside the Pictures frost: centre (under the sun) must read
    # warmer than the left (under dark mountain), zone by zone like her pick
    centre = median_rgb(img, boxes["Pictures"], 0.38, 0.55, 0.62, 0.72)
    left = median_rgb(img, boxes["Pictures"], 0.08, 0.55, 0.25, 0.72)
    zone = (centre[0]-centre[2]) - (left[0]-left[2])
    ok = zone > 10
    results.append(("T6 hue zones in frost (centre warmer than left by >10)", ok,
                    f"centre={centre} left={left} warm-zone delta={zone}"))

    allpass = True
    for name, ok, detail in results:
        print(f"{'PASS' if ok else 'FAIL'}  {name}\n      {detail}")
        allpass = allpass and ok
    print("VERDICT:", "ALL PASS" if allpass else "FAILURES PRESENT")
    sys.exit(0 if allpass else 1)

if __name__ == "__main__":
    main()
