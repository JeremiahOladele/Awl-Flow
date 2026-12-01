//! Synthetic drawer input tests. Every device effect goes to `Fake`; nothing
//! here can change a real volume, brightness, radio or Settings page.
use super::*;

#[derive(Default)]
struct Fake {
    levels: Vec<(usize, usize, u8)>,
    radio: Vec<Effect>,
}
impl Devices for Fake {
    fn level(&mut self, monitor: usize, lane: usize, value: u8) {
        self.levels.push((monitor, lane, value));
    }
    fn radio(&mut self, effect: Effect) {
        self.radio.push(effect);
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
    rows: Vec<Setting>,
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
        let rows = shared.rows(&snapshot);
        Self {
            m: Monitor::default(),
            quick,
            shared,
            fake: Fake::default(),
            scale,
            rows,
        }
    }
    fn slim(&self) -> Option<quick_controls::View> {
        if self.m.drawer.visible() {
            None
        } else {
            self.quick.view(W as f32, H as f32, self.scale as f32)
        }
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
            &self.rows,
            &mut self.shared,
            &mut self.fake,
        )
    }
    fn track(&self, lane: usize) -> [f64; 2] {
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
    fn row(&self, s: Setting) -> [f64; 2] {
        let layout = self.m.drawer.layout(W, H, &self.rows);
        let r = layout.rows.iter().find(|(x, _)| *x == s).unwrap().1;
        assert!(
            r[3] - self.m.drawer.scroll <= layout.viewport[3],
            "{s:?} needs scrolling"
        );
        [
            (r[0] + r[2]) / 2.,
            (r[1] + r[3]) / 2. - self.m.drawer.scroll,
        ]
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
    // Open drawer, start closing drag, lose capture: stays open.
    r.open();
    let p = r.row(Setting::Vpn);
    r.ev(Kind::Down, p[0], p[1]);
    r.ev(Kind::Move, p[0] + 300., p[1]);
    assert!(r.m.drawer.progress() < 0.5);
    r.ev(Kind::Cancel, p[0] + 300., p[1]);
    r.settle();
    assert!(r.m.drawer.open && r.m.drawer.progress() == 1.);
    assert!(r.fake.levels.is_empty() && r.fake.radio.is_empty());
}

#[test]
fn drawer_clicks_release_off_target_dismissal_and_escape() {
    let mut r = Rig::new(1.5, None);
    r.open();
    // Release off-target: no action.
    let vpn = r.row(Setting::Vpn);
    let proxy = r.row(Setting::Proxy);
    r.ev(Kind::Down, vpn[0], vpn[1]);
    r.ev(Kind::Up, proxy[0], proxy[1]);
    assert!(r.fake.radio.is_empty() && r.m.drawer.open);
    // Settings row: recorded open, drawer closes.
    r.click(vpn);
    assert_eq!(
        r.fake.radio,
        [Effect::OpenSettings("ms-settings:network-vpn")]
    );
    r.settle();
    assert!(!r.m.drawer.open);
    // Bluetooth toggle: one access request, drawer stays open.
    r.open();
    r.fake.radio.clear();
    let bt = r.row(Setting::Bluetooth);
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
            fallback: false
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
    // Outside press and Escape both dismiss.
    r.open();
    assert!(r.m.outside_press(W, H, 10., 10.));
    r.settle();
    assert!(!r.m.drawer.open);
    r.open();
    assert!(
        !r.m.outside_press(W, H, W - 5., H / 2.),
        "press inside keeps it"
    );
    assert!(r.m.drawer.open);
    // A cancel with no gesture (capture change) keeps it open.
    r.ev(Kind::Cancel, 0., 0.);
    r.settle();
    assert!(r.m.drawer.open);
    assert!(r.fake.levels.is_empty());
}

#[test]
fn slot_assignment_persists_and_survives_restart() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/system-drawer-slots/sidebar-slots.txt");
    let _ = std::fs::remove_file(&path);
    let mut r = Rig::new(1., Some(path.clone()));
    assert_eq!(r.shared.load, LoadOutcome::Missing);
    r.open();
    let layout = r.m.drawer.layout(W, H, &r.rows);
    let slot = layout.slots[2];
    r.click([(slot[0] + slot[2]) / 2., (slot[1] + slot[3]) / 2.]);
    assert_eq!(r.m.drawer.selected_slot, Some(2));
    let vol = r.row(Setting::Volume);
    r.click(vol);
    assert_eq!(r.shared.slots.0[2], Setting::Volume);
    assert!(
        r.fake.radio.is_empty(),
        "assigning must not run the row's action"
    );
    assert!(!r.shared.save_error);
    let restarted = Shared::load(Some(path));
    assert_eq!(restarted.load, LoadOutcome::Loaded);
    assert_eq!(
        restarted.slots.0,
        [Setting::Wifi, Setting::Bluetooth, Setting::Volume]
    );
}

#[test]
fn drag_scroll_reaches_last_row_and_hover_follows_items() {
    let mut r = Rig::new(1., None);
    r.open();
    let layout = r.m.drawer.layout(W, H, &r.rows);
    let p = r.row(Setting::Vpn);
    r.ev(Kind::Down, p[0], p[1]);
    r.ev(Kind::Move, p[0], p[1] - 100.);
    r.ev(Kind::Move, p[0], p[1] - 5000.);
    r.ev(Kind::Up, p[0], p[1] - 5000.);
    assert_eq!(r.m.drawer.scroll, layout.max_scroll());
    assert!(r.fake.radio.is_empty(), "scroll is not a click");
    let last = *r.rows.last().unwrap();
    let q = r.row(last);
    r.ev(Kind::Hover, q[0], q[1]);
    assert_eq!(r.m.drawer.hovered, Some(Item::Row(last)));
    r.ev(Kind::Leave, q[0], q[1]);
    assert_eq!(r.m.drawer.hovered, None);
}

#[test]
fn support_values_and_slot_text_follow_setting_identity() {
    let mut snapshot = Snapshot::default();
    snapshot.battery = Battery::Absent;
    assert_eq!(support(Setting::Battery, &snapshot), Support::Unsupported);
    let shared = Shared::load(None);
    assert!(!shared.rows(&snapshot).contains(&Setting::Battery));
    assert!(
        shared.rows(&snapshot).contains(&Setting::Cellular),
        "unknown stays listed"
    );
    assert_eq!(
        shared.value(Setting::Volume, &snapshot, [Some(35), None]),
        Value::Text("35%".into())
    );
    assert_eq!(
        shared.value(Setting::Brightness, &snapshot, [Some(35), None]),
        Value::OpenSettings
    );
    assert_eq!(
        shared.value(Setting::Vpn, &snapshot, [None; 2]),
        Value::OpenSettings
    );
    assert_eq!(
        slot_text(Setting::Vpn, &snapshot, [None; 2]),
        "VPN · Open settings"
    );
    assert_eq!(
        slot_text(Setting::Volume, &snapshot, [Some(12), None]),
        "Sound 12%"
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
    // Pointer left every edge: the drawer still holds the right edge.
    assert_eq!(
        hold_reveal([false; 4], &r.m.drawer),
        [false, true, false, false]
    );
    // Hover elsewhere does not close it.
    r.ev(Kind::Leave, 10., 10.);
    assert!(r.m.drawer.open);
    assert!(r.m.outside_press(W, H, 10., 10.));
    // Closing animation keeps the edge until the drawer is gone.
    assert!(hold_reveal([false; 4], &r.m.drawer)[1]);
    r.settle();
    assert_eq!(hold_reveal([false; 4], &r.m.drawer), [false; 4]);
}

#[test]
fn release_beyond_the_drawer_edge_then_capture_change_keeps_it_open() {
    // Owner repro: pull further than the drawer is wide so the pointer is
    // past its left edge, release there; Windows then sends WM_CAPTURECHANGED.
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
    assert_eq!(hold_reveal([false; 4], &r.m.drawer)[1], true);
    // Only a later, separate press outside closes it.
    assert!(r.m.outside_press(W, H, 100., 100.));
}

#[test]
fn covering_window_never_slices_an_open_drawer_or_search_panel() {
    // Owner repro: with a window open, the drawer/search stopped at a hard line
    // (the fixed 74 DIP right / search reserves cut by the opaque window).
    use crate::shell_geometry as sg;
    use awl_core::{BorderField, WindowBite, WindowSpec};
    let _apartment = awl_platform::Apartment::new().unwrap();
    let tracker = awl_platform::tracking::Tracker::new();
    let mut c = awl_config::Config::load(None).unwrap();
    c.home_dock = true;
    let mut sections =
        crate::hover_detail::sections(&c, W, H, &crate::hover_detail::Detail::default()).unwrap();
    crate::system_drawer::reserve(&mut sections, W, H, 1.);
    let quick = sections
        .iter()
        .position(|s| s.id == quick_controls::ID)
        .unwrap();
    let search = sections
        .iter()
        .position(|s| s.id == awl_core::app_search::ID)
        .unwrap();
    let mut depths = vec![0.; sections.len()];
    depths[quick] = quick_controls::depth(0., 1., W);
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
    // Drawer content points (tabs, slots, rows) and the search panel interior.
    let mut drawer = Drawer::default();
    drawer.growth.value = 1.;
    let layout = drawer.layout(W, H, Setting::ALL);
    let mut points: Vec<[f64; 2]> = Vec::new();
    for r in layout
        .tabs
        .iter()
        .chain(&layout.slots)
        .chain(layout.rows.iter().map(|r| &r.1))
    {
        if r[3] <= layout.viewport[3] {
            points.push([(r[0] + r[2]) / 2., (r[1] + r[3]) / 2.]);
            points.push([r[0] + 2., (r[1] + r[3]) / 2.]);
        }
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
