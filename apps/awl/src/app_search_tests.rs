//! Generated catalog only: no installed-app names, artwork or launches in evidence.
use super::*;
use awl_core::app_search::{self as search, State};
#[test]
#[ignore = "native synthetic side-exit/drop/content-fit review; no installed catalog"]
fn app_search_native_side_exit_fit_preview() {
    let _a = Apartment::new().unwrap();
    awl_platform::register_class().unwrap();
    let b = Rect {
        x: 0,
        y: 0,
        width: 800,
        height: 600,
    };
    let overlay = Overlay::new(awl_platform::Monitor {
        name: "Awl synthetic fitted search".into(),
        bounds: b,
        work: b,
    })
    .unwrap();
    let mut renderer = Renderer::new().unwrap();
    assert!(renderer.gpu_active(), "{:?}", renderer.gpu_failure());
    renderer.border_opacity = 1.;
    renderer.theme = awl_core::theme::Theme {
        border: [0.025, 0.07, 0.06, 1.],
        hover: [0.13, 0.35, 0.30, 1.],
        text: [0.94, 0.97, 0.95, 1.],
        themed: true,
    };
    renderer.app_search_names = std::sync::Arc::new(
        (0..6)
            .map(|i| {
                format!(
                    "Generated {} {}",
                    if [0, 2, 5].contains(&i) {
                        "Match"
                    } else {
                        "Other"
                    },
                    i + 1
                )
            })
            .collect(),
    );
    renderer.app_search_icons = std::sync::Arc::new(
        (0..6)
            .map(|i| {
                let mut pixels = vec![0u8; 32 * 32 * 4];
                for y in 5..27 {
                    for x in 5..27 {
                        pixels[(y * 32 + x) * 4..(y * 32 + x) * 4 + 4].copy_from_slice(&[
                            170,
                            90 + i * 18,
                            60 + i * 12,
                            255,
                        ]);
                    }
                }
                awl_render::DockIcon {
                    pixels: pixels.into(),
                    size: 32,
                    active: false,
                    running: false,
                }
            })
            .collect(),
    );
    let db = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/search-description-fixture/native.json");
    std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    std::fs::write(&db, br#"{"version":1,"descriptions":{"Generated Match 1":"Synthetic custom subtitle","Generated Match 3":"Another owner-authored description"}}"#).unwrap();
    let mut catalog = awl_platform::app_catalog::Catalog {
        apps: renderer
            .app_search_names
            .iter()
            .enumerate()
            .map(|(i, name)| awl_platform::app_catalog::App {
                name: name.clone(),
                description: None,
                target: "generated-target".into(),
                aumid: None,
                icon: renderer.app_search_icons[i].pixels.clone(),
            })
            .collect(),
        revision: 0,
        warning: None,
    };
    search_descriptions::apply_from(&db, &mut catalog);
    assert_eq!(
        catalog.apps[0].description.as_deref(),
        Some("Synthetic custom subtitle")
    );
    renderer.app_search_descriptions = std::sync::Arc::new(
        catalog
            .apps
            .into_iter()
            .map(|app| app.description)
            .collect(),
    );
    let nominal = BorderField::new(800., 600., awl_core::BorderSpec::default())
        .unwrap()
        .with_sections(vec![search::section(800., 600.)], 12.)
        .unwrap();
    let frame = FrameGeometry::from_field(b, 96, &nominal).unwrap();
    let scene = renderer
        .attach_field(
            overlay.hwnd,
            &frame,
            &nominal.shader_snapshot(b, 96).unwrap(),
            renderer.theme.border,
        )
        .unwrap();
    let ids = scene.surface_ids();
    let rebuilds = renderer.scene_rebuilds;
    let mut state = State::default();
    state.show();
    state.growth.advance(1.);
    let mut motion = search::RowMotion::default();
    let out = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/search-fit-review");
    std::fs::create_dir_all(&out).unwrap();
    let mut exports = 0;
    for step in 0..=20 {
        if step == 1 {
            state.text("match");
        }
        // Exercise the actual default/filter ranking with a generated favorite.
        let matches = search::rank_flags(
            &renderer.app_search_names,
            &state.query,
            &[false, false, false, false, false, true],
        );
        assert_eq!(matches.first(), Some(&5));
        let mut view = state.view(800., 600., 1., &matches, false).unwrap();
        view.favorites = vec![5];
        let active = motion.update(&mut view, if step == 0 { 0.3 } else { 1. / 60. });
        assert!(view.rows.iter().all(|(i, _)| matches.contains(i)));
        let depth = (600. - view.bounds[1]) as f64;
        let fitted = nominal.clone().with_section_depths(&[depth]).unwrap();
        let snapshot = fitted.shader_snapshot(b, 96).unwrap();
        renderer.app_search = Some(view);
        renderer.invalidate_dock();
        renderer
            .redraw_field(&scene, &snapshot, renderer.theme.border)
            .unwrap();
        assert_eq!(scene.surface_ids(), ids);
        if [0, 2, 5, 8, 11, 20].contains(&step) {
            renderer
                .export_shader_frame(
                    &frame,
                    &snapshot,
                    renderer.theme.border,
                    &out.join(format!("fit-{step}.bgra")),
                )
                .unwrap();
            exports += 1;
        }
        if step == 20 {
            assert!(!active);
        }
    }
    assert_eq!(renderer.scene_rebuilds, rebuilds);
    assert_eq!(renderer.empty_content_commits, 0);
    println!(
        "search_fit stable_ids=true rebuild_delta=0 empty_commits=0 synthetic_exports={exports}"
    );
    renderer.release_scene(scene);
}
#[test]
#[ignore = "native synthetic search growth, preview and marked static idle"]
fn app_search_native_growth_idle_preview() {
    let _a = Apartment::new().unwrap();
    awl_platform::register_class().unwrap();
    let b = Rect {
        x: 0,
        y: 0,
        width: 800,
        height: 600,
    };
    let overlay = Overlay::new(awl_platform::Monitor {
        name: "Awl synthetic app search".into(),
        bounds: b,
        work: b,
    })
    .unwrap();
    let mut renderer = Renderer::new().unwrap();
    assert!(renderer.gpu_active(), "{:?}", renderer.gpu_failure());
    renderer.border_opacity = 1.;
    renderer.theme = awl_core::theme::Theme {
        border: [0.025, 0.07, 0.06, 1.],
        hover: [0.13, 0.35, 0.30, 1.],
        text: [0.94, 0.97, 0.95, 1.],
        themed: true,
    };
    renderer.app_search_names = std::sync::Arc::new(
        [
            "Atlas Browser with a Very Long Generated Application Name",
            "Canvas Studio",
            "Chat Room",
            "Code Editor",
            "Music Player",
            "Notes",
            "Terminal",
            "Video Player",
        ]
        .map(String::from)
        .to_vec(),
    );
    renderer.app_search_icons = std::sync::Arc::new(
        (0..8)
            .map(|i| {
                let mut pixels = Vec::new();
                for y in 0..32 {
                    for x in 0..32 {
                        pixels.extend(if (4..28).contains(&x) && (4..28).contains(&y) {
                            [180, 80 + i * 16, 45 + i * 12, 255]
                        } else {
                            [0, 0, 0, 0]
                        });
                    }
                }
                awl_render::DockIcon {
                    pixels: pixels.into(),
                    size: 32,
                    active: false,
                    running: false,
                }
            })
            .collect(),
    );
    renderer.app_search_descriptions = std::sync::Arc::new(
        [
            Some("Browse and explore the web".into()),
            Some("Create drawings and illustrations".into()),
            Some("Voice and text conversations".into()),
            Some("Edit source code and projects".into()),
            Some("Listen to your music library".into()),
            None,
            None,
            Some("Play your videos".into()),
        ]
        .to_vec(),
    );
    let nominal = BorderField::new(800., 600., awl_core::BorderSpec::default())
        .unwrap()
        .with_sections(vec![search::section(800., 600.)], 12.)
        .unwrap();
    let f = nominal.clone().with_section_depths(&[0.]).unwrap();
    let frame = FrameGeometry::from_field(b, 96, &f).unwrap();
    let scene = renderer
        .attach_field(
            overlay.hwnd,
            &frame,
            &f.shader_snapshot(b, 96).unwrap(),
            renderer.theme.border,
        )
        .unwrap();
    let ids = scene.surface_ids();
    let rebuilds = renderer.scene_rebuilds;
    let mut state = State::default();
    state.show();
    let out = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/search-polish-review");
    std::fs::create_dir_all(&out).unwrap();
    for step in 1..=12 {
        state.growth.advance(1. / 60.);
        let matches = search::rank(&renderer.app_search_names, &state.query);
        renderer.app_search = state.view(800., 600., 1., &matches, false);
        renderer.invalidate_dock();
        let f = nominal
            .clone()
            .with_section_depths(&[440. * state.growth.value as f64])
            .unwrap();
        let snapshot = f.shader_snapshot(b, 96).unwrap();
        renderer
            .redraw_field(&scene, &snapshot, renderer.theme.border)
            .unwrap();
        assert_eq!(scene.surface_ids(), ids);
        if [2, 3, 4, 5, 8, 12].contains(&step) {
            renderer
                .export_shader_frame(
                    &frame,
                    &snapshot,
                    renderer.theme.border,
                    &out.join(format!("growth-{step}.bgra")),
                )
                .unwrap();
        }
    }
    assert!(!state.growth.active());
    let mut rows = search::RowMotion::default();
    let all = search::rank(&renderer.app_search_names, "");
    let mut seed = state.view(800., 600., 1., &all, false).unwrap();
    rows.update(&mut seed, 0.2);
    rows.click(0);
    let f = nominal.clone().with_section_depths(&[440.]).unwrap();
    let snapshot = f.shader_snapshot(b, 96).unwrap();
    for step in 0..12 {
        let mut view = state.view(800., 600., 1., &all, false).unwrap();
        view.favorites = vec![0];
        let active = rows.update(&mut view, 1. / 60.);
        renderer.app_search = Some(view);
        renderer.invalidate_dock();
        renderer
            .redraw_field(&scene, &snapshot, renderer.theme.border)
            .unwrap();
        if [1, 5, 11].contains(&step) {
            renderer
                .export_shader_frame(
                    &frame,
                    &snapshot,
                    renderer.theme.border,
                    &out.join(format!("favorite-{step}.bgra")),
                )
                .unwrap();
        }
        if step == 11 {
            assert!(!active);
        }
    }
    rows.click(0);
    for step in 0..12 {
        let mut view = state.view(800., 600., 1., &all[1..], false).unwrap();
        view.favorites = vec![0];
        let active = rows.update(&mut view, 1. / 60.);
        assert!(view.rows.iter().all(|(i, _)| *i != 0));
        renderer.app_search = Some(view);
        renderer.invalidate_dock();
        renderer
            .redraw_field(&scene, &snapshot, renderer.theme.border)
            .unwrap();
        if [1, 5, 11].contains(&step) {
            renderer
                .export_shader_frame(
                    &frame,
                    &snapshot,
                    renderer.theme.border,
                    &out.join(format!("hide-{step}.bgra")),
                )
                .unwrap();
        }
        if step == 11 {
            assert!(!active);
        }
    }
    let mut highlight = search::Highlight::default();
    let all = search::rank(&renderer.app_search_names, "");
    let initial = state.view(800., 600., 1., &all, false).unwrap();
    highlight.update(Some(initial.rows[0].1), 1., 0.);
    state.selected = 1;
    let f = nominal.clone().with_section_depths(&[440.]).unwrap();
    let snapshot = f.shader_snapshot(b, 96).unwrap();
    for step in 0..=12 {
        let mut view = state.view(800., 600., 1., &all, false).unwrap();
        let (mark, active) = highlight.update(Some(view.rows[1].1), 1., 1. / 60.);
        view.highlight = mark;
        view.favorites = vec![0];
        renderer.app_search = Some(view);
        renderer.invalidate_dock();
        renderer
            .redraw_field(&scene, &snapshot, renderer.theme.border)
            .unwrap();
        assert_eq!(scene.surface_ids(), ids);
        if [1, 3, 12].contains(&step) {
            renderer
                .export_shader_frame(
                    &frame,
                    &snapshot,
                    renderer.theme.border,
                    &out.join(format!("hover-{step}.bgra")),
                )
                .unwrap();
        }
        if step == 12 {
            assert!(!active);
        }
    }
    state.text("code");
    let matches = search::rank(&renderer.app_search_names, &state.query);
    assert_eq!(matches.len(), 1);
    renderer.app_search = state.view(800., 600., 1., &matches, false);
    renderer.invalidate_dock();
    let f = nominal.clone().with_section_depths(&[440.]).unwrap();
    let snapshot = f.shader_snapshot(b, 96).unwrap();
    renderer
        .redraw_field(&scene, &snapshot, renderer.theme.border)
        .unwrap();
    renderer
        .export_shader_frame(
            &frame,
            &snapshot,
            renderer.theme.border,
            &out.join("filtered.bgra"),
        )
        .unwrap();
    let before = (renderer.presents, renderer.commits);
    println!(
        "SEARCH_IDLE_BEGIN presents={} commits={}",
        before.0, before.1
    );
    let start = std::time::Instant::now();
    while start.elapsed().as_secs() < 10 {
        assert!(!state.growth.advance(1. / 60.));
        assert_eq!(
            renderer.app_search,
            state.view(800., 600., 1., &matches, false)
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert_eq!(before, (renderer.presents, renderer.commits));
    println!("SEARCH_IDLE_END presents_delta=0 commits_delta=0");
    // Command mode (APP_SEARCH_COMMANDS.md): `>` lists the commands.
    let mut commands = State::default();
    commands.show();
    commands.growth.advance(1.);
    commands.text(">");
    let listed = search::rank_commands(search::command_filter(&commands.query).unwrap());
    let mut command_view = commands.view(800., 600., 1., &listed, false).unwrap();
    assert!(command_view.commands && command_view.rows.len() == 6);
    command_view.highlight = Some(command_view.rows[1].1);
    command_view.selected = Some(1);
    renderer.app_search = Some(command_view);
    renderer.invalidate_dock();
    renderer
        .redraw_field(&scene, &snapshot, renderer.theme.border)
        .unwrap();
    assert_eq!(scene.surface_ids(), ids);
    renderer
        .export_shader_frame(
            &frame,
            &snapshot,
            renderer.theme.border,
            &out.join("commands.bgra"),
        )
        .unwrap();
    // Config view and the command hint (SEARCH_CONFIG.md): the empty box,
    // then the switch on and off. Generated content only.
    let mut empty = State::default();
    empty.show();
    empty.growth.advance(1.);
    let mut config = State::default();
    config.show();
    config.growth.advance(1.);
    config.text(">config");
    config.set_settings(true);
    // CONFIG_SLIDERS.md C7: the six rows with values (defaults, one row
    // highlighted), and the same view at frost 20% / 100% and contrast 2.0x.
    let with_values = |on: bool, focus: usize| {
        let mut v = config.view(800., 600., 1., &[], false).unwrap();
        let s = v.settings.as_mut().unwrap();
        s.on = on;
        s.focus = focus;
        let defaults = awl_core::appearance::Appearance::defaults(0.6);
        for r in &mut s.sliders {
            let value = defaults.get(r.slider);
            r.fraction = r.slider.fraction(value);
            r.text = r.slider.text(value);
        }
        v
    };
    let (opacity, tint) = (renderer.border_opacity, renderer.section_tint);
    for (name, view, frost, contrast) in [
        (
            "placeholder",
            empty.view(800., 600., 1., &[], false).unwrap(),
            None,
            1.,
        ),
        ("config-on", with_values(true, 2), None, 1.),
        ("config-off", with_values(false, 0), None, 1.),
        ("config-frost-20", with_values(true, 1), Some(0.2), 1.),
        ("config-frost-100", with_values(true, 1), Some(1.), 1.),
        ("config-contrast-2", with_values(true, 2), None, 2.),
    ] {
        renderer.border_opacity = frost.unwrap_or(opacity);
        renderer.section_tint = frost.map_or(tint, |f| (f + 0.2).min(1.));
        renderer.contrast = contrast;
        renderer.app_search = Some(view);
        renderer.invalidate_dock();
        renderer
            .redraw_field(&scene, &snapshot, renderer.theme.border)
            .unwrap();
        assert_eq!(scene.surface_ids(), ids);
        renderer
            .export_shader_frame(
                &frame,
                &snapshot,
                renderer.theme.border,
                &out.join(format!("{name}.bgra")),
            )
            .unwrap();
    }
    renderer.border_opacity = opacity;
    renderer.section_tint = tint;
    renderer.contrast = 1.;
    // AWL_070.md H8: the Calculator, empty, with a sum, after "=", an error.
    for (name, typed, hover) in [
        ("calc-empty", "", None),
        (
            "calc-sum",
            "(2+3)×4²−√9",
            Some(awl_core::calculator::Key::Square),
        ),
        ("calc-equals", "(2+3)×4²−√9=", None),
        ("calc-error", "7÷(2−2)=", None),
    ] {
        let mut calc = State::default();
        calc.show();
        calc.growth.advance(1.);
        calc.set_calculator(true);
        calc.calc.type_text(typed);
        let mut v = calc.view(800., 600., 1., &[], false).unwrap();
        v.query = calc.calc.expr.clone();
        let c = v.calculator.as_mut().unwrap();
        c.previous = calc.calc.previous.clone().unwrap_or_default();
        match (calc.calc.failed, calc.calc.answer()) {
            (Some(e), _) => {
                c.answer = e.message().into();
                c.error = true;
            }
            (None, Some(Ok(a))) => c.answer = awl_core::calculator::format(a),
            _ => c.answer = "0".into(),
        }
        c.hovered = hover;
        renderer.app_search = Some(v);
        renderer.invalidate_dock();
        renderer
            .redraw_field(&scene, &snapshot, renderer.theme.border)
            .unwrap();
        assert_eq!(scene.surface_ids(), ids);
        renderer
            .export_shader_frame(
                &frame,
                &snapshot,
                renderer.theme.border,
                &out.join(format!("{name}.bgra")),
            )
            .unwrap();
    }
    // Wallpaper picker (WALLPAPER_PICKER.md): widened section, synthetic
    // gradient thumbnails only.
    use awl_core::wallpaper_picker::{AddSheet, Picker, THUMB_H, THUMB_W};
    let gradient = |a: [u8; 3], c: [u8; 3]| {
        let mut pixels = Vec::with_capacity((THUMB_W * THUMB_H * 4) as usize);
        for y in 0..THUMB_H {
            for x in 0..THUMB_W {
                let t = (x + y) as f32 / (THUMB_W + THUMB_H) as f32;
                let mix = |i: usize| (a[i] as f32 + (c[i] as f32 - a[i] as f32) * t) as u8;
                pixels.extend([mix(2), mix(1), mix(0), 255]);
            }
        }
        Some(std::sync::Arc::new(pixels))
    };
    renderer.wallpaper_titles = std::sync::Arc::new(
        [
            "Generated dunes",
            "Generated scene",
            "Workshop 43 · not subscribed",
        ]
        .map(String::from)
        .to_vec(),
    );
    renderer.wallpaper_thumbs = std::sync::Arc::new(vec![
        gradient([230, 150, 70], [120, 40, 90]),
        gradient([40, 120, 200], [20, 200, 160]),
        None,
    ]);
    let mut wide = State::default();
    wide.show();
    wide.growth.advance(1.);
    wide.set_picker(true);
    let mut picker = Picker::default();
    picker.snap(1, 4);
    let mut count = 4;
    for (step, name) in [
        (0.06, "picker-widening"),
        (1., "picker"),
        (0., "picker-add"),
        (0., "picker-both"),
        (0., "picker-rename"),
    ] {
        wide.wide.advance(step);
        if name == "picker-add" {
            picker.adding = Some(AddSheet {
                link: "steamcommunity.com/sharedfiles/filedetails/?id=42".into(),
                error: None,
            });
        }
        if name == "picker-both" {
            // Seven wallpapers overflow the row: a "+" at both ends.
            let colors = [
                ([230, 150, 70], [120, 40, 90]),
                ([40, 120, 200], [20, 200, 160]),
                ([90, 60, 160], [230, 120, 160]),
                ([30, 90, 60], [200, 220, 120]),
                ([200, 60, 60], [250, 200, 90]),
                ([20, 40, 80], [90, 150, 230]),
                ([120, 120, 120], [230, 230, 230]),
            ];
            renderer.wallpaper_titles = std::sync::Arc::new(
                (1..=7)
                    .map(|n| format!("Generated wallpaper {n}"))
                    .collect(),
            );
            renderer.wallpaper_thumbs =
                std::sync::Arc::new(colors.iter().map(|(a, c)| gradient(*a, *c)).collect());
            let full = search::picker_panel(800., 600., 1., 1.);
            assert!(awl_core::wallpaper_picker::needs_both(7, full, 1.));
            assert!(!awl_core::wallpaper_picker::needs_both(2, full, 1.));
            picker = Picker::default();
            picker.set_leading(true);
            count = 9;
            picker.snap(2, count);
            let v = picker.view(full, count, 1.);
            assert!(v.entry(0).is_none() && v.entry(8).is_none() && v.entry(2) == Some(1));
        }
        if name == "picker-rename" {
            picker.renaming = Some("Evening dunes".into());
        }
        let mut view = wide.view(800., 600., 1., &[], false).unwrap();
        let panel = search::picker_panel(800., 600., 1., wide.wide.value);
        view.picker = Some(picker.view(panel, count, 1.));
        // The app fills the typed field's caret (AWL_148): the name's end
        // while renaming, otherwise the filter's.
        if let Some(p) = &mut view.picker {
            p.mark = Some(awl_core::text_edit::Mark {
                caret: p.renaming.as_ref().map_or(0, |n| n.chars().count()),
                selection: None,
            });
        }
        let mut section = search::section(800., 600.);
        (section.from, section.to) = search::span(800., 600., wide.wide.value);
        let field = BorderField::new(800., 600., awl_core::BorderSpec::default())
            .unwrap()
            .with_sections(vec![section], 12.)
            .unwrap()
            .with_section_depths(&[(600. - view.bounds[1]) as f64])
            .unwrap();
        let snapshot = field.shader_snapshot(b, 96).unwrap();
        renderer.app_search = Some(view);
        renderer.invalidate_dock();
        renderer
            .redraw_field(&scene, &snapshot, renderer.theme.border)
            .unwrap();
        assert_eq!(scene.surface_ids(), ids);
        renderer
            .export_shader_frame(
                &frame,
                &snapshot,
                renderer.theme.border,
                &out.join(format!("{name}.bgra")),
            )
            .unwrap();
    }
    // AWL_147: Quick Browse previews (made-up text, generated pictures).
    {
        use awl_core::browse::{Bitmap, Browse, BrowseView, Overview, Picture, WebResult};
        let px = awl_core::media_tab::ART_PX;
        let art = |a: [u8; 3], c: [u8; 3]| {
            let mut pixels = Vec::with_capacity((px * px * 4) as usize);
            for y in 0..px {
                for x in 0..px {
                    let t = (x + y) as f32 / (2 * px) as f32;
                    let mix = |i: usize| (a[i] as f32 + (c[i] as f32 - a[i] as f32) * t) as u8;
                    pixels.extend([mix(2), mix(1), mix(0), 255]);
                }
            }
            awl_core::dashboard::Art { key: (a[0] as u64) << 16 | (c[1] as u64), pixels: std::sync::Arc::new(pixels) }
        };
        let colors = [
            ([230, 150, 70], [120, 40, 90]),
            ([40, 120, 200], [20, 200, 160]),
            ([90, 60, 160], [230, 120, 160]),
            ([30, 90, 60], [200, 220, 120]),
            ([200, 60, 60], [250, 200, 90]),
            ([20, 40, 80], [90, 150, 230]),
        ];
        let mut model = Browse::default();
        model.begin("generated sample query");
        let results: Vec<WebResult> = (1..=6)
            .map(|n| WebResult {
                title: format!("Generated result {n}: a sample page title"),
                site: format!("example{n}.test"),
                url: format!("https://example{n}.test/page"),
                snippet: "A made-up snippet line that stands in for the page's description text.".into(),
            })
            .collect();
        let overview = Overview {
            label: "AI Overview".into(),
            text: "Generated overview text. This paragraph stands in for the summary Google writes at the top of a search.
A second line keeps going so the column wraps over several lines and shows how longer answers are trimmed at the bottom of the box.
Key points
One more generated sentence to fill the space.".into(),
        };
        let searching = model.clone();
        model.web_reply("generated sample query", Ok((Some(overview), results)));
        model.images_reply(
            "generated sample query",
            Ok((0..12)
                .map(|n| Picture {
                    title: format!("Generated picture {}", n + 1),
                    site: "pictures.test".into(),
                    url: format!("https://pictures.test/{n}.png"),
                    page: format!("https://pictures.test/{n}"),
                    thumb_url: format!("https://thumbs.test/{n}"),
                    thumb: None,
                })
                .collect()),
        );
        let g = model.generation;
        for n in 0..12 {
            let (a, c) = colors[n % colors.len()];
            model.set_thumb(g, n, art(a, c));
        }
        let mut viewer = model.clone();
        viewer.open(2);
        let (w, h) = (480u32, 270u32);
        let mut big = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            for x in 0..w {
                let t = x as f32 / w as f32;
                let u = y as f32 / h as f32;
                big.extend([(90. + 140. * u) as u8, (60. + 120. * t) as u8, (160. + 70. * t) as u8, 255]);
            }
        }
        viewer.set_full(g, 2, Ok(Bitmap { key: 9, size: [w, h], pixels: std::sync::Arc::new(big) }));
        viewer.note = Some("Copied the image address".into());
        let mut check = Browse::default();
        check.begin("generated sample query");
        check.web_reply("generated sample query", Err(awl_core::browse::GOOGLE_CHECK.into()));
        check.images_reply("generated sample query", Ok(viewer.images.clone()));
        check.viewing = None;
        check.full = None;
        let g = check.generation;
        for n in 0..12 {
            let (a, c) = colors[n % colors.len()];
            check.set_thumb(g, n, art(a, c));
        }
        let mut browse = State::default();
        browse.show();
        browse.growth.advance(1.);
        browse.set_browse(true);
        while browse.wide.advance(1. / 60.) {}
        for (name, m, query, hovered) in [
            ("browse-empty", Browse::default(), "", None),
            ("browse-searching", searching, "generated sample query", None),
            ("browse-results", model, "generated sample query", Some(awl_core::browse::Hit::Result(1))),
            ("browse-viewer", viewer, "generated sample query", Some(awl_core::browse::Hit::Copy)),
            ("browse-check", check, "generated sample query", None),
        ] {
            browse.query = query.into();
            let mut view = browse.view(800., 600., 1., &[], false).unwrap();
            let bnd = view.bounds;
            let mut bv = BrowseView::layout(&m, bnd[0], bnd[2], bnd[1] + 10., view.input[1] - 12., 1.);
            bv.hovered = hovered;
            view.browse = Some(bv);
            let mut section = search::section(800., 600.);
            (section.from, section.to) = search::span(800., 600., browse.wide.value);
            let field = BorderField::new(800., 600., awl_core::BorderSpec::default())
                .unwrap()
                .with_sections(vec![section], 12.)
                .unwrap()
                .with_section_depths(&[(600. - view.bounds[1]) as f64])
                .unwrap();
            let snapshot = field.shader_snapshot(b, 96).unwrap();
            renderer.app_search = Some(view);
            renderer.invalidate_dock();
            renderer
                .redraw_field(&scene, &snapshot, renderer.theme.border)
                .unwrap();
            renderer
                .export_shader_frame(
                    &frame,
                    &snapshot,
                    renderer.theme.border,
                    &out.join(format!("{name}.bgra")),
                )
                .unwrap();
        }
    }
    // AWL_148 E4: the caret mid-text, and a selection.
    for (name, mark) in [
        ("edit-caret", awl_core::text_edit::Mark { caret: 9, selection: None }),
        ("edit-selection", awl_core::text_edit::Mark { caret: 16, selection: Some((10, 16)) }),
    ] {
        let mut st = State::default();
        st.show();
        st.growth.advance(1.);
        st.query = "generated sample text".into();
        let mut view = st.view(800., 600., 1., &[], false).unwrap();
        view.mark = Some(mark);
        let mut section = search::section(800., 600.);
        (section.from, section.to) = search::span(800., 600., 0.);
        let field = BorderField::new(800., 600., awl_core::BorderSpec::default())
            .unwrap()
            .with_sections(vec![section], 12.)
            .unwrap()
            .with_section_depths(&[(600. - view.bounds[1]) as f64])
            .unwrap();
        let snapshot = field.shader_snapshot(b, 96).unwrap();
        renderer.app_search = Some(view);
        renderer.invalidate_dock();
        renderer
            .redraw_field(&scene, &snapshot, renderer.theme.border)
            .unwrap();
        renderer
            .export_shader_frame(&frame, &snapshot, renderer.theme.border, &out.join(format!("{name}.bgra")))
            .unwrap();
    }
    // AWL_149 X6: the Extensions view, a visual applied, a pack applied.
    {
        use awl_core::extensions::{self as ext, ExtView, Item, Kind, Tab};
        let outer = b;
        let item = |id: &str, name: &str, kind: Kind, enabled: bool, installed: bool, d: &str| Item {
            id: id.into(),
            name: name.into(),
            kind,
            version: "1.0.0".into(),
            description: d.into(),
            installed,
            enabled,
            busy: false,
            // AWL_150: the repo's own icons (others show their type's glyph).
            icon: std::fs::read(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../extensions").join(id).join("icon.png"),
            )
            .ok()
            .and_then(|b| super::extensions::decode(&b, super::extensions::ICON_PX)),
            settings: false,
            asks: Vec::new(),
        };
        let items = vec![
            item("midnight", "Midnight", Kind::Visual, true, true, "Deep blue glass with rounder corners"),
            item("bahnschrift", "Bahnschrift", Kind::Pack, false, true, "Awl's text in Bahnschrift"),
            item("timer", "Focus timer", Kind::Core, false, true, "A focus timer section"),
        ];
        let browse = vec![
            item("midnight", "Midnight", Kind::Visual, true, true, "Deep blue glass with rounder corners"),
            item("dawn", "Dawn", Kind::Visual, false, false, "Warm light borders"),
            item("bahnschrift", "Bahnschrift", Kind::Pack, false, true, "Awl's text in Bahnschrift"),
        ];
        let mut st = State::default();
        st.show();
        st.growth.advance(1.);
        st.set_extensions(true);
        let base_field = |view: &awl_core::app_search::View, spec: awl_core::BorderSpec| {
            let mut section = search::section(800., 600.);
            (section.from, section.to) = search::span(800., 600., 0.);
            BorderField::new(800., 600., spec)
                .unwrap()
                .with_sections(vec![section], 12.)
                .unwrap()
                .with_section_depths(&[(600. - view.bounds[1]) as f64])
                .unwrap()
        };
        for (name, list, tab, confirm) in [
            ("extensions-installed", &items, Tab::Installed, Some("timer")),
            ("extensions-browse", &browse, Tab::Browse, None),
        ] {
            let mut view = st.view(800., 600., 1., &[], false).unwrap();
            let shown = ext::filter(list, "");
            let vb = view.bounds;
            view.extensions = Some(ExtView::layout(
                &shown,
                tab,
                0,
                confirm,
                (tab == Tab::Browse).then(|| "Installed Midnight — enable it under Installed".to_string()),
                [vb[0], vb[2], vb[1], view.input[1] - 12.],
                1.,
            ));
            let snapshot = base_field(&view, awl_core::BorderSpec::default()).shader_snapshot(outer, 96).unwrap();
            renderer.app_search = Some(view);
            renderer.invalidate_dock();
            renderer.redraw_field(&scene, &snapshot, renderer.theme.border).unwrap();
            renderer
                .export_shader_frame(&frame, &snapshot, renderer.theme.border, &out.join(format!("{name}.bgra")))
                .unwrap();
        }
        // AWL_153 D3: Timed Wallpapers' details, its pictures from the repo.
        {
            let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../extensions/timed-wallpapers");
            let m = ext::parse_manifest(&std::fs::read_to_string(folder.join("extension.json")).unwrap()).unwrap();
            let icon = std::fs::read(folder.join("icon.png")).ok().and_then(|b| super::extensions::decode(&b, super::extensions::ICON_PX));
            let mut d = ext::Details::from_manifest(&m, icon);
            for (k, f) in m.screenshots.iter().enumerate() {
                let (pixels, w, h) = awl_platform::media::picture(&std::fs::read(folder.join(f)).unwrap(), super::extensions::SHOT_PX).unwrap();
                d.images[k] = Some(ext::Sprite { pixels: std::sync::Arc::new(pixels), w, h });
            }
            let mut tw = item("timed-wallpapers", "Timed Wallpapers", Kind::Core, false, false, "");
            tw.installed = false;
            let mut view = st.view(800., 600., 1., &[], false).unwrap();
            let vb = view.bounds;
            let bounds = [vb[0], vb[2], vb[1], view.input[1] - 12.];
            let mut ev = ExtView::layout(&[], Tab::Browse, 0, None, None, bounds, 1.);
            let [left, right, top, bottom] = bounds.map(f64::from);
            ev.details = Some(ext::details_view(&d, Some(ext::primary_for(&tw, Tab::Browse)), true, [left + 16., top + 12., right - 16., bottom - 8.], 1.));
            view.extensions = Some(ev);
            let snapshot = base_field(&view, awl_core::BorderSpec::default()).shader_snapshot(outer, 96).unwrap();
            renderer.app_search = Some(view);
            renderer.invalidate_dock();
            renderer.redraw_field(&scene, &snapshot, renderer.theme.border).unwrap();
            renderer
                .export_shader_frame(&frame, &snapshot, renderer.theme.border, &out.join("extensions-details.bgra"))
                .unwrap();
        }
        // A visual: colours and corners; then a pack: font and one icon.
        let visual = ext::parse_manifest(
            r##"{"id":"midnight","name":"Midnight","version":"1.0.0","type":"visual",
            "visual":{"colors":{"border":"#0b1530","hover":"#3a5a9a","text":"#e8ecf5"},"corner_radius":44,"box_radius":20}}"##,
        )
        .unwrap()
        .visual
        .unwrap();
        let theme_before = renderer.theme;
        let mut commands = State::default();
        commands.show();
        commands.growth.advance(1.);
        commands.query = ">".into();
        let rows: Vec<usize> = (0..awl_core::app_search::COMMANDS.len()).collect();
        for name in ["visual-applied", "pack-applied"] {
            let view = commands.view(800., 600., 1., &rows, false).unwrap();
            let mut spec = awl_core::BorderSpec::default();
            if name == "visual-applied" {
                renderer.theme = ext::colored(theme_before, Some(&visual));
                spec.inner_corner_radius = 44.;
                spec.border_box_corner_radius = 20.;
            } else {
                renderer.theme = theme_before;
                let mut tile = Vec::new();
                for y in 0..48u32 {
                    for x in 0..48u32 {
                        let on = (x as i32 - 24).pow(2) + (y as i32 - 24).pow(2) < 400;
                        tile.extend(if on { [40u8, 170, 250, 255] } else { [0, 0, 0, 0] });
                    }
                }
                renderer
                    .set_pack(Some(awl_render::PackFonts {
                        ui: Some("Bahnschrift".into()),
                        images: vec![(0xE8EF, tile, 48, 48)],
                        ..Default::default()
                    }))
                    .unwrap();
                let (ui, icons, images) = renderer.font_names();
                assert_eq!((ui.as_str(), icons.as_str(), images), ("Bahnschrift", "Segoe Fluent Icons", 1));
            }
            let snapshot = base_field(&view, spec).shader_snapshot(outer, 96).unwrap();
            renderer.app_search = Some(view);
            renderer.invalidate_dock();
            renderer.redraw_field(&scene, &snapshot, renderer.theme.border).unwrap();
            renderer
                .export_shader_frame(&frame, &snapshot, renderer.theme.border, &out.join(format!("{name}.bgra")))
                .unwrap();
        }
        // A missing font is reported; no pack gives Awl's own back.
        let err = renderer
            .set_pack(Some(awl_render::PackFonts { ui: Some("No Such Font 149".into()), ..Default::default() }))
            .unwrap_err();
        assert!(err.contains("isn't installed"), "{err}");
        renderer.set_pack(None).unwrap();
        assert_eq!(renderer.font_names(), ("Segoe UI".into(), "Segoe Fluent Icons".into(), 0));
        renderer.theme = theme_before;
    }
    // AWL_158 V1: a pinned row beside rows that aren't.
    let mut pinned = state.view(800., 600., 1., &[7, 8, 9], false).unwrap();
    pinned.pinned = vec![7];
    pinned.favorites = vec![7, 8];
    pinned.query.clear();
    renderer.app_search = Some(pinned);
    renderer.invalidate_dock();
    renderer
        .redraw_field(&scene, &snapshot, renderer.theme.border)
        .unwrap();
    renderer
        .export_shader_frame(
            &frame,
            &snapshot,
            renderer.theme.border,
            &out.join("pinned.bgra"),
        )
        .unwrap();
    state.close();
    for _ in 0..12 {
        state.growth.advance(1. / 60.);
        renderer.app_search = state.view(800., 600., 1., &matches, false);
        renderer.invalidate_dock();
        let f = nominal
            .clone()
            .with_section_depths(&[440. * state.growth.value as f64])
            .unwrap();
        renderer
            .redraw_field(
                &scene,
                &f.shader_snapshot(b, 96).unwrap(),
                renderer.theme.border,
            )
            .unwrap();
        assert_eq!(scene.surface_ids(), ids);
    }
    assert!(renderer.app_search.is_none());
    assert_eq!(renderer.scene_rebuilds, rebuilds);
    assert_eq!(renderer.empty_content_commits, 0);
    println!("search_growth stable_ids=true rebuild_delta=0 empty_commits=0 synthetic_exports=31");
    renderer.release_scene(scene);
}
