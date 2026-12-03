//! Production GPU painting with generated icons only; no desktop capture.
use awl_core::{
    BorderField, BorderSpec, FrameGeometry, Rect,
    home_dock::{Category as C, Groups, Hit},
    ui_motion::DockMotion,
};
use awl_render::{DockIcon, Renderer};
#[test]
#[ignore = "synthetic nine-panel review exports; no real windows, apps or power actions"]
fn export_circle_fit_review_states() {
    let _apartment = awl_platform::Apartment::new().unwrap();
    let mut renderer = Renderer::new().unwrap();
    assert!(renderer.gpu_active());
    renderer.frame_underlay = true;
    let cats: Vec<_> = [
        (C::Home, 8),
        (C::Media, 8),
        (C::Music, 48),
        (C::Games, 8),
        (C::Social, 8),
        (C::Pinned, 24),
    ]
    .into_iter()
    .flat_map(|(c, n)| std::iter::repeat_n(c, n))
    .collect();
    renderer.dock_icons = (0..cats.len())
        .map(|i| {
            let mut pixels = vec![0u8; 32 * 32 * 4];
            for y in 0i32..32 {
                for x in 0i32..32 {
                    if (x - 16).pow(2) + (y - 16).pow(2) < 121 {
                        let p = ((y * 32 + x) * 4) as usize;
                        pixels[p..p + 4].copy_from_slice(&[90 + (i % 4) as u8 * 25, 150, 190, 255]);
                    }
                }
            }
            DockIcon {
                pixels: pixels.into(),
                size: 32,
                active: i == 0 || i == 80,
                running: i < 80,
            }
        })
        .collect();
    renderer.invalidate_dock();
    let out =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/circle-fit-review");
    std::fs::create_dir_all(&out).unwrap();
    for height in [300, 600, 900] {
        let b = Rect {
            x: 0,
            y: 0,
            width: 240,
            height,
        };
        let field = BorderField::new(
            240.,
            height as f64,
            BorderSpec {
                thickness: 39.,
                edge_thickness: Some([12., 12., 12., 58.5]),
                ..Default::default()
            },
        )
        .unwrap();
        let frame = FrameGeometry::from_field(b, 96, &field).unwrap();
        let shader = field.shader_snapshot(b, 96).unwrap();
        for column in 0..3 {
            let data = if column == 2 {
                cats.iter()
                    .map(|c| if *c == C::Pinned { C::Pinned } else { C::Home })
                    .collect::<Vec<_>>()
            } else {
                cats.clone()
            };
            let mut state = Groups::default();
            match column {
                0 => state.hovered = Some(Hit::Section(C::Pinned)),
                1 => {
                    state.selected = Some(C::Pinned);
                    state.hovered = Some(Hit::CategoryApp(C::Pinned, 80));
                }
                _ => {
                    state.selected = Some(C::Home);
                    state.hovered = Some(Hit::App(0));
                }
            }
            let mut motion = DockMotion::default();
            let (l, active) =
                motion.update(state.layout(58.5, height as f32, 1., &data).unwrap(), 0.5);
            assert!(!active);
            assert!(l.outer[3] < l.power[1]);
            for t in &l.tabs {
                assert_eq!(t.header[2] - t.header[0], t.header[3] - t.header[1]);
            }
            renderer.home_dock = Some(l);
            renderer
                .export_shader_frame(
                    &frame,
                    &shader,
                    [8. / 255., 8. / 255., 8. / 255., 1.],
                    &out.join(format!("{height}-{column}.bgra")),
                )
                .unwrap();
        }
    }
    println!(
        "review_exports=9 synthetic_icons=true personal_content=false compact_600_900=arrangement_only_not_trigger"
    );
}
