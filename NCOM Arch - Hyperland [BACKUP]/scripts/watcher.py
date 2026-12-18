#!/usr/bin/env python3
"""Corner-busy watcher: detect app buttons (e.g. browser tab-close X) in each
window's top-right corner zone from the jena-eyes frame, so NCOM chrome can
yield instead of overlapping real buttons. Writes {address: busy} JSON."""
import json, os, subprocess, time

EYES = "/run/user/1000/jena-eyes/latest.jpg"
OUT = "/run/user/1000/ncom-corner-busy.json"

def clients():
    sig = sorted(os.listdir("/run/user/1000/hypr"))[0]
    env = dict(os.environ, XDG_RUNTIME_DIR="/run/user/1000",
               HYPRLAND_INSTANCE_SIGNATURE=sig, WAYLAND_DISPLAY="wayland-1")
    r = subprocess.run(["hyprctl", "clients", "-j"], capture_output=True, text=True, env=env, timeout=5)
    return json.loads(r.stdout)

def zone_pixels(right, top):
    # zone: right-38..right-4, top+2..top+30 (tab-close X territory)
    x0 = max(0, right - 56); y0 = max(0, top + 2)
    w = max(1, right - 4 - x0); h = 28
    r = subprocess.run(["ffmpeg", "-v", "error", "-i", EYES, "-vf", f"crop={w}:{h}:{x0}:{y0}",
                        "-f", "rawvideo", "-pix_fmt", "rgb24", "-"],
                       capture_output=True, timeout=5)
    return r.stdout

def zone_busy_rect(x0, y0, w, h, block_thresh=26):
    r = subprocess.run(["ffmpeg", "-v", "error", "-i", EYES, "-vf", f"crop={w}:{h}:{x0}:{y0}",
                        "-f", "rawvideo", "-pix_fmt", "rgb24", "-"],
                       capture_output=True, timeout=5)
    raw = r.stdout
    if len(raw) < w * h * 3:
        return False
    lum = []
    red = 0
    for i in range(0, w * h * 3, 3):
        rr, g, b = raw[i], raw[i + 1], raw[i + 2]
        lum.append(0.299 * rr + 0.587 * g + 0.114 * b)
        if rr > 140 and rr - g > 55 and rr - b > 55:
            red += 1
    sl = sorted(lum)
    med = sl[len(sl) // 2]
    blocks = 0
    for by in range(0, h - 3, 4):
        for bx in range(0, w - 3, 4):
            vals = [lum[(by + dy) * w + bx + dx] for dy in range(4) for dx in range(4)]
            if abs(sum(vals) / 16 - med) > 22:
                blocks += 1
    return red > 45 or blocks >= block_thresh

def busy_in_zone(right, top):
    raw = zone_pixels(right, top)
    w = 52; h = 28
    if len(raw) < w * h * 3:
        return False
    x0 = right - 56; y0 = top + 2
    lum = []
    red = 0
    keep = []
    for yy in range(h):
        for xx in range(w):
            i = (yy * w + xx) * 3
            r, g, b = raw[i], raw[i + 1], raw[i + 2]
            lum.append(0.299 * r + 0.587 * g + 0.114 * b)
            sx = x0 + xx; sy = y0 + yy
            in_pill = (right - 66 <= sx <= right - 32) and (top + 2 <= sy <= top + 13)
            dx = sx - (right - 24); dy = sy - (top + 24)
            d2 = dx * dx + dy * dy
            in_arc = 120 <= d2 <= 560
            outside = (sx > right - 24 and sy < top + 24 and d2 > 576)
            keep.append(not (in_pill or in_arc or outside))
            if keep[-1] and r > 140 and r - g > 55 and r - b > 55:
                red += 1
    kept = [lum[i] for i in range(w * h) if keep[i]]
    if not kept:
        return False
    sl = sorted(kept)
    med = sl[len(sl) // 2]
    blocks = 0
    for by in range(0, h - 3, 4):
        for bx in range(0, w - 3, 4):
            vals = [lum[(by + dy) * w + bx + dx] for dy in range(4) for dx in range(4)
                    if keep[(by + dy) * w + bx + dx]]
            if len(vals) >= 8 and abs(sum(vals) / len(vals) - med) > 22:
                blocks += 1
    return red > 45 or blocks >= 26


def dots_zone_busy(x0, y0, dots_cx, top):
    w, h = 44, 20
    r = subprocess.run(["ffmpeg", "-v", "error", "-i", EYES, "-vf", f"crop={w}:{h}:{x0}:{y0}",
                        "-f", "rawvideo", "-pix_fmt", "rgb24", "-"],
                       capture_output=True, timeout=5)
    raw = r.stdout
    if len(raw) < w * h * 3:
        return False
    lum = []
    keep = []
    for yy in range(h):
        for xx in range(w):
            i = (yy * w + xx) * 3
            lum.append(0.299 * raw[i] + 0.587 * raw[i + 1] + 0.114 * raw[i + 2])
            sx = x0 + xx; sy = y0 + yy
            in_dots = False
            for off in (-9, 0, 9):
                ddx = sx - (dots_cx + off); ddy = sy - (top + 7)
                if ddx * ddx + ddy * ddy <= 36:
                    in_dots = True
            keep.append(not in_dots)
    kept = [lum[i] for i in range(w * h) if keep[i]]
    if not kept:
        return False
    sl = sorted(kept)
    med = sl[len(sl) // 2]
    blocks = 0
    for by in range(0, h - 3, 4):
        for bx in range(0, w - 3, 4):
            vals = [lum[(by + dy) * w + bx + dx] for dy in range(4) for dx in range(4)
                    if keep[(by + dy) * w + bx + dx]]
            if len(vals) >= 8 and abs(sum(vals) / len(vals) - med) > 22:
                blocks += 1
    return blocks >= 14

def main():
    while True:
        try:
            out = {}
            for c in clients():
                if c.get("pinned") or c["size"][0] < 220:
                    continue
                right = c["at"][0] + c["size"][0]
                top = c["at"][1]
                corner = busy_in_zone(right, top)
                # Dots candidates along the top edge: center, -46, +46, -92, +92.
                # A candidate is busy when app UI (tab text/buttons) fills it.
                cx = c["at"][0] + c["size"][0] // 2
                dots = []
                for dx in (0, -46, 46, -92, 92):
                    zx = max(0, cx + dx - 22)
                    dots.append(dots_zone_busy(zx, max(0, top + 3), cx + dx, top))
                out[c["address"]] = {"corner": corner, "dots": dots}
            tmp = OUT + ".tmp"
            with open(tmp, "w") as f:
                json.dump(out, f)
            os.replace(tmp, OUT)
        except Exception:
            pass
        time.sleep(1.0)

if __name__ == "__main__":
    main()
