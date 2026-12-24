//! Slice-2 native gates for the right-edge drawer (RIGHT_SYSTEM_PANEL.md).
//! Synthetic monitors and HWNDs only; no device, radio or Settings action.
use super::*;
use awl_core::system_panel::{self as sp, Drawer, FeedState, Setting, Slots, Tab};

fn sections(c: &Config, w: f64, h: f64, drawer: Option<f64>) -> Vec<awl_core::Section> {
    let mut s = hover_detail::sections(c, w, h, &Default::default()).unwrap();
    if let Some(p) = drawer {
        system_drawer::reserve(&mut s, w, h, p);
    }
    s
}
fn base(c: &Config, w: f64, h: f64, sections: Vec<awl_core::Section>) -> BorderField {
    BorderField::new(w, h, c.border_spec(w, h).unwrap())
        .unwrap()
        .with_sections(sections, c.frame.merge_blend_radius)
        .unwrap()
}
fn depths(sections: &[awl_core::Section], growth: f32, drawer: f64, w: f64) -> Vec<f64> {
    sections
        .iter()
        .map(|s| {
            // The app holds the slim strip open while the drawer is visible.
            if s.id == awl_core::quick_controls::ID {
                let held = if drawer > 0. { 1. } else { growth };
                awl_core::quick_controls::depth(held, drawer, w)
            } else if s.id == awl_core::quick_controls::DRAWER_ID {
                awl_core::quick_controls::drawer_depth(drawer, w)
            } else {
                0.
            }
        })
        .collect()
}
fn bytes(strips: &[Rect]) -> u64 {
    strips
        .iter()
        .map(|r| r.width as u64 * r.height as u64 * 8)
        .sum()
}

#[test]
#[ignore = "release-mode CPU allocation matrix; writes target/system-drawer/allocation.csv"]
fn drawer_allocation_budget_matrix_report() {
    let mut c = Config::load(None).unwrap();
    c.home_dock = true;
    let out = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/system-drawer");
    std::fs::create_dir_all(&out).unwrap();
    let mut csv = String::from(
        "width_dip,height_dip,dpi,partitioned,before_right_px,after_right_px,before_bytes,after_bytes,detached_bytes,right_budget_bytes,right_after_bytes\n",
    );
    let mut cases = 0;
    let mut preexisting = 0;
    for w in [640., 800., 1280., 1600.] {
        for h in [300., 360., 480., 600., 768., 900., 1080.] {
            for dpi in [96u32, 120, 144, 192] {
                let scale = f64::from(dpi) / 96.;
                let b = Rect {
                    x: 0,
                    y: 0,
                    width: (w * scale).round() as i32,
                    height: (h * scale).round() as i32,
                };
                // Field extent must match the physical monitor exactly.
                let (fw, fh) = (b.width as f64 / scale, b.height as f64 / scale);
                let before = FrameGeometry::from_field(
                    b,
                    dpi,
                    &base(&c, fw, fh, sections(&c, fw, fh, None)),
                );
                let after_sections = sections(&c, fw, fh, Some(0.));
                let after_base = base(&c, fw, fh, after_sections.clone());
                let after = FrameGeometry::from_field(b, dpi, &after_base);
                // A size the unchanged geometry already rejects is recorded, not
                // rescued; the drawer must not add a new rejection.
                let (before, after) = match (before, after) {
                    (Ok(before), Ok(after)) => (before, after),
                    (Err(e), Err(_)) => {
                        csv.push_str(&format!(
                            "{w},{h},{dpi},preexisting_reject:{e}
"
                        ));
                        preexisting += 1;
                        continue;
                    }
                    (Ok(_), Err(e)) => panic!("drawer regression {w}x{h}@{dpi}: {e}"),
                    (Err(e), Ok(_)) => panic!("unexpected before-only reject {w}x{h}@{dpi}: {e}"),
                };
                assert_eq!(after.strips.len(), 4, "{w}x{h}@{dpi}");
                // Allocation is independent of slim/drawer state (nominal reservation).
                for (growth, drawer) in [(1., 0.), (1., 0.5), (0., 1.)] {
                    let s = sections(&c, fw, fh, Some(drawer));
                    let f = base(&c, fw, fh, s.clone())
                        .with_section_depths(&depths(&s, growth, drawer, fw))
                        .unwrap();
                    let g = FrameGeometry::from_field(b, dpi, &f)
                        .unwrap_or_else(|e| panic!("state {w}x{h}@{dpi} {drawer}: {e}"));
                    assert_eq!(g.strips, after.strips, "{w}x{h}@{dpi} drawer={drawer}");
                }
                let partitioned = after.strips.iter().all(|r| r.width == b.width);
                let right = |g: &FrameGeometry| {
                    if partitioned { 0 } else { g.strips[3].width }
                };
                let budget =
                    ((sp::drawer_width(fw) + f64::from(awl_core::quick_controls::WIDTH) + 31.)
                        * scale)
                        .ceil() as u64
                        * b.height as u64
                        * 8;
                let right_bytes = if partitioned {
                    0
                } else {
                    after.strips[3].width as u64 * after.strips[3].height as u64 * 8
                };
                if !partitioned {
                    assert!(
                        right_bytes <= budget,
                        "{w}x{h}@{dpi}: {right_bytes} > {budget}"
                    );
                }
                assert!(bytes(&after.strips) <= 64 * 1024 * 1024);
                let power = after_sections.len() - 1;
                let detached = after_base
                    .clone()
                    .with_free_section(power, [fw / 2., fh / 2.], [120., 44.])
                    .unwrap();
                let motion = detached.motion_frame(b, dpi, &after.strips).unwrap();
                csv.push_str(&format!(
                    "{w},{h},{dpi},{partitioned},{},{},{},{},{},{budget},{right_bytes}\n",
                    right(&before),
                    right(&after),
                    bytes(&before.strips),
                    bytes(&after.strips),
                    bytes(&motion.strips),
                ));
                cases += 1;
            }
        }
    }
    std::fs::write(out.join("allocation.csv"), csv).unwrap();
    println!(
        "DRAWER_ALLOCATION cases={cases} preexisting_rejects={preexisting} strips=4 budget=PASS"
    );
}

#[test]
#[ignore = "native synthetic HWND: drawer progress exact input, stable surfaces, exports, 10 s idle"]
fn drawer_native_progress_exact_input_stable_surfaces() {
    let _a = Apartment::new().unwrap();
    awl_platform::register_class().unwrap();
    let mut c = Config::load(None).unwrap();
    c.home_dock = true;
    let mut renderer = Renderer::new().unwrap();
    assert!(renderer.gpu_active());
    renderer.frame_underlay = true;
    let out = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/system-drawer");
    std::fs::create_dir_all(&out).unwrap();
    let tiles = sp::quick_tiles(&Slots::default());
    let mut slots = Slots::default();
    let mut cases = 0;
    let fixtures: [(f64, f64, u32, bool); 7] = [
        (1600., 900., 96, false),
        (1600., 900., 96, true),
        (1600., 900., 120, false),
        (1600., 900., 144, false),
        (1600., 900., 192, false),
        (640., 300., 96, false),
        (1280., 1080., 144, false),
    ];
    for (w, h, dpi, covered) in fixtures {
        let scale = f64::from(dpi) / 96.;
        let b = Rect {
            x: 0,
            y: 0,
            width: (w * scale).round() as i32,
            height: (h * scale).round() as i32,
        };
        let (fw, fh) = (b.width as f64 / scale, b.height as f64 / scale);
        let overlay = Overlay::new(awl_platform::Monitor {
            name: "Awl generated drawer fixture".into(),
            bounds: b,
            work: b,
        })
        .unwrap();
        let build = |p: f64, growth: f32| {
            let s = sections(&c, fw, fh, Some(p));
            let mut f = base(&c, fw, fh, s.clone())
                .with_section_depths(&depths(&s, growth, p, fw))
                .unwrap();
            if covered {
                // A maximized window covering the whole work area.
                let windows = shell_geometry::windows(
                    &c,
                    vec![WindowBite {
                        creation_id: 1,
                        piece_index: 0,
                        x0: -8.,
                        y0: -8.,
                        x1: fw + 8.,
                        y1: fh + 8.,
                    }],
                    fw,
                    fh,
                    // The app keeps the right edge revealed while the pointer is
                    // on the slim controls or the drawer (hook control rects).
                    [0., 1., 0., 0.],
                );
                f = f
                    .with_windows(
                        windows,
                        WindowSpec {
                            margin: c.frame.window_margin,
                            smoothing: c.frame.window_smoothing,
                            corner_radius: c.frame.window_corner_radius,
                        },
                    )
                    .unwrap()
                    .with_straight_edge_guard();
            }
            f
        };
        let closed = build(0., 0.);
        let allocation = FrameGeometry::from_field(b, dpi, &closed).unwrap();
        assert_eq!(allocation.strips.len(), 4);
        let mut scene = renderer
            .attach_field(
                overlay.hwnd,
                &allocation,
                &closed.shader_snapshot(b, dpi).unwrap(),
                c.color().unwrap(),
            )
            .unwrap();
        let ids = scene.surface_ids();
        let before = (renderer.scene_rebuilds, renderer.populated_swaps);
        let steps: [(f32, f64); 12] = [
            (0.5, 0.),
            (1., 0.),
            (1., 0.000001),
            (1., 0.01),
            (1., 0.1),
            (1., 0.35),
            (0.6, 0.6),
            (0., 1.),
            (0., 0.75),
            (0., 0.3),
            (0., 0.01),
            (0., 0.),
        ];
        for (step, (growth, p)) in steps.into_iter().enumerate() {
            let field = build(p, growth);
            let exact = FrameGeometry::from_field(b, dpi, &field)
                .unwrap_or_else(|e| panic!("{w}x{h}@{dpi} p={p}: {e}"));
            assert_eq!(exact.strips, allocation.strips, "allocation moved at p={p}");
            let region = awl_platform::Region::for_frame(&exact).unwrap();
            for y in (0..b.height).step_by(37) {
                for x in (0..b.width).step_by(29) {
                    let d = field.sample(x as f64 / scale, y as f64 / scale);
                    if d < -2. / scale {
                        assert!(region.contains(x, y), "{w}x{h}@{dpi} p={p} inside {x},{y}");
                    }
                    if d > 2. / scale {
                        assert!(
                            !region.contains(x, y),
                            "{w}x{h}@{dpi} p={p} outside {x},{y}"
                        );
                    }
                }
            }
            // Every drawer content rect lies inside the field once fully open.
            let mut drawer = Drawer::default();
            drawer.growth.value = p as f32;
            drawer.open = p > 0.;
            if p == 1. {
                let layout = drawer.layout(fw, fh, &tiles);
                let mut strip = awl_core::quick_controls::Panel::default();
                strip.growth.value = 1.;
                strip.offset = awl_core::quick_controls::drawer_depth(1., fw) as f32;
                let strip_view = strip.view(fw as f32, fh as f32, 1.).unwrap();
                let tracks: Vec<[f64; 4]> = strip_view
                    .tracks
                    .iter()
                    .chain(strip_view.labels.iter())
                    .map(|t| t.map(f64::from))
                    .collect();
                for r in layout
                    .tabs
                    .iter()
                    .chain(layout.slots.iter())
                    .chain(layout.quick.iter().map(|q| &q.1))
                    .chain([&layout.all_settings])
                    .chain(layout.links.iter())
                    .chain(tracks.iter())
                    .filter(|r| r[3] <= layout.footer[3])
                {
                    for [x, y] in [[r[0], r[1]], [r[2], r[3]], [r[0], r[3]], [r[2], r[1]]] {
                        assert!(
                            field.sample(x, y) < 0.,
                            "{w}x{h}@{dpi} content outside {x},{y}"
                        );
                    }
                }
            }
            overlay.apply_region(&exact).unwrap();
            let mut quick = awl_core::quick_controls::Panel::default();
            quick.values = [Some(55), Some(70)];
            quick.growth.value = if p > 0. { 1. } else { growth };
            quick.offset = awl_core::quick_controls::drawer_depth(p, fw) as f32;
            renderer.quick_controls = quick.view(fw as f32, fh as f32, scale as f32);
            // NOTIFICATION_ACCESS.md gate N6: every access state of the tab.
            let variants: &[(&str, Tab, Option<usize>, FeedState)] =
                if p == 1. && dpi == 96 && !covered {
                    &[
                        ("system", Tab::Configuration, None, FeedState::NotEnabled),
                        ("assign", Tab::Configuration, Some(2), FeedState::NotEnabled),
                        (
                            "notifications",
                            Tab::Notifications,
                            None,
                            FeedState::NotEnabled,
                        ),
                        (
                            "notifications-ask",
                            Tab::Notifications,
                            None,
                            FeedState::Ask,
                        ),
                        (
                            "notifications-asking",
                            Tab::Notifications,
                            None,
                            FeedState::Asking,
                        ),
                        (
                            "notifications-allowed",
                            Tab::Notifications,
                            None,
                            FeedState::Allowed,
                        ),
                        (
                            "notifications-denied",
                            Tab::Notifications,
                            None,
                            FeedState::Denied,
                        ),
                        // Checkpoint 2 gate C5: synthetic notifications only.
                        ("list-empty", Tab::Notifications, None, FeedState::Empty),
                        ("list-one", Tab::Notifications, None, FeedState::Ready),
                        ("list-three", Tab::Notifications, None, FeedState::Ready),
                        ("list-scrolled", Tab::Notifications, None, FeedState::Ready),
                        ("list-delete", Tab::Notifications, None, FeedState::Ready),
                        ("list-swipe", Tab::Notifications, None, FeedState::Ready),
                        ("list-fall", Tab::Notifications, None, FeedState::Ready),
                        // GLASS_HOVER_AND_UPDATE.md G3: frosted hover.
                        (
                            "hover-tile",
                            Tab::Configuration,
                            None,
                            FeedState::NotEnabled,
                        ),
                        (
                            "hover-link",
                            Tab::Configuration,
                            None,
                            FeedState::NotEnabled,
                        ),
                        ("list-hover", Tab::Notifications, None, FeedState::Ready),
                        // AWL_RUNNER.md G7: the game screens and the dot.
                        ("runner-idle", Tab::Notifications, None, FeedState::Empty),
                        ("runner-ready", Tab::Notifications, None, FeedState::Empty),
                        ("runner-running", Tab::Notifications, None, FeedState::Empty),
                        ("runner-duck", Tab::Notifications, None, FeedState::Empty),
                        ("runner-over", Tab::Notifications, None, FeedState::Empty),
                        ("runner-dot", Tab::Notifications, None, FeedState::Ready),
                        // AWL_146: the game picker (hovered) and Awl Snake.
                        ("runner-pick", Tab::Notifications, None, FeedState::Empty),
                        // AWL_160: the same scenes at Christmas.
                        ("runner-festive-idle", Tab::Notifications, None, FeedState::Empty),
                        ("runner-festive-running", Tab::Notifications, None, FeedState::Empty),
                        ("runner-festive-duck", Tab::Notifications, None, FeedState::Empty),
                        ("snake-ready", Tab::Notifications, None, FeedState::Empty),
                        ("snake-running", Tab::Notifications, None, FeedState::Empty),
                        ("snake-over", Tab::Notifications, None, FeedState::Empty),
                        // AWL_150: game extensions on the scene, a skinned
                        // run and snake, each with the best beside the score.
                        ("runner-extra", Tab::Notifications, None, FeedState::Empty),
                        ("runner-skin", Tab::Notifications, None, FeedState::Empty),
                        ("snake-skin", Tab::Notifications, None, FeedState::Empty),
                        // AWL_155 M9: a game-maker game (the repo's Coin Catch).
                        ("custom-ready", Tab::Notifications, None, FeedState::Empty),
                        ("custom-playing", Tab::Notifications, None, FeedState::Empty),
                        ("custom-over", Tab::Notifications, None, FeedState::Empty),
                        // AWL_152 C7: a core extension's side panel page.
                        ("ext-page", Tab::Ext(0), None, FeedState::Empty),
                    ]
                } else {
                    &[("plain", Tab::Configuration, None, FeedState::NotEnabled)]
                };
            for &(name, tab, selected, feed) in variants {
                drawer.set_ext_pages(if name == "ext-page" { vec![pulse_page()] } else { Vec::new() });
                renderer.festive = name
                    .contains("festive")
                    .then(|| awl_core::festive::state(true, 12, 25, 7).unwrap());
                drawer.tab = tab;
                drawer.feed = feed;
                drawer.drag = None;
                drawer.hovered = match name {
                    "hover-tile" => Some(sp::Item::Quick(Setting::Cast)),
                    "hover-link" => Some(sp::Item::Link(1)),
                    _ => None,
                };
                if let Some(slot) = selected {
                    // Mid-drag: Cast held over the slot, drop target lit.
                    let layout = drawer.layout(fw, fh, &tiles);
                    let cast = layout
                        .quick
                        .iter()
                        .find(|q| q.0 == Setting::Cast)
                        .unwrap()
                        .1;
                    let t = layout.slots[slot];
                    drawer.begin_drag(
                        sp::Item::Quick(Setting::Cast),
                        &Slots::default(),
                        &layout,
                        [cast[0] + 20., cast[1] + 20.],
                    );
                    drawer.drag_to(
                        &layout,
                        &Slots::default(),
                        [(t[0] + t[2]) / 2. - 30., (t[1] + t[3]) / 2.],
                    );
                    drawer.advance_with(1., &Slots::default(), |_| None);
                    drawer.growth.value = 1.;
                }

                slots = Slots::default();
                // As in the app: eased on/off follows the tiles' live values.
                drawer.advance_with(1., &slots, |s| {
                    Some(matches!(s, Setting::Wifi | Setting::Battery))
                });
                drawer.growth.value = p as f32;
                renderer.system_drawer =
                    drawer.view(fw, fh, scale as f32, &slots, feed, |s| match s {
                        Setting::Wifi => sp::Value::Toggle {
                            actual: awl_core::system_status::Radio::On,
                            busy: false,
                            fallback: false,
                            status: None,
                        },
                        Setting::Bluetooth => sp::Value::Toggle {
                            actual: awl_core::system_status::Radio::Off,
                            busy: false,
                            fallback: false,
                            status: None,
                        },
                        Setting::Volume => sp::Value::Text("55%".into()),
                        Setting::Battery => sp::Value::Text("80%".into()),
                        _ => sp::Value::OpenSettings,
                    });
                if let (Some(v), true) =
                    (renderer.system_drawer.as_mut(), name.starts_with("list-"))
                {
                    let viewport = drawer.layout(fw, fh, &tiles).viewport;
                    v.feed_list = synthetic_list(name, viewport, scale as f32);
                }
                if let (Some(v), true) =
                    (renderer.system_drawer.as_mut(), name.starts_with("runner-"))
                {
                    let viewport = drawer.layout(fw, fh, &tiles).viewport;
                    let mut game = synthetic_game(&name.replace("-festive", ""));
                    if name == "runner-extra" {
                        game.extras = vec!["Space Dash".into(), "Neon Snake".into()];
                    }
                    let mut rv = awl_core::runner::view(
                        &game,
                        viewport,
                        scale as f32,
                        name == "runner-dot",
                        false,
                    );
                    if name == "runner-pick" {
                        rv.pick_hover = Some(1);
                    }
                    if name == "runner-skin" {
                        rv.skin = Some(repo_skin("space-dash"));
                    }
                    v.runner = Some(rv);
                }
                if let (Some(v), true) =
                    (renderer.system_drawer.as_mut(), name.starts_with("snake-"))
                {
                    let viewport = drawer.layout(fw, fh, &tiles).viewport;
                    let mut g = awl_core::snake::Game::default();
                    g.show(viewport);
                    if name != "snake-ready" {
                        g.start();
                        g.food = [g.cols - 4, 3];
                        // A 12-cell snake bent twice, heading up.
                        let mut body: Vec<[i32; 2]> = (0..4).map(|k| [10, 6 + k]).collect();
                        body.extend((0..5).map(|k| [10 - k, 10]));
                        body.extend((1..4).map(|k| [6, 10 + k]));
                        g.body = body.into_iter().collect();
                        g.dir = awl_core::snake::Dir::Up;
                        g.score = 9;
                        g.best = 31;
                    }
                    if name == "snake-over" {
                        g.screen = awl_core::snake::Screen::Over;
                    }
                    let mut sv = awl_core::snake::view(&g, viewport, scale as f32, false, false);
                    if name == "snake-skin" {
                        sv.skin = Some(repo_skin("neon-snake"));
                    }
                    v.snake = Some(sv);
                }
                if let (Some(v), true) =
                    (renderer.system_drawer.as_mut(), name.starts_with("custom-"))
                {
                    let viewport = drawer.layout(fw, fh, &tiles).viewport;
                    v.custom = Some(custom_preview(name, viewport, scale as f32));
                }
                let motion = field.motion_frame(b, dpi, &allocation.strips).unwrap();
                let snapshot = field.shader_snapshot(b, dpi).unwrap();
                renderer
                    .update_scene(&mut scene, &motion, &snapshot, c.color().unwrap())
                    .unwrap();
                assert_eq!(scene.content_surfaces(), 4);
                assert_eq!(scene.surface_ids(), ids);
                assert_eq!((renderer.scene_rebuilds, renderer.populated_swaps), before);
                assert_eq!(renderer.empty_content_commits, 0);
                if dpi == 96 && w == 1600. && !covered && [1, 5, 7, 9].contains(&step) {
                    renderer
                        .export_shader_frame(
                            &motion,
                            &snapshot,
                            c.color().unwrap(),
                            &out.join(format!("drawer-{name}-step-{step}.bgra")),
                        )
                        .unwrap();
                }
                cases += 1;
            }
        }
        renderer.system_drawer = None;
        renderer.release_scene(scene);
        println!("DRAWER_CYCLE {w}x{h}@{dpi} covered={covered} stable_surfaces=true rebuilds=0");
    }
    let _ = &mut slots;
    let idle = (renderer.presents, renderer.commits);
    std::thread::sleep(std::time::Duration::from_secs(10));
    assert_eq!(idle, (renderer.presents, renderer.commits));
    println!(
        "DRAWER_NATIVE cases={cases} surfaces=4 rebuilds=0 empty_commits=0 closed_idle_delta=0/0"
    );
}

/// AWL_155 M9: Coin Catch on its Ready screen, mid-game, or over.
fn custom_preview(name: &str, vp: [f64; 4], scale: f32) -> awl_core::game_maker::View {
    use awl_core::game_maker as gm;
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../extensions/coin-catch");
    let m = awl_core::extensions::parse_manifest(&std::fs::read_to_string(dir.join("extension.json")).unwrap()).unwrap();
    let g = m.game.as_ref().unwrap();
    let skin = super::extensions::skin(&dir, g);
    let mut game = gm::Game::default();
    game.load(g.custom.clone().unwrap(), 42, 2026);
    if name != "custom-ready" {
        game.press(gm::SPACE);
        // Play a few seconds, the basket following the lowest coin.
        let p = g.custom.clone().unwrap();
        let kind = |n: &str| p.kinds.iter().position(|k| k.name == n).unwrap();
        for _ in 0..60 * 9 {
            let b = game.objs.iter().find(|o| o.kind == kind("basket")).map_or(0., |o| o.x);
            let t = game.objs.iter().filter(|o| o.kind == kind("coin")).max_by(|a, c| a.y.total_cmp(&c.y)).map(|o| o.x);
            game.set_held(match t {
                Some(t) if t < b - 4. => 1,
                Some(t) if t > b + 4. => 2,
                _ => 0,
            });
            game.advance(1. / 60.);
        }
    }
    if name == "custom-over" {
        game.score = 23.;
        game.values[0] = 0.;
        game.advance(1. / 60.);
    }
    let mut v = gm::view(&mut game, vp, scale, false, false).unwrap();
    v.images = Some(skin.images.clone());
    v
}
/// Scripted game states for the G7 previews (AWL_RUNNER.md).
/// AWL_150: a repo example game's look (its own pictures).
fn repo_skin(id: &str) -> std::sync::Arc<awl_core::extensions::Skin> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../extensions").join(id);
    let m = awl_core::extensions::parse_manifest(&std::fs::read_to_string(dir.join("extension.json")).unwrap()).unwrap();
    std::sync::Arc::new(super::extensions::skin(&dir, m.game.as_ref().unwrap()))
}
fn synthetic_game(name: &str) -> awl_core::runner::Game {
    use awl_core::runner::{DRIFT, Game, Kind, Obstacle, Screen};
    let mut g = Game::default();
    let rock = |x: f64, w: f64, h: f64| Obstacle {
        kind: Kind::Rock,
        x,
        y: 0.,
        w,
        h,
    };
    match name {
        "runner-idle" | "runner-pick" | "runner-extra" => {}
        "runner-ready" => g.show(),
        "runner-running" | "runner-dot" | "runner-skin" => {
            g.show();
            g.screen = Screen::Running;
            g.distance = 4210.;
            g.best = 512;
            g.height = 46.;
            g.steps = 900;
            g.obstacles = vec![rock(52., 22., 28.), rock(240., 34., 38.)];
        }
        "runner-duck" => {
            g.show();
            g.screen = Screen::Running;
            g.distance = 6480.;
            g.duck = true;
            g.steps = 1500;
            let (y, h) = DRIFT[1];
            g.obstacles = vec![Obstacle {
                kind: Kind::Drifter(1),
                x: 30.,
                y,
                w: 26.,
                h,
            }];
        }
        "runner-over" => {
            g.show();
            g.screen = Screen::Over;
            g.distance = 1870.;
            g.best = 512;
            g.obstacles = vec![rock(46., 26., 32.)];
        }
        _ => unreachable!(),
    }
    g
}

/// Synthetic notification lists for the C5 review exports: made-up apps and
/// texts, generated round logos. No real notification is read.
fn synthetic_list(
    name: &str,
    viewport: [f64; 4],
    scale: f32,
) -> Option<awl_core::notification_list::ListView> {
    use awl_core::{notification_list as list, system_panel as sp};
    let note = |id: u32, app: &str, title: &str, body: &str, age: u64| sp::Notification {
        id,
        app: app.into(),
        title: title.into(),
        body: body.into(),
        arrived: 10_000 - age,
    };
    let entries = match name {
        "list-one" => vec![
            note(
                1,
                "Sample Recorder",
                "Recording started",
                "Recording to the sample folder now",
                5,
            ),
            note(
                2,
                "Sample Recorder",
                "Recording stopped",
                "Recording saved to the sample folder",
                20,
            ),
            note(
                3,
                "Sample Recorder",
                "Screenshot taken",
                "Screenshot stored in the sample folder",
                40,
            ),
        ],
        "list-three" | "list-scrolled" | "list-delete" | "list-swipe" | "list-fall"
        | "list-hover" => {
            let mut v = vec![
                note(
                    1,
                    "Sample Recorder",
                    "Recording started",
                    "Recording to the sample folder now",
                    5,
                ),
                note(
                    2,
                    "Sample Recorder",
                    "Recording stopped",
                    "Recording saved to the sample folder",
                    20,
                ),
                note(
                    3,
                    "Demo Mail",
                    "New message",
                    "A generated message preview that is long enough to wrap onto a second line in the card",
                    300,
                ),
                note(
                    4,
                    "Demo Mail",
                    "Weekly digest",
                    "Three generated items are waiting",
                    4000,
                ),
                note(
                    5,
                    "Test Updater",
                    "Update ready",
                    "Restart to finish a synthetic update",
                    90_000 % 10_000,
                ),
            ];
            if name == "list-scrolled" {
                for i in 0..8 {
                    v.push(note(
                        10 + i,
                        &format!("Generated App {i}"),
                        "Generated title",
                        "Generated body text for scrolling",
                        500 + u64::from(i) * 60,
                    ));
                }
            }
            v
        }
        _ => Vec::new(),
    };
    let mut feed = sp::Feed::default();
    feed.set_access(sp::NotificationAccess::Allowed);
    feed.replace(entries);
    let groups = feed.groups();
    // Checkpoint 3 (gate D6): delete buttons, a mid-swipe and a mid-fall frame.
    let expanded = |app: &str| {
        matches!(name, "list-three" | "list-delete" | "list-swipe") && app == "Demo Mail"
    };
    let spec: Vec<list::GroupSpec> = groups
        .iter()
        .map(|g| list::GroupSpec {
            leave: g
                .entries
                .iter()
                .map(|e| (name == "list-swipe" && e.id == 3).then_some(0.13))
                .collect(),
            expanded: expanded(g.app),
        })
        .collect();
    let layout = list::layout(viewport, &spec);
    let fall = (name == "list-fall").then_some(0.3);
    let scroll = if name == "list-scrolled" {
        layout.max_scroll()
    } else {
        0.
    };
    // Generated logo: a soft two-tone disc, premultiplied BGRA.
    let logo = |app: &str| -> Option<std::sync::Arc<[u8]>> {
        if app.starts_with("Generated") {
            return None; // exercises the initial-letter fallback
        }
        let tone = (app.len() as u8).wrapping_mul(23);
        let mut px = vec![0u8; 32 * 32 * 4];
        for y in 0..32 {
            for x in 0..32 {
                let d = ((x as f32 - 15.5).powi(2) + (y as f32 - 15.5).powi(2)).sqrt();
                let a = ((15.5 - d).clamp(0., 1.) * 255.) as u8;
                let f = a as f32 / 255.;
                let i = (y * 32 + x) * 4;
                px[i] = (f * (120 + tone / 2) as f32) as u8;
                px[i + 1] = (f * (90 + y as u8 * 3) as f32) as u8;
                px[i + 2] = (f * (60 + x as u8 * 4) as f32) as u8;
                px[i + 3] = a;
            }
        }
        Some(px.into())
    };
    (!groups.is_empty()).then(|| {
        list::view(
            &layout,
            &groups,
            expanded,
            logo,
            10_000,
            scale,
            scroll,
            (name == "list-hover").then_some(list::ListHit::Badge(0)),
            fall,
        )
    })
}

/// AWL_152 C7: Pulse's page with made-up readings.
fn pulse_page() -> awl_core::core_extension::SectionState {
    use awl_core::core_extension::{self as ce};
    let def = ce::SectionDef { id: "page".into(), title: "Pulse".into(), place: ce::Place::Drawer };
    let mut st = ce::SectionState::new("pulse", &def, false);
    st.set_tree(&pulse_tree());
    st
}
pub(crate) fn pulse_tree() -> serde_json::Value {
    serde_json::json!([
        { "type": "text", "text": "Pulse", "style": "title" },
        { "type": "value", "label": "CPU", "value": "23%" },
        { "type": "bar", "value": 0.23 },
        { "type": "value", "label": "Highest", "value": "61%" },
        { "type": "value", "label": "Memory", "value": "6.4 of 16 GB" },
        { "type": "bar", "value": 0.4 },
        { "type": "value", "label": "Battery", "value": "80% charging" },
        { "type": "bar", "value": 0.8 },
        { "type": "space", "size": 6 },
        { "type": "row", "children": [
            { "type": "button", "id": "pause", "label": "Pause" },
            { "type": "button", "id": "reset", "label": "Reset highest" } ] }
    ])
}
