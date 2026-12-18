#!/bin/bash
# Load hyprliquid with retry, then apply glass layer rules. Flag only on success.
FLAG="/run/user/$(id -u)/ncom-liquid-${HYPRLAND_INSTANCE_SIGNATURE:-boot}"
[ -f "$FLAG" ] && hyprctl plugin list 2>/dev/null | grep -q hyprliquid && exit 0
for i in $(seq 1 30); do
  hyprctl plugin load /home/saidie/.local/lib/ncom/libhyprliquid.so >/dev/null 2>&1
  if hyprctl plugin list 2>/dev/null | grep -q hyprliquid; then break; fi
  sleep 1
done
hyprctl plugin list 2>/dev/null | grep -q hyprliquid || exit 1
for ns in ncom-browser-chrome ncom-bar noctalia-bar-default noctalia-dock noctalia-notification ouijaboard ncom-shell-bar ncom-shell-dock; do
  hyprctl eval "hl.layer_rule({ name = \"ncom-glass-$ns\", match = { namespace = \"$ns\" }, blur = true, [\"hyprliquid:effect\"] = \"liquid_glass\", [\"hyprliquid:corner_radius\"] = 24, [\"hyprliquid:highlight_style\"] = 4, [\"hyprliquid:glass_dispersion\"] = true, [\"hyprliquid:vdf_map_mode\"] = 1, [\"hyprliquid:vdf_map_update_policy\"] = \"onchange\" })" >/dev/null 2>&1
done
# Dial glass band (2026-12-18): real compositor refraction, radius ~half band width.
hyprctl eval "hl.layer_rule({ name = \"ncom-glass-ncom-dial-glass\", match = { namespace = \"ncom-dial-glass\" }, blur = true, [\"hyprliquid:effect\"] = \"liquid_glass\", [\"hyprliquid:corner_radius\"] = 8, [\"hyprliquid:highlight_style\"] = 4, [\"hyprliquid:glass_dispersion\"] = true, [\"hyprliquid:vdf_map_mode\"] = 1, [\"hyprliquid:vdf_map_update_policy\"] = \"onchange\" })" >/dev/null 2>&1
hyprctl eval "hl.layer_rule({ name = \"ncom-glass-ncom-popover-glass\", match = { namespace = \"ncom-popover-glass\" }, blur = true, [\"hyprliquid:effect\"] = \"liquid_glass\", [\"hyprliquid:corner_radius\"] = 24, [\"hyprliquid:highlight_style\"] = 4, [\"hyprliquid:glass_dispersion\"] = true, [\"hyprliquid:vdf_map_mode\"] = 1, [\"hyprliquid:vdf_map_update_policy\"] = \"onchange\" })" >/dev/null 2>&1
# Launcher fullscreen: acrylic frost, NOT liquid_glass refraction (2026-12-12:
# clear refraction blended browser text sharp through tiles at any scrim alpha).
hyprctl eval "hl.layer_rule({ name = \"ncom-launcher-acrylic\", match = { namespace = \"ncom-launcher\" }, blur = true, [\"hyprliquid:effect\"] = \"acrylic\", [\"hyprliquid:color_scheme\"] = \"dark\", [\"hyprliquid:tint_color\"] = \"0xcc0a1220\", [\"hyprliquid:brightness\"] = 0.6 })" >/dev/null 2>&1
# Browser chrome + Store window glass (2026-12-13 compositor route)
for cls in ncom-browser-kt ncom-store-kt; do
  hyprctl eval "hl.window_rule({ name = \"ncom-glass-$cls\", match = { class = \"$cls\" }, [\"hyprliquid:effect\"] = \"liquid_glass\", [\"hyprliquid:rounding_lua\"] = 24, [\"hyprliquid:highlight_style\"] = 4, [\"hyprliquid:glass_dispersion\"] = true, [\"hyprliquid:vdf_map_mode\"] = 1, [\"hyprliquid:vdf_map_update_policy\"] = \"onchange\" })" >/dev/null 2>&1
done
hyprctl eval 'hl.config({ plugin = { hyprliquid = { glass_ior = 1.12, glass_thickness = 700 } } })' >/dev/null 2>&1
touch "$FLAG"
