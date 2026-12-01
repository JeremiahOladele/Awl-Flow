//! Synthetic status variants through the production renderer; no desktop capture.
use awl_core::{
    BorderField, BorderSpec, FrameGeometry, Rect,
    home_dock::{Groups, Hit},
    system_status::{Battery, Radio, Snapshot, Wifi},
    ui_motion::DockMotion,
};
use awl_render::Renderer;
#[test]
#[ignore = "native synthetic status and hold-ring review exports; no real actions"]
fn status_icon_and_ring_variants() {
    let _apartment = awl_platform::Apartment::new().unwrap();
    let mut renderer = Renderer::new().unwrap();
    assert!(renderer.gpu_active());
    renderer.frame_underlay = true;
    let bounds = Rect {
        x: 0,
        y: 0,
        width: 240,
        height: 600,
    };
    let field = BorderField::new(
        240.,
        600.,
        BorderSpec {
            thickness: 39.,
            edge_thickness: Some([12., 12., 12., 58.5]),
            ..Default::default()
        },
    )
    .unwrap();
    let frame = FrameGeometry::from_field(bounds, 96, &field).unwrap();
    let shader = field.shader_snapshot(bounds, 96).unwrap();
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/status-icons-review");
    std::fs::create_dir_all(&out).unwrap();
    let variants = [
        (Wifi::Unknown, Radio::Unknown, Battery::Unknown, None),
        (Wifi::Off, Radio::Off, Battery::Absent, None),
        (
            Wifi::Disconnected,
            Radio::On,
            Battery::Discharging,
            Some(12),
        ),
        (Wifi::Local, Radio::On, Battery::Charging, Some(64)),
        (Wifi::Constrained, Radio::On, Battery::PluggedIn, Some(100)),
        (Wifi::Internet, Radio::On, Battery::Discharging, Some(85)),
    ];
    for (i, (wifi, bluetooth, battery, charge)) in variants.into_iter().enumerate() {
        let mut state = Groups::default();
        state.status_enabled = true;
        state.power_open = true;
        let mut motion = DockMotion::default();
        let (mut layout, active) = motion.update(state.layout(58.5, 600., 1., &[]).unwrap(), 0.5);
        assert!(!active);
        layout.status_values = Snapshot {
            wifi,
            bluetooth,
            battery,
            charge,
            ..Default::default()
        };
        layout.hold = Some((
            if i == 5 {
                Hit::PowerAction(2)
            } else {
                Hit::Status(i % 3)
            },
            0.72,
        ));
        renderer.home_dock = Some(layout);
        renderer.invalidate_dock();
        renderer
            .export_shader_frame(
                &frame,
                &shader,
                [8. / 255., 8. / 255., 8. / 255., 1.],
                &out.join(format!("state-{i}.bgra")),
            )
            .unwrap();
    }
    println!(
        "status_variants=6 white_settings_rings=true red_restart_ring=true synthetic_only=true"
    );
}

#[test]
#[ignore = "native synthetic sidebar slot variants (RIGHT_SYSTEM_PANEL slice 2); no real actions"]
fn sidebar_slot_setting_icons() {
    use awl_core::system_panel::Setting;
    let _apartment = awl_platform::Apartment::new().unwrap();
    let mut renderer = Renderer::new().unwrap();
    assert!(renderer.gpu_active());
    renderer.frame_underlay = true;
    let bounds = Rect {
        x: 0,
        y: 0,
        width: 240,
        height: 600,
    };
    let field = BorderField::new(
        240.,
        600.,
        BorderSpec {
            thickness: 39.,
            edge_thickness: Some([12., 12., 12., 58.5]),
            ..Default::default()
        },
    )
    .unwrap();
    let frame = FrameGeometry::from_field(bounds, 96, &field).unwrap();
    let shader = field.shader_snapshot(bounds, 96).unwrap();
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/status-icons-review");
    std::fs::create_dir_all(&out).unwrap();
    for (i, slots) in [
        [Setting::Vpn, Setting::Volume, Setting::Battery],
        [Setting::Airplane, Setting::NightLight, Setting::AllSettings],
    ]
    .into_iter()
    .enumerate()
    {
        let mut state = Groups::default();
        state.status_enabled = true;
        let mut motion = DockMotion::default();
        let (mut layout, _) = motion.update(state.layout(58.5, 600., 1., &[]).unwrap(), 0.5);
        layout.status_values = Snapshot {
            wifi: Wifi::Internet,
            bluetooth: Radio::On,
            battery: Battery::Discharging,
            charge: Some(70),
            ..Default::default()
        };
        layout.status_slots = slots;
        renderer.home_dock = Some(layout);
        renderer.invalidate_dock();
        renderer
            .export_shader_frame(
                &frame,
                &shader,
                [8. / 255., 8. / 255., 8. / 255., 1.],
                &out.join(format!("slots-{i}.bgra")),
            )
            .unwrap();
    }
    println!("sidebar_slot_variants=2 synthetic_only=true");
}
