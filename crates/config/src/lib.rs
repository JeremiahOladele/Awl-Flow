//! Checkpoint 1a's implemented configuration subset. No hot reload or future schema stubs.
use awl_core::Edge;
use serde::Deserialize;
use std::{error::Error, io::Read, path::Path};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub schema_version: u32,
    pub frame: Frame,
    pub theme: Theme,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Frame {
    pub bar_edge: BarEdge,
    pub thickness: f32,
    pub bar_thickness: f32,
    pub radius: f32,
}

#[derive(Debug, Deserialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum BarEdge {
    Top,
    Left,
    Bottom,
    Right,
}
impl From<BarEdge> for Edge {
    fn from(value: BarEdge) -> Self {
        match value {
            BarEdge::Top => Self::Top,
            BarEdge::Left => Self::Left,
            BarEdge::Bottom => Self::Bottom,
            BarEdge::Right => Self::Right,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Theme {
    pub frame_color: String,
}

impl Config {
    pub fn load(path: Option<&Path>) -> Result<Self, Box<dyn Error>> {
        let text = match path {
            Some(path) => {
                let mut text = String::new();
                std::fs::File::open(path)?
                    .take(64 * 1024 + 1)
                    .read_to_string(&mut text)?;
                text
            }
            None => include_str!("../../../config/awl.toml").to_owned(),
        };
        if text.len() > 64 * 1024 {
            return Err("config exceeds checkpoint size limit".into());
        }
        let config: Self = toml::from_str(&text)?;
        if config.schema_version != 1 {
            return Err("unsupported schema_version".into());
        }
        for (name, value, min, max) in [
            ("thickness", config.frame.thickness, 1.0, 64.0),
            ("bar_thickness", config.frame.bar_thickness, 1.0, 128.0),
            ("radius", config.frame.radius, 0.0, 128.0),
        ] {
            if !value.is_finite() || !(min..=max).contains(&value) {
                return Err(
                    format!("frame.{name} must be finite and in {min}..={max} DIPs").into(),
                );
            }
        }
        if config.frame.bar_thickness < config.frame.thickness {
            return Err("bar_thickness must be >= thickness".into());
        }
        config.color()?;
        Ok(config)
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
        let value = u32::from_str_radix(hex, 16)?;
        Ok([
            ((value >> 16) & 255) as f32 / 255.0,
            ((value >> 8) & 255) as f32 / 255.0,
            (value & 255) as f32 / 255.0,
            1.0,
        ])
    }
}
