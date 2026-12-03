//! Strict startup configuration and explicit schema1 migration. Live reload is not implemented.
use awl_core::{BorderSpec, Edge, Gap, Section};
use serde::Deserialize;
use std::{error::Error, io::Read, path::Path};
fn clock_default() -> bool {
    true
}
#[derive(Debug)]
pub struct Config {
    pub clock_enabled: bool,
    pub home_dock: bool,
    pub hide_taskbar: bool,
    pub frame: Frame,
    pub theme: Theme,
    pub gaps: Vec<Gap>,
    pub migration: Option<String>,
    pub sections: Vec<SectionInput>,
    pub dock_pins: Vec<DockPin>,
    legacy_bar: Option<(Edge, f64)>,
}
#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Frame {
    pub border_thickness: f64,
    pub border_top_thickness: Option<f64>,
    pub border_right_thickness: Option<f64>,
    pub border_bottom_thickness: Option<f64>,
    pub border_left_thickness: Option<f64>,
    pub inner_corner_radius: f64,
    pub end_fillet: f64,
    pub merge_blend_radius: f64,
    pub detach_distance: f64,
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
            border_top_thickness: None,
            border_right_thickness: None,
            border_bottom_thickness: None,
            border_left_thickness: None,
            inner_corner_radius: 28.,
            end_fillet: 20.,
            merge_blend_radius: 40.,
            detach_distance: 6.,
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
    #[serde(default)]
    pub wallpaper_blur: WallpaperBlur,
    #[serde(default)]
    pub wallpaper: bool,
    pub frame_color: String,
    #[serde(default)]
    pub frame_underlay: bool,
}
impl Default for Theme {
    fn default() -> Self {
        Self {
            wallpaper_blur: WallpaperBlur::default(),
            wallpaper: false,
            frame_color: "#080808".into(),
            frame_underlay: true,
        }
    }
}
#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct WallpaperBlur {
    pub enabled: bool,
    pub tint_opacity: f32,
    pub blur_radius: f32,
    pub saturation: f32,
    pub grain: f32,
    /// Frosted sections: share of a section's own colour over the frost
    /// (1.0 = opaque sections, the previous look).
    pub section_tint_opacity: f32,
    /// Blur source: the wallpaper image, or a one-shot screen snapshot retaken
    /// only when windows or the wallpaper change. Snapshot mode excludes Awl's
    /// overlays from screen capture (they vanish from screenshots/recordings).
    pub source: FrostSource,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FrostSource {
    #[default]
    Wallpaper,
    Snapshot,
}
impl Default for WallpaperBlur {
    fn default() -> Self {
        Self {
            enabled: false,
            tint_opacity: 0.9,
            blur_radius: 20.,
            saturation: 1.1,
            grain: 0.002,
            section_tint_opacity: 1.,
            source: FrostSource::Wallpaper,
        }
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GapInput {
    center_pct: f64,
    width_pct: f64,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SectionInput {
    pub id: String,
    pub coordinate_space: String,
    pub edge: Option<String>,
    pub from_pct: f64,
    pub to_pct: f64,
    pub depth: f64,
    #[serde(default = "section_radius")]
    pub corner_radius: f64,
    pub label: String,
}
fn section_radius() -> f64 {
    20.
}
impl SectionInput {
    pub fn resolve(&self, width: f64, height: f64) -> Result<Section, Box<dyn Error>> {
        let parse_edge = |e: &str| -> Result<Edge, Box<dyn Error>> {
            match e {
                "top" => Ok(Edge::Top),
                "right" => Ok(Edge::Right),
                "bottom" => Ok(Edge::Bottom),
                "left" => Ok(Edge::Left),
                _ => Err("invalid section edge".into()),
            }
        };
        let (edge, from, to) = if self.coordinate_space == "edge" {
            let e = parse_edge(
                self.edge
                    .as_deref()
                    .ok_or("edge coordinate section requires edge")?,
            )?;
            let len = match e {
                Edge::Top | Edge::Bottom => width,
                _ => height,
            };
            (e, self.from_pct * len / 100., self.to_pct * len / 100.)
        } else if self.coordinate_space == "perimeter" {
            if self.edge.is_some() {
                return Err("perimeter section must not specify edge".into());
            }
            let p = 2. * (width + height);
            let a = self.from_pct * p / 100.;
            let b = self.to_pct * p / 100.;
            let (e, start, end) = if a < width {
                (Edge::Top, 0., width)
            } else if a < width + height {
                (Edge::Right, width, width + height)
            } else if a < 2. * width + height {
                (Edge::Bottom, width + height, 2. * width + height)
            } else {
                (Edge::Left, 2. * width + height, p)
            };
            if b > end {
                return Err("section crosses a screen corner; split into separate sections".into());
            }
            match e {
                Edge::Bottom | Edge::Left => (e, end - b, end - a),
                _ => (e, a - start, b - start),
            }
        } else {
            return Err("section coordinate_space must be edge or perimeter".into());
        };
        Ok(Section {
            id: self.id.clone(),
            edge,
            from,
            to,
            depth: self.depth,
            corner_radius: self.corner_radius,
            label: self.label.clone(),
        })
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(untagged)]
enum DockPinInput {
    Exe { exe: String },
    Packaged { aumid: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DockPin {
    Exe(String),
    Packaged(String),
}

impl DockPin {
    fn validate(input: DockPinInput) -> Result<Self, &'static str> {
        match input {
            DockPinInput::Exe { exe }
                if !exe.contains('\0')
                    && Path::new(&exe).is_absolute()
                    && Path::new(&exe)
                        .extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("exe")) =>
            {
                Ok(Self::Exe(exe))
            }
            DockPinInput::Packaged { aumid }
                if aumid.split_once('!').is_some_and(|(family, app)| {
                    !family.is_empty()
                        && !app.is_empty()
                        && family
                            .bytes()
                            .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
                        && app
                            .bytes()
                            .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
                }) =>
            {
                Ok(Self::Packaged(aumid))
            }
            _ => Err("dock pin requires an absolute .exe path or a package-family!app AUMID"),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DockInput {
    #[serde(default, rename = "pin")]
    pins: Vec<DockPinInput>,
    edge: String,
    from_pct: f64,
    to_pct: f64,
    depth: f64,
    #[serde(default = "section_radius")]
    corner_radius: f64,
}
impl From<DockInput> for SectionInput {
    fn from(dock: DockInput) -> Self {
        Self {
            id: "dock".into(),
            coordinate_space: "edge".into(),
            edge: Some(dock.edge),
            from_pct: dock.from_pct,
            to_pct: dock.to_pct,
            depth: dock.depth,
            corner_radius: dock.corner_radius,
            label: String::new(),
        }
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct V2 {
    #[serde(default = "clock_default")]
    clock_enabled: bool,
    #[serde(default)]
    home_dock: bool,
    #[serde(default)]
    hide_taskbar: bool,
    schema_version: u32,
    #[serde(default)]
    frame: Frame,
    #[serde(default)]
    theme: Theme,
    #[serde(default, rename = "gap")]
    gaps: Vec<GapInput>,
    #[serde(default, rename = "section")]
    sections: Vec<SectionInput>,
    dock: Option<DockInput>,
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
                    home_dock: false,
                    clock_enabled: false,
                    hide_taskbar: false,
                    frame,
                    theme: old.theme,
                    gaps: Vec::new(),
                    sections: Vec::new(),
                    dock_pins: Vec::new(),
                    legacy_bar: Some((edge, depth)),
                    migration: Some(format!(
                        "schema1 -> schema2: thickness/radius preserved, {edge:?} full-edge geometric extension depth={depth}; section merge40/radius20 retained; smooth-union outline differs from1a; input file unchanged"
                    )),
                }
            }
            2 => {
                let mut parsed: V2 = value.try_into()?;
                if parsed.schema_version != 2 {
                    return Err("invalid schema version".into());
                }
                if parsed.home_dock && parsed.dock.is_some() {
                    return Err("home_dock and legacy dock section are mutually exclusive".into());
                }
                if parsed.home_dock
                    && parsed
                        .frame
                        .border_left_thickness
                        .unwrap_or(parsed.frame.border_thickness)
                        < 28.
                {
                    return Err("Home dock requires a left border at least 28 DIPs wide".into());
                }
                let mut dock_pins = Vec::new();
                if let Some(mut dock) = parsed.dock.take() {
                    if dock.pins.len() > 128 {
                        return Err("dock supports at most 128 pins".into());
                    }
                    for pin in std::mem::take(&mut dock.pins) {
                        let pin = DockPin::validate(pin)?;
                        if dock_pins.contains(&pin) {
                            return Err("duplicate dock pin".into());
                        }
                        dock_pins.push(pin);
                    }
                    if dock.depth <= parsed.frame.border_thickness {
                        return Err("dock depth must exceed the border thickness".into());
                    }
                    parsed.sections.push(dock.into());
                }
                Self {
                    home_dock: parsed.home_dock,
                    clock_enabled: parsed.clock_enabled,
                    hide_taskbar: parsed.hide_taskbar,
                    dock_pins,
                    sections: parsed.sections,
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
        let blur = &result.theme.wallpaper_blur;
        for (v, max) in [
            (blur.tint_opacity, 1.),
            (blur.blur_radius, 128.),
            (blur.saturation, 2.),
            (blur.grain, 0.05),
            (blur.section_tint_opacity, 1.),
        ] {
            if !v.is_finite() || v < 0. || v > max {
                return Err("invalid wallpaper_blur setting".into());
            }
        }
        let f = &result.frame;
        if !f.border_thickness.is_finite()
            || (f.border_thickness <= 1. && result.legacy_bar.is_none())
            || f.border_thickness < 1.
            || f.border_thickness > 256.
        {
            return Err("border_thickness must be finite, >1 and <=256 DIPs".into());
        }
        for value in [
            f.border_top_thickness,
            f.border_right_thickness,
            f.border_bottom_thickness,
            f.border_left_thickness,
        ]
        .into_iter()
        .flatten()
        {
            if !value.is_finite() || value <= 1. || value > 256. {
                return Err("per-edge thickness must be finite, >1 and <=256 DIPs".into());
            }
        }
        for (name, v) in [
            ("inner_corner_radius", f.inner_corner_radius),
            ("end_fillet", f.end_fillet),
            ("merge_blend_radius", f.merge_blend_radius),
            ("detach_distance", f.detach_distance),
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
        if result.sections.len() > 32 {
            return Err("at most32 sections".into());
        }
        let mut ids = std::collections::HashSet::new();
        for section in &result.sections {
            if section.id.is_empty()
                || section.id.len() > 64
                || !ids.insert(&section.id)
                || section.label.len() > 4096
                || section.label.contains('\0')
                || !section.from_pct.is_finite()
                || !section.to_pct.is_finite()
                || section.from_pct < 0.
                || section.to_pct > 100.
                || section.to_pct <= section.from_pct
                || !section.depth.is_finite()
                || !(0. ..=512.).contains(&section.depth)
                || !section.corner_radius.is_finite()
                || !(0. ..=512.).contains(&section.corner_radius)
            {
                return Err("invalid section id/percentages/depth/radius/label".into());
            }
            // Structural validation; aspect-dependent corner rejection occurs per monitor.
            match section.coordinate_space.as_str() {
                "edge" => {
                    section.resolve(960., 540.)?;
                }
                "perimeter" if section.edge.is_none() => {}
                _ => return Err("invalid section coordinate_space/edge combination".into()),
            }
        }
        result.color()?;
        Ok(result)
    }
    pub fn border_spec(&self, width: f64, height: f64) -> Result<BorderSpec, Box<dyn Error>> {
        let spec = BorderSpec {
            thickness: self.frame.border_thickness,
            edge_thickness: {
                let overrides = [
                    self.frame.border_top_thickness,
                    self.frame.border_right_thickness,
                    self.frame.border_bottom_thickness,
                    self.frame.border_left_thickness,
                ];
                overrides
                    .iter()
                    .any(Option::is_some)
                    .then(|| overrides.map(|v| v.unwrap_or(self.frame.border_thickness)))
            },
            inner_corner_radius: self.frame.inner_corner_radius,
            end_fillet: self.frame.end_fillet,
            border_box_corner_radius: self.frame.border_box_corner_radius,
            gaps: self.gaps.clone(),
            legacy_bar: self.legacy_bar,
        };
        awl_core::BorderField::new(width, height, spec.clone())?;
        Ok(spec)
    }
    pub fn sections_for(&self, width: f64, height: f64) -> Result<Vec<Section>, Box<dyn Error>> {
        self.sections
            .iter()
            .map(|s| s.resolve(width, height))
            .collect()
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
