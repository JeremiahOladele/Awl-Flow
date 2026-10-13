//! Strict startup configuration and explicit schema1 migration. Live reload is not implemented.
use awl_core::{BorderSpec, Edge, Gap};
use serde::Deserialize;
use std::{error::Error, io::Read, path::Path};
#[derive(Debug)]
pub struct Config {
    pub frame: Frame,
    pub theme: Theme,
    pub gaps: Vec<Gap>,
    pub migration: Option<String>,
    legacy_bar: Option<(Edge, f64)>,
}
#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Frame {
    pub border_thickness: f64,
    pub inner_corner_radius: f64,
    pub end_fillet: f64,
    pub merge_blend_radius: f64,
    pub snap_back_distance: f64,
    pub border_box_corner_radius: f64,
    pub window_margin: f64,
    pub window_smoothing: f64,
    pub window_corner_radius: f64,
    pub section_push_margin: f64,
    pub push_factor_60hz: f64,
    pub yield_to_taskbar: bool,
    pub reservation: String,
}
impl Default for Frame {
    fn default() -> Self {
        Self {
            border_thickness: 26.,
            inner_corner_radius: 28.,
            end_fillet: 20.,
            merge_blend_radius: 40.,
            snap_back_distance: 90.,
            border_box_corner_radius: 14.,
            window_margin: 14.,
            window_smoothing: 12.,
            window_corner_radius: 18.,
            section_push_margin: 14.,
            push_factor_60hz: 0.25,
            yield_to_taskbar: true,
            reservation: "none".into(),
        }
    }
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Theme {
    pub frame_color: String,
}
impl Default for Theme {
    fn default() -> Self {
        Self {
            frame_color: "#18252d".into(),
        }
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GapInput {
    center_pct: f64,
    width_pct: f64,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct V2 {
    schema_version: u32,
    #[serde(default)]
    frame: Frame,
    #[serde(default)]
    theme: Theme,
    #[serde(default, rename = "gap")]
    gaps: Vec<GapInput>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct V1 {
    schema_version: u32,
    frame: LegacyFrame,
    theme: Theme,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LegacyFrame {
    bar_edge: String,
    thickness: f64,
    bar_thickness: f64,
    radius: f64,
}
impl Config {
    pub fn load(path: Option<&Path>) -> Result<Self, Box<dyn Error>> {
        let text = match path {
            Some(p) => {
                let mut s = String::new();
                std::fs::File::open(p)?
                    .take(1024 * 1024 + 1)
                    .read_to_string(&mut s)?;
                s
            }
            None => include_str!("../../../config/awl.toml").to_owned(),
        };
        Self::parse(&text)
    }
    pub fn parse(text: &str) -> Result<Self, Box<dyn Error>> {
        if text.len() > 1024 * 1024 {
            return Err("config exceeds 1 MiB".into());
        }
        let value: toml::Value = toml::from_str(text)?;
        let version = value
            .get("schema_version")
            .and_then(|v| v.as_integer())
            .unwrap_or(1);
        let result = match version {
            1 => {
                // Versionless historical-style files are a reviewed new compatibility convention.
                let mut adjusted = value;
                if adjusted.get("schema_version").is_none() {
                    adjusted
                        .as_table_mut()
                        .ok_or("config is not a table")?
                        .insert("schema_version".into(), 1.into());
                }
                let old: V1 = adjusted.try_into()?;
                if old.schema_version != 1 {
                    return Err("invalid legacy version".into());
                }
                let edge = match old.frame.bar_edge.as_str() {
                    "top" => Edge::Top,
                    "right" => Edge::Right,
                    "bottom" => Edge::Bottom,
                    "left" => Edge::Left,
                    _ => return Err("invalid legacy bar_edge".into()),
                };
                if !old.frame.bar_thickness.is_finite()
                    || old.frame.bar_thickness < old.frame.thickness
                    || old.frame.bar_thickness > 256.
                {
                    return Err("invalid legacy bar_thickness".into());
                }
                let frame = Frame {
                    border_thickness: old.frame.thickness,
                    inner_corner_radius: old.frame.radius,
                    ..Frame::default()
                };
                let depth = old.frame.bar_thickness;
                Self {
                    frame,
                    theme: old.theme,
                    gaps: Vec::new(),
                    legacy_bar: Some((edge, depth)),
                    migration: Some(format!(
                        "schema1 -> schema2: thickness/radius preserved, {edge:?} full-edge geometric extension depth={depth}; section merge40/radius20 retained; smooth-union outline differs from1a; input file unchanged"
                    )),
                }
            }
            2 => {
                let parsed: V2 = value.try_into()?;
                if parsed.schema_version != 2 {
                    return Err("invalid schema version".into());
                }
                Self {
                    frame: parsed.frame,
                    theme: parsed.theme,
                    gaps: parsed
                        .gaps
                        .into_iter()
                        .map(|g| Gap {
                            center_pct: g.center_pct,
                            width_pct: g.width_pct,
                        })
                        .collect(),
                    migration: None,
                    legacy_bar: None,
                }
            }
            _ => return Err("unsupported schema_version".into()),
        };
        let f = &result.frame;
        if !f.border_thickness.is_finite()
            || (f.border_thickness <= 1. && result.legacy_bar.is_none())
            || f.border_thickness < 1.
            || f.border_thickness > 256.
        {
            return Err("border_thickness must be finite, >1 and <=256 DIPs".into());
        }
        for (name, v) in [
            ("inner_corner_radius", f.inner_corner_radius),
            ("end_fillet", f.end_fillet),
            ("merge_blend_radius", f.merge_blend_radius),
            ("snap_back_distance", f.snap_back_distance),
            ("border_box_corner_radius", f.border_box_corner_radius),
            ("window_margin", f.window_margin),
            ("window_smoothing", f.window_smoothing),
            ("window_corner_radius", f.window_corner_radius),
            ("section_push_margin", f.section_push_margin),
        ] {
            if !v.is_finite() || !(0. ..=512.).contains(&v) {
                return Err(format!("{name} must be finite and in0..512").into());
            }
        }
        if !f.push_factor_60hz.is_finite() || f.push_factor_60hz <= 0. || f.push_factor_60hz > 1. {
            return Err("push_factor_60hz must be finite and in(0,1]".into());
        }
        if f.reservation != "none" {
            return Err("only reservation=none is authorized".into());
        }
        if result.gaps.len() > 64 {
            return Err("at most64 gaps".into());
        }
        for g in &result.gaps {
            if !g.center_pct.is_finite()
                || !g.width_pct.is_finite()
                || !(0. ..=100.).contains(&g.center_pct)
                || !(0. ..=100.).contains(&g.width_pct)
            {
                return Err("gap percentages must be finite in0..100".into());
            }
        }
        result.color()?;
        Ok(result)
    }
    pub fn border_spec(&self, width: f64, height: f64) -> Result<BorderSpec, Box<dyn Error>> {
        let spec = BorderSpec {
            thickness: self.frame.border_thickness,
            inner_corner_radius: self.frame.inner_corner_radius,
            end_fillet: self.frame.end_fillet,
            border_box_corner_radius: self.frame.border_box_corner_radius,
            gaps: self.gaps.clone(),
            legacy_bar: self.legacy_bar,
        };
        awl_core::BorderField::new(width, height, spec.clone())?;
        Ok(spec)
    }
    pub fn color(&self) -> Result<[f32; 4], Box<dyn Error>> {
        let hex = self
            .theme
            .frame_color
            .strip_prefix('#')
            .ok_or("frame_color must be #RRGGBB")?;
        if hex.len() != 6 || !hex.is_ascii() {
            return Err("frame_color must be #RRGGBB".into());
        }
        let n = u32::from_str_radix(hex, 16)?;
        Ok([
            ((n >> 16) & 255) as f32 / 255.,
            ((n >> 8) & 255) as f32 / 255.,
            (n & 255) as f32 / 255.,
            1.,
        ])
    }
}
