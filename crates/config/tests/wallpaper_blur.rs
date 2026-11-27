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
