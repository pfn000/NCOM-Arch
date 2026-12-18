#!/usr/bin/env python3
"""Runtime window-geometry persistence without editing hyprland.lua.
hyprland.lua edit = plugin-reload segfault risk (2026-12-10), so geometry
that differs from lua rules is reapplied at runtime: on login (systemd user
service) and polled, so fresh launches land right. Supervised lua edit is
the permanent route; this is the safe bridge until Saidie supervises it.
Targets: phone 390x660@(956,96) below bar; hub (403,64); launcher acrylic.

Store/phone overlap (2026-12-12): Store tiles full-width (20,56 1326x692)
and the floating phone (956,96 390x660) lands on top of it, clipping the
search pill and right-hand cards; it returned on every relaunch because
Store had no geometry rule at all. Fix, transition-only so a manual drag
is never fought: when Store is newly seen overlapping the phone, or the
phone newly appears over Store, float Store into the left zone
(20,56 920x692, 16px gap to the phone at x=956). When the phone closes
and Store is still exactly where this script put it, restore full width
(20,56 1326x692). Relaunching either window re-triggers the fix.
"""
import json, os, subprocess, time
RUNTIME="/run/user/1000"
def env():
    e=dict(os.environ); e["XDG_RUNTIME_DIR"]=RUNTIME
    try: e["HYPRLAND_INSTANCE_SIGNATURE"]=os.listdir(RUNTIME+"/hypr")[0]
    except Exception: e["HYPRLAND_INSTANCE_SIGNATURE"]=""
    return e
def hyprctl(*a):
    return subprocess.run(["hyprctl",*a],capture_output=True,text=True,env=env(),timeout=10)
def apply_rules():
    # dead-space fix 2026-12-18: gaps_out 20 -> 8 (Saidie gripe); lua edit avoided (plugin reload segfault)
    hyprctl("eval","hl.config({ general = { gaps_out = 8 } })")
    hyprctl("eval","hl.layer_rule({ name = \"ncom-launcher-acrylic\", match = { namespace = \"ncom-launcher\" }, blur = true, [\"hyprliquid:effect\"] = \"acrylic\", [\"hyprliquid:color_scheme\"] = \"dark\", [\"hyprliquid:tint_color\"] = \"0xcc0a1220\", [\"hyprliquid:brightness\"] = 0.6 })")
TARGETS={"OuijaBoard Phone":(956,96,390,660),"OuijaBoard":(403,64,560,700)}
STORE_LEFT=(20,56,920,692)    # beside phone, 16px gap
STORE_FULL=(20,56,1326,692)   # as tiled originally
def dispatch(addr,body):
    hyprctl("eval",f"for _,win in ipairs(hl.get_windows()) do if win.address==\"{addr}\" then hl.dispatch({body}) end end")
def set_geometry(c,x,y,w,h):
    addr=c["address"]
    if not c.get("floating"):
        dispatch(addr,"hl.dsp.window.float({window=win})")
        time.sleep(0.3)
    # resize is center-anchored in Hyprland: resize first, then move
    dispatch(addr,f"hl.dsp.window.resize({{x={w},y={h},window=win}})")
    dispatch(addr,f"hl.dsp.window.move({{x={x},y={y},window=win}})")
def overlaps(a,b):
    ax,ay=a["at"]; aw,ah=a["size"]; bx,by=b["at"]; bw,bh=b["size"]
    return ax<bx+bw and bx<ax+aw and ay<by+bh and by<ay+ah
_state={"seen_store":set(),"prev_phone":None,"shrunk_addr":None}
def fix_geometry():
    try: clients=json.loads(hyprctl("clients","-j").stdout or "[]")
    except Exception: return
    for c in clients:
        t=TARGETS.get(c.get("title",""))
        if not t: continue
        x,y,w,h=t
        if c["at"]!=[x,y]:
            dispatch(c["address"],f"hl.dsp.window.move({{x={x},y={y},window=win}})")
        if c["size"]!=[w,h]:
            dispatch(c["address"],f"hl.dsp.window.resize({{x={w},y={h},window=win}})")
    store=next((c for c in clients if c.get("title")=="NCOM Store"),None)
    phone=next((c for c in clients if c.get("title")=="OuijaBoard Phone"),None)
    st=_state
    if store and phone and overlaps(store,phone):
        # act on relaunch transitions only, never fight a manual drag
        if store["address"] not in st["seen_store"] or st["prev_phone"] is not True:
            set_geometry(store,*STORE_LEFT)
            st["shrunk_addr"]=store["address"]
    elif store and not phone and st["prev_phone"] is True \
            and st["shrunk_addr"]==store["address"] \
            and store["at"]==[STORE_LEFT[0],STORE_LEFT[1]] \
            and store["size"]==[STORE_LEFT[2],STORE_LEFT[3]]:
        set_geometry(store,*STORE_FULL)
        st["shrunk_addr"]=None
    st["seen_store"]={store["address"]} if store else set()
    st["prev_phone"]=bool(phone)
if __name__=="__main__":
    apply_rules()
    while True:
        fix_geometry(); time.sleep(5)
