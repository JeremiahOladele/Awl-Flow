//! Runtime-only power fallback, using the same Section/B4 field and drag state.
use awl_core::{Edge, Section, ShaderField, home_dock::Layout};
pub const ID: &str = "__awl_power";
pub const DEPTH: f64 = 180.;
pub fn sections(
    c: &awl_config::Config,
    w: f64,
    h: f64,
) -> Result<Vec<Section>, Box<dyn std::error::Error>> {
    let mut sections = c.sections_for(w, h)?;
    if c.home_dock {
        if sections.len() >= 32 {
            return Err("Home power fallback requires one of the existing 32 section slots".into());
        }
        sections.push(Section {
            id: ID.into(),
            edge: Edge::Left,
            from: (h - 82.).max(0.),
            to: (h - 8.).max(1.),
            depth: DEPTH.min(w),
            corner_radius: 20.,
            label: String::new(),
        });
    }
    Ok(sections)
}
pub fn place(layout: &mut Layout, shader: &ShaderField) {
    if layout.panel_progress <= 0. {
        return;
    }
    if let Some(label) = shader.labels.last() {
        let s = layout.scale;
        let dx = label.bounds_physical[0] - shader.outer.x as f32;
        let dy = label.bounds_physical[1] - shader.outer.y as f32 - (shader.height - 82.) * s;
        for r in &mut layout.power_actions {
            r[0] += dx;
            r[2] += dx;
            r[1] += dy;
            r[3] += dy;
        }
        if matches!(
            layout.hovered,
            Some(awl_core::home_dock::Hit::PowerAction(_))
        ) {
            if let Some(mark) = &mut layout.hover_mark {
                mark.rect[0] += dx;
                mark.rect[2] += dx;
                mark.rect[1] += dy;
                mark.rect[3] += dy;
            }
        }
    }
}
