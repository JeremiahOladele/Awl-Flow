//! Synthetic drawer input tests. Every device effect goes to `Fake`; nothing
//! here can change a real volume, brightness, radio or Settings page.
use super::*;

#[derive(Default)]
struct Fake {
    levels: Vec<(usize, usize, u8)>,
    radio: Vec<Effect>,
    /// What a status read returns (None = no identity).
    access: Option<NotificationAccess>,
    access_reads: usize,
    access_requests: usize,
    loads: usize,
    clears: usize,
    watches: usize,
    removed: Vec<u32>,
}
impl Devices for Fake {
    fn level(&mut self, monitor: usize, lane: usize, value: u8) {
        self.levels.push((monitor, lane, value));
    }
    fn radio(&mut self, effect: Effect) {
        self.radio.push(effect);
    }
    fn notification_access(&mut self) -> NotificationAccess {
        self.access_reads += 1;
        self.access.unwrap_or(NotificationAccess::NoIdentity)
    }
    fn request_notification_access(&mut self) {
        self.access_requests += 1;
    }
    fn load_notifications(&mut self) {
        self.loads += 1;
    }
    fn clear_notifications(&mut self) {
        self.clears += 1;
    }
    fn remove_notification(&mut self, id: u32) {
        self.removed.push(id);
    }
    fn watch_notifications(&mut self) -> bool {
        self.watches += 1;
        true
    }
}

const W: f64 = 1600.;
const H: f64 = 900.;

struct Rig {
    m: Monitor,
    quick: quick_controls::Panel,
    shared: Shared,
    fake: Fake,
    scale: f64,
}
impl Rig {
    fn new(scale: f64, path: Option<PathBuf>) -> Self {
        let mut quick = quick_controls::Panel::default();
        quick.values = [Some(40), Some(70)];
        quick.growth.value = 1.;
        let mut shared = Shared::load(path);
        let mut snapshot = Snapshot::default();
        snapshot.wifi = Wifi::Internet;
        snapshot.bluetooth = Radio::Off;
        shared.status(&snapshot);
        Self {
            m: Monitor::default(),
            quick,
            shared,
            fake: Fake::default(),
            scale,
        }
    }
    /// The slim strip, riding on the drawer's left edge like the app does.
    fn slim(&mut self) -> Option<quick_controls::View> {
        self.quick.offset = quick_controls::drawer_depth(self.m.drawer.progress(), W) as f32;
        self.quick.view(W as f32, H as f32, self.scale as f32)
    }
    /// Send one event at DIP coordinates.
    fn ev(&mut self, kind: Kind, x: f64, y: f64) -> Response {
        let slim = self.slim();
        self.m.pointer(
            0,
            kind,
            (x * self.scale).round() as i32,
            (y * self.scale).round() as i32,
            self.scale,
            W,
            H,
            &mut self.quick,
            slim.as_ref(),
            &mut self.shared,
            &mut self.fake,
        )
    }
    fn track(&mut self, lane: usize) -> [f64; 2] {
        let v = self.slim().unwrap();
        let r = v.tracks[lane];
        let s = self.scale as f32;
        [
            ((r[0] + r[2]) / 2. / s) as f64,
            ((r[1] + r[3]) / 2. / s) as f64,
        ]
    }
    fn settle(&mut self) {
        self.m.drawer.advance(1.);
    }
    fn open(&mut self) {
        let [x, y] = self.track(0);
        self.ev(Kind::Down, x, y);
        self.ev(Kind::Move, x - 300., y);
        self.ev(Kind::Up, x - 300., y);
        self.settle();
        assert!(self.m.drawer.open && self.m.drawer.progress() == 1.);
    }
    fn layout(&self) -> ConfigLayout {
        self.m.drawer.layout(W, H, &quick_tiles(&self.shared.slots))
    }
    fn center(&self, r: [f64; 4]) -> [f64; 2] {
        let layout = self.layout();
        assert!(
            r[3] - self.m.drawer.scroll <= layout.viewport[3],
            "needs scrolling"
        );
        [
            (r[0] + r[2]) / 2.,
            (r[1] + r[3]) / 2. - self.m.drawer.scroll,
        ]
    }
    fn tile(&self, s: Setting) -> [f64; 2] {
        let r = self.layout().quick.iter().find(|(x, _)| *x == s).unwrap().1;
        self.center(r)
    }
    fn slot(&self, i: usize) -> [f64; 2] {
        self.center(self.layout().slots[i])
    }
    fn click(&mut self, p: [f64; 2]) {
        assert!(self.ev(Kind::Down, p[0], p[1]).handled);
        self.ev(Kind::Up, p[0], p[1]);
    }
}

#[test]
fn pull_from_slim_track_opens_drawer_with_zero_device_writes() {
    for scale in [1., 1.25, 1.5, 2.] {
        let mut r = Rig::new(scale, None);
        let [x, y] = r.track(1);
        let down = r.ev(Kind::Down, x, y);
        assert!(down.handled && down.capture);
        for dx in [2., 5., 40., 150., 200.] {
            r.ev(Kind::Move, x - dx, y + dx / 10.);
        }
        assert!(r.m.drawer.progress() > COMMIT);
        let up = r.ev(Kind::Up, x - 200., y + 20.);
        assert!(up.release);
        assert!(
            r.fake.levels.is_empty(),
            "pull wrote a level at scale {scale}"
        );
        assert!(r.fake.radio.is_empty());
        assert!(r.m.drawer.open);
    }
}

#[test]
fn vertical_track_drag_writes_and_tap_sets_level() {
    let mut r = Rig::new(1.25, None);
    let [x, y] = r.track(0);
    r.ev(Kind::Down, x, y);
    r.ev(Kind::Move, x, y + 3.);
    assert!(r.fake.levels.is_empty(), "undecided motion must not write");
    r.ev(Kind::Move, x + 1., y - 40.);
    r.ev(Kind::Up, x + 1., y - 50.);
    assert!(r.fake.levels.len() == 2 && r.fake.levels.iter().all(|l| l.1 == 0));
    assert!(r.fake.levels[1].2 > 40, "dragging up raises volume");
    assert_eq!(r.quick.held, None);
    assert!(!r.m.drawer.open);
    r.fake.levels.clear();
    let [x, y] = r.track(1);
    r.ev(Kind::Down, x, y);
    r.ev(Kind::Up, x, y);
    assert_eq!(r.fake.levels.len(), 1);
    assert_eq!(r.fake.levels[0].1, 1);
}

#[test]
fn attached_strip_rides_the_open_drawer_and_still_works() {
    let mut r = Rig::new(1., None);
    r.open();
    // The strip sits just left of the drawer and stays open while it is visible.
    let v = r.slim().unwrap();
    let drawer_left = drawer_rect(W, H, 1.)[0] as f32;
    assert!(
        (v.bounds[2] - drawer_left).abs() < 0.5,
        "strip attached to drawer edge"
    );
    assert!(r.quick.observe(10., 10., W as f32, H as f32, false) || r.quick.growth.value == 1.);
    assert_eq!(r.quick.growth.value, 1.);
    // Vertical drag on its track writes; a tap sets a level; drawer stays open.
    let [x, y] = r.track(1);
    r.ev(Kind::Down, x, y);
    r.ev(Kind::Move, x, y - 30.);
    r.ev(Kind::Up, x, y - 30.);
    let [x, y] = r.track(0);
    r.ev(Kind::Down, x, y);
    r.ev(Kind::Up, x, y);
    assert_eq!(
        r.fake.levels.iter().map(|l| l.1).collect::<Vec<_>>(),
        [1, 1, 0]
    );
    assert!(r.m.drawer.open && r.fake.radio.is_empty());
    // Dragging the strip right closes the drawer, with no level write.
    r.fake.levels.clear();
    let [x, y] = r.track(0);
    r.ev(Kind::Down, x, y);
    r.ev(Kind::Move, x + 300., y);
    r.ev(Kind::Up, x + 300., y);
    r.settle();
    assert!(!r.m.drawer.open);
    assert!(r.fake.levels.is_empty());
}

#[test]
fn cancel_and_capture_loss_restore_state_without_writes() {
    let mut r = Rig::new(1., None);
    let [x, y] = r.track(0);
    r.ev(Kind::Down, x, y);
    r.ev(Kind::Move, x - 300., y);
    assert!(r.m.drawer.progress() > 0.5);
    let c = r.ev(Kind::Cancel, x - 300., y);
    assert!(c.release);
    r.settle();
    assert!(!r.m.drawer.open && !r.m.drawer.visible());
    assert!(r.fake.levels.is_empty());
    // Open drawer, start closing drag from a non-tile area, lose capture: stays open.
    r.open();
    let f = r.layout().footer;
    let p = [f[0] + 20., f[1] - 12.];
    r.ev(Kind::Down, p[0], p[1]);
    r.ev(Kind::Move, p[0] + 300., p[1]);
    assert!(r.m.drawer.progress() < 0.5);
    r.ev(Kind::Cancel, p[0] + 300., p[1]);
    r.settle();
    assert!(r.m.drawer.open && r.m.drawer.progress() == 1.);
    assert!(r.fake.levels.is_empty() && r.fake.radio.is_empty());
}

#[test]
fn tiles_release_off_target_dismissal_and_capture_change() {
    let mut r = Rig::new(1.5, None);
    r.open();
    // Release off-target: no action.
    let cast = r.tile(Setting::Cast);
    let project = r.tile(Setting::DisplayLayout);
    r.ev(Kind::Down, cast[0], cast[1]);
    r.ev(Kind::Up, project[0], project[1]);
    assert!(r.fake.radio.is_empty() && r.m.drawer.open);
    // A Settings tile: recorded open (never executed), drawer closes.
    r.click(cast);
    assert_eq!(
        r.fake.radio,
        [Effect::OpenSettings("ms-settings:connecteddevices")]
    );
    r.settle();
    assert!(!r.m.drawer.open);
    // Airplane mode still opens Settings (owner decision 2026-12-02).
    for (s, uri) in [(Setting::Airplane, "ms-settings:network-airplanemode")] {
        r.open();
        r.fake.radio.clear();
        let p = r.tile(s);
        r.click(p);
        assert_eq!(r.fake.radio, [Effect::OpenSettings(uri)]);
        r.settle();
    }
    // Footer "All settings".
    r.open();
    r.fake.radio.clear();
    let a = r.layout().all_settings;
    r.click([(a[0] + a[2]) / 2., (a[1] + a[3]) / 2.]);
    assert_eq!(r.fake.radio, [Effect::OpenSettings("ms-settings:")]);
    r.settle();
    // Bluetooth tray tile: one access request, drawer stays open.
    r.open();
    r.fake.radio.clear();
    let bt = r.slot(1);
    r.click(bt);
    assert_eq!(r.fake.radio, [Effect::RequestAccess(RadioKind::Bluetooth)]);
    assert!(r.m.drawer.open);
    r.shared
        .access(RadioKind::Bluetooth, Access::Allowed, &mut r.fake);
    assert_eq!(
        &r.fake.radio[1..],
        [
            Effect::SetState(RadioKind::Bluetooth, true),
            Effect::ArmTimeout(RadioKind::Bluetooth)
        ]
    );
    r.shared.queued(RadioKind::Bluetooth, true);
    // Unconfirmed: displayed state stays actual (Off); timeout → fallback.
    let value = r
        .shared
        .value(Setting::Bluetooth, &Snapshot::default(), [None; 2]);
    assert_eq!(
        value,
        Value::Toggle {
            actual: Radio::Off,
            busy: true,
            fallback: false,
            status: None,
        }
    );
    assert!(!r.shared.expire(std::time::Instant::now()));
    assert!(r.shared.expire(std::time::Instant::now() + RADIO_TIMEOUT));
    r.fake.radio.clear();
    r.click(bt);
    assert_eq!(
        r.fake.radio,
        [Effect::OpenSettings("ms-settings:bluetooth")]
    );
    r.settle();
    assert!(!r.m.drawer.open);
    // Outside press dismisses; a press inside keeps it; capture change keeps it.
    r.open();
    assert!(r.m.outside_press(W, H, 10., 10., None));
    r.settle();
    assert!(!r.m.drawer.open);
    r.open();
    assert!(
        !r.m.outside_press(W, H, W - 5., H / 2., None),
        "press inside keeps it"
    );
    r.ev(Kind::Cancel, 0., 0.);
    r.settle();
    assert!(r.m.drawer.open);
    assert!(r.fake.levels.is_empty());
}

#[test]
fn drag_to_swap_persists_never_acts_and_survives_restart() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/system-drawer-slots/sidebar-slots.txt");
    let _ = std::fs::remove_file(&path);
    let mut r = Rig::new(1., Some(path.clone()));
    assert_eq!(r.shared.load, LoadOutcome::Missing);
    r.open();
    let drag = |r: &mut Rig, from: [f64; 2], to: [f64; 2]| {
        assert!(r.ev(Kind::Down, from[0], from[1]).capture);
        for k in 1..=6 {
            let t = k as f64 / 6.;
            r.ev(
                Kind::Move,
                from[0] + (to[0] - from[0]) * t,
                from[1] + (to[1] - from[1]) * t,
            );
        }
        assert!(r.ev(Kind::Up, to[0], to[1]).release);
    };
    // Cast tile onto slot 3: assigned; Battery returns to the grid.
    let (cast, s3) = (r.tile(Setting::Cast), r.slot(2));
    drag(&mut r, cast, s3);
    assert_eq!(r.shared.slots.0[2], Setting::Cast);
    // Slot 1 onto slot 2: switch places.
    let (s1, s2) = (r.slot(0), r.slot(1));
    drag(&mut r, s1, s2);
    assert_eq!(
        r.shared.slots.0,
        [Setting::Bluetooth, Setting::Wifi, Setting::Cast]
    );
    // A tile drag never runs an action, writes a level or moves the drawer.
    assert!(r.fake.radio.is_empty() && r.fake.levels.is_empty());
    assert!(r.m.drawer.open && r.m.drawer.progress() == 1.);
    let far = r.tile(Setting::DisplayLayout);
    drag(&mut r, far, [W + 400., far[1]]);
    r.settle();
    assert!(
        r.m.drawer.open,
        "dragging a tile right does not close the drawer"
    );
    // Mid-drag capture loss: no swap, tile glides back.
    let before = r.shared.slots;
    let (a, b) = (r.slot(0), r.slot(2));
    r.ev(Kind::Down, a[0], a[1]);
    r.ev(Kind::Move, b[0], b[1]);
    r.ev(Kind::Cancel, b[0], b[1]);
    assert_eq!(r.shared.slots, before);
    assert!(r.m.drawer.drag.is_none());
    assert!(!r.shared.save_error);
    let restarted = Shared::load(Some(path));
    assert_eq!(restarted.load, LoadOutcome::Loaded);
    assert_eq!(
        restarted.slots.0,
        [Setting::Bluetooth, Setting::Wifi, Setting::Cast]
    );
    assert!(quick_tiles(&r.shared.slots).contains(&Setting::Battery));
}

#[test]
fn drag_scroll_on_short_screens_and_hover_follows_items() {
    const SHORT: f64 = 300.;
    let mut d = Drawer::default();
    d.settle(true);
    d.advance(1.);
    let tiles = quick_tiles(&Slots::default());
    let layout = d.layout(W, SHORT, &tiles);
    assert!(layout.max_scroll() > 0., "a 300 DIP screen needs scrolling");
    assert!(d.scroll_by(&layout, 1e6));
    assert_eq!(d.scroll, layout.max_scroll());
    // The bottom of the scroll is the last Settings row (redesign 2026-12-02).
    let row = *layout.links.last().unwrap();
    let p = [(row[0] + row[2]) / 2., (row[1] + row[3]) / 2. - d.scroll];
    assert_eq!(
        d.hit(&layout, p[0], p[1]),
        Some(Item::Link(layout.links.len() - 1))
    );
    // The last quick tile is still reachable by scrolling to it.
    let last = layout.quick.last().unwrap();
    d.scroll = layout.reveal(d.scroll, last.1);
    let p = [
        (last.1[0] + last.1[2]) / 2.,
        (last.1[1] + last.1[3]) / 2. - d.scroll,
    ];
    assert_eq!(d.hit(&layout, p[0], p[1]), Some(Item::Quick(last.0)));
    // Hover on the full-height drawer follows the pointer.
    let mut r = Rig::new(1., None);
    r.open();
    let q = r.tile(Setting::NearbySharing);
    r.ev(Kind::Hover, q[0], q[1]);
    assert_eq!(
        r.m.drawer.hovered,
        Some(Item::Quick(Setting::NearbySharing))
    );
    r.ev(Kind::Leave, q[0], q[1]);
    assert_eq!(r.m.drawer.hovered, None);
}

#[test]
fn wifi_tile_shows_live_connection_state_not_just_radio_on() {
    // Owner bug: the tile said "Connected" while Windows was still connecting.
    let mut shared = Shared::load(None);
    for (wifi, caption) in [
        (Wifi::Disconnected, "Not connected"),
        (Wifi::Local, "No internet"),
        (Wifi::Constrained, "Limited"),
        (Wifi::Internet, "Connected"),
        (Wifi::Off, "Off"),
        (Wifi::Unknown, "Unknown"),
    ] {
        let mut snapshot = Snapshot::default();
        snapshot.wifi = wifi;
        shared.status(&snapshot);
        let value = shared.value(Setting::Wifi, &snapshot, [None; 2]);
        assert_eq!(value.caption(Setting::Wifi), caption, "{wifi:?}");
        assert_eq!(value.lit(), wifi_radio(wifi) == Radio::On);
    }
}

#[test]
fn values_and_slot_text_follow_setting_identity() {
    let mut snapshot = Snapshot::default();
    snapshot.charge = Some(64);
    let shared = Shared::load(None);
    assert_eq!(
        shared.value(Setting::Battery, &snapshot, [None; 2]),
        Value::Text("64%".into())
    );
    assert_eq!(
        shared.value(Setting::Cast, &snapshot, [None; 2]),
        Value::OpenSettings
    );
    assert_eq!(Value::OpenSettings.caption(Setting::Cast), "Settings");
    assert_eq!(
        slot_text(Setting::Cast, &snapshot, [None; 2]),
        "Cast · Open settings"
    );
    assert_eq!(
        slot_text(Setting::Bluetooth, &snapshot, [None; 2]),
        crate::hover_detail::status_text(1, &snapshot)
    );
}

#[test]
fn open_drawer_holds_right_edge_until_outside_click() {
    let mut r = Rig::new(1., None);
    assert_eq!(hold_reveal([false; 4], &r.m.drawer), [false; 4]);
    r.open();
    assert_eq!(
        hold_reveal([false; 4], &r.m.drawer),
        [false, true, false, false]
    );
    r.ev(Kind::Leave, 10., 10.);
    assert!(r.m.drawer.open);
    assert!(r.m.outside_press(W, H, 10., 10., None));
    assert!(hold_reveal([false; 4], &r.m.drawer)[1]);
    r.settle();
    assert_eq!(hold_reveal([false; 4], &r.m.drawer), [false; 4]);
}

#[test]
fn release_beyond_the_drawer_edge_then_capture_change_keeps_it_open() {
    let mut r = Rig::new(1., None);
    let [x, y] = r.track(0);
    r.ev(Kind::Down, x, y);
    r.ev(Kind::Move, x - 300., y);
    r.ev(Kind::Move, x - 900., y + 40.);
    let up = r.ev(Kind::Up, x - 900., y + 40.);
    assert!(up.release);
    r.ev(Kind::Cancel, x - 900., y + 40.);
    r.ev(Kind::Leave, x - 900., y + 40.);
    r.settle();
    assert!(r.m.drawer.open, "drawer must stay open after release");
    assert!(hold_reveal([false; 4], &r.m.drawer)[1]);
    assert!(r.m.outside_press(W, H, 100., 100., None));
}

#[test]
fn covering_window_never_slices_an_open_drawer_or_search_panel() {
    use crate::shell_geometry as sg;
    use awl_core::{BorderField, WindowBite, WindowSpec};
    let _apartment = awl_platform::Apartment::new().unwrap();
    let tracker = awl_platform::tracking::Tracker::new();
    let mut c = awl_config::Config::load(None).unwrap();
    c.home_dock = true;
    let mut sections =
        crate::hover_detail::sections(&c, W, H, &crate::hover_detail::Detail::default()).unwrap();
    crate::system_drawer::reserve(&mut sections, W, H, 1.);
    let index = |id: &str| sections.iter().position(|s| s.id == id).unwrap();
    let (quick, drawer, search) = (
        index(quick_controls::ID),
        index(quick_controls::DRAWER_ID),
        index(awl_core::app_search::ID),
    );
    let mut depths = vec![0.; sections.len()];
    depths[quick] = quick_controls::depth(1., 1., W);
    depths[drawer] = quick_controls::drawer_depth(1., W);
    depths[search] = sections[search].depth;
    let reveal = [0., 1., 1., 0.];
    let build = |protect: bool| {
        let bite = WindowBite {
            creation_id: 7,
            piece_index: 0,
            x0: -8.,
            y0: -8.,
            x1: W + 8.,
            y1: H + 8.,
        };
        let mut windows = sg::windows_search(&c, vec![bite], W, H, reveal, 1.);
        let monitor = awl_core::Rect {
            x: 0,
            y: 0,
            width: 1600,
            height: 900,
        };
        let mut opaque = sg::opaque_search(&c, vec![monitor], 96, 1600, 900, reveal, 1.);
        if protect {
            sg::protect_runtime_panels(
                &c,
                &tracker,
                &mut windows,
                &mut opaque,
                96,
                &sections,
                &depths,
                |_| false,
                [W, H],
            );
        }
        BorderField::new(W, H, c.border_spec(W, H).unwrap())
            .unwrap()
            .with_sections(sections.clone(), c.frame.merge_blend_radius)
            .unwrap()
            .with_section_depths(&depths)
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
                opaque
                    .iter()
                    .map(|r| WindowBite {
                        creation_id: 0,
                        piece_index: 0,
                        x0: r.x as f64,
                        y0: r.y as f64,
                        x1: r.right() as f64,
                        y1: r.bottom() as f64,
                    })
                    .collect(),
            )
            .unwrap()
    };
    // Drawer content (tabs, tray, quick tiles, footer), both slim tracks, search.
    let mut d = Drawer::default();
    d.growth.value = 1.;
    let layout = d.layout(W, H, &quick_tiles(&Slots::default()));
    let mut points: Vec<[f64; 2]> = Vec::new();
    for r in layout
        .tabs
        .iter()
        .chain(&layout.slots)
        .chain(layout.quick.iter().map(|q| &q.1))
        .chain([&layout.all_settings])
    {
        points.push([(r[0] + r[2]) / 2., (r[1] + r[3]) / 2.]);
        points.push([r[0] + 2., (r[1] + r[3]) / 2.]);
    }
    let mut strip = quick_controls::Panel::default();
    strip.growth.value = 1.;
    strip.offset = quick_controls::drawer_depth(1., W) as f32;
    let v = strip.view(W as f32, H as f32, 1.).unwrap();
    for t in v.tracks {
        points.push([((t[0] + t[2]) / 2.) as f64, ((t[1] + t[3]) / 2.) as f64]);
    }
    let sb = sections[search].bounds(W, H, 0.);
    points.push([sb[0], H - depths[search] / 2.]);
    let before = build(false);
    assert!(
        points.iter().any(|p| before.sample(p[0], p[1]) > 0.),
        "reproduction: the unprotected field cuts the open panels"
    );
    let after = build(true);
    for p in &points {
        assert!(after.sample(p[0], p[1]) < 0., "panel cut at {p:?}");
    }
}

#[test]
fn hotspot_and_cellular_switch_directly_with_live_state() {
    for (kind, setting) in [
        (RadioKind::Hotspot, Setting::Hotspot),
        (RadioKind::Cellular, Setting::Cellular),
    ] {
        let mut r = Rig::new(1., None);
        let mut snapshot = Snapshot::default();
        snapshot.hotspot = Radio::Off;
        snapshot.cellular = Radio::Off;
        r.shared.status(&snapshot);
        r.open();
        let p = r.tile(setting);
        r.click(p);
        assert_eq!(r.fake.radio, [Effect::RequestAccess(kind)], "{setting:?}");
        assert!(r.m.drawer.open, "a switch keeps the drawer open");
        r.shared.access(kind, Access::Allowed, &mut r.fake);
        assert_eq!(
            &r.fake.radio[1..],
            [Effect::SetState(kind, true), Effect::ArmTimeout(kind)]
        );
        r.shared.queued(kind, true);
        // Not shown as on until Windows reports it on.
        assert!(!r.shared.value(setting, &snapshot, [None; 2]).lit());
        if kind == RadioKind::Hotspot {
            snapshot.hotspot = Radio::On;
        } else {
            snapshot.cellular = Radio::On;
        }
        r.shared.status(&snapshot);
        let v = r.shared.value(setting, &snapshot, [None; 2]);
        assert!(v.lit() && v.caption(setting) == "On");
        assert_eq!(
            slot_text(setting, &snapshot, [None; 2]),
            format!("{} on", setting.label())
        );
        // Unknown hardware state: straight to the Settings fallback, no request.
        let mut r = Rig::new(1., None);
        r.open();
        let p = r.tile(setting);
        r.click(p);
        assert!(r.fake.radio.is_empty());
        let v = r.shared.value(setting, &Snapshot::default(), [None; 2]);
        assert_eq!(v.caption(setting), "Open settings");
    }
}

#[test]
fn clicks_on_the_attached_strip_keep_the_drawer_open() {
    let mut r = Rig::new(1., None);
    r.open();
    let v = r.slim().unwrap();
    let strip = v.bounds.map(f64::from);
    let [x, y] = r.track(1);
    // The global hook sees this press too: it must not dismiss the drawer.
    assert!(!r.m.outside_press(W, H, x, y, Some(strip)));
    assert!(r.m.drawer.open);
    // And the strip itself still works (tap sets a level).
    r.ev(Kind::Down, x, y);
    r.ev(Kind::Up, x, y);
    assert_eq!(r.fake.levels.len(), 1);
    r.settle();
    assert!(r.m.drawer.open);
    // A press truly outside still closes it.
    assert!(r.m.outside_press(W, H, 100., 100., Some(strip)));
}

#[test]
fn settings_rows_and_gear_open_their_pages_through_input() {
    use awl_core::system_panel::LINKS;
    let mut r = Rig::new(1., None);
    let uris = [
        "ms-settings:display",
        "ms-settings:personalization-background",
        "ms-settings:windowsupdate",
        "ms-settings:",
    ];
    for (i, uri) in uris.into_iter().enumerate() {
        r.open();
        r.fake.radio.clear();
        let row = r.layout().links[i];
        r.m.drawer.scroll = r.layout().reveal(r.m.drawer.scroll, row);
        let p = r.center(row);
        assert_eq!(LINKS[i].settings_uri(), uri);
        // A drag that starts on a row never picks anything up.
        r.ev(Kind::Down, p[0], p[1]);
        r.ev(Kind::Move, p[0] - 60., p[1] + 30.);
        assert!(r.m.drawer.drag.is_none(), "rows never drag");
        r.ev(Kind::Up, p[0] - 60., p[1] + 30.);
        assert!(r.fake.radio.is_empty(), "release off the row: no action");
        r.click(p);
        assert_eq!(r.fake.radio, [Effect::OpenSettings(uri)], "row {i}");
        r.settle();
        r.m.drawer.scroll = 0.;
    }
    // Gear: bottom right of the drawer footer, opens Windows Settings home.
    r.open();
    r.fake.radio.clear();
    let layout = r.layout();
    let g = layout.all_settings;
    assert!(g[0] > (layout.panel[0] + layout.panel[2]) / 2.);
    r.click([(g[0] + g[2]) / 2., (g[1] + g[3]) / 2.]);
    assert_eq!(r.fake.radio, [Effect::OpenSettings("ms-settings:")]);
    assert!(r.fake.levels.is_empty());
}

/// NOTIFICATION_ACCESS.md gate N2 (fake devices only; never asks Windows).
#[test]
fn notification_access_button_requests_once_and_follows_outcomes() {
    for scale in [1., 1.25, 1.5, 2.] {
        let mut r = Rig::new(scale, None);
        r.fake.access = Some(NotificationAccess::Unspecified);
        r.open();
        let tab = r.layout().tabs[0];
        r.click([(tab[0] + tab[2]) / 2., (tab[1] + tab[3]) / 2.]);
        assert_eq!(r.m.drawer.tab, Tab::Notifications);
        assert_eq!(r.fake.access_reads, 1, "opening the tab reads the status");
        assert_eq!(r.shared.feed.state(), FeedState::Ask);
        let b = r.layout().feed_button;
        let button = [(b[0] + b[2]) / 2., (b[1] + b[3]) / 2.];
        r.click(button);
        assert_eq!(r.fake.access_requests, 1);
        assert_eq!(r.shared.feed.state(), FeedState::Asking);
        // No button while asking, and the tab does not re-read over it.
        r.click(button);
        r.click([(tab[0] + tab[2]) / 2., (tab[1] + tab[3]) / 2.]);
        assert_eq!((r.fake.access_requests, r.fake.access_reads), (1, 1));
        assert_eq!(r.shared.feed.state(), FeedState::Asking);
        r.shared
            .notification_outcome(NotificationAccess::Allowed, &mut r.fake);
        assert_eq!(
            r.shared.feed.state(),
            FeedState::Loading,
            "allowed starts a load"
        );
        r.click(button);
        assert_eq!(r.fake.access_requests, 1, "no button once allowed");
        // Denied: the button opens the privacy page and closes the drawer.
        r.shared
            .notification_outcome(NotificationAccess::Denied, &mut r.fake);
        r.click(button);
        assert_eq!(
            r.fake.radio,
            [Effect::OpenSettings(NOTIFICATION_PRIVACY_URI)]
        );
        r.settle();
        assert!(!r.m.drawer.open);
        // No identity: the tab shows "not enabled" and has no button.
        r.fake.access = None;
        r.open();
        r.click([(tab[0] + tab[2]) / 2., (tab[1] + tab[3]) / 2.]);
        assert_eq!(r.shared.feed.state(), FeedState::NotEnabled);
        r.click(button);
        assert_eq!(r.fake.access_requests, 1);
        assert_eq!(r.fake.radio.len(), 1);
        assert!(r.fake.levels.is_empty());
    }
}

fn synthetic(id: u32, app: &str, arrived: u64) -> Notification {
    Notification {
        id,
        app: app.into(),
        title: format!("Synthetic title {id}"),
        body: format!("Synthetic body {id}"),
        arrived,
    }
}

/// NOTIFICATION_ACCESS.md gate C3 (fake devices only; never reads Windows).
#[test]
fn notification_list_loads_once_clears_expands_and_drops_on_revoke() {
    for scale in [1., 1.25, 1.5, 2.] {
        let mut r = Rig::new(scale, None);
        r.fake.access = Some(NotificationAccess::Allowed);
        r.open();
        let tab = r.layout().tabs[0];
        let tab = [(tab[0] + tab[2]) / 2., (tab[1] + tab[3]) / 2.];
        r.click(tab);
        assert_eq!(
            (r.fake.loads, r.fake.watches),
            (1, 1),
            "one load, one subscription"
        );
        assert_eq!(r.shared.feed.state(), FeedState::Loading);
        // A change (or another tab click) while loading queues exactly one more.
        r.shared.load_notifications(&mut r.fake);
        r.click(tab);
        assert_eq!(r.fake.loads, 1);
        let entries = vec![
            synthetic(1, "Alpha", 100),
            synthetic(2, "Beta", 300),
            synthetic(3, "Alpha", 200),
            synthetic(4, "Alpha", 50),
            synthetic(5, "Alpha", 40),
        ];
        r.shared
            .notifications_loaded(Ok((entries.clone(), Default::default())), &mut r.fake);
        assert_eq!(r.fake.loads, 2, "the queued reload starts");
        r.shared
            .notifications_loaded(Ok((entries, Default::default())), &mut r.fake);
        assert_eq!(r.fake.loads, 2, "nothing else queued");
        assert_eq!(
            (r.shared.feed.state(), r.shared.feed.len()),
            (FeedState::Ready, 5)
        );
        // Badge of the second card (Alpha, 4 entries) expands it.
        let l = r.m.list_layout(&r.shared, W, H).unwrap();
        assert_eq!(l.cards[1].lines.len(), 3, "collapsed shows 3");
        let b = l.cards[1].badge;
        r.click([(b[0] + b[2]) / 2., (b[1] + b[3]) / 2.]);
        assert_eq!(r.shared.expanded, ["Alpha"]);
        let l = r.m.list_layout(&r.shared, W, H).unwrap();
        assert_eq!(l.cards[1].lines.len(), 4);
        r.click([(b[0] + b[2]) / 2., (b[1] + b[3]) / 2.]);
        assert!(r.shared.expanded.is_empty(), "toggles back");
        // Clear all: the cards fall first (checkpoint 3), then one fake clear.
        let c = l.clear.unwrap();
        r.click([(c[0] + c[2]) / 2., (c[1] + c[3]) / 2.]);
        assert_eq!(r.fake.clears, 0, "not before the fall ends");
        while r.shared.advance_list(1. / 60., &mut r.fake) {}
        assert_eq!(r.fake.clears, 1);
        assert_eq!(
            (r.shared.feed.state(), r.shared.feed.len()),
            (FeedState::Empty, 0)
        );
        assert!(r.m.drawer.open, "clearing keeps the drawer open");
        // Revocation drops every entry.
        r.shared.notifications_loaded(
            Ok((vec![synthetic(9, "Gamma", 1)], Default::default())),
            &mut r.fake,
        );
        assert_eq!(r.shared.feed.len(), 1);
        r.fake.access = Some(NotificationAccess::Denied);
        r.click(tab);
        assert_eq!(
            (r.shared.feed.state(), r.shared.feed.len()),
            (FeedState::Denied, 0)
        );
        r.fake.access = None;
        r.click(tab);
        assert_eq!(
            (r.shared.feed.state(), r.shared.feed.len()),
            (FeedState::NotEnabled, 0)
        );
        // A failed load shows "unavailable", not an empty list.
        r.fake.access = Some(NotificationAccess::Allowed);
        r.click(tab);
        r.shared.notifications_loaded(Err(()), &mut r.fake);
        assert_eq!(r.shared.feed.state(), FeedState::Unavailable);
        assert!(r.fake.levels.is_empty() && r.fake.radio.is_empty());
    }
}

/// NOTIFICATION_ACCESS.md gate D5 (fake devices only).
#[test]
fn delete_swipes_then_removes_and_clear_all_falls_then_clears() {
    let mut r = Rig::new(1.25, None);
    r.fake.access = Some(NotificationAccess::Allowed);
    r.open();
    let tab = r.layout().tabs[0];
    let tab = [(tab[0] + tab[2]) / 2., (tab[1] + tab[3]) / 2.];
    r.click(tab);
    let entries = vec![
        synthetic(1, "Alpha", 300),
        synthetic(2, "Alpha", 200),
        synthetic(3, "Beta", 100),
    ];
    r.shared
        .notifications_loaded(Ok((entries.clone(), Default::default())), &mut r.fake);
    assert!(!r.shared.advance_list(0.1, &mut r.fake), "inactive at rest");
    // Expand Alpha, then delete its second entry.
    let b = r.m.list_layout(&r.shared, W, H).unwrap().cards[0].badge;
    r.click([(b[0] + b[2]) / 2., (b[1] + b[3]) / 2.]);
    let l = r.m.list_layout(&r.shared, W, H).unwrap();
    let d = l.cards[0].lines[1].delete.unwrap();
    r.click([(d[0] + d[2]) / 2., (d[1] + d[3]) / 2.]);
    assert_eq!(r.shared.leaving.len(), 1);
    r.click([(d[0] + d[2]) / 2., (d[1] + d[3]) / 2.]);
    assert_eq!(r.shared.leaving.len(), 1, "one swipe per entry");
    assert!(r.shared.advance_list(0.1, &mut r.fake));
    assert!(
        r.fake.removed.is_empty(),
        "Windows is told only when the swipe ends"
    );
    // A reload mid-swipe keeps the swipe; after it, the entry stays gone.
    r.shared
        .notifications_loaded(Ok((entries.clone(), Default::default())), &mut r.fake);
    assert_eq!(r.shared.leaving.len(), 1);
    while r.shared.advance_list(1. / 60., &mut r.fake) {}
    assert_eq!(r.fake.removed, [2]);
    assert_eq!(r.shared.feed.len(), 2);
    r.shared
        .notifications_loaded(Ok((entries.clone(), Default::default())), &mut r.fake);
    assert_eq!(
        r.shared.feed.len(),
        2,
        "not resurrected before Windows confirms"
    );
    r.shared.notifications_loaded(
        Ok((
            vec![synthetic(1, "Alpha", 300), synthetic(3, "Beta", 100)],
            Default::default(),
        )),
        &mut r.fake,
    );
    assert_eq!(r.shared.feed.len(), 2);
    // Clear all: the fall blocks list input and clears Windows once at the end.
    let l = r.m.list_layout(&r.shared, W, H).unwrap();
    let c = l.clear.unwrap();
    r.click([(c[0] + c[2]) / 2., (c[1] + c[3]) / 2.]);
    assert!(r.shared.falling.is_some());
    let b = l.cards[0].badge;
    r.click([(b[0] + b[2]) / 2., (b[1] + b[3]) / 2.]);
    let expanded = r.shared.expanded.clone();
    assert!(r.shared.advance_list(0.3, &mut r.fake));
    assert_eq!(r.fake.clears, 0);
    while r.shared.advance_list(1. / 60., &mut r.fake) {}
    assert_eq!(r.fake.clears, 1);
    assert_eq!(
        (r.shared.feed.state(), r.shared.feed.len()),
        (FeedState::Empty, 0)
    );
    assert!(
        expanded == ["Alpha"],
        "the badge click during the fall did nothing"
    );
    assert!(!r.shared.advance_list(0.1, &mut r.fake), "inactive again");
    assert_eq!(r.fake.removed, [2]);
}

/// AWL_RUNNER.md G5: Awl Runner in the Notifications tab (fake devices).
#[test]
fn g5_runner_only_without_notifications_dot_and_leaving() {
    use awl_core::runner::Screen;
    for scale in [1., 1.5] {
        let mut r = Rig::new(scale, None);
        r.fake.access = Some(NotificationAccess::Allowed);
        r.open();
        let tab = r.layout().tabs[0];
        let tab = [(tab[0] + tab[2]) / 2., (tab[1] + tab[3]) / 2.];
        r.click(tab);
        // Notifications listed: no game.
        r.shared.notifications_loaded(
            Ok((vec![synthetic(1, "Alpha", 100)], Default::default())),
            &mut r.fake,
        );
        assert_eq!(r.shared.feed.state(), FeedState::Ready);
        assert!(!r.m.runner_shown(&r.shared));
        assert!(r.m.runner_view(&r.shared, W, H, scale as f32).is_none());
        // None: the idle scene; a click opens the game screen.
        r.shared
            .notifications_loaded(Ok((Vec::new(), Default::default())), &mut r.fake);
        assert_eq!(r.shared.feed.state(), FeedState::Empty);
        let v = r.m.runner_view(&r.shared, W, H, scale as f32).unwrap();
        assert_eq!(v.screen, Screen::Idle);
        let vp = r.m.runner_viewport(&r.shared, W, H);
        let mid = [(vp[0] + vp[2]) / 2., (vp[1] + vp[3]) / 2.];
        r.click(mid);
        assert_eq!(r.m.runner.screen, Screen::Ready);
        r.click(mid);
        assert_eq!(r.m.runner.screen, Screen::Running, "a click starts");
        // A notification arrives: the game stays, the dot shows, no list.
        r.shared.notifications_loaded(
            Ok((vec![synthetic(2, "Beta", 200)], Default::default())),
            &mut r.fake,
        );
        let v = r.m.runner_view(&r.shared, W, H, scale as f32).unwrap();
        assert!(v.dot && v.screen == Screen::Running);
        assert!(r.m.list_layout(&r.shared, W, H).is_none());
        // X: back to the list.
        let c = awl_core::runner::close_rect(vp);
        r.click([c[0] + 4., c[1] + 4.]);
        assert_eq!(r.m.runner.screen, Screen::Idle);
        assert!(r.m.runner_view(&r.shared, W, H, scale as f32).is_none());
        assert!(r.m.list_layout(&r.shared, W, H).is_some());
        // Closing the drawer (or another tab) leaves an open game.
        r.shared
            .notifications_loaded(Ok((Vec::new(), Default::default())), &mut r.fake);
        r.click(mid);
        assert!(r.m.runner.open());
        assert!(!r.m.runner_keep(), "open drawer, Notifications tab: stays");
        r.m.drawer.settle(false);
        assert!(r.m.runner_keep() && !r.m.runner.open());
    }
}
