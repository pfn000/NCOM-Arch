use ncom_core::Rect;
use serde::{Deserialize, Serialize};

/// Hyprland 0.57.2 `eBlurType::BLUR_DUAL_KAWASE`.
pub const BLUR_DUAL_KAWASE: i64 = 0;
/// Hyprland 0.57.2 `eBlurType::BLUR_ACRYLIC` (Liquid Glass edge refraction).
pub const BLUR_ACRYLIC: i64 = 8;

/// Conservative coordinate and dimension bounds (logical pixels).
pub const COORD_MIN: f64 = -16384.0;
pub const COORD_MAX: f64 = 16384.0;
pub const SIZE_MIN_W: f64 = 80.0;
pub const SIZE_MIN_H: f64 = 60.0;
pub const SIZE_MAX: f64 = 16384.0;

/// Safe numeric bounds for Hyprland acrylic Liquid Glass parameters.
pub const REFRACTION_MIN: f64 = 0.0;
pub const REFRACTION_MAX: f64 = 128.0;
pub const BULB_MIN: f64 = 0.0;
pub const BULB_MAX: f64 = 256.0;

/// Tuned fallback defaults when Hyprland omits an option field.
pub const DEFAULT_REFRACTION: f64 = 36.0;
pub const DEFAULT_BULB: f64 = 48.0;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct RectDto {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl From<Rect> for RectDto {
    fn from(r: Rect) -> Self {
        Self {
            x: r.x,
            y: r.y,
            w: r.w,
            h: r.h,
        }
    }
}

impl From<RectDto> for Rect {
    fn from(r: RectDto) -> Self {
        Rect::new(r.x, r.y, r.w, r.h)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WindowInfo {
    pub address: String,
    pub title: String,
    pub app: String,
    pub rect: RectDto,
    pub monitor: i64,
    pub workspace: i64,
    pub focused: bool,
    pub floating: bool,
    pub pinned: bool,
    pub resizable: bool,
    pub fullscreen: bool,
    pub maximized: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MonitorInfo {
    pub id: i64,
    pub name: String,
    pub rect: RectDto,
    pub work_area: RectDto,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct GlassState {
    pub enabled: bool,
    pub shadow: bool,
    pub refraction: f64,
    pub bulb: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StateResponse {
    pub ok: bool,
    pub windows: Vec<WindowInfo>,
    pub minimized: Vec<WindowInfo>,
    pub monitors: Vec<MonitorInfo>,
    pub theme: String,
    pub glass: GlassState,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SimpleOkResponse {
    pub ok: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ErrorResponse {
    pub ok: bool,
    pub error: String,
}

impl ErrorResponse {
    pub fn new(error: impl Into<String>) -> Self {
        Self {
            ok: false,
            error: error.into(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SnapEdge {
    Top,
    Left,
    Right,
    Bottom,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(tag = "op")]
pub enum OverlayRequest {
    GetState,
    Focus {
        address: String,
    },
    Close {
        address: String,
    },
    Minimize {
        address: String,
    },
    Maximize {
        address: String,
    },
    Restore {
        address: String,
    },
    Snap {
        address: String,
        edge: SnapEdge,
    },
    InsertBetween {
        address: String,
        before: String,
        after: String,
        vertical: bool,
    },
    Move {
        address: String,
        x: f64,
        y: f64,
    },
    Resize {
        address: String,
        w: f64,
        h: f64,
    },
    ToggleFloat {
        address: String,
    },
    TogglePin {
        address: String,
    },
    SetGlass {
        #[serde(default)]
        enabled: Option<bool>,
        #[serde(default)]
        shadow: Option<bool>,
        #[serde(default)]
        refraction: Option<f64>,
        #[serde(default)]
        bulb: Option<f64>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToggleAction {
    Toggle,
    Enable,
    Disable,
}

impl ToggleAction {
    pub fn as_lua_str(self) -> &'static str {
        match self {
            ToggleAction::Toggle => "toggle",
            ToggleAction::Enable => "enable",
            ToggleAction::Disable => "disable",
        }
    }
}

/// Strict Hyprland window address validator: `0x` followed by 1..=16 ASCII hex digits.
/// Prevents any arbitrary Lua or command token injection.
pub fn validate_address(address: &str) -> Result<&str, String> {
    let Some(hex) = address.strip_prefix("0x") else {
        return Err(format!("Malformed window address: {address:?}"));
    };
    if hex.is_empty() || hex.len() > 16 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!("Malformed window address: {address:?}"));
    }
    Ok(address)
}

pub fn validate_coord(name: &str, value: f64) -> Result<i64, String> {
    if !value.is_finite() {
        return Err(format!("Invalid non-finite coordinate {name}"));
    }
    Ok(value.clamp(COORD_MIN, COORD_MAX).round() as i64)
}

pub fn validate_size(name: &str, value: f64, min: f64) -> Result<i64, String> {
    if !value.is_finite() || value <= 0.0 {
        return Err(format!("Invalid dimension {name}: must be finite and > 0"));
    }
    Ok(value.clamp(min, SIZE_MAX).round() as i64)
}

pub fn validate_glass_float(name: &str, value: f64, min: f64, max: f64) -> Result<f64, String> {
    if !value.is_finite() {
        return Err(format!("Invalid non-finite {name} value"));
    }
    Ok(value.clamp(min, max))
}

/// Hyprland 0.57.2 Lua dispatcher builders — every token is either a static literal,
/// strictly validated hex address, or clamped finite number.
pub fn lua_focus(address: &str) -> Result<String, String> {
    let addr = validate_address(address)?;
    Ok(format!(
        r#"dispatch hl.dsp.focus({{ window = "address:{addr}" }})"#
    ))
}

pub fn lua_close(address: &str) -> Result<String, String> {
    let addr = validate_address(address)?;
    Ok(format!(
        r#"dispatch hl.dsp.window.close({{ window = "address:{addr}" }})"#
    ))
}

pub fn lua_float(address: &str, action: ToggleAction) -> Result<String, String> {
    let addr = validate_address(address)?;
    let act = action.as_lua_str();
    Ok(format!(
        r#"dispatch hl.dsp.window.float({{ action = "{act}", window = "address:{addr}" }})"#
    ))
}

pub fn lua_pin(address: &str, action: ToggleAction) -> Result<String, String> {
    let addr = validate_address(address)?;
    let act = action.as_lua_str();
    Ok(format!(
        r#"dispatch hl.dsp.window.pin({{ action = "{act}", window = "address:{addr}" }})"#
    ))
}

pub fn lua_move_xy(address: &str, x: f64, y: f64) -> Result<String, String> {
    let addr = validate_address(address)?;
    let xi = validate_coord("x", x)?;
    let yi = validate_coord("y", y)?;
    Ok(format!(
        r#"dispatch hl.dsp.window.move({{ x = {xi}, y = {yi}, relative = false, window = "address:{addr}" }})"#
    ))
}

pub fn lua_resize_wh(address: &str, w: f64, h: f64) -> Result<String, String> {
    let addr = validate_address(address)?;
    let wi = validate_size("w", w, SIZE_MIN_W)?;
    let hi = validate_size("h", h, SIZE_MIN_H)?;
    Ok(format!(
        r#"dispatch hl.dsp.window.resize({{ x = {wi}, y = {hi}, relative = false, window = "address:{addr}" }})"#
    ))
}

/// Dwindle preselect: the next window tiled into the focused window's
/// node lands on the given side ("l"/"r"/"u"/"d"). Used by
/// InsertBetween so the inserted window splits the `after` neighbor.
pub fn lua_layout_preselect(dir: &str) -> Result<String, String> {
    if !matches!(dir, "l" | "r" | "u" | "d") {
        return Err(format!("Invalid preselect direction: {dir:?}"));
    }
    Ok(format!(r#"dispatch hl.dsp.layout("preselect {dir}")"#))
}

pub fn lua_move_to_minimized(address: &str) -> Result<String, String> {
    let addr = validate_address(address)?;
    Ok(format!(
        r#"dispatch hl.dsp.window.move({{ workspace = "special:minimized", follow = false, window = "address:{addr}" }})"#
    ))
}

pub fn lua_move_to_workspace_id(address: &str, workspace_id: i64) -> Result<String, String> {
    let addr = validate_address(address)?;
    if workspace_id <= 0 || workspace_id > 10_000 {
        return Err(format!("Invalid restore workspace ID: {workspace_id}"));
    }
    Ok(format!(
        r#"dispatch hl.dsp.window.move({{ workspace = {workspace_id}, follow = false, window = "address:{addr}" }})"#
    ))
}

pub fn lua_unmaximize_fullscreen(address: &str) -> Result<String, String> {
    let addr = validate_address(address)?;
    Ok(format!(
        r#"dispatch hl.dsp.window.fullscreen({{ mode = 1, action = "disable", window = "address:{addr}" }})"#
    ))
}

/// Builds a strict numeric/boolean `eval hl.config(...)` call for `SetGlass`.
/// Switches blur variant between 8 (`BLUR_ACRYLIC`) and 0 (`BLUR_DUAL_KAWASE`)
/// without turning off Noctalia's blur entirely.
pub fn lua_set_glass(
    enabled: Option<bool>,
    shadow: Option<bool>,
    refraction: Option<f64>,
    bulb: Option<f64>,
) -> Result<Option<String>, String> {
    let mut blur_fields: Vec<String> = Vec::new();
    let mut acrylic_fields: Vec<String> = Vec::new();
    let mut dec_fields: Vec<String> = Vec::new();

    if let Some(en) = enabled {
        if en {
            blur_fields.push("enabled = true".into());
            blur_fields.push(format!("variant = {BLUR_ACRYLIC}"));
        } else {
            blur_fields.push(format!("variant = {BLUR_DUAL_KAWASE}"));
        }
    }

    if let Some(r) = refraction {
        let clamped = validate_glass_float("refraction", r, REFRACTION_MIN, REFRACTION_MAX)?;
        acrylic_fields.push(format!("refraction = {clamped:.3}"));
    }

    if let Some(b) = bulb {
        let clamped = validate_glass_float("bulb", b, BULB_MIN, BULB_MAX)?;
        acrylic_fields.push(format!("bulb = {clamped:.3}"));
    }

    if !acrylic_fields.is_empty() {
        blur_fields.push(format!("acrylic = {{ {} }}", acrylic_fields.join(", ")));
    }

    if !blur_fields.is_empty() {
        dec_fields.push(format!("blur = {{ {} }}", blur_fields.join(", ")));
    }

    if let Some(sh) = shadow {
        dec_fields.push(format!("shadow = {{ enabled = {sh} }}"));
    }

    if dec_fields.is_empty() {
        return Ok(None);
    }

    Ok(Some(format!(
        "eval hl.config({{ decoration = {{ {} }} }})",
        dec_fields.join(", ")
    )))
}
