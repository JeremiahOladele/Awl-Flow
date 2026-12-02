use awl_config::Config;
#[test]
fn blur_is_opt_in_and_settings_are_bounded() {
    let c = Config::parse("schema_version=2").unwrap();
    assert!(!c.theme.wallpaper_blur.enabled);
    assert_eq!(c.theme.wallpaper_blur.tint_opacity, 0.9);
    let prefix = "schema_version=2\n[theme]\nframe_color='#080808'\n[theme.wallpaper_blur]\n";
    let c = Config::parse(&format!(
        "{prefix}enabled=true\ntint_opacity=0.5\nblur_radius=40.0\nsaturation=1.2\ngrain=0.001"
    ))
    .unwrap();
    assert!(c.theme.wallpaper_blur.enabled);
    for bad in [
        "tint_opacity=1.1",
        "blur_radius=-1.0",
        "blur_radius=nan",
        "saturation=inf",
        "grain=0.1",
        "capture=true",
    ] {
        assert!(Config::parse(&format!("{prefix}{bad}")).is_err(), "{bad}");
    }
}
#[test]
fn frosted_sections_and_snapshot_source_are_validated() {
    use awl_config::FrostSource;
    let c = Config::parse("schema_version=2").unwrap();
    assert_eq!(c.theme.wallpaper_blur.section_tint_opacity, 1.);
    assert_eq!(c.theme.wallpaper_blur.source, FrostSource::Wallpaper);
    let prefix = "schema_version=2\n[theme]\nframe_color='#080808'\n[theme.wallpaper_blur]\n";
    let c = Config::parse(&format!(
        "{prefix}enabled=true\nsection_tint_opacity=0.8\nsource='snapshot'"
    ))
    .unwrap();
    assert_eq!(c.theme.wallpaper_blur.section_tint_opacity, 0.8);
    assert_eq!(c.theme.wallpaper_blur.source, FrostSource::Snapshot);
    let c = Config::parse(&format!("{prefix}source='wallpaper'")).unwrap();
    assert_eq!(c.theme.wallpaper_blur.source, FrostSource::Wallpaper);
    for bad in [
        "source='screen'",
        "source='Snapshot'",
        "source=1",
        "section_tint_opacity=1.5",
        "section_tint_opacity=-0.1",
        "section_tint_opacity=nan",
    ] {
        assert!(Config::parse(&format!("{prefix}{bad}")).is_err(), "{bad}");
    }
}
