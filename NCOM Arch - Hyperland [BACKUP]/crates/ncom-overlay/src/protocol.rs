//! Exact Unix socket JSON ABI shared with `ncom-hyprland`.
//!
//! Wire format: one newline-terminated JSON object per Unix stream connection
//! (EOF is also accepted by the bridge).

use ncom_core::geometry::{Point, Rect};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RectF {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl RectF {
    pub const fn new(x: f64, y: f64, w: f64, h: f64) -> Self {
        Self { x, y, w, h }
    }

    pub fn to_core(self) -> Rect {
        Rect::new(self.x, self.y, self.w, self.h)
    }

    pub fn right(self) -> f64 {
        self.x + self.w
    }

    pub fn bottom(self) -> f64 {
        self.y + self.h
    }

    pub fn inflate(self, dx: f64, dy: f64) -> RectF {
        RectF::new(self.x - dx, self.y - dy, self.w + dx * 2.0, self.h + dy * 2.0)
    }

    pub fn center(self) -> Point {
        Point::new(self.x + self.w * 0.5, self.y + self.h * 0.5)
    }

    pub fn contains(self, x: f64, y: f64) -> bool {
        x >= self.x && x < self.right() && y >= self.y && y < self.bottom()
    }

    #[allow(dead_code)]
    pub fn intersect(self, other: RectF) -> Option<RectF> {
        let x1 = self.x.max(other.x);
        let y1 = self.y.max(other.y);
        let x2 = self.right().min(other.right());
        let y2 = self.bottom().min(other.bottom());
        if x2 > x1 && y2 > y1 {
            Some(RectF::new(x1, y1, x2 - x1, y2 - y1))
        } else {
            None
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WindowInfo {
    pub address: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub app: String,
    pub rect: RectF,
    #[serde(default)]
    pub monitor: i64,
    #[serde(default)]
    pub workspace: i64,
    #[serde(default)]
    pub focused: bool,
    #[serde(default)]
    pub floating: bool,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default = "default_true")]
    pub resizable: bool,
    #[serde(default)]
    pub fullscreen: bool,
    #[serde(default)]
    pub maximized: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MonitorInfo {
    pub id: i64,
    #[serde(default)]
    pub name: String,
    pub rect: RectF,
    pub work_area: RectF,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    Light,
    #[default]
    Dark,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct GlassState {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_true")]
    pub shadow: bool,
    #[serde(default = "default_refraction")]
    pub refraction: f64,
    #[serde(default = "default_bulb")]
    pub bulb: f64,
}

fn default_refraction() -> f64 {
    0.55
}

fn default_bulb() -> f64 {
    0.25
}

impl Default for GlassState {
    fn default() -> Self {
        Self {
            enabled: true,
            shadow: true,
            refraction: default_refraction(),
            bulb: default_bulb(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BridgeState {
    pub windows: Vec<WindowInfo>,
    pub minimized: Vec<WindowInfo>,
    pub monitors: Vec<MonitorInfo>,
    pub theme: ThemeMode,
    pub glass: GlassState,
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op")]
pub enum BridgeRequest {
    GetState,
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
    Focus {
        address: String,
    },
    Snap {
        address: String,
        edge: SnapEdge,
    },
    /// Insert `address` into the tiling between tiled neighbors
    /// `before` and `after` (dwell-to-insert). `vertical` = neighbors
    /// are side by side (boundary is a vertical line).
    InsertBetween {
        address: String,
        before: String,
        after: String,
        vertical: bool,
    },
    ToggleFloat {
        address: String,
    },
    TogglePin {
        address: String,
    },
    SetGlass {
        #[serde(skip_serializing_if = "Option::is_none")]
        enabled: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        shadow: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        refraction: Option<f64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        bulb: Option<f64>,
    },
}

#[derive(Clone, Debug, Deserialize)]
pub struct StateResponse {
    pub ok: bool,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub windows: Vec<WindowInfo>,
    #[serde(default)]
    pub minimized: Vec<WindowInfo>,
    #[serde(default)]
    pub monitors: Vec<MonitorInfo>,
    #[serde(default)]
    pub theme: ThemeMode,
    #[serde(default)]
    pub glass: GlassState,
}

impl StateResponse {
    pub fn into_result(self) -> Result<BridgeState, String> {
        if self.ok {
            Ok(BridgeState {
                windows: self.windows,
                minimized: self.minimized,
                monitors: self.monitors,
                theme: self.theme,
                glass: self.glass,
            })
        } else {
            Err(self.error.unwrap_or_else(|| "bridge returned ok=false".into()))
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct ActionResponse {
    pub ok: bool,
    #[serde(default)]
    pub error: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_exact_bridge_abi() {
        let req = BridgeRequest::GetState;
        assert_eq!(serde_json::to_string(&req).unwrap(), r#"{"op":"GetState"}"#);

        let mv = BridgeRequest::Move {
            address: "0xabc".into(),
            x: 120.0,
            y: 48.0,
        };
        let v: serde_json::Value = serde_json::to_value(&mv).unwrap();
        assert_eq!(v["op"], "Move");
        assert_eq!(v["address"], "0xabc");
        assert_eq!(v["x"], 120.0);
        assert_eq!(v["y"], 48.0);

        let snap = BridgeRequest::Snap {
            address: "0xabc".into(),
            edge: SnapEdge::Left,
        };
        let v: serde_json::Value = serde_json::to_value(&snap).unwrap();
        assert_eq!(v["op"], "Snap");
        assert_eq!(v["edge"], "Left");

        let glass = BridgeRequest::SetGlass {
            enabled: Some(true),
            shadow: None,
            refraction: Some(0.75),
            bulb: None,
        };
        let s = serde_json::to_string(&glass).unwrap();
        assert!(s.contains(r#""op":"SetGlass""#));
        assert!(s.contains(r#""enabled":true"#));
        assert!(s.contains(r#""refraction":0.75"#));
        assert!(!s.contains("shadow"));
        assert!(!s.contains("bulb"));
    }

    #[test]
    fn parses_get_state_response() {
        let raw = r#"{
            "ok": true,
            "windows": [{
                "address": "0x1234",
                "title": "Notes",
                "app": "org.notes",
                "rect": {"x": 10, "y": 40, "w": 640, "h": 480},
                "monitor": 0,
                "workspace": 1,
                "focused": true,
                "floating": true,
                "pinned": false,
                "resizable": true,
                "fullscreen": false,
                "maximized": false
            }],
            "minimized": [],
            "monitors": [{
                "id": 0,
                "name": "eDP-1",
                "rect": {"x": 0, "y": 0, "w": 1366, "h": 768},
                "work_area": {"x": 0, "y": 34, "w": 1366, "h": 658}
            }],
            "theme": "light",
            "glass": {"enabled": true, "shadow": true, "refraction": 0.6, "bulb": 0.25}
        }"#;
        let parsed: StateResponse = serde_json::from_str(raw).unwrap();
        let st = parsed.into_result().unwrap();
        assert_eq!(st.theme, ThemeMode::Light);
        assert_eq!(st.windows.len(), 1);
        assert_eq!(st.monitors[0].work_area.y, 34.0);
        assert_eq!(st.glass.refraction, 0.6);
    }
}
