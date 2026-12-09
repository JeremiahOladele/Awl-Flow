//! Awl Snake (AWL_146.md): an original snake game in the drawer's
//! Notifications tab, picked from the idle scene beside Awl Runner. A teal
//! segmented snake eats amber gems on a grid that fills the viewport below
//! a top bar; walls and its own body end the run. Pure: the app feeds keys,
//! clicks and time; the renderer draws `View`.
use std::collections::VecDeque;

/// One cell (DIP).
pub const CELL: f64 = 16.;
/// The top bar over the board (close button and score), and the margin
/// around the board (DIP).
pub const TOP_BAR: f64 = 44.;
pub const MARGIN: f64 = 10.;
/// Step time: the start, the cut per gem and the floor (seconds).
pub const STEP_START: f64 = 0.140;
pub const STEP_CUT: f64 = 0.004;
pub const STEP_MIN: f64 = 0.070;
pub const START_LEN: usize = 3;
/// Turns kept ahead of the steps (quick double turns are not lost).
pub const TURNS_AHEAD: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    /// Not open (the idle scene shows the picker).
    Idle,
    /// The board, waiting for Space, an arrow or a click.
    Ready,
    Running,
    Over,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}
impl Dir {
    fn delta(self) -> [i32; 2] {
        match self {
            Dir::Up => [0, -1],
            Dir::Down => [0, 1],
            Dir::Left => [-1, 0],
            Dir::Right => [1, 0],
        }
    }
    fn opposite(self) -> Dir {
        match self {
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }
}
/// A sound the app should play.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Eat,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Game {
    pub screen: Screen,
    pub cols: i32,
    pub rows: i32,
    /// Cells, head first.
    pub body: VecDeque<[i32; 2]>,
    pub dir: Dir,
    turns: Vec<Dir>,
    pub food: [i32; 2],
    pub score: u32,
    pub best: u32,
    /// The board was filled.
    pub won: bool,
    acc: f64,
    rng: u64,
    sound: Option<Sound>,
    /// AWL_150: a game extension's speed (1 = Awl Snake's own).
    pub pace: f64,
}
impl Default for Game {
    fn default() -> Self {
        Self::new(0x2545_F491_4F6C_DD1D)
    }
}
/// Columns and rows that fit viewport `vp` (DIP).
pub fn board_size(vp: [f64; 4]) -> (i32, i32) {
    let cols = ((vp[2] - vp[0] - 2. * MARGIN) / CELL).floor().max(6.) as i32;
    let rows = ((vp[3] - vp[1] - TOP_BAR - MARGIN) / CELL).floor().max(6.) as i32;
    (cols, rows)
}
impl Game {
    pub fn new(seed: u64) -> Self {
        Self {
            screen: Screen::Idle,
            cols: 16,
            rows: 16,
            body: VecDeque::new(),
            dir: Dir::Right,
            turns: Vec::new(),
            food: [0, 0],
            score: 0,
            best: 0,
            won: false,
            acc: 0.,
            rng: seed | 1,
            sound: None,
            pace: 1.,
        }
    }
    fn random(&mut self) -> u64 {
        // xorshift64*
        self.rng ^= self.rng >> 12;
        self.rng ^= self.rng << 25;
        self.rng ^= self.rng >> 27;
        self.rng.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn reset(&mut self) {
        let (hx, hy) = ((self.cols / 4 + 2).min(self.cols - 1), self.rows / 2);
        self.body = (0..START_LEN as i32).map(|k| [(hx - k).max(0), hy]).collect();
        self.dir = Dir::Right;
        self.turns.clear();
        self.score = 0;
        self.won = false;
        self.acc = 0.;
        self.sound = None;
        self.place_food();
    }
    fn place_food(&mut self) {
        let free: Vec<[i32; 2]> = (0..self.rows)
            .flat_map(|y| (0..self.cols).map(move |x| [x, y]))
            .filter(|c| !self.body.contains(c))
            .collect();
        if !free.is_empty() {
            let i = (self.random() % free.len() as u64) as usize;
            self.food = free[i];
        }
    }
    pub fn open(&self) -> bool {
        self.screen != Screen::Idle
    }
    pub fn running(&self) -> bool {
        self.screen == Screen::Running
    }
    /// Open the board sized to viewport `vp` (from the picker).
    pub fn show(&mut self, vp: [f64; 4]) {
        let (cols, rows) = board_size(vp);
        self.cols = cols;
        self.rows = rows;
        self.reset();
        self.screen = Screen::Ready;
    }
    /// Leave (X, the drawer closed, another tab). The best score stays.
    pub fn close(&mut self) {
        self.screen = Screen::Idle;
        self.turns.clear();
    }
    /// Space or a click: start, or play again.
    pub fn start(&mut self) {
        match self.screen {
            Screen::Ready => self.screen = Screen::Running,
            Screen::Over => {
                self.reset();
                self.screen = Screen::Running;
            }
            _ => {}
        }
    }
    /// An arrow: queue a turn (a reverse or a repeat is ignored). On the
    /// Ready screen it also starts.
    pub fn turn(&mut self, d: Dir) {
        match self.screen {
            Screen::Ready => self.screen = Screen::Running,
            Screen::Running => {}
            _ => return,
        }
        let last = self.turns.last().copied().unwrap_or(self.dir);
        if d != last && d != last.opposite() && self.turns.len() < TURNS_AHEAD {
            self.turns.push(d);
        }
    }
    /// Seconds per step now.
    pub fn interval(&self) -> f64 {
        (STEP_START - STEP_CUT * f64::from(self.score)).max(STEP_MIN)
    }
    pub fn take_sound(&mut self) -> Option<Sound> {
        self.sound.take()
    }
    /// Run `dt` seconds; whether the snake moved.
    pub fn advance(&mut self, dt: f64) -> bool {
        if !self.running() {
            return false;
        }
        self.acc += dt.clamp(0., 0.25) * self.pace;
        let mut moved = false;
        while self.running() && self.acc >= self.interval() {
            self.acc -= self.interval();
            self.step();
            moved = true;
        }
        moved
    }
    fn over(&mut self) {
        self.screen = Screen::Over;
        self.best = self.best.max(self.score);
        self.turns.clear();
    }
    fn step(&mut self) {
        if !self.turns.is_empty() {
            self.dir = self.turns.remove(0);
        }
        let head = self.body[0];
        let d = self.dir.delta();
        let next = [head[0] + d[0], head[1] + d[1]];
        if next[0] < 0 || next[1] < 0 || next[0] >= self.cols || next[1] >= self.rows {
            self.over();
            return;
        }
        let grows = next == self.food;
        // The tail moves away this step unless the snake grows.
        let keep = self.body.len() - usize::from(!grows);
        if self.body.iter().take(keep).any(|&c| c == next) {
            self.over();
            return;
        }
        self.body.push_front(next);
        if grows {
            self.score += 1;
            self.sound = Some(Sound::Eat);
            if self.body.len() as i32 >= self.cols * self.rows {
                self.won = true;
                self.over();
                return;
            }
            self.place_food();
        } else {
            self.body.pop_back();
        }
    }
}

/// The board (DIP) in viewport `vp`: centred under the top bar.
pub fn board_rect(game: &Game, vp: [f64; 4]) -> [f64; 4] {
    let (w, h) = (f64::from(game.cols) * CELL, f64::from(game.rows) * CELL);
    let x = ((vp[0] + vp[2]) / 2. - w / 2.).floor();
    let top = vp[1] + TOP_BAR;
    let y = (top + ((vp[3] - MARGIN - top) - h).max(0.) / 2.).floor();
    [x, y, x + w, y + h]
}
/// The close button (DIP), as the Runner's.
pub fn close_rect(vp: [f64; 4]) -> [f64; 4] {
    crate::runner::close_rect(vp)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    Close,
    /// The board: start or play again.
    Start,
}
pub fn hit(game: &Game, vp: [f64; 4], x: f64, y: f64) -> Option<Hit> {
    let inside = |r: [f64; 4]| x >= r[0] && x < r[2] && y >= r[1] && y < r[3];
    if !game.open() || !inside(vp) {
        return None;
    }
    Some(if inside(close_rect(vp)) { Hit::Close } else { Hit::Start })
}

/// What the drawer draws (pixels).
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub screen: Screen,
    pub scale: f32,
    pub field: [f32; 4],
    pub board: [f32; 4],
    pub cell: f32,
    /// Segment cells (pixels), head first.
    pub segments: Vec<[f32; 4]>,
    pub dir: Dir,
    pub food: [f32; 4],
    pub score: String,
    pub best: u32,
    pub won: bool,
    pub title: [f32; 4],
    pub detail: [f32; 4],
    pub close: [f32; 4],
    pub close_hover: bool,
    /// A notification came in while playing.
    pub dot: bool,
    /// AWL_150: a game extension's look.
    pub skin: Option<std::sync::Arc<crate::extensions::Skin>>,
}
pub fn view(game: &Game, vp: [f64; 4], scale: f32, dot: bool, close_hover: bool) -> View {
    let s = f64::from(scale);
    let px = |r: [f64; 4]| r.map(|v| (v * s) as f32);
    let b = board_rect(game, vp);
    let cell = |c: [i32; 2]| {
        let x = b[0] + f64::from(c[0]) * CELL;
        let y = b[1] + f64::from(c[1]) * CELL;
        px([x, y, x + CELL, y + CELL])
    };
    // The text sits in the board's upper part, clear of the start row.
    let cy = b[1] + (b[3] - b[1]) * 0.22;
    View {
        screen: game.screen,
        scale,
        field: px(vp),
        board: px(b),
        cell: (CELL * s) as f32,
        segments: game.body.iter().map(|&c| cell(c)).collect(),
        dir: game.dir,
        food: cell(game.food),
        score: format!("{:03}", game.score),
        best: game.best,
        won: game.won,
        title: px([vp[0], cy, vp[2], cy + 24.]),
        detail: px([vp[0], cy + 24., vp[2], cy + 44.]),
        close: px(close_rect(vp)),
        close_hover,
        dot,
        skin: None,
    }
}

/// The game's keys while it is open: plain arrows and Space.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Turn(Dir),
    Start,
}
pub const VK_LEFT: u16 = 0x25;
pub const VK_RIGHT: u16 = 0x27;
pub fn key_route(vk: u16, armed: bool, injected: bool, modified: bool) -> Option<Key> {
    use crate::runner::{VK_DOWN, VK_SPACE, VK_UP};
    if !armed || injected || modified {
        return None;
    }
    Some(match vk {
        VK_UP => Key::Turn(Dir::Up),
        VK_DOWN => Key::Turn(Dir::Down),
        VK_LEFT => Key::Turn(Dir::Left),
        VK_RIGHT => Key::Turn(Dir::Right),
        VK_SPACE => Key::Start,
        _ => return None,
    })
}
/// The eat blip as WAV bytes (synthesized, original).
pub fn wav(sound: Sound) -> Vec<u8> {
    match sound {
        Sound::Eat => crate::runner::tones(&[(740., 1180., 0.06)]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const VP: [f64; 4] = [0., 0., 300., 400.];

    fn ready() -> Game {
        let mut g = Game::new(7);
        g.show(VP);
        g
    }
    fn steps(g: &mut Game, n: usize) {
        for _ in 0..n {
            let i = g.interval();
            g.advance(i + 1e-9);
        }
    }

    /// S1: 3 cells heading right, the gem on a free cell; no steps before
    /// a start.
    #[test]
    fn s1_start_state() {
        let mut g = ready();
        assert_eq!(board_size(VP), (17, 21));
        assert_eq!((g.cols, g.rows), (17, 21));
        assert_eq!(g.body.len(), START_LEN);
        assert_eq!(g.body[0], [6, 10]);
        assert_eq!(g.body[1], [5, 10]);
        assert!(!g.body.contains(&g.food));
        assert!(g.food[0] < g.cols && g.food[1] < g.rows);
        assert!(!g.advance(1.), "no steps before Space");
        g.start();
        assert!(g.running());
        g.food = [0, 0];
        steps(&mut g, 1);
        assert_eq!(g.body[0], [7, 10]);
        assert_eq!(g.body.len(), START_LEN);
    }
    /// S2: a reverse is ignored; two quick turns apply one per step; an
    /// arrow on the Ready screen starts.
    #[test]
    fn s2_turns() {
        let mut g = ready();
        g.food = [0, 0];
        g.turn(Dir::Left);
        assert!(g.running(), "an arrow starts");
        steps(&mut g, 1);
        assert_eq!(g.body[0], [7, 10], "the reverse was ignored");
        g.turn(Dir::Up);
        g.turn(Dir::Left);
        g.turn(Dir::Down);
        steps(&mut g, 1);
        assert_eq!(g.body[0], [7, 9]);
        steps(&mut g, 1);
        assert_eq!(g.body[0], [6, 9], "the second turn, a step later");
        assert_eq!(g.dir, Dir::Left);
    }
    /// S3: eating grows, scores, moves the gem and speeds up to the floor.
    #[test]
    fn s3_eat_and_speed() {
        let mut g = ready();
        g.start();
        g.food = [7, 10];
        let before = g.interval();
        steps(&mut g, 1);
        assert_eq!((g.score, g.body.len()), (1, START_LEN + 1));
        assert_eq!(g.take_sound(), Some(Sound::Eat));
        assert!(!g.body.contains(&g.food));
        assert!(g.interval() < before);
        g.score = 1000;
        assert_eq!(g.interval(), STEP_MIN);
        assert!(!wav(Sound::Eat).is_empty());
    }
    /// S4: a wall ends the run and keeps the best; the body too; Space
    /// plays again from the start.
    #[test]
    fn s4_crash_and_again() {
        let mut g = ready();
        g.start();
        g.food = [0, 0];
        g.score = 4;
        steps(&mut g, 40);
        assert_eq!(g.screen, Screen::Over);
        assert_eq!(g.best, 4);
        g.start();
        assert!(g.running());
        assert_eq!((g.score, g.body.len(), g.body[0]), (0, START_LEN, [6, 10]));
        // Into its own body: a long snake turning back on itself.
        g.body = [[5, 5], [6, 5], [6, 6], [5, 6], [4, 6]].into_iter().collect();
        g.dir = Dir::Left;
        g.food = [0, 0];
        g.turn(Dir::Down);
        steps(&mut g, 1);
        assert_eq!(g.screen, Screen::Over, "hit its own body");
        // Its tail moving away is not a hit.
        let mut g = ready();
        g.start();
        g.body = [[5, 5], [6, 5], [6, 6], [5, 6]].into_iter().collect();
        g.dir = Dir::Left;
        g.food = [0, 0];
        g.turn(Dir::Down);
        steps(&mut g, 1);
        assert!(g.running(), "the tail leaves that cell");
    }
    /// S5: the snake screen's hits; closing keeps the best.
    #[test]
    fn s5_hits() {
        let mut g = ready();
        let c = close_rect(VP);
        assert_eq!(hit(&g, VP, c[0] + 2., c[1] + 2.), Some(Hit::Close));
        assert_eq!(hit(&g, VP, 150., 200.), Some(Hit::Start));
        assert_eq!(hit(&g, VP, 400., 200.), None);
        let b = board_rect(&g, VP);
        assert!(b[0] >= VP[0] && b[2] <= VP[2] && b[1] >= VP[1] + TOP_BAR && b[3] <= VP[3]);
        let v = view(&g, VP, 1.5, false, false);
        assert_eq!(v.segments.len(), START_LEN);
        assert!((v.cell - 24.).abs() < 1e-4);
        g.best = 9;
        g.close();
        assert!(!g.open());
        assert_eq!(hit(&g, VP, 150., 200.), None);
        assert_eq!(g.best, 9);
    }
    /// S6: plain arrows and Space only.
    #[test]
    fn s6_keys() {
        assert_eq!(key_route(0x25, true, false, false), Some(Key::Turn(Dir::Left)));
        assert_eq!(key_route(0x26, true, false, false), Some(Key::Turn(Dir::Up)));
        assert_eq!(key_route(0x27, true, false, false), Some(Key::Turn(Dir::Right)));
        assert_eq!(key_route(0x28, true, false, false), Some(Key::Turn(Dir::Down)));
        assert_eq!(key_route(0x20, true, false, false), Some(Key::Start));
        assert_eq!(key_route(0x41, true, false, false), None);
        assert_eq!(key_route(0x25, false, false, false), None);
        assert_eq!(key_route(0x25, true, true, false), None);
        assert_eq!(key_route(0x25, true, false, true), None);
    }
}
