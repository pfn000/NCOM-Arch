#!/usr/bin/env python3
"""Compare two frames cell-by-cell; box the changed regions.

Usage: frame-diff.py before.jpg after.jpg [annotated-out.jpg]
Exit 0: no significant change. Exit 1: changed cells listed.
"""
import sys
from PIL import Image, ImageDraw

COLS, ROWS = 8, 6
THRESHOLD = 6.0  # mean absolute per-channel difference

def main():
    if len(sys.argv) < 3:
        print(__doc__); return 2
    before = Image.open(sys.argv[1]).convert("RGB")
    after = Image.open(sys.argv[2]).convert("RGB")
    out_path = sys.argv[3] if len(sys.argv) > 3 else "frame-diff-out.jpg"
    if before.size != after.size:
        after = after.resize(before.size)
    w, h = before.size
    cw, ch = w / COLS, h / ROWS
    bp, ap = before.load(), after.load()
    changed = []
    step = 4  # sample every 4th pixel for speed
    for r in range(ROWS):
        for c in range(COLS):
            total, n = 0.0, 0
            for y in range(int(r*ch), int((r+1)*ch), step):
                for x in range(int(c*cw), int((c+1)*cw), step):
                    b, a = bp[x, y], ap[x, y]
                    total += (abs(a[0]-b[0]) + abs(a[1]-b[1]) + abs(a[2]-b[2])) / 3
                    n += 1
            mean = total / max(n, 1)
            if mean > THRESHOLD:
                changed.append((c, r, round(mean, 1)))
    annotated = after.copy()
    d = ImageDraw.Draw(annotated)
    for c, r, mean in changed:
        d.rectangle([c*cw+2, r*ch+2, (c+1)*cw-2, (r+1)*ch-2], outline=(255, 79, 216), width=3)
        d.text((c*cw+6, r*ch+4), f"{mean}", fill=(255, 79, 216))
    annotated.save(out_path, quality=85)
    if changed:
        print(f"CHANGED {len(changed)} cell(s) -> {out_path}")
        for c, r, mean in changed:
            print(f"  cell col={c} row={r} x~{int((c+0.5)*100/COLS)}% y~{int((r+0.5)*100/ROWS)}% mean-diff={mean}")
        return 1
    print(f"NO SIGNIFICANT CHANGE -> {out_path}")
    return 0

if __name__ == "__main__":
    sys.exit(main())
