//! Generated-only dock and detail crossing fixture. No installed app launch.
use super::*;
use awl_core::home_dock::{Category, Groups, Hit};
fn fixture_field(
    c: &Config,
    b: Rect,
    dpi: u32,
    base: BorderField,
    detail: &awl_core::Section,
    depth: f64,
    covered: bool,
) -> (BorderField, Vec<Rect>) {
    if !covered {
        return (base, vec![]);
    }
    let scale = dpi as f64 / 96.;
    let mut windows = shell_geometry::windows(
        c,
        vec![WindowBite {
            creation_id: 1,
            piece_index: 0,
            x0: -8.,
            y0: -8.,
            x1: b.width as f64 / scale + 8.,
            y1: b.height as f64 / scale + 8.,
        }],
        b.width as f64 / scale,
        b.height as f64 / scale,
        [0., 0., 0., 1.],
    );
    let mut cuts = shell_geometry::opaque(c, vec![b], dpi, b.width, b.height, [0., 0., 0., 1.]);
    shell_geometry::protect_detail(
        c,
        &awl_platform::tracking::Tracker::new(),
        &mut windows,
        &mut cuts,
        dpi,
        hover_detail::coverage(detail, depth, None),
    );
    let f = base
        .with_windows(
            windows,
            WindowSpec {
                margin: c.frame.window_margin,
                smoothing: c.frame.window_smoothing,
                corner_radius: c.frame.window_corner_radius,
            },
        )
        .unwrap()
        .with_straight_edge_guard()
        .without_rects(
            cuts.iter()
                .map(|r| WindowBite {
                    creation_id: 1,
                    piece_index: 0,
                    x0: r.x as f64 / scale,
                    y0: r.y as f64 / scale,
                    x1: r.right() as f64 / scale,
                    y1: r.bottom() as f64 / scale,
                })
                .collect(),
        )
        .unwrap();
    (f, cuts)
}
#[test]
#[ignore = "native generated Favorites dock, source bridge exact input and static idle"]
fn favorites_bridge_preview_input_and_idle() {
    let _apartment = Apartment::new().unwrap();
    awl_platform::register_class().unwrap();
    let mut c = Config::load(None).unwrap();
    c.home_dock = true;
    c.frame.border_left_thickness = Some(46.8);
    let mut renderer = Renderer::new().unwrap();
    assert!(renderer.gpu_active());
    renderer.frame_underlay = true;
    let categories = [
        Category::Home,
        Category::Pinned,
        Category::Favorites,
        Category::Favorites,
        Category::Favorites,
    ];
    renderer.dock_icons = (0..5)
        .map(|_| awl_render::DockIcon {
            pixels: awl_platform::dock::generic(32, 0),
            size: 32,
            running: false,
            active: false,
        })
        .collect();
    let out =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/favorite-dock-bridge-review");
    std::fs::create_dir_all(&out).unwrap();
    let mut cases = 0;
    let mut points = 0;
    let mut exports = 0;
    for dpi in [96, 120, 144] {
        let scale = dpi as f64 / 96.;
        let b = Rect {
            x: 0,
            y: 0,
            width: (800. * scale) as i32,
            height: (600. * scale) as i32,
        };
        let overlay = Overlay::new(awl_platform::Monitor {
            name: "Awl generated favorites bridge".into(),
            bounds: b,
            work: b,
        })
        .unwrap();
        let nominal =
            hover_detail::sections(&c, 800., 600., &hover_detail::Detail::default()).unwrap();
        let allocation = BorderField::new(800., 600., c.border_spec(800., 600.).unwrap())
            .unwrap()
            .with_sections(nominal, c.frame.merge_blend_radius)
            .unwrap();
        let frame = FrameGeometry::from_field(b, dpi, &allocation).unwrap();
        let mut scene = renderer
            .attach_field(
                overlay.hwnd,
                &frame,
                &allocation.shader_snapshot(b, dpi).unwrap(),
                c.color().unwrap(),
            )
            .unwrap();
        let ids = scene.surface_ids();
        assert_eq!(ids.len(), 4);
        for covered in [false, true] {
            for (kind, hit) in [
                Hit::App(0),
                Hit::CategoryApp(Category::Favorites, 2),
                Hit::Status(0),
                Hit::Status(1),
                Hit::Status(2),
            ]
            .into_iter()
            .enumerate()
            {
                let mut groups = Groups::default();
                groups.selected = Some(if matches!(hit, Hit::App(_)) {
                    Category::Home
                } else {
                    Category::Favorites
                });
                groups.hovered = Some(hit);
                let view = home_layout(&c, &groups, b, dpi, &categories).unwrap();
                let order = view.tabs.iter().map(|t| t.category).collect::<Vec<_>>();
                assert_eq!(
                    order,
                    vec![Category::Home, Category::Favorites, Category::Pinned]
                );
                let source = view.rect_for(hit).unwrap().map(|v| v as f64 / scale);
                assert_eq!(
                    view.hit(
                        ((source[0] + source[2]) / 2. * scale) as f32,
                        ((source[1] + source[3]) / 2. * scale) as f32
                    ),
                    Some(hit)
                );
                renderer.home_dock = Some(view);
                let mut d = hover_detail::Detail::default();
                d.y = (source[1] + source[3]) / 2.;
                d.text = "Fixture detail".into();
                d.fit(&renderer, 46.8, 800.).unwrap();
                d.observe(Some(hit), 1, 0., false);
                assert_eq!(d.ready(0.2), Some(hit));
                d.growth.advance(1.);
                let sections = hover_detail::sections(&c, 800., 600., &d).unwrap();
                let detail = sections
                    .iter()
                    .find(|s| s.id == hover_detail::ID)
                    .unwrap()
                    .clone();
                let depths = sections
                    .iter()
                    .map(|s| {
                        if s.id == hover_detail::ID {
                            d.depth
                        } else {
                            0.
                        }
                    })
                    .collect::<Vec<_>>();
                let base = BorderField::new(800., 600., c.border_spec(800., 600.).unwrap())
                    .unwrap()
                    .with_sections(sections, c.frame.merge_blend_radius)
                    .unwrap();
                let (f, cuts) = fixture_field(
                    &c,
                    b,
                    dpi,
                    base.clone().with_section_depths(&depths).unwrap(),
                    &detail,
                    d.depth,
                    covered,
                );
                let motion = f.motion_frame(b, dpi, &frame.strips).unwrap();
                renderer
                    .update_scene(
                        &mut scene,
                        &motion,
                        &f.shader_snapshot(b, dpi).unwrap(),
                        c.color().unwrap(),
                    )
                    .unwrap();
                assert_eq!(scene.surface_ids(), ids);
                let worker = awl_platform::ExactRegionWorker::new(overlay.hwnd);
                worker.submit(0, 1, b, dpi, f.clone(), cuts);
                let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
                loop {
                    if let Some(result) = worker.try_recv() {
                        match result {
                            awl_platform::ExactRegionCompletion::Ready(p) => {
                                let body = hover_detail::coverage(&detail, d.depth, None);
                                for step in 0..=80 {
                                    let t = step as f64 / 80.;
                                    let point = [
                                        (source[0] + source[2]) / 2. * (1. - t)
                                            + (d.depth - 16.) * t,
                                        (source[1] + source[3]) / 2. * (1. - t)
                                            + (detail.from + detail.to) / 2. * t,
                                    ];
                                    assert!(
                                        f.sample(point[0], point[1]) < 0.,
                                        "bridge path left painted field"
                                    );
                                    assert!(
                                        p.region.contains(
                                            (point[0] * scale) as i32,
                                            (point[1] * scale) as i32
                                        ),
                                        "native bridge input gap"
                                    );
                                    let keep = d.retains(point, Some(source), body, false);
                                    assert!(keep);
                                    assert!(!d.observe(None, 1, 0.5, keep));
                                    assert_eq!(d.shown, Some(hit));
                                    assert_eq!(d.growth.value, 1.);
                                    points += 1;
                                }
                                overlay.install_prepared_region(p.region).unwrap();
                            }
                            awl_platform::ExactRegionCompletion::Failed(f) => {
                                panic!("{}", f.message)
                            }
                        };
                        break;
                    }
                    assert!(std::time::Instant::now() < deadline, "exact input timeout");
                    std::thread::sleep(std::time::Duration::from_millis(1));
                }
                if dpi == 120 {
                    renderer
                        .export_shader_frame(
                            &motion,
                            &f.shader_snapshot(b, dpi).unwrap(),
                            c.color().unwrap(),
                            &out.join(format!("case-{kind}-covered-{covered}.bgra")),
                        )
                        .unwrap();
                    exports += 1;
                }
                assert!(!d.retains(
                    [600., 300.],
                    Some(source),
                    hover_detail::coverage(&detail, d.depth, None),
                    false
                ));
                assert!(d.observe(None, 1, 1., false));
                d.ready(1. + hover_detail::CLOSE_GRACE_SECONDS);
                d.growth.advance(1.);
                assert_eq!(d.growth.value, 0.);
                let closed_depths = vec![0.; depths.len()];
                let (closed, _) = fixture_field(
                    &c,
                    b,
                    dpi,
                    base.with_section_depths(&closed_depths).unwrap(),
                    &detail,
                    0.,
                    covered,
                );
                let closed_motion = closed.motion_frame(b, dpi, &frame.strips).unwrap();
                renderer
                    .update_scene(
                        &mut scene,
                        &closed_motion,
                        &closed.shader_snapshot(b, dpi).unwrap(),
                        c.color().unwrap(),
                    )
                    .unwrap();
                assert_eq!(scene.surface_ids(), ids);
                assert!(
                    closed.sample(140., (detail.from + detail.to) / 2.) > 0.,
                    "detail failed to retract"
                );
                cases += 1;
            }
        }
        renderer.release_scene(scene);
    }
    assert_eq!(renderer.scene_rebuilds, 0);
    assert_eq!(renderer.empty_content_commits, 0);
    let before = (renderer.presents, renderer.commits);
    println!(
        "FAVORITE_BRIDGE_IDLE_BEGIN presents={} commits={} cases={cases} points={points} exports={exports} rebuilds=0 empty=0",
        before.0, before.1
    );
    std::thread::sleep(std::time::Duration::from_secs(10));
    assert_eq!(before, (renderer.presents, renderer.commits));
    println!(
        "FAVORITE_BRIDGE_IDLE_END presents={} commits={} idle_delta=0/0",
        renderer.presents, renderer.commits
    );
}

#[test]
fn expansion_fits_rows_then_pages_or_opens_sideways_without_overlap() {
    fn overlaps(a: [f32; 4], b: [f32; 4]) -> bool {
        a[0] < b[2] && a[2] > b[0] && a[1] < b[3] && a[3] > b[1]
    }
    let c = Config::load(None).unwrap();
    for dpi in [96, 120, 144, 192] {
        let scale = dpi as f32 / 96.;
        for h in [300., 360., 480., 600., 768., 900., 1080.] {
            for total in [8, 40] {
                for category in [Category::Home, Category::Favorites, Category::Pinned] {
                    for open in [false, true] {
                        let mut groups = Groups::default();
                        groups.selected = Some(category);
                        groups.power_open = open;
                        let cats = Category::ALL
                            .into_iter()
                            .flat_map(|c| std::iter::repeat_n(c, total))
                            .collect::<Vec<_>>();
                        let b = Rect {
                            x: 0,
                            y: 0,
                            width: (800. * scale) as i32,
                            height: (h * scale) as i32,
                        };
                        let mut seen = std::collections::BTreeSet::new();
                        for page in 0..100 {
                            let view = home_layout(&c, &groups, b, dpi, &cats).unwrap();
                            let mut motion = awl_core::ui_motion::DockMotion::default();
                            let (view, active) = motion.update(view, 1.);
                            assert!(!active);
                            if page == 0
                                && dpi == 96
                                && total == 8
                                && category == Category::Favorites
                                && !open
                            {
                                let empty = cats
                                    .iter()
                                    .copied()
                                    .filter(|c| *c != Category::Favorites)
                                    .collect::<Vec<_>>();
                                let mut empty_groups = groups.clone();
                                empty_groups.sync(&empty);
                                let empty_view =
                                    home_layout(&c, &empty_groups, b, dpi, &empty).unwrap();
                                assert!(
                                    !empty_view
                                        .tabs
                                        .iter()
                                        .any(|t| t.category == Category::Favorites)
                                );
                                println!(
                                    "RUNTIME_HEIGHT height_dip={h} populated_categories={} compact={} empty_categories={} empty_compact={}",
                                    Category::ALL.len(),
                                    view.tabs.len() < Category::ALL.len(),
                                    Category::ALL.len() - 1,
                                    empty_view.tabs.len() < Category::ALL.len() - 1
                                );
                            }
                            let tab = view.tabs.iter().find(|t| t.category == category).unwrap();
                            assert!(
                                !tab.items.is_empty(),
                                "selected nonempty category has no cells"
                            );
                            assert_eq!(tab.navigation.is_some(), tab.total > tab.items.len());
                            let mut controls =
                                view.tabs.iter().map(|t| t.header).collect::<Vec<_>>();
                            controls.push(view.power);
                            controls.extend(view.clock);
                            if let Some(status) = view.status {
                                controls.extend(status);
                            }
                            if view.power_open {
                                controls.extend(view.power_actions);
                            }
                            for (r, slot) in tab.items.iter().zip(&tab.slots) {
                                assert!(
                                    r[0] >= 0.
                                        && r[1] >= 0.
                                        && r[2] <= b.width as f32
                                        && r[3] <= b.height as f32,
                                    "item outside viewport"
                                );
                                for control in &controls {
                                    assert!(
                                        !overlaps(*r, *control),
                                        "expanded item overlaps another control"
                                    );
                                }
                                if let Some(nav) = tab.navigation {
                                    assert!(!overlaps(*r, nav));
                                }
                                let hit = if category == Category::Home {
                                    Hit::App(*slot)
                                } else {
                                    Hit::CategoryApp(category, *slot)
                                };
                                assert_eq!(
                                    view.hit((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.),
                                    Some(hit)
                                );
                                seen.insert(*slot);
                            }
                            if let Some(panel) = tab.panel {
                                assert!(
                                    panel[0] >= 0.
                                        && panel[1] >= 0.
                                        && panel[2] <= b.width as f32
                                        && panel[3] <= b.height as f32
                                );
                            }
                            let next = if category == Category::Home {
                                Hit::Next
                            } else {
                                Hit::Page(category, true)
                            };
                            if let Some(nav) = tab.navigation {
                                assert_eq!(
                                    view.hit((nav[0] + 3. * nav[2]) / 4., (nav[1] + nav[3]) / 2.),
                                    Some(next)
                                );
                            }
                            if !groups.act(next, &view) {
                                break;
                            }
                        }
                        // AWL_110.md: without room for a Recent tab its
                        // apps are listed in Home.
                        let recent_tab = home_layout(&c, &groups, b, dpi, &cats)
                            .unwrap()
                            .tabs
                            .iter()
                            .any(|t| t.category == Category::Recent);
                        let expected = cats
                            .iter()
                            .enumerate()
                            .filter(|(_, c)| {
                                if category == Category::Home {
                                    !c.quick_access() || (**c == Category::Recent && !recent_tab)
                                } else {
                                    **c == category
                                }
                            })
                            .map(|(i, _)| i)
                            .collect::<std::collections::BTreeSet<_>>();
                        assert_eq!(seen, expected);
                    }
                }
            }
        }
    }
    let mut groups = Groups::default();
    groups.selected = Some(Category::Favorites);
    let cats = [
        vec![Category::Home],
        vec![Category::Favorites; 8],
        vec![Category::Pinned],
    ]
    .concat();
    let view = groups.layout(58.5, 420., 1., &cats).unwrap();
    let tab = view
        .tabs
        .iter()
        .find(|t| t.category == Category::Favorites)
        .unwrap();
    assert_eq!(tab.items.len(), 3);
    assert!(tab.navigation.is_some());
    assert!(tab.panel.is_none());
    let view = groups.layout(58.5, 280., 1., &cats).unwrap();
    let tab = view
        .tabs
        .iter()
        .find(|t| t.category == Category::Favorites)
        .unwrap();
    assert!(tab.panel.is_some());
    assert!(!tab.items.is_empty());
}

#[test]
#[ignore = "native sideways category Section, paging exact input and idle; generated icons only"]
fn sideways_category_preview_input_and_idle() {
    let _apartment = Apartment::new().unwrap();
    awl_platform::register_class().unwrap();
    let mut c = Config::load(None).unwrap();
    c.home_dock = true;
    c.frame.border_left_thickness = Some(46.8);
    let cats = [
        vec![Category::Home; 80],
        vec![Category::Favorites; 80],
        vec![Category::Pinned; 80],
    ]
    .concat();
    let mut renderer = Renderer::new().unwrap();
    assert!(renderer.gpu_active());
    renderer.frame_underlay = true;
    renderer.dock_icons = (0..cats.len())
        .map(|_| awl_render::DockIcon {
            pixels: awl_platform::dock::generic(32, 0),
            size: 32,
            running: false,
            active: false,
        })
        .collect();
    let out = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/dock-overflow-review");
    std::fs::create_dir_all(&out).unwrap();
    let mut cases = 0;
    let mut exports = 0;
    for dpi in [96, 120, 144] {
        let scale = dpi as f64 / 96.;
        let b = Rect {
            x: 0,
            y: 0,
            width: (800. * scale) as i32,
            height: (300. * scale) as i32,
        };
        let overlay = Overlay::new(awl_platform::Monitor {
            name: "Awl generated sideways category".into(),
            bounds: b,
            work: b,
        })
        .unwrap();
        let sections =
            hover_detail::sections(&c, 800., 300., &hover_detail::Detail::default()).unwrap();
        let allocation = BorderField::new(800., 300., c.border_spec(800., 300.).unwrap())
            .unwrap()
            .with_sections(sections, c.frame.merge_blend_radius)
            .unwrap();
        let frame = FrameGeometry::from_field(b, dpi, &allocation).unwrap();
        let mut scene = renderer
            .attach_field(
                overlay.hwnd,
                &frame,
                &allocation.shader_snapshot(b, dpi).unwrap(),
                c.color().unwrap(),
            )
            .unwrap();
        let ids = scene.surface_ids();
        assert_eq!(ids.len(), 4);
        for covered in [false, true] {
            for (kind, category) in [Category::Home, Category::Favorites, Category::Pinned]
                .into_iter()
                .enumerate()
            {
                let mut groups = Groups::default();
                groups.selected = Some(category);
                let view = home_layout(&c, &groups, b, dpi, &cats).unwrap();
                let mut motion = awl_core::ui_motion::DockMotion::default();
                let (view, active) = motion.update(view, 1.);
                assert!(!active);
                let tab = view.tabs.iter().find(|t| t.category == category).unwrap();
                assert!(tab.panel.is_some());
                assert!(tab.navigation.is_some());
                let (bounds, progress) = dock::overflow_geometry(&view, scale).unwrap();
                assert_eq!(progress, 1.);
                let mut nominal =
                    hover_detail::sections(&c, 800., 300., &hover_detail::Detail::default())
                        .unwrap();
                let index = nominal
                    .iter()
                    .position(|s| s.id == awl_core::home_dock::OVERFLOW_ID)
                    .unwrap();
                nominal[index].from = bounds[1];
                nominal[index].to = bounds[3];
                nominal[index].depth = bounds[2];
                let panel_section = nominal[index].clone();
                let mut depths = vec![0.; nominal.len()];
                depths[index] = bounds[2];
                let base = BorderField::new(800., 300., c.border_spec(800., 300.).unwrap())
                    .unwrap()
                    .with_sections(nominal, c.frame.merge_blend_radius)
                    .unwrap();
                let (field, cuts) = fixture_field(
                    &c,
                    b,
                    dpi,
                    base.clone().with_section_depths(&depths).unwrap(),
                    &panel_section,
                    bounds[2],
                    covered,
                );
                renderer.home_dock = Some(view.clone());
                let m = field.motion_frame(b, dpi, &frame.strips).unwrap();
                renderer
                    .update_scene(
                        &mut scene,
                        &m,
                        &field.shader_snapshot(b, dpi).unwrap(),
                        c.color().unwrap(),
                    )
                    .unwrap();
                assert_eq!(scene.surface_ids(), ids);
                let worker = awl_platform::ExactRegionWorker::new(overlay.hwnd);
                worker.submit(0, 1, b, dpi, field.clone(), cuts);
                let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
                loop {
                    if let Some(result) = worker.try_recv() {
                        match result {
                            awl_platform::ExactRegionCompletion::Ready(p) => {
                                for (r, slot) in tab.items.iter().zip(&tab.slots) {
                                    let x = (r[0] + r[2]) / 2.;
                                    let y = (r[1] + r[3]) / 2.;
                                    assert!(field.sample(x as f64 / scale, y as f64 / scale) < 0.);
                                    assert!(p.region.contains(x as i32, y as i32));
                                    assert_eq!(
                                        view.hit(x, y),
                                        Some(if category == Category::Home {
                                            Hit::App(*slot)
                                        } else {
                                            Hit::CategoryApp(category, *slot)
                                        })
                                    );
                                }
                                let nav = tab.navigation.unwrap();
                                for x in [(3. * nav[0] + nav[2]) / 4., (nav[0] + 3. * nav[2]) / 4.]
                                {
                                    assert!(
                                        p.region
                                            .contains(x as i32, ((nav[1] + nav[3]) / 2.) as i32)
                                    );
                                }
                                overlay.install_prepared_region(p.region).unwrap();
                            }
                            awl_platform::ExactRegionCompletion::Failed(e) => {
                                panic!("{}", e.message)
                            }
                        }
                        break;
                    }
                    assert!(
                        std::time::Instant::now() < deadline,
                        "sideways exact input timeout"
                    );
                    std::thread::sleep(std::time::Duration::from_millis(1));
                }
                if dpi == 120 {
                    renderer
                        .export_shader_frame(
                            &m,
                            &field.shader_snapshot(b, dpi).unwrap(),
                            c.color().unwrap(),
                            &out.join(format!("category-{kind}-covered-{covered}.bgra")),
                        )
                        .unwrap();
                    exports += 1;
                }
                let (closed, _) = fixture_field(
                    &c,
                    b,
                    dpi,
                    base.with_section_depths(&vec![0.; depths.len()]).unwrap(),
                    &panel_section,
                    0.,
                    covered,
                );
                assert!(closed.sample(140., (bounds[1] + bounds[3]) / 2.) > 0.);
                groups.selected = None;
                renderer.home_dock = home_layout(&c, &groups, b, dpi, &cats);
                let m = closed.motion_frame(b, dpi, &frame.strips).unwrap();
                renderer
                    .update_scene(
                        &mut scene,
                        &m,
                        &closed.shader_snapshot(b, dpi).unwrap(),
                        c.color().unwrap(),
                    )
                    .unwrap();
                assert_eq!(scene.surface_ids(), ids);
                cases += 1;
            }
        }
        renderer.release_scene(scene);
    }
    assert_eq!(renderer.scene_rebuilds, 0);
    assert_eq!(renderer.empty_content_commits, 0);
    let before = (renderer.presents, renderer.commits);
    println!(
        "SIDEWAYS_IDLE_BEGIN presents={} commits={} cases={cases} exports={exports} rebuilds=0 empty=0",
        before.0, before.1
    );
    std::thread::sleep(std::time::Duration::from_secs(10));
    assert_eq!(before, (renderer.presents, renderer.commits));
    println!(
        "SIDEWAYS_IDLE_END presents={} commits={} idle_delta=0/0",
        renderer.presents, renderer.commits
    );
}

#[test]
#[ignore = "native generic left/top/bottom source retention placements and animated exact input"]
fn bridge_placements_motion_exact_input() {
    let _apartment = Apartment::new().unwrap();
    awl_platform::register_class().unwrap();
    let mut c = Config::load(None).unwrap();
    for thickness in [
        &mut c.frame.border_left_thickness,
        &mut c.frame.border_top_thickness,
        &mut c.frame.border_bottom_thickness,
        &mut c.frame.border_right_thickness,
    ] {
        *thickness = Some(46.8);
    }
    let mut renderer = Renderer::new().unwrap();
    renderer.frame_underlay = true;
    let mut frames = 0;
    let mut points = 0;
    for dpi in [96, 120, 144] {
        let scale = dpi as f64 / 96.;
        let b = Rect {
            x: 0,
            y: 0,
            width: (800. * scale) as i32,
            height: (480. * scale) as i32,
        };
        let overlay = Overlay::new(awl_platform::Monitor {
            name: "Awl generated placement input".into(),
            bounds: b,
            work: b,
        })
        .unwrap();
        for (edge, source, from, to, lane) in [
            (awl_core::Edge::Left, [8., 210., 36., 238.], 202., 246., 3),
            (awl_core::Edge::Top, [340., 8., 368., 36.], 328., 380., 0),
            (
                awl_core::Edge::Bottom,
                [340., 444., 368., 472.],
                328.,
                380.,
                2,
            ),
        ] {
            let section = awl_core::Section {
                id: "generated-placement".into(),
                edge,
                from,
                to,
                depth: 180.,
                corner_radius: 12.,
                label: String::new(),
            };
            let full = BorderField::new(800., 480., c.border_spec(800., 480.).unwrap())
                .unwrap()
                .with_sections(vec![section.clone()], c.frame.merge_blend_radius)
                .unwrap();
            let allocation = FrameGeometry::from_field(b, dpi, &full).unwrap();
            let mut scene = renderer
                .attach_field(
                    overlay.hwnd,
                    &allocation,
                    &full.shader_snapshot(b, dpi).unwrap(),
                    c.color().unwrap(),
                )
                .unwrap();
            let ids = scene.surface_ids();
            for covered in [false, true] {
                let mut d = hover_detail::Detail::default();
                d.observe(Some(Hit::App(0)), 1, 0., false);
                d.ready(0.2);
                let worker = awl_platform::ExactRegionWorker::new(overlay.hwnd);
                for n in 0..6 {
                    if n == 3 {
                        d.observe(None, 1, 1., false);
                        d.ready(1. + hover_detail::CLOSE_GRACE_SECONDS);
                    }
                    d.growth.advance(0.06);
                    let depth = 180. * d.growth.value as f64;
                    let mut current = section.clone();
                    current.depth = depth;
                    let raw = current.bounds(800., 480., 0.);
                    let body = (depth > 0.).then_some([
                        raw[0] - raw[2],
                        raw[1] - raw[3],
                        raw[0] + raw[2],
                        raw[1] + raw[3],
                    ]);
                    let mut windows = Vec::new();
                    let mut cuts = Vec::new();
                    if covered {
                        let mut reveal = [0.; 4];
                        reveal[lane] = 1.;
                        windows = shell_geometry::windows(
                            &c,
                            vec![WindowBite {
                                creation_id: 1,
                                piece_index: 0,
                                x0: -8.,
                                y0: -8.,
                                x1: 808.,
                                y1: 488.,
                            }],
                            800.,
                            480.,
                            reveal,
                        );
                        cuts = shell_geometry::opaque(&c, vec![b], dpi, b.width, b.height, reveal);
                        shell_geometry::protect_detail(
                            &c,
                            &awl_platform::tracking::Tracker::new(),
                            &mut windows,
                            &mut cuts,
                            dpi,
                            body,
                        );
                    }
                    let f = full
                        .clone()
                        .with_section_depths(&[depth])
                        .unwrap()
                        .with_windows(
                            windows,
                            WindowSpec {
                                margin: c.frame.window_margin,
                                smoothing: c.frame.window_smoothing,
                                corner_radius: c.frame.window_corner_radius,
                            },
                        )
                        .unwrap()
                        .with_straight_edge_guard()
                        .without_rects(
                            cuts.iter()
                                .map(|r| WindowBite {
                                    creation_id: 1,
                                    piece_index: 0,
                                    x0: r.x as f64 / scale,
                                    y0: r.y as f64 / scale,
                                    x1: r.right() as f64 / scale,
                                    y1: r.bottom() as f64 / scale,
                                })
                                .collect(),
                        )
                        .unwrap();
                    let motion = f.motion_frame(b, dpi, &allocation.strips).unwrap();
                    renderer
                        .update_scene(
                            &mut scene,
                            &motion,
                            &f.shader_snapshot(b, dpi).unwrap(),
                            c.color().unwrap(),
                        )
                        .unwrap();
                    assert_eq!(scene.surface_ids(), ids);
                    worker.submit(0, n + 1, b, dpi, f.clone(), cuts);
                    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
                    loop {
                        if let Some(result) = worker.try_recv() {
                            match result {
                                awl_platform::ExactRegionCompletion::Ready(p) => {
                                    if n < 3 {
                                        let body = body.unwrap();
                                        let start = [
                                            (source[0] + source[2]) / 2.,
                                            (source[1] + source[3]) / 2.,
                                        ];
                                        for diagonal in [false, true] {
                                            for step in 0..=20 {
                                                let t = step as f64 / 20.;
                                                let end = [
                                                    (body[0] + body[2]) / 2.,
                                                    if diagonal {
                                                        body[1] + (body[3] - body[1]) * 0.6
                                                    } else {
                                                        (body[1] + body[3]) / 2.
                                                    },
                                                ];
                                                let q = [
                                                    start[0] * (1. - t) + end[0] * t,
                                                    start[1] * (1. - t) + end[1] * t,
                                                ];
                                                assert!(d.retains(
                                                    q,
                                                    Some(source),
                                                    Some(body),
                                                    false
                                                ));
                                                assert!(f.sample(q[0], q[1]) < 0.);
                                                assert!(p.region.contains(
                                                    (q[0] * scale) as i32,
                                                    (q[1] * scale) as i32
                                                ));
                                                points += 1;
                                            }
                                        }
                                    }
                                    assert!(
                                        !p.region
                                            .contains((700. * scale) as i32, (240. * scale) as i32)
                                    );
                                    overlay.install_prepared_region(p.region).unwrap();
                                }
                                awl_platform::ExactRegionCompletion::Failed(f) => {
                                    panic!("{}", f.message)
                                }
                            }
                            break;
                        }
                        assert!(
                            std::time::Instant::now() < deadline,
                            "placement exact input timeout"
                        );
                        std::thread::sleep(std::time::Duration::from_millis(1));
                    }
                    frames += 1;
                }
                assert_eq!(d.growth.value, 0.);
            }
            renderer.release_scene(scene);
        }
    }
    assert_eq!(renderer.scene_rebuilds, 0);
    assert_eq!(renderer.empty_content_commits, 0);
    println!(
        "PLACEMENT_INPUT frames={frames} path_points={points} surfaces=4 rebuilds=0 empty=0 desktop_outside_region=true"
    );
}

#[test]
#[ignore = "native four-partition short viewport retains B4 four/five/four allocation lifecycle"]
fn short_viewport_b4_surface_lifecycle() {
    let _apartment = Apartment::new().unwrap();
    awl_platform::register_class().unwrap();
    let mut c = Config::load(None).unwrap();
    c.home_dock = true;
    c.frame.border_left_thickness = Some(46.8);
    let mut renderer = Renderer::new().unwrap();
    renderer.frame_underlay = true;
    let mut cases = 0;
    for dpi in [96, 120, 144] {
        let scale = dpi as f64 / 96.;
        let b = Rect {
            x: 0,
            y: 0,
            width: (800. * scale) as i32,
            height: (300. * scale) as i32,
        };
        let overlay = Overlay::new(awl_platform::Monitor {
            name: "Awl generated short B4 allocation".into(),
            bounds: b,
            work: b,
        })
        .unwrap();
        let sections =
            hover_detail::sections(&c, 800., 300., &hover_detail::Detail::default()).unwrap();
        let index = sections
            .iter()
            .position(|s| s.id == hover_detail::ID)
            .unwrap();
        let base = BorderField::new(800., 300., c.border_spec(800., 300.).unwrap())
            .unwrap()
            .with_sections(sections, c.frame.merge_blend_radius)
            .unwrap();
        let allocation = FrameGeometry::from_field(b, dpi, &base).unwrap();
        assert_eq!(allocation.strips.len(), 4);
        assert_eq!(
            allocation
                .strips
                .iter()
                .map(|r| r.width * r.height)
                .sum::<i32>(),
            b.width * b.height
        );
        let mut depths = vec![0.; base.shader_snapshot(b, dpi).unwrap().labels.len()];
        depths[index] = 140.;
        let attached = base.clone().with_section_depths(&depths).unwrap();
        let mut scene = renderer
            .attach_field(
                overlay.hwnd,
                &allocation,
                &attached.shader_snapshot(b, dpi).unwrap(),
                c.color().unwrap(),
            )
            .unwrap();
        let old = scene.surface_ids();
        let start = (renderer.scene_rebuilds, renderer.populated_swaps);
        let mut free_ids = Vec::new();
        for step in 0..5 {
            let f = attached
                .clone()
                .with_free_section(index, [220. + step as f64, 150.], [80., 44.])
                .unwrap();
            let motion = f.motion_frame(b, dpi, &allocation.strips).unwrap();
            assert_eq!(motion.strips.len(), 5);
            renderer
                .update_scene(
                    &mut scene,
                    &motion,
                    &f.shader_snapshot(b, dpi).unwrap(),
                    c.color().unwrap(),
                )
                .unwrap();
            assert_eq!(renderer.scene_rebuilds, start.0 + 1);
            assert_eq!(renderer.populated_swaps, start.1 + 1);
            if step == 0 {
                free_ids = scene.surface_ids();
                assert_ne!(free_ids, old);
            } else {
                assert_eq!(scene.surface_ids(), free_ids);
            }
        }
        let motion = attached.motion_frame(b, dpi, &allocation.strips).unwrap();
        renderer
            .update_scene(
                &mut scene,
                &motion,
                &attached.shader_snapshot(b, dpi).unwrap(),
                c.color().unwrap(),
            )
            .unwrap();
        assert_eq!(scene.content_surfaces(), 4);
        assert_eq!(renderer.scene_rebuilds, start.0 + 2);
        assert_eq!(renderer.populated_swaps, start.1 + 2);
        assert_eq!(renderer.empty_content_commits, 0);
        renderer.release_scene(scene);
        cases += 1;
    }
    println!(
        "SHORT_B4 cases={cases} attached_surfaces=4 detached_surfaces=5 swaps_per_case=2 position_rebuilds=0 empty_root_commits=0"
    );
}
