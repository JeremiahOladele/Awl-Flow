use awl_config::Config;
#[test]
fn wallpaper_theme_is_explicit_and_boolean() {
    assert!(!Config::parse("schema_version=2").unwrap().theme.wallpaper);
    assert!(
        Config::parse("schema_version=2\n[theme]\nframe_color='#080808'\nwallpaper=true")
            .unwrap()
            .theme
            .wallpaper
    );
    assert!(
        Config::parse("schema_version=2\n[theme]\nframe_color='#080808'\nwallpaper='yes'").is_err()
    );
}
#[test]
fn home_dock_is_explicit_and_requires_room() {
    let shipped = Config::load(None).unwrap();
    assert!(shipped.home_dock);
    assert!(shipped.sections.is_empty());
    assert!(shipped.dock_pins.is_empty());
    assert!(!Config::parse("schema_version=2").unwrap().home_dock);
    assert!(
        Config::parse("schema_version=2\nhome_dock=true\n[frame]\nborder_thickness=39").is_ok()
    );
    assert!(Config::parse("schema_version=2\nhome_dock=true").is_err());
    assert!(Config::parse("schema_version=2\nhome_dock='yes'").is_err());
}

#[test]
fn clock_configuration_defaults_on_and_can_be_disabled() {
    assert!(Config::parse("schema_version=2").unwrap().clock_enabled);
    assert!(
        !Config::parse("schema_version=2\nclock_enabled=false")
            .unwrap()
            .clock_enabled
    );
    assert!(Config::parse("schema_version=2\nclock_enabled='off'").is_err());
}
