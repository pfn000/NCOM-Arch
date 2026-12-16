-- NCOM Arch • one adaptive material for Hyprland + the Noctalia shell.
-- The compositor samples what is behind translucent surfaces at render time.
-- No Noctalia files, wallpaper, keybindings, applications, or layout are edited.
local glass = {
    enabled = true,
    variant = "acrylic",
    size = 3,
    passes = 1,
    vibrancy = 0.0,
    new_optimizations = false,
    xray = false,
    acrylic = {
        refraction = 32.0,
        bulb = 56.0,
        clarity = 0.96,
        aberration = 0.0, -- no colored fringe
        tint = "rgba(ffffff00)", -- clear lens, without a gray or tinted fill
    },
}

hl.config({
    general = {
        border_size = 0, -- no drawn rim; let the compositor lens carry the edge
        col = {
            active_border = "rgba(00000000)",
            inactive_border = "rgba(00000000)",
        },
    },
    decoration = {
        rounding = 24,
        rounding_power = 2.6,
        -- Keep application pixels sharp. Acrylic refracts only through intentional alpha.
        active_opacity = 1.0,
        inactive_opacity = 1.0,
        fullscreen_opacity = 1.0,
        shadow = {
            enabled = true,
            range = 36,
            render_power = 4,
            sharp = false,
            scale = 1.0,
            offset = { 0, 10 },
            color = "rgba(0a09084d)",
            color_inactive = "rgba(0a09082a)",
        },
        blur = glass,
    },
})

hl.layer_rule({
    name = "ncom-arch-noctalia-glass",
    match = { namespace = "^noctalia-(bar-.+|notification|dock|panel|attached-panel|osd|window-switcher)$" },
    blur = true,
    blur_popups = true,
    -- Noctalia uses a rounded mask in a screen-width layer; keep margins clear.
    ignore_alpha = 0.5,
})

hl.layer_rule({
    name = "ncom-arch-overlay-glass",
    match = { namespace = "^ncom-arch-.*$" },
    blur = true,
    blur_popups = true,
    -- Transparent overlay pixels must not blur the whole screen.
    ignore_alpha = 0.2,
    no_anim = true,
})

hl.on("hyprland.start", function()
    hl.exec_cmd([=[sh -c 'if [ -x "$HOME/.local/bin/ncom-arch-session-start" ]; then exec "$HOME/.local/bin/ncom-arch-session-start"; elif command -v ncom-arch-session-start >/dev/null 2>&1; then exec ncom-arch-session-start; fi']=])
end)

return true
