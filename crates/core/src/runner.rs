//! Awl Runner (AWL_RUNNER.md): an original endless runner played in the
//! drawer's Notifications tab when there are no notifications. Pure model in
//! DIP with fixed 1/120 s steps; the view and the pointer share one layout.

/// Fixed simulation step (seconds).
pub const STEP: f64 = 1. / 120.;
/// Gravity and take-off speed (DIP/s², DIP/s).
pub const GRAVITY: f64 = 2600.;
pub const JUMP: f64 = 820.;
/// Holding Down in the air falls this many times faster.
pub const FAST_FALL: f64 = 3.;
/// Running speed (DIP/s; AWL_070.md H1): the start, the gain per speed
/// level (every `LEVEL_POINTS` points, like Chrome's game), the top, and the
/// ramp (DIP/s²) to a new level's speed.
pub const SPEED_START: f64 = 200.;
pub const SPEED_STEP: f64 = 20.;
pub const SPEED_MAX: f64 = 440.;
pub const ACCEL: f64 = 40.;
pub const LEVEL_POINTS: u32 = 100;
/// Distance (DIP) per point.
pub const POINT: f64 = 20.;
/// The mascot's box standing and ducking (width, height) and its left edge.
pub const STAND: [f64; 2] = [34., 40.];
pub const DUCK: [f64; 2] = [46., 24.];
pub const RUNNER_X: f64 = 24.;
/// Each box is shrunk by this much on every side before a hit counts.
pub const LENIENCY: f64 = 4.;
/// Drifting shapes appear once the score passes this.
pub const DRIFTERS_FROM: u32 = 300;
/// Seconds a jump stays in the air (no fast fall).
pub const AIR: f64 = 2. * JUMP / GRAVITY;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    /// The "All up to date!" scene (static).
    Idle,
    /// The game screen, waiting for the first jump.
    Ready,
    Running,
    Over,
}

/// A sound the app should play (AWL_070.md H2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Jump,
    Level,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Rock,
    /// A drifting shape: 0 low (jump), 1 middle (duck), 2 high (run under).
    Drifter(u8),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Obstacle {
    pub kind: Kind,
    /// Left edge from the field's left (DIP), bottom above the ground.
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}
/// Drifter heights: (bottom above the ground, height).
pub const DRIFT: [(f64, f64); 3] = [(8., 22.), (30., 22.), (58., 22.)];

impl Default for Game {
    fn default() -> Self {
        Self::new(0x9E37_79B9_7F4A_7C15)
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Game {
    pub screen: Screen,
    /// Height of the mascot's feet above the ground and its vertical speed.
    pub height: f64,
    pub vy: f64,
    /// Down is held.
    pub duck: bool,
    pub speed: f64,
    pub distance: f64,
    pub best: u32,
    pub obstacles: Vec<Obstacle>,
    /// The next obstacle, decided ahead, and the free run planned before it.
    next: Obstacle,
    gap: f64,
    /// Run (DIP) since the last obstacle's back edge entered the field.
    free: f64,
    rng: u64,
    acc: f64,
    /// Steps run since the start (the legs' rhythm).
    pub steps: u64,
    seed: u64,
    /// The sound not yet played (Level wins over Jump).
    sound: Option<Sound>,
    /// AWL_150: a game extension's speed (1 = Awl Runner's own), and the
    /// game extensions' buttons after Runner and Snake on the idle scene.
    pub pace: f64,
    pub extras: Vec<String>,
}

impl Game {
    pub fn new(seed: u64) -> Self {
        let mut g = Self {
            screen: Screen::Idle,
            height: 0.,
            vy: 0.,
            duck: false,
            speed: SPEED_START,
            distance: 0.,
            best: 0,
            obstacles: Vec::new(),
            next: Obstacle {
                kind: Kind::Rock,
                x: 0.,
                y: 0.,
                w: 24.,
                h: 30.,
            },
            gap: 0.,
            free: 0.,
            rng: seed | 1,
            acc: 0.,
            steps: 0,
            seed: seed | 1,
            sound: None,
            pace: 1.,
            extras: Vec::new(),
        };
        g.reset();
        g
    }
    fn reset(&mut self) {
        self.height = 0.;
        self.vy = 0.;
        self.speed = SPEED_START;
        self.distance = 0.;
        self.obstacles.clear();
        self.acc = 0.;
        self.steps = 0;
        self.rng = self.seed;
        self.next = self.pick();
        // A calm start: the first obstacle comes after a longer run.
        self.gap = 420.;
        self.free = 0.;
        self.sound = None;
    }
    pub fn score(&self) -> u32 {
        (self.distance / POINT) as u32
    }
    /// The speed level (one per `LEVEL_POINTS` points).
    pub fn level(&self) -> u32 {
        self.score() / LEVEL_POINTS
    }
    /// The speed a level runs at.
    pub fn level_speed(level: u32) -> f64 {
        (SPEED_START + SPEED_STEP * f64::from(level)).min(SPEED_MAX)
    }
    /// The sound to play now, once.
    pub fn take_sound(&mut self) -> Option<Sound> {
        self.sound.take()
    }
    fn sound(&mut self, s: Sound) {
        if self.sound != Some(Sound::Level) {
            self.sound = Some(s);
        }
    }
    /// The game screen is open (Ready, Running or Over).
    pub fn open(&self) -> bool {
        self.screen != Screen::Idle
    }
    pub fn running(&self) -> bool {
        self.screen == Screen::Running
    }
    /// A new course for each run (still deterministic from the first seed).
    fn reseed(&mut self) {
        self.seed = self
            .seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407)
            | 1;
    }
    /// Show the game screen (from the idle scene).
    pub fn show(&mut self) {
        if self.screen == Screen::Idle {
            self.reseed();
            self.reset();
            self.screen = Screen::Ready;
        }
    }
    /// Leave the game screen (X, the drawer closed, another tab). The best
    /// score stays.
    pub fn close(&mut self) {
        self.screen = Screen::Idle;
        self.duck = false;
        self.reset();
    }
    /// Space, Up or a click: start, jump, or play again.
    pub fn jump(&mut self) {
        match self.screen {
            Screen::Idle => {}
            Screen::Ready => {
                self.screen = Screen::Running;
                self.vy = JUMP;
                self.sound(Sound::Jump);
            }
            Screen::Over => {
                self.reseed();
                self.reset();
                self.screen = Screen::Running;
            }
            Screen::Running => {
                if self.height <= 0. {
                    self.vy = JUMP;
                    self.sound(Sound::Jump);
                }
            }
        }
    }
    pub fn set_duck(&mut self, on: bool) {
        self.duck = on;
    }
    /// The mascot's box (field DIP: x from the left, y above the ground).
    pub fn runner_box(&self) -> [f64; 4] {
        let size = if self.duck && self.height <= 0. {
            DUCK
        } else {
            STAND
        };
        [
            RUNNER_X,
            self.height,
            RUNNER_X + size[0],
            self.height + size[1],
        ]
    }
    fn random(&mut self) -> f64 {
        // xorshift64*
        let mut x = self.rng;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng = x;
        (x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn pick(&mut self) -> Obstacle {
        let drift = self.score() >= DRIFTERS_FROM && self.random() < 0.3;
        if drift {
            let level = (self.random() * 3.).min(2.) as u8;
            let (y, h) = DRIFT[level as usize];
            return Obstacle {
                kind: Kind::Drifter(level),
                x: 0.,
                y,
                w: 30.,
                h,
            };
        }
        let w = 18. + (self.random() * 28.).round();
        let h = 22. + (self.random() * 24.).round();
        Obstacle {
            kind: Kind::Rock,
            x: 0.,
            y: 0.,
            w,
            h,
        }
    }
    /// The free run (DIP) a jump needs before an obstacle `w` wide at
    /// `speed`: the jump's whole time in the air plus the obstacle.
    pub fn needed(speed: f64, w: f64) -> f64 {
        speed * AIR + w
    }
    /// Run the clock `dt` seconds in fixed steps on a field `width` DIP
    /// wide; true when anything moved. Only a running game moves.
    pub fn advance(&mut self, dt: f64, width: f64) -> bool {
        if self.screen != Screen::Running {
            self.acc = 0.;
            return false;
        }
        // A stalled frame never skips the mascot through an obstacle.
        self.acc += dt.clamp(0., 0.1) * self.pace;
        let mut moved = false;
        while self.acc >= STEP - 1e-12 && self.screen == Screen::Running {
            self.acc -= STEP;
            self.step(width);
            moved = true;
        }
        moved
    }
    fn step(&mut self, width: f64) {
        self.steps += 1;
        let level = self.level();
        self.speed = (self.speed + ACCEL * STEP).min(Self::level_speed(level));
        let run = self.speed * STEP;
        self.distance += run;
        if self.level() > level {
            self.sound(Sound::Level);
        }
        let g = if self.duck && self.height > 0. {
            GRAVITY * FAST_FALL
        } else {
            GRAVITY
        };
        // Exact for constant gravity over the step (no height lost at the top).
        self.height += self.vy * STEP - 0.5 * g * STEP * STEP;
        self.vy -= g * STEP;
        if self.height <= 0. {
            self.height = 0.;
            self.vy = 0.;
        }
        for o in &mut self.obstacles {
            o.x -= run;
        }
        self.obstacles.retain(|o| o.x + o.w > -8.);
        // The next obstacle enters at the right edge once the free run since
        // the last one is long enough (never shorter than a jump needs).
        self.free += run;
        let need = self.gap.max(Self::needed(self.speed, self.next.w));
        if self.free >= need {
            let mut o = self.next;
            o.x = width;
            self.obstacles.push(o);
            self.free = -o.w;
            self.next = self.pick();
            self.gap = Self::needed(self.speed, self.next.w) * 1.1 + self.random() * 260.;
        }
        if self.hit() {
            self.screen = Screen::Over;
            self.duck = false;
            self.best = self.best.max(self.score());
        }
    }
    fn hit(&self) -> bool {
        let r = self.runner_box();
        let l = LENIENCY;
        self.obstacles.iter().any(|o| {
            r[0] + l < o.x + o.w - l
                && r[2] - l > o.x + l
                && r[1] + l < o.y + o.h - l
                && r[3] - l > o.y + l
        })
    }
}

/// What the drawer draws (pixels), from the layout the pointer also hits.
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub screen: Screen,
    pub scale: f32,
    /// The playing field and its ground line (y, pixels).
    pub field: [f32; 4],
    pub ground: f32,
    /// The mascot's box, ducking, in the air, and its stride (0 or 1).
    pub runner: [f32; 4],
    pub ducking: bool,
    pub airborne: bool,
    pub stride: u8,
    /// Obstacles (pixels) and their kinds.
    pub obstacles: Vec<(Kind, [f32; 4])>,
    /// Clouds (pixels), drifting slowly.
    pub clouds: Vec<[f32; 4]>,
    /// Ground pebbles: x positions (pixels) along the ground.
    pub pebbles: Vec<f32>,
    pub close: [f32; 4],
    pub close_hover: bool,
    pub score: String,
    pub best: u32,
    pub title: [f32; 4],
    pub detail: [f32; 4],
    /// A notification came in while playing.
    pub dot: bool,
    /// AWL_146: the idle scene's game buttons (Runner, Snake, then game
    /// extensions, AWL_150), their labels, and the one under the pointer
    /// (set by the app).
    pub picks: Vec<[f32; 4]>,
    pub pick_labels: Vec<String>,
    pub pick_hover: Option<u8>,
    /// AWL_150: a game extension's look.
    pub skin: Option<std::sync::Arc<crate::extensions::Skin>>,
}
/// AWL_146: the games the idle scene offers, in button order.
pub const GAMES: [&str; 2] = ["Runner", "Snake"];

/// What a click on the drawer's viewport `vp` (DIP) means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    /// The idle scene's Runner button: open the game screen.
    Open,
    /// AWL_146: the idle scene's Snake button.
    Snake,
    /// AWL_150: a game extension's button (its index in `extras`).
    Extra(usize),
    Close,
    /// The game screen elsewhere: start, jump or play again.
    Jump,
}

/// The close button (DIP) in viewport `vp`.
pub fn close_rect(vp: [f64; 4]) -> [f64; 4] {
    [vp[0] + 8., vp[1] + 8., vp[0] + 40., vp[1] + 40.]
}
/// The ground line (DIP): low on the game screen, mid-height on the idle scene.
pub fn ground(vp: [f64; 4], screen: Screen) -> f64 {
    if screen == Screen::Idle {
        (vp[1] + vp[3]) / 2. + 10.
    } else {
        vp[3] - 40.
    }
}
/// AWL_146: the idle scene's game buttons (DIP), under its text; AWL_150:
/// `n` of them (Runner, Snake, then game extensions), three to a row.
pub fn picks(vp: [f64; 4], n: usize) -> Vec<[f64; 4]> {
    let g = ground(vp, Screen::Idle);
    let (w, gap) = (96., 10.);
    let cx = (vp[0] + vp[2]) / 2.;
    let top = g + 78.;
    (0..n)
        .map(|k| {
            let (row, col) = (k / 3, k % 3);
            let in_row = (n - row * 3).min(3) as f64;
            let x0 = cx - (in_row * w + (in_row - 1.) * gap) / 2. + col as f64 * (w + gap);
            let y = top + row as f64 * (32. + 8.);
            [x0, y, x0 + w, y + 32.]
        })
        .collect()
}
pub fn hit(game: &Game, vp: [f64; 4], x: f64, y: f64) -> Option<Hit> {
    let inside = |r: [f64; 4]| x >= r[0] && x < r[2] && y >= r[1] && y < r[3];
    if !inside(vp) {
        return None;
    }
    Some(match game.screen {
        // AWL_146: pick a game; elsewhere on the scene is not a press.
        Screen::Idle => {
            match picks(vp, 2 + game.extras.len()).into_iter().position(inside) {
                Some(0) => Hit::Open,
                Some(1) => Hit::Snake,
                Some(k) => Hit::Extra(k - 2),
                None => return None,
            }
        }
        _ if inside(close_rect(vp)) => Hit::Close,
        _ => Hit::Jump,
    })
}

pub fn view(game: &Game, vp: [f64; 4], scale: f32, dot: bool, close_hover: bool) -> View {
    let s = f64::from(scale);
    let px = |r: [f64; 4]| r.map(|v| (v * s) as f32);
    let g = ground(vp, game.screen);
    // Field DIP (x from the left, y above the ground) to screen pixels.
    let to = |x0: f64, y0: f64, x1: f64, y1: f64| px([vp[0] + x0, g - y1, vp[0] + x1, g - y0]);
    let width = vp[2] - vp[0];
    let idle = game.screen == Screen::Idle;
    let r = game.runner_box();
    let obstacles = if idle {
        // The idle scene: one rock near the right end.
        vec![(Kind::Rock, to(width - 64., 0., width - 36., 32.))]
    } else {
        game.obstacles
            .iter()
            .map(|o| (o.kind, to(o.x, o.y, o.x + o.w, o.y + o.h)))
            .collect()
    };
    let drift = game.distance * 0.08;
    let clouds = [(0.62, 70., 44.), (0.2, 96., 36.)]
        .iter()
        .enumerate()
        .filter(|(i, _)| !idle || *i == 0)
        .map(|(_, &(at, up, w))| {
            let x = (at * width - drift).rem_euclid(width + w) - w * 0.5;
            to(x, up, x + w, up + 16.)
        })
        .collect();
    let pebbles = (0..8)
        .map(|k| {
            let x = (f64::from(k) * width / 8. + 13. * f64::from(k % 3) - game.distance)
                .rem_euclid(width);
            ((vp[0] + x) * s) as f32
        })
        .collect();
    let (title, detail) = if idle {
        (
            [vp[0], g + 30., vp[2], g + 52.],
            [vp[0], g + 52., vp[2], g + 70.],
        )
    } else {
        let cy = (vp[1] + vp[3]) / 2. - 40.;
        (
            [vp[0], cy, vp[2], cy + 24.],
            [vp[0], cy + 24., vp[2], cy + 44.],
        )
    };
    View {
        screen: game.screen,
        scale,
        field: px(vp),
        ground: (g * s) as f32,
        runner: to(r[0], r[1], r[2], r[3]),
        ducking: game.duck && game.height <= 0. && !idle,
        airborne: game.height > 0.,
        stride: if game.running() {
            ((game.steps / 9) % 2) as u8
        } else {
            0
        },
        obstacles,
        clouds,
        pebbles,
        close: px(close_rect(vp)),
        close_hover,
        score: format!("{:05}", game.score()),
        best: game.best,
        title: px(title),
        detail: px(detail),
        dot,
        picks: picks(vp, 2 + game.extras.len()).into_iter().map(px).collect(),
        pick_labels: GAMES.iter().map(|g| g.to_string()).chain(game.extras.iter().cloned()).collect(),
        pick_hover: None,
        skin: None,
    }
}

/// Sample rate of the game's sounds (Hz).
pub const SAMPLE_RATE: u32 = 22_050;
/// The game's sounds as 16-bit mono WAV bytes, synthesized (original; no
/// files): a short rising blip for a jump, a two-note chime for a new level.
pub fn wav(sound: Sound) -> Vec<u8> {
    // (start Hz, end Hz, seconds) per note.
    tones(match sound {
        Sound::Jump => &[(420., 860., 0.09)],
        Sound::Level => &[(660., 660., 0.08), (990., 990., 0.13)],
    })
}
/// Notes (start Hz, end Hz, seconds) as 16-bit mono WAV bytes (AWL_146:
/// shared with Awl Snake).
pub fn tones(notes: &[(f64, f64, f64)]) -> Vec<u8> {
    let rate = f64::from(SAMPLE_RATE);
    let mut samples: Vec<i16> = Vec::new();
    for &(f0, f1, len) in notes {
        let n = (len * rate) as usize;
        let mut phase = 0.;
        for i in 0..n {
            let t = i as f64 / n as f64;
            let f = f0 + (f1 - f0) * t;
            phase += std::f64::consts::TAU * f / rate;
            // Quick attack, smooth decay; a little second harmonic for body.
            let env = (i as f64 / (0.004 * rate)).min(1.) * (1. - t).powf(1.6);
            let v = (phase.sin() + 0.25 * (2. * phase).sin()) / 1.25 * env * 0.3;
            samples.push((v * f64::from(i16::MAX)) as i16);
        }
    }
    let data = samples.len() as u32 * 2;
    let mut out = Vec::with_capacity(44 + data as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    out.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data.to_le_bytes());
    for v in samples {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

/// Space, Up and Down while the game has the keys (AWL_RUNNER.md G6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Jump,
    Duck,
}
pub const VK_SPACE: u16 = 0x20;
pub const VK_UP: u16 = 0x26;
pub const VK_DOWN: u16 = 0x28;
/// Which game key `vk` is, when the game is `armed` and the key is plain
/// (not injected, no Ctrl/Alt/Shift); `None` passes it on.
pub fn key_route(vk: u16, armed: bool, injected: bool, modified: bool) -> Option<Key> {
    if !armed || injected || modified {
        return None;
    }
    match vk {
        VK_SPACE | VK_UP => Some(Key::Jump),
        VK_DOWN => Some(Key::Duck),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const W: f64 = 280.;

    fn running(seed: u64) -> Game {
        let mut g = Game::new(seed);
        g.show();
        g.jump();
        // Land the starting hop.
        while g.height > 0. || g.vy > 0. {
            g.advance(STEP, W);
        }
        g
    }

    /// G4: the jump's top.
    #[test]
    fn g4_jump_reaches_the_expected_height() {
        let mut g = running(3);
        g.obstacles.clear();
        g.gap = 1e9;
        g.jump();
        let mut top: f64 = 0.;
        for _ in 0..200 {
            g.advance(STEP, W);
            top = top.max(g.height);
        }
        let want = JUMP * JUMP / (2. * GRAVITY);
        assert!((top - want).abs() <= 2., "top {top} want {want}");
        // Ducking lowers the box top; in the air Down falls faster.
        let stand = g.runner_box();
        g.set_duck(true);
        let duck = g.runner_box();
        assert!(duck[3] < stand[3]);
    }

    /// Run until the first obstacle is behind the mascot (or a hit).
    fn pass(g: &mut Game) {
        while g.screen == Screen::Running
            && g.obstacles
                .first()
                .is_some_and(|o| o.x + o.w >= RUNNER_X - LENIENCY)
        {
            g.advance(STEP, W);
        }
    }
    fn rock_at(g: &mut Game, x: f64) {
        g.obstacles = vec![Obstacle {
            kind: Kind::Rock,
            x,
            y: 0.,
            w: 30.,
            h: 40.,
        }];
        g.gap = 1e9;
    }

    /// G4: a placed rock hits without a jump and is cleared with one; a
    /// middle drifter is cleared by ducking.
    #[test]
    fn g4_rocks_and_drifters() {
        let mut g = running(5);
        rock_at(&mut g, 200.);
        pass(&mut g);
        assert_eq!(g.screen, Screen::Over, "no jump: hit");
        let best = g.best;
        assert_eq!(best, g.score());
        let mut g = running(5);
        rock_at(&mut g, 200.);
        // Jump when the rock is one jump's half-run away.
        while g.obstacles[0].x - (RUNNER_X + STAND[0]) > g.speed * AIR * 0.35 {
            g.advance(STEP, W);
        }
        g.jump();
        pass(&mut g);
        assert_eq!(g.screen, Screen::Running, "jumped over");
        let mut g = running(5);
        let (y, h) = DRIFT[1];
        g.obstacles = vec![Obstacle {
            kind: Kind::Drifter(1),
            x: 200.,
            y,
            w: 30.,
            h,
        }];
        g.gap = 1e9;
        g.set_duck(true);
        pass(&mut g);
        assert_eq!(g.screen, Screen::Running, "ducked under");
        let mut g = running(5);
        g.obstacles = vec![Obstacle {
            kind: Kind::Drifter(1),
            x: 200.,
            y,
            w: 30.,
            h,
        }];
        g.gap = 1e9;
        pass(&mut g);
        assert_eq!(g.screen, Screen::Over, "standing: hit");
        // A high drifter passes over a standing mascot.
        let mut g = running(5);
        let (y, h) = DRIFT[2];
        g.obstacles = vec![Obstacle {
            kind: Kind::Drifter(2),
            x: 200.,
            y,
            w: 30.,
            h,
        }];
        g.gap = 1e9;
        pass(&mut g);
        assert_eq!(g.screen, Screen::Running, "high drifter");
    }

    /// G4: speed, score, restart.
    #[test]
    fn g4_speed_score_and_restart() {
        let mut g = running(9);
        g.obstacles.clear();
        g.gap = 1e12;
        g.next.w = 0.;
        let mut last = g.speed;
        // 0.7.0: the top speed comes at level 12 (AWL_070.md H1).
        for _ in 0..(120 * 180) {
            g.advance(STEP, 1e9);
            assert!(g.speed >= last && g.speed <= SPEED_MAX);
            last = g.speed;
            g.obstacles.clear();
        }
        assert_eq!(g.speed, SPEED_MAX);
        assert_eq!(g.score(), (g.distance / POINT) as u32);
        g.best = 77;
        g.screen = Screen::Over;
        g.jump();
        assert_eq!(g.screen, Screen::Running);
        assert_eq!((g.distance, g.speed, g.best), (0., SPEED_START, 77));
        assert!(g.obstacles.is_empty());
        g.close();
        assert_eq!((g.screen, g.best), (Screen::Idle, 77));
        // Nothing moves unless running.
        for s in [Screen::Idle, Screen::Ready, Screen::Over] {
            g.screen = s;
            assert!(!g.advance(1., W));
        }
    }

    /// G4: every generated gap leaves room for a jump.
    #[test]
    fn g4_gaps_are_always_jumpable() {
        for seed in [1, 42, 9001] {
            // A wide field keeps several obstacles in view; each new one is
            // checked against the one before it when it enters.
            const WIDE: f64 = 6000.;
            let mut g = running(seed);
            let mut count = 0;
            let mut last: Option<Obstacle> = None;
            while count < 10_000 {
                // Invincible for the census: no hits.
                g.height = 1e6;
                g.vy = 0.;
                g.advance(STEP, WIDE);
                let newest = g.obstacles.last().copied();
                if let (Some(b), true) = (newest, newest != last) {
                    if b.x == WIDE && g.obstacles.len() >= 2 {
                        let a = g.obstacles[g.obstacles.len() - 2];
                        let free = b.x - (a.x + a.w);
                        let need = Game::needed(g.speed, b.w);
                        assert!(free >= need - 1e-6, "seed {seed}: {free} < {need}");
                        count += 1;
                    }
                    last = newest;
                }
            }
            assert!(g.score() >= DRIFTERS_FROM, "drifters reached");
        }
    }

    /// G4: the same scripted run at 30, 60 and 144 frames per second.
    #[test]
    fn g4_outcome_is_independent_of_the_frame_rate() {
        // Inputs at fixed times (seconds): jumps and duck holds.
        let jumps: Vec<f64> = (1..40).map(|k| f64::from(k) * 0.77).collect();
        let ducks = [(5.0, 5.6), (12.0, 12.4), (20.0, 21.0)];
        let run = |fps: f64| {
            let mut g = running(11);
            let mut t = 0.;
            let mut events: Vec<f64> = jumps.clone();
            for (a, b) in ducks {
                events.extend([a, b]);
            }
            let mut frame = 0.;
            while t < 30. && g.screen == Screen::Running {
                frame += 1. / fps;
                // Split frames at input times so inputs land on the same step.
                let mut cuts: Vec<f64> = events
                    .iter()
                    .copied()
                    .filter(|&e| e > t && e <= frame)
                    .collect();
                cuts.sort_by(f64::total_cmp);
                cuts.push(frame);
                for c in cuts {
                    g.advance(c - t, W);
                    t = c;
                    // 0.7.0: a press after the hit must not restart the run
                    // within the same frame (harness fix, AWL_070.md).
                    if g.screen != Screen::Running {
                        break;
                    }
                    if jumps.iter().any(|&j| (j - t).abs() < 1e-12) {
                        g.jump();
                    }
                    for (a, b) in ducks {
                        if (a - t).abs() < 1e-12 {
                            g.set_duck(true);
                        }
                        if (b - t).abs() < 1e-12 {
                            g.set_duck(false);
                        }
                    }
                }
            }
            g
        };
        let a = run(30.);
        for fps in [60., 144.] {
            let b = run(fps);
            assert_eq!(a.screen, b.screen, "{fps}");
            assert_eq!(a.steps, b.steps, "{fps}");
            assert!((a.distance - b.distance).abs() <= 1., "{fps}");
            assert!((a.height - b.height).abs() <= 1., "{fps}");
            assert_eq!(a.obstacles.len(), b.obstacles.len());
            for (x, y) in a.obstacles.iter().zip(&b.obstacles) {
                assert!((x.x - y.x).abs() <= 1.);
            }
        }
        println!(
            "G4 scripted run: screen={:?} score={} steps={}",
            a.screen,
            a.score(),
            a.steps
        );
    }

    /// G5/G6 routing and hits.
    #[test]
    fn g6_keys_route_only_when_armed() {
        assert_eq!(key_route(VK_SPACE, true, false, false), Some(Key::Jump));
        assert_eq!(key_route(VK_UP, true, false, false), Some(Key::Jump));
        assert_eq!(key_route(VK_DOWN, true, false, false), Some(Key::Duck));
        for (vk, armed, injected, modified) in [
            (VK_SPACE, false, false, false),
            (VK_SPACE, true, true, false),
            (VK_SPACE, true, false, true),
            (0x41, true, false, false),
            (0x0D, true, false, false),
            (0x1B, true, false, false),
        ] {
            assert_eq!(key_route(vk, armed, injected, modified), None);
        }
    }

    #[test]
    fn g5_clicks_open_close_and_jump() {
        let vp = [1000., 100., 1300., 700.];
        let mut g = Game::new(1);
        // AWL_146 (owner): the idle scene picks a game; elsewhere is not a press.
        let p = picks(vp, 2);
        assert_eq!(hit(&g, vp, p[0][0] + 4., p[0][1] + 4.), Some(Hit::Open));
        assert_eq!(hit(&g, vp, p[1][2] - 4., p[1][3] - 4.), Some(Hit::Snake));
        assert_eq!(hit(&g, vp, 1150., 400.), None);
        assert_eq!(hit(&g, vp, 900., 400.), None);
        assert!(p[0][2] <= p[1][0] && p[1][3] <= vp[3], "apart, inside the viewport");
        g.show();
        let c = close_rect(vp);
        assert_eq!(hit(&g, vp, c[0] + 4., c[1] + 4.), Some(Hit::Close));
        assert_eq!(hit(&g, vp, 1150., 400.), Some(Hit::Jump));
        // The view's close button is the same rectangle.
        let v = view(&g, vp, 1.5, false, false);
        assert_eq!(v.close, c.map(|x| (x * 1.5) as f32));
        assert!(v.field[0] <= v.runner[0] && v.runner[3] <= v.ground + 0.01);
    }

    /// H1: score, speed levels, the ramp and the cap.
    #[test]
    fn h1_speed_levels_like_chrome() {
        let mut g = running(21);
        g.obstacles.clear();
        g.gap = 1e12;
        g.next.w = 0.;
        assert!((g.speed - SPEED_START).abs() < 1e-9 && SPEED_START == 200.);
        let mut level_at: Option<(u32, u64)> = None;
        let mut reached = Vec::new();
        for _ in 0..(120 * 240) {
            let before = g.level();
            g.advance(STEP, 1e9);
            g.obstacles.clear();
            assert_eq!(g.score(), (g.distance / 20.) as u32);
            let cap = (200. + 20. * f64::from(g.level())).min(440.);
            assert!(g.speed <= cap + 1e-9, "speed {} over {cap}", g.speed);
            if g.level() > before {
                level_at = Some((g.level(), g.steps));
            }
            if let Some((level, at)) = level_at {
                let target = Game::level_speed(level);
                if (g.speed - target).abs() < 1e-9 {
                    let seconds = (g.steps - at) as f64 * STEP;
                    assert!(seconds <= 0.6, "level {level} took {seconds} s");
                    reached.push(level);
                    level_at = None;
                }
            }
        }
        assert!(reached.contains(&1) && reached.contains(&12), "{reached:?}");
        assert_eq!(Game::level_speed(1), 220.);
        assert_eq!(Game::level_speed(12), 440.);
        assert_eq!(Game::level_speed(40), 440.);
        assert_eq!(g.speed, 440.);
        g.best = 9;
        g.screen = Screen::Over;
        g.jump();
        assert_eq!((g.speed, g.level(), g.best), (SPEED_START, 0, 9));
    }

    /// H2: which presses and levels make a sound, and the sounds' bytes.
    #[test]
    fn h2_sounds() {
        let mut g = Game::new(4);
        g.jump();
        assert_eq!(g.take_sound(), None, "idle");
        g.show();
        g.jump();
        assert_eq!(g.take_sound(), Some(Sound::Jump), "starting hop");
        assert_eq!(g.take_sound(), None, "once");
        g.advance(0.05, W);
        assert!(g.height > 0.);
        g.jump();
        assert_eq!(g.take_sound(), None, "in the air");
        while g.height > 0. || g.vy > 0. {
            g.advance(STEP, W);
        }
        g.jump();
        assert_eq!(g.take_sound(), Some(Sound::Jump), "from the ground");
        g.screen = Screen::Over;
        g.jump();
        assert_eq!(g.take_sound(), None, "restart");
        // Each new level once; Level wins over a Jump on the same frame.
        g.obstacles.clear();
        g.gap = 1e12;
        g.next.w = 0.;
        let mut levels = 0;
        while g.level() < 3 {
            g.height = 1e6;
            g.vy = 0.;
            let before = g.level();
            g.advance(STEP, 1e9);
            match g.take_sound() {
                Some(Sound::Level) => {
                    assert_eq!(g.level(), before + 1);
                    levels += 1;
                }
                None => assert_eq!(g.level(), before),
                Some(Sound::Jump) => panic!("no jump pressed"),
            }
        }
        assert_eq!(levels, 3);
        g.sound(Sound::Level);
        g.sound(Sound::Jump);
        assert_eq!(g.take_sound(), Some(Sound::Level));
        for (sound, lo, hi) in [(Sound::Jump, 0.06, 0.15), (Sound::Level, 0.15, 0.3)] {
            let b = wav(sound);
            assert_eq!(&b[0..4], b"RIFF");
            assert_eq!(&b[8..16], b"WAVEfmt ");
            assert_eq!(u16::from_le_bytes([b[22], b[23]]), 1, "mono");
            assert_eq!(u16::from_le_bytes([b[34], b[35]]), 16, "16-bit");
            let data = u32::from_le_bytes([b[40], b[41], b[42], b[43]]) as usize;
            assert_eq!(b.len(), 44 + data);
            let seconds = data as f64 / 2. / f64::from(SAMPLE_RATE);
            assert!(seconds >= lo && seconds <= hi, "{sound:?} {seconds}");
            let peak = b[44..]
                .chunks(2)
                .map(|c| i16::from_le_bytes([c[0], c[1]]).unsigned_abs())
                .max()
                .unwrap();
            assert!(
                f64::from(peak) < 0.5 * f64::from(i16::MAX),
                "{sound:?} {peak}"
            );
        }
    }
}
