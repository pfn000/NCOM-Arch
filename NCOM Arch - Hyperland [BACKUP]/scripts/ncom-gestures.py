#!/usr/bin/env python3
"""ncom-gestures v2 (2026-12-11 track L): three-finger swipe up OPENS the
NCOM launcher, three-finger swipe down CLOSES it. Reads ELAN touchpad MT
slots from evdev (passive; Hyprland/libinput still see the same events).

Measured device (ELAN07BA:00 04F3:3276 Touchpad, /dev/input/event10):
  ABS_MT_SLOT 0..4 (5 contacts), ABS_MT_POSITION_X 0..3831,
  ABS_MT_POSITION_Y 0..2424, resolution 31 units/mm
  => pad 123.6 x 78.2 mm. BTN_TOOL_TRIPLETAP present. No touchscreen.
Thresholds (tunable, her hand is the verdict -- synthetic proof does
not transfer): centroid travel >= 450 units (14.5 mm) within 700 ms,
|dx| <= 0.6*|dy| (vertical-dominant; Hyprland owns 3-finger horizontal
workspace swipe), fire once per contact set, 800 ms cooldown.
"""
import subprocess
import sys
import time

THRESHOLD = 450        # ABS units of centroid travel (14.5 mm @31/mm)
MAX_MS = 700           # swipe must complete within this window
COOLDOWN = 0.8
OPEN_CMD = ["/home/saidie/bin/ncom-launcher-open.sh"]
CLOSE_CMD = ["pkill", "-x", "ncom-launcher"]


class Detector:
    """Pure state machine: feed (type, code, value, t_seconds).
    Returns 'open', 'close', or None. Codes are evdev ecodes ints;
    constants duplicated so --selftest needs no evdev device."""
    EV_SYN, EV_ABS = 0, 3
    SYN_REPORT, SYN_DROPPED = 0, 3
    ABS_MT_SLOT, ABS_MT_POSITION_X, ABS_MT_POSITION_Y, ABS_MT_TRACKING_ID = 47, 53, 54, 57

    def __init__(self):
        self.slots = {}        # slot -> [x, y, known_x, known_y]
        self.cur = 0
        self.start = None      # (cx, cy, t)
        self.fired = False
        self.last_fire = -1e9

    def _centroid(self):
        pts = [(s[0], s[1]) for s in self.slots.values() if s[2] and s[3]]
        if len(pts) < 3 or len(pts) != len(self.slots):
            return None
        return (sum(p[0] for p in pts) / len(pts),
                sum(p[1] for p in pts) / len(pts))

    def feed(self, etype, code, value, t):
        if etype == self.EV_ABS:
            if code == self.ABS_MT_SLOT:
                self.cur = value
            elif code == self.ABS_MT_TRACKING_ID:
                if value == -1:
                    self.slots.pop(self.cur, None)
                else:
                    self.slots.setdefault(self.cur, [0, 0, False, False])
            elif code == self.ABS_MT_POSITION_X:
                s = self.slots.setdefault(self.cur, [0, 0, False, False])
                s[0], s[2] = value, True
            elif code == self.ABS_MT_POSITION_Y:
                s = self.slots.setdefault(self.cur, [0, 0, False, False])
                s[1], s[3] = value, True
            return None
        if etype == self.EV_SYN and code == self.SYN_DROPPED:
            self.slots.clear(); self.start = None; self.fired = False
            return None
        if etype != self.EV_SYN or code != self.SYN_REPORT:
            return None
        c = self._centroid()
        if c is None:
            if len(self.slots) < 3:
                self.start = None; self.fired = False
            return None
        if self.start is None:
            self.start = (c[0], c[1], t); self.fired = False
            return None
        if self.fired:
            return None
        dx, dy = c[0] - self.start[0], c[1] - self.start[1]
        dt_ms = (t - self.start[2]) * 1000.0
        if dt_ms > MAX_MS:
            # slow drift: re-anchor so a later fast swipe can still fire
            self.start = (c[0], c[1], t)
            return None
        if abs(dy) >= THRESHOLD and abs(dx) <= 0.6 * abs(dy) \
                and t - self.last_fire > COOLDOWN:
            self.fired = True; self.last_fire = t
            return "open" if dy < 0 else "close"
        return None


def find_touchpad():
    import evdev
    for path in sorted(evdev.list_devices()):
        try:
            d = evdev.InputDevice(path)
        except Exception:
            continue
        caps = d.capabilities()
        abs_codes = [c for c, _ in caps.get(3, [])]
        if "Touchpad" in d.name and 47 in abs_codes:
            return d
    return evdev.InputDevice("/dev/input/event10")


def main():
    import evdev
    dev = find_touchpad()
    print(f"ncom-gestures v2 on {dev.path} {dev.name}", flush=True)
    det = Detector()
    for ev in dev.read_loop():
        action = det.feed(ev.type, ev.code, ev.value, time.monotonic())
        if action == "open":
            subprocess.Popen(OPEN_CMD)
        elif action == "close":
            subprocess.Popen(CLOSE_CMD)


def _stream(det, fingers, dy_total, dx_total=0, steps=10, dt=0.03, t0=0.0):
    """Synthetic contact stream; returns list of actions fired."""
    out = []
    base = [(1000 + i * 600, 1500) for i in range(fingers)]
    def frame(t, dx, dy):
        for i, (bx, by) in enumerate(base):
            det.feed(3, 47, i, t)
            if dx == 0 and dy == 0:
                det.feed(3, 57, 100 + i, t)
            det.feed(3, 53, int(bx + dx), t)
            det.feed(3, 54, int(by + dy), t)
        a = det.feed(0, 0, 0, t)
        if a: out.append(a)
    frame(t0, 0, 0)
    for s in range(1, steps + 1):
        frame(t0 + s * dt, dx_total * s / steps, dy_total * s / steps)
    for i in range(fingers):
        det.feed(3, 47, i, t0 + 1); det.feed(3, 57, -1, t0 + 1)
    det.feed(0, 0, 0, t0 + 1)
    return out


def selftest():
    cases = [
        ("3-finger up 600u/300ms -> open", _stream(Detector(), 3, -600), ["open"]),
        ("3-finger down 600u -> close", _stream(Detector(), 3, 600), ["close"]),
        ("2-finger up -> none", _stream(Detector(), 2, -600), []),
        ("3-finger horizontal -> none (Hyprland workspace)", _stream(Detector(), 3, -100, dx_total=700), []),
        ("3-finger small drift 200u -> none", _stream(Detector(), 3, -200), []),
        ("3-finger slow 600u/2s -> none", _stream(Detector(), 3, -600, steps=20, dt=0.1), []),
        ("4-finger up -> open", _stream(Detector(), 4, -600), ["open"]),
    ]
    ok = True
    for name, got, want in cases:
        status = "PASS" if got == want else "FAIL"
        if got != want: ok = False
        print(f"{status} {name}: got={got} want={want}")
    print("SELFTEST", "PASS" if ok else "FAIL")
    return 0 if ok else 1


if __name__ == "__main__":
    if "--selftest" in sys.argv:
        sys.exit(selftest())
    main()
