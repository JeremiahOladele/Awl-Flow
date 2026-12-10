//! AWL_155: the game maker. A game extension with `"template": "custom"`
//! describes its whole game in its `game` section: a world, pictures,
//! values, objects and rules. This module parses that, runs it (pure, CPU
//! f64, one seeded random source) and gives the drawing data. No script
//! engine: every block is native and bounded.
use serde_json::Value;
use std::sync::Arc;

pub const MAX_IMAGES: usize = 16;
pub const MAX_VALUES: usize = 32;
pub const MAX_KINDS: usize = 32;
pub const MAX_RULES: usize = 64;
pub const MAX_ACTIONS: usize = 32;
/// Live objects at once; spawns past this are ignored.
pub const MAX_OBJECTS: usize = 64;
/// Actions run in one frame at most (a runaway rule stops here).
pub const ACTION_BUDGET: usize = 2000;
pub const MAX_DEPTH: usize = 32;
pub const MAX_DT: f64 = 0.05;
/// Room above the world for the score line and the close button (DIP).
pub const TOP: f64 = 44.;
pub const MARGIN: f64 = 12.;

// ---------------------------------------------------------------- keys --

/// Key names, by index (a bit each in a key mask).
pub const KEYS: [&str; 42] = [
    "left", "right", "up", "down", "space", "enter", "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l",
    "m", "n", "o", "p", "q", "r", "s", "t", "u", "v", "w", "x", "y", "z", "0", "1", "2", "3", "4", "5", "6",
    "7", "8", "9",
];
pub const SPACE: u8 = 4;
pub fn key_index(name: &str) -> Option<u8> {
    KEYS.iter().position(|k| *k == name).map(|k| k as u8)
}
/// The Windows virtual-key code of key `k`.
pub fn key_vk(k: u8) -> u16 {
    match k {
        0 => 0x25,
        1 => 0x27,
        2 => 0x26,
        3 => 0x28,
        4 => 0x20,
        5 => 0x0D,
        6..=31 => 0x41 + u16::from(k - 6),
        _ => 0x30 + u16::from(k - 32),
    }
}
/// The game key for virtual key `vk`, when the game uses it (`mask`) and
/// the press is plain (not injected, no Ctrl, Alt, Shift or Win).
pub fn key_route(vk: u16, mask: u64, injected: bool, modified: bool) -> Option<u8> {
    if injected || modified || mask == 0 {
        return None;
    }
    (0..KEYS.len() as u8).find(|&k| key_vk(k) == vk && mask & (1 << k) != 0)
}

// --------------------------------------------------------- expressions --

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
    /// Every copy of an object kind (reading: the first copy).
    Kind(usize),
    This,
    Other,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    X,
    Y,
    W,
    H,
    Vx,
    Vy,
    Hidden,
}
impl Field {
    fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "x" => Self::X,
            "y" => Self::Y,
            "w" => Self::W,
            "h" => Self::H,
            "vx" => Self::Vx,
            "vy" => Self::Vy,
            "hidden" => Self::Hidden,
            _ => return None,
        })
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Builtin {
    Score,
    Best,
    Time,
    Dt,
    Width,
    Height,
    MouseX,
    MouseY,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Func {
    Random,
    RandInt,
    Min,
    Max,
    Abs,
    Floor,
    Ceil,
    Round,
    Sqrt,
    Sin,
    Cos,
    Clamp,
    Sign,
}
impl Func {
    fn parse(s: &str) -> Option<(Self, usize)> {
        Some(match s {
            "random" => (Self::Random, 2),
            "randint" => (Self::RandInt, 2),
            "min" => (Self::Min, 2),
            "max" => (Self::Max, 2),
            "abs" => (Self::Abs, 1),
            "floor" => (Self::Floor, 1),
            "ceil" => (Self::Ceil, 1),
            "round" => (Self::Round, 1),
            "sqrt" => (Self::Sqrt, 1),
            "sin" => (Self::Sin, 1),
            "cos" => (Self::Cos, 1),
            "clamp" => (Self::Clamp, 3),
            "sign" => (Self::Sign, 1),
            _ => return None,
        })
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Num(f64),
    Value(usize),
    Builtin(Builtin),
    Field(Who, Field),
    Count(usize),
    Neg(Box<Expr>),
    Not(Box<Expr>),
    Bin(Op, Box<Expr>, Box<Expr>),
    Call(Func, Vec<Expr>),
}

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Num(f64),
    Name(String),
    Op(&'static str),
}
fn tokens(src: &str) -> Result<Vec<Tok>, String> {
    let b = src.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c.is_ascii_whitespace() {
            i += 1;
        } else if c.is_ascii_digit() || (c == b'.' && b.get(i + 1).is_some_and(u8::is_ascii_digit)) {
            let start = i;
            while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'.') {
                i += 1;
            }
            let n: f64 = src[start..i].parse().map_err(|_| format!("bad number in {src:?}"))?;
            out.push(Tok::Num(n));
        } else if c.is_ascii_alphabetic() || c == b'_' {
            let start = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_' || b[i] == b'.') {
                i += 1;
            }
            out.push(Tok::Name(src[start..i].to_owned()));
        } else {
            let two = src.get(i..i + 2).unwrap_or("");
            let op: &'static str = match two {
                "==" => "==",
                "!=" => "!=",
                "<=" => "<=",
                ">=" => ">=",
                "&&" => "and",
                "||" => "or",
                _ => match c {
                    b'+' => "+",
                    b'-' => "-",
                    b'*' => "*",
                    b'/' => "/",
                    b'%' => "%",
                    b'(' => "(",
                    b')' => ")",
                    b',' => ",",
                    b'<' => "<",
                    b'>' => ">",
                    b'!' => "not",
                    _ => return Err(format!("unexpected {:?} in {src:?}", c as char)),
                },
            };
            i += if matches!(two, "==" | "!=" | "<=" | ">=" | "&&" | "||") { 2 } else { 1 };
            out.push(Tok::Op(op));
        }
    }
    Ok(out)
}
/// The names an expression may use.
pub struct Names<'a> {
    pub values: &'a [(String, f64)],
    pub kinds: &'a [String],
}
impl Names<'_> {
    fn value(&self, n: &str) -> Option<usize> {
        self.values.iter().position(|v| v.0 == n)
    }
    fn kind(&self, n: &str) -> Option<usize> {
        self.kinds.iter().position(|k| k == n)
    }
    /// `self`, `other` or an object kind.
    fn who(&self, n: &str) -> Option<Who> {
        match n {
            "self" => Some(Who::This),
            "other" => Some(Who::Other),
            _ => self.kind(n).map(Who::Kind),
        }
    }
}
struct Parser<'a> {
    toks: Vec<Tok>,
    at: usize,
    names: &'a Names<'a>,
    src: &'a str,
    depth: usize,
}
impl Parser<'_> {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.at)
    }
    fn is_op(&self, op: &str) -> bool {
        matches!(self.peek(), Some(Tok::Op(o)) if *o == op)
            || matches!(self.peek(), Some(Tok::Name(n)) if (op == "and" || op == "or" || op == "not") && n == op)
    }
    fn eat(&mut self, op: &str) -> bool {
        let yes = self.is_op(op);
        if yes {
            self.at += 1;
        }
        yes
    }
    fn err(&self, what: &str) -> String {
        format!("{what} in {:?}", self.src)
    }
    fn deeper(&mut self) -> Result<(), String> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(self.err("too deep"));
        }
        Ok(())
    }
    fn or(&mut self) -> Result<Expr, String> {
        let mut a = self.and()?;
        while self.eat("or") {
            a = Expr::Bin(Op::Or, Box::new(a), Box::new(self.and()?));
        }
        Ok(a)
    }
    fn and(&mut self) -> Result<Expr, String> {
        let mut a = self.not()?;
        while self.eat("and") {
            a = Expr::Bin(Op::And, Box::new(a), Box::new(self.not()?));
        }
        Ok(a)
    }
    fn not(&mut self) -> Result<Expr, String> {
        if self.eat("not") {
            self.deeper()?;
            let e = self.not()?;
            self.depth -= 1;
            return Ok(Expr::Not(Box::new(e)));
        }
        self.compare()
    }
    fn compare(&mut self) -> Result<Expr, String> {
        let a = self.sum()?;
        for (s, op) in [("==", Op::Eq), ("!=", Op::Ne), ("<=", Op::Le), (">=", Op::Ge), ("<", Op::Lt), (">", Op::Gt)] {
            if self.eat(s) {
                return Ok(Expr::Bin(op, Box::new(a), Box::new(self.sum()?)));
            }
        }
        Ok(a)
    }
    fn sum(&mut self) -> Result<Expr, String> {
        let mut a = self.product()?;
        loop {
            let op = if self.eat("+") {
                Op::Add
            } else if self.eat("-") {
                Op::Sub
            } else {
                return Ok(a);
            };
            a = Expr::Bin(op, Box::new(a), Box::new(self.product()?));
        }
    }
    fn product(&mut self) -> Result<Expr, String> {
        let mut a = self.unary()?;
        loop {
            let op = if self.eat("*") {
                Op::Mul
            } else if self.eat("/") {
                Op::Div
            } else if self.eat("%") {
                Op::Rem
            } else {
                return Ok(a);
            };
            a = Expr::Bin(op, Box::new(a), Box::new(self.unary()?));
        }
    }
    fn unary(&mut self) -> Result<Expr, String> {
        if self.eat("-") {
            self.deeper()?;
            let e = self.unary()?;
            self.depth -= 1;
            return Ok(Expr::Neg(Box::new(e)));
        }
        if self.eat("+") {
            return self.unary();
        }
        self.primary()
    }
    fn primary(&mut self) -> Result<Expr, String> {
        match self.peek().cloned() {
            Some(Tok::Num(n)) => {
                self.at += 1;
                Ok(Expr::Num(n))
            }
            Some(Tok::Op("(")) => {
                self.at += 1;
                self.deeper()?;
                let e = self.or()?;
                self.depth -= 1;
                if !self.eat(")") {
                    return Err(self.err("missing )"));
                }
                Ok(e)
            }
            Some(Tok::Name(n)) => {
                self.at += 1;
                if self.is_op("(") {
                    self.at += 1;
                    if n == "count" {
                        let Some(Tok::Name(k)) = self.peek().cloned() else {
                            return Err(self.err("count needs an object name"));
                        };
                        self.at += 1;
                        let k = self.names.kind(&k).ok_or_else(|| self.err(&format!("unknown object {k:?}")))?;
                        if !self.eat(")") {
                            return Err(self.err("missing )"));
                        }
                        return Ok(Expr::Count(k));
                    }
                    let (f, arity) = Func::parse(&n).ok_or_else(|| self.err(&format!("unknown function {n:?}")))?;
                    self.deeper()?;
                    let mut args = Vec::new();
                    if !self.is_op(")") {
                        loop {
                            args.push(self.or()?);
                            if !self.eat(",") {
                                break;
                            }
                        }
                    }
                    self.depth -= 1;
                    if !self.eat(")") {
                        return Err(self.err("missing )"));
                    }
                    if args.len() != arity {
                        return Err(self.err(&format!("{n} takes {arity}")));
                    }
                    return Ok(Expr::Call(f, args));
                }
                name_expr(&n, self.names).ok_or_else(|| self.err(&format!("unknown name {n:?}")))
            }
            _ => Err(self.err("expected a value")),
        }
    }
}
fn builtin(n: &str) -> Option<Builtin> {
    Some(match n {
        "score" => Builtin::Score,
        "best" => Builtin::Best,
        "time" => Builtin::Time,
        "dt" => Builtin::Dt,
        "width" => Builtin::Width,
        "height" => Builtin::Height,
        "mouse_x" => Builtin::MouseX,
        "mouse_y" => Builtin::MouseY,
        _ => return None,
    })
}
fn name_expr(n: &str, names: &Names) -> Option<Expr> {
    if let Some((who, field)) = n.split_once('.') {
        return Some(Expr::Field(names.who(who)?, Field::parse(field)?));
    }
    if n == "true" {
        return Some(Expr::Num(1.));
    }
    if n == "false" {
        return Some(Expr::Num(0.));
    }
    builtin(n).map(Expr::Builtin).or_else(|| names.value(n).map(Expr::Value))
}
pub fn parse_expr(src: &str, names: &Names) -> Result<Expr, String> {
    if src.len() > 400 {
        return Err("an expression is too long".into());
    }
    let mut p = Parser { toks: tokens(src)?, at: 0, names, src, depth: 0 };
    if p.toks.is_empty() {
        return Err("an empty expression".into());
    }
    let e = p.or()?;
    if p.at != p.toks.len() {
        return Err(p.err("unexpected text"));
    }
    Ok(e)
}
/// A number or an expression (in a string).
fn num_or_expr(v: Option<&Value>, default: f64, names: &Names, what: &str) -> Result<Expr, String> {
    match v {
        None | Some(Value::Null) => Ok(Expr::Num(default)),
        Some(Value::Number(n)) => Ok(Expr::Num(n.as_f64().unwrap_or(default))),
        Some(Value::String(s)) => parse_expr(s, names),
        Some(_) => Err(format!("{what} must be a number or an expression")),
    }
}

// ------------------------------------------------------------- program --

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Point,
    Hit,
    Jump,
    Win,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Assign {
    Set,
    Add,
    Sub,
    Mul,
    Div,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Value(usize),
    Score,
    Field(Who, Field),
}
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Set(Target, Assign, Expr),
    Spawn(usize, Option<(Expr, Expr)>),
    Remove(Who),
    Image(Who, usize),
    Sound(Sound),
    End,
    Win,
}
#[derive(Clone, Debug, PartialEq)]
pub enum On {
    Start,
    Tick,
    Every(f64),
    Press(u8),
    Hold(u8),
    Click(Option<usize>),
    Touch(usize, usize),
}
#[derive(Clone, Debug, PartialEq)]
pub struct Rule {
    pub on: On,
    /// `tick`/`every` with an object: once for each copy (as `self`).
    pub each: Option<usize>,
    pub cond: Option<Expr>,
    pub actions: Vec<Action>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Part {
    Text(String),
    Expr(Expr),
}
#[derive(Clone, Debug, PartialEq)]
pub struct Kind {
    pub name: String,
    pub x: Expr,
    pub y: Expr,
    pub w: Expr,
    pub h: Expr,
    pub vx: Expr,
    pub vy: Expr,
    pub image: Option<usize>,
    pub color: [f32; 4],
    pub round: bool,
    pub text: Option<Vec<Part>>,
    pub hidden: bool,
    pub at_start: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Program {
    pub title: String,
    pub hint: String,
    pub world: [f64; 2],
    pub background: [f32; 4],
    /// Picture names and their files (PNG, in the extension's folder).
    pub images: Vec<(String, String)>,
    pub values: Vec<(String, f64)>,
    pub kinds: Vec<Kind>,
    pub rules: Vec<Rule>,
    /// The keys its rules use (a bit per `KEYS` index), Space always.
    pub keys: u64,
}
fn parse_text(s: &str, names: &Names) -> Result<Vec<Part>, String> {
    let mut out = Vec::new();
    let mut rest = s;
    while let Some(open) = rest.find('{') {
        if open > 0 {
            out.push(Part::Text(rest[..open].to_owned()));
        }
        let close = rest[open..].find('}').ok_or("a text has { without }")? + open;
        out.push(Part::Expr(parse_expr(&rest[open + 1..close], names)?));
        rest = &rest[close + 1..];
    }
    if !rest.is_empty() {
        out.push(Part::Text(rest.to_owned()));
    }
    Ok(out)
}
fn target(s: &str, names: &Names) -> Result<Target, String> {
    if s == "score" {
        return Ok(Target::Score);
    }
    if let Some((who, field)) = s.split_once('.') {
        let who = names.who(who).ok_or_else(|| format!("unknown object {who:?}"))?;
        let field = Field::parse(field).ok_or_else(|| format!("unknown field {field:?}"))?;
        return Ok(Target::Field(who, field));
    }
    names.value(s).map(Target::Value).ok_or_else(|| format!("unknown value {s:?}"))
}
fn parse_action(s: &str, names: &Names, images: &[(String, String)]) -> Result<Action, String> {
    let s = s.trim();
    let (word, rest) = s.split_once(char::is_whitespace).map_or((s, ""), |(a, b)| (a, b.trim()));
    match word {
        "end" if rest.is_empty() => return Ok(Action::End),
        "win" if rest.is_empty() => return Ok(Action::Win),
        "sound" => {
            return Ok(Action::Sound(match rest {
                "point" => Sound::Point,
                "hit" => Sound::Hit,
                "jump" => Sound::Jump,
                "win" => Sound::Win,
                _ => return Err(format!("unknown sound {rest:?}")),
            }));
        }
        "remove" => return names.who(rest).map(Action::Remove).ok_or_else(|| format!("unknown object {rest:?}")),
        "image" => {
            let (who, pic) = rest.split_once(char::is_whitespace).ok_or("image needs an object and a picture")?;
            let who = names.who(who.trim()).ok_or_else(|| format!("unknown object {who:?}"))?;
            let pic = pic.trim();
            let k = images.iter().position(|i| i.0 == pic).ok_or_else(|| format!("unknown picture {pic:?}"))?;
            return Ok(Action::Image(who, k));
        }
        "spawn" => {
            let (name, at) = match rest.split_once(" at ") {
                Some((n, a)) => (n.trim(), Some(a)),
                None => (rest, None),
            };
            let k = names.kind(name).ok_or_else(|| format!("unknown object {name:?}"))?;
            let at = match at {
                None => None,
                Some(a) => {
                    // Split "x, y" at the top-level comma.
                    let mut depth = 0i32;
                    let cut = a
                        .char_indices()
                        .find(|&(_, c)| {
                            depth += match c {
                                '(' => 1,
                                ')' => -1,
                                _ => 0,
                            };
                            c == ',' && depth == 0
                        })
                        .map(|(i, _)| i)
                        .ok_or("spawn … at needs x, y")?;
                    Some((parse_expr(&a[..cut], names)?, parse_expr(&a[cut + 1..], names)?))
                }
            };
            return Ok(Action::Spawn(k, at));
        }
        _ => {}
    }
    let eq = s.find('=').ok_or_else(|| format!("unknown action {s:?}"))?;
    if s[eq + 1..].starts_with('=') {
        return Err(format!("unknown action {s:?}"));
    }
    let (lhs, op) = match s[..eq].chars().last() {
        Some('+') => (&s[..eq - 1], Assign::Add),
        Some('-') => (&s[..eq - 1], Assign::Sub),
        Some('*') => (&s[..eq - 1], Assign::Mul),
        Some('/') => (&s[..eq - 1], Assign::Div),
        _ => (&s[..eq], Assign::Set),
    };
    Ok(Action::Set(target(lhs.trim(), names)?, op, parse_expr(&s[eq + 1..], names)?))
}
fn name_ok(n: &str) -> bool {
    (1..=24).contains(&n.len())
        && n.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        && n.as_bytes()[0].is_ascii_lowercase()
        && builtin(n).is_none()
        && !matches!(n, "self" | "other" | "true" | "false" | "and" | "or" | "not" | "count")
}
fn key_of(r: &Value) -> Result<u8, String> {
    let k = r.get("key").and_then(Value::as_str).ok_or("press and hold need a key")?;
    key_index(k).ok_or_else(|| format!("unknown key {k:?}"))
}
/// Parse a custom game's `game` section. `title` is the game's title.
pub fn parse(v: &Value, title: &str) -> Result<Program, String> {
    let world = match v.get("world").and_then(Value::as_array) {
        Some(a) if a.len() == 2 => {
            let w = a[0].as_f64().unwrap_or(0.);
            let h = a[1].as_f64().unwrap_or(0.);
            if !(40. ..=2000.).contains(&w) || !(40. ..=2000.).contains(&h) {
                return Err("world must be [width, height], each 40–2000".into());
            }
            [w, h]
        }
        _ => return Err("world must be [width, height]".into()),
    };
    let background = match v.get("background").and_then(Value::as_str) {
        None => [0.06, 0.07, 0.10, 1.],
        Some(c) => crate::extensions::color(c).ok_or("background must be #rrggbb")?,
    };
    let mut images = Vec::new();
    if let Some(map) = v.get("images").and_then(Value::as_object) {
        if map.len() > MAX_IMAGES {
            return Err(format!("more than {MAX_IMAGES} images"));
        }
        for (name, file) in map {
            let file = file.as_str().ok_or_else(|| format!("image {name} needs a file"))?;
            crate::extensions::check_path(file)?;
            if !name_ok(name) || !file.to_ascii_lowercase().ends_with(".png") {
                return Err(format!("image {name:?} must be a name and a .png"));
            }
            images.push((name.clone(), file.to_owned()));
        }
    }
    let mut values = Vec::new();
    if let Some(map) = v.get("values").and_then(Value::as_object) {
        if map.len() > MAX_VALUES {
            return Err(format!("more than {MAX_VALUES} values"));
        }
        for (name, n) in map {
            let n = n.as_f64().filter(|n| n.is_finite()).ok_or_else(|| format!("value {name} must be a number"))?;
            if !name_ok(name) {
                return Err(format!("{name:?} can't be a value name"));
            }
            values.push((name.clone(), n));
        }
    }
    let defs = v.get("objects").and_then(Value::as_array).ok_or("objects must be a list")?;
    if defs.is_empty() || defs.len() > MAX_KINDS {
        return Err(format!("1–{MAX_KINDS} objects"));
    }
    let mut kind_names = Vec::new();
    for o in defs {
        let n = o.get("name").and_then(Value::as_str).ok_or("every object needs a name")?;
        if !name_ok(n) || kind_names.iter().any(|k| k == n) || values.iter().any(|v| v.0 == n) {
            return Err(format!("{n:?} can't be an object name"));
        }
        kind_names.push(n.to_owned());
    }
    let names = Names { values: &values, kinds: &kind_names };
    let mut kinds = Vec::new();
    for (o, name) in defs.iter().zip(&kind_names) {
        let image = match o.get("image").and_then(Value::as_str) {
            None => None,
            Some(p) => Some(images.iter().position(|i| i.0 == p).ok_or_else(|| format!("unknown picture {p:?}"))?),
        };
        let color = match o.get("color").and_then(Value::as_str) {
            None => [0.92, 0.93, 0.95, 1.],
            Some(c) => crate::extensions::color(c).ok_or_else(|| format!("{name}: color must be #rrggbb"))?,
        };
        let text = match o.get("text").and_then(Value::as_str) {
            None => None,
            Some(t) if t.len() <= 80 => Some(parse_text(t, &names)?),
            Some(_) => return Err(format!("{name}: text is too long")),
        };
        kinds.push(Kind {
            name: name.clone(),
            x: num_or_expr(o.get("x"), world[0] / 2., &names, "x")?,
            y: num_or_expr(o.get("y"), world[1] / 2., &names, "y")?,
            w: num_or_expr(o.get("w"), 16., &names, "w")?,
            h: num_or_expr(o.get("h"), 16., &names, "h")?,
            vx: num_or_expr(o.get("vx"), 0., &names, "vx")?,
            vy: num_or_expr(o.get("vy"), 0., &names, "vy")?,
            image,
            color,
            round: o.get("round").and_then(Value::as_bool).unwrap_or(false),
            text,
            hidden: o.get("hidden").and_then(Value::as_bool).unwrap_or(false),
            at_start: o.get("at_start").and_then(Value::as_bool).unwrap_or(true),
        });
    }
    let list = v.get("rules").and_then(Value::as_array).ok_or("rules must be a list")?;
    if list.len() > MAX_RULES {
        return Err(format!("more than {MAX_RULES} rules"));
    }
    let mut keys = 1u64 << SPACE;
    let mut rules = Vec::new();
    for r in list {
        let kind_at = |key: &str| -> Result<Option<usize>, String> {
            match r.get(key).and_then(Value::as_str) {
                None => Ok(None),
                Some(n) => names.kind(n).map(Some).ok_or_else(|| format!("unknown object {n:?}")),
            }
        };
        let on_text = r.get("on").and_then(Value::as_str).ok_or("every rule needs on")?;
        let mut each = None;
        let on = match on_text {
            "start" => On::Start,
            "tick" => {
                each = kind_at("object")?;
                On::Tick
            }
            "every" => {
                each = kind_at("object")?;
                let s = r.get("seconds").and_then(Value::as_f64).unwrap_or(0.);
                if !(0.05..=60.).contains(&s) {
                    return Err("every needs seconds, 0.05–60".into());
                }
                On::Every(s)
            }
            "press" => On::Press(key_of(r)?),
            "hold" => On::Hold(key_of(r)?),
            "click" => On::Click(kind_at("object")?),
            "touch" => match (kind_at("object")?, kind_at("other")?) {
                (Some(a), Some(b)) => On::Touch(a, b),
                _ => return Err("touch needs object and other".into()),
            },
            other => return Err(format!("unknown rule {other:?}")),
        };
        if let On::Press(k) | On::Hold(k) = on {
            keys |= 1 << k;
        }
        let cond = match r.get("if") {
            None | Some(Value::Null) => None,
            Some(Value::String(s)) => Some(parse_expr(s, &names)?),
            Some(_) => return Err("if must be an expression".into()),
        };
        let raw = match r.get("do") {
            Some(Value::String(s)) => vec![Value::String(s.clone())],
            Some(Value::Array(a)) => a.clone(),
            _ => return Err("do must be a list of actions".into()),
        };
        if raw.len() > MAX_ACTIONS {
            return Err(format!("more than {MAX_ACTIONS} actions in a rule"));
        }
        let mut actions = Vec::new();
        for a in &raw {
            actions.push(parse_action(a.as_str().ok_or("actions are text")?, &names, &images)?);
        }
        rules.push(Rule { on, each, cond, actions });
    }
    let hint = v.get("hint").and_then(Value::as_str).unwrap_or("Space or click to start");
    if hint.len() > 60 {
        return Err("hint is too long".into());
    }
    Ok(Program {
        title: title.to_owned(),
        hint: hint.to_owned(),
        world,
        background,
        images,
        values,
        kinds,
        rules,
        keys,
    })
}

// ------------------------------------------------------------- runtime --

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Screen {
    #[default]
    Closed,
    Ready,
    Playing,
    Over,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Obj {
    pub kind: usize,
    pub id: u32,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub vx: f64,
    pub vy: f64,
    pub hidden: bool,
    pub image: Option<usize>,
    pub alive: bool,
}
impl Obj {
    fn rect(&self) -> [f64; 4] {
        [self.x - self.w / 2., self.y - self.h / 2., self.x + self.w / 2., self.y + self.h / 2.]
    }
    fn get(&self, f: Field) -> f64 {
        match f {
            Field::X => self.x,
            Field::Y => self.y,
            Field::W => self.w,
            Field::H => self.h,
            Field::Vx => self.vx,
            Field::Vy => self.vy,
            Field::Hidden => f64::from(u8::from(self.hidden)),
        }
    }
    fn set(&mut self, f: Field, v: f64) {
        let v = if v.is_finite() { v.clamp(-1e6, 1e6) } else { 0. };
        match f {
            Field::X => self.x = v,
            Field::Y => self.y = v,
            Field::W => self.w = v.max(0.),
            Field::H => self.h = v.max(0.),
            Field::Vx => self.vx = v,
            Field::Vy => self.vy = v,
            Field::Hidden => self.hidden = v != 0.,
        }
    }
}
fn overlap(a: [f64; 4], b: [f64; 4]) -> bool {
    a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
}
#[derive(Clone, Copy, Default)]
struct Ctx {
    this: Option<usize>,
    other: Option<usize>,
}
#[derive(Clone, Debug, Default)]
pub struct Game {
    pub program: Option<Arc<Program>>,
    pub screen: Screen,
    pub won: bool,
    pub best: u32,
    pub values: Vec<f64>,
    pub score: f64,
    pub time: f64,
    dt: f64,
    pub mouse: [f64; 2],
    pub objs: Vec<Obj>,
    next_id: u32,
    timers: Vec<f64>,
    touching: Vec<(u32, u32, usize)>,
    held: u64,
    presses: Vec<u8>,
    clicks: Vec<[f64; 2]>,
    rng: u64,
    budget: usize,
    sounds: Vec<Sound>,
}
impl Game {
    /// Open the game's Ready screen.
    pub fn load(&mut self, program: Arc<Program>, best: u32, seed: u64) {
        *self = Game { program: Some(program), screen: Screen::Ready, best, rng: (seed ^ 0x9E37_79B9_7F4A_7C15).max(1), ..Default::default() };
    }
    pub fn close(&mut self) {
        self.screen = Screen::Closed;
        self.held = 0;
        self.presses.clear();
        self.clicks.clear();
    }
    pub fn open(&self) -> bool {
        self.screen != Screen::Closed
    }
    /// Only while playing does the game ask for frames.
    pub fn running(&self) -> bool {
        self.screen == Screen::Playing
    }
    pub fn keys(&self) -> u64 {
        if self.open() { self.program.as_ref().map_or(0, |p| p.keys) } else { 0 }
    }
    pub fn score(&self) -> u32 {
        self.score.max(0.).min(u32::MAX as f64) as u32
    }
    pub fn take_sound(&mut self) -> Option<Sound> {
        (!self.sounds.is_empty()).then(|| self.sounds.remove(0))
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
    /// Play from the start values and objects; `start` rules run.
    pub fn start(&mut self) {
        let Some(p) = self.program.clone() else { return };
        self.screen = Screen::Playing;
        self.won = false;
        self.values = p.values.iter().map(|v| v.1).collect();
        self.score = 0.;
        self.time = 0.;
        self.dt = 0.;
        self.objs.clear();
        self.timers = vec![0.; p.rules.len()];
        self.touching.clear();
        self.presses.clear();
        self.clicks.clear();
        self.budget = ACTION_BUDGET;
        for k in 0..p.kinds.len() {
            if p.kinds[k].at_start {
                self.spawn(&p, k, None);
            }
        }
        for (r, rule) in p.rules.iter().enumerate() {
            if rule.on == On::Start {
                self.run(&p, r, Ctx::default());
            }
        }
        self.sweep();
    }
    /// A key went down: Space starts from Ready or Over; while playing it
    /// is queued for `press` rules.
    pub fn press(&mut self, k: u8) {
        match self.screen {
            Screen::Ready | Screen::Over if k == SPACE => self.start(),
            Screen::Playing if self.presses.len() < 16 => self.presses.push(k),
            _ => {}
        }
    }
    /// The keys held now (a bit per key).
    pub fn set_held(&mut self, held: u64) {
        self.held = held;
    }
    /// A press at world point `p` (starts from Ready or Over).
    pub fn click(&mut self, p: [f64; 2]) {
        self.mouse = p;
        match self.screen {
            Screen::Ready | Screen::Over => self.start(),
            Screen::Playing if self.clicks.len() < 8 => self.clicks.push(p),
            _ => {}
        }
    }
    /// One frame; true while it plays on.
    pub fn advance(&mut self, dt: f64) -> bool {
        let Some(p) = self.program.clone() else { return false };
        if self.screen != Screen::Playing {
            self.presses.clear();
            self.clicks.clear();
            return false;
        }
        let dt = if dt.is_finite() { dt.clamp(0., MAX_DT) } else { 0. };
        self.dt = dt;
        self.time += dt;
        self.budget = ACTION_BUDGET;
        for o in self.objs.iter_mut().filter(|o| o.alive) {
            o.set(Field::X, o.x + o.vx * dt);
            o.set(Field::Y, o.y + o.vy * dt);
        }
        let presses = std::mem::take(&mut self.presses);
        let clicks = std::mem::take(&mut self.clicks);
        let mut touching = Vec::new();
        for (r, rule) in p.rules.iter().enumerate() {
            if self.screen != Screen::Playing || self.budget == 0 {
                break;
            }
            match rule.on {
                On::Start => {}
                On::Tick => self.run_each(&p, r),
                On::Every(s) => {
                    self.timers[r] += dt;
                    let mut fires = 0;
                    while self.timers[r] >= s && fires < 4 {
                        self.timers[r] -= s;
                        fires += 1;
                        self.run_each(&p, r);
                    }
                }
                On::Hold(k) if self.held & (1 << k) != 0 => self.run(&p, r, Ctx::default()),
                On::Hold(_) => {}
                On::Press(k) => {
                    for _ in presses.iter().filter(|&&q| q == k) {
                        self.run(&p, r, Ctx::default());
                    }
                }
                On::Click(kind) => {
                    for &c in &clicks {
                        self.mouse = c;
                        match kind {
                            None => self.run(&p, r, Ctx::default()),
                            Some(k) => {
                                let at = (0..self.objs.len()).rev().find(|&i| {
                                    let o = &self.objs[i];
                                    o.alive
                                        && o.kind == k
                                        && overlap(o.rect(), [c[0], c[1], c[0] + 1e-9, c[1] + 1e-9])
                                });
                                if let Some(i) = at {
                                    self.run(&p, r, Ctx { this: Some(i), other: None });
                                }
                            }
                        }
                    }
                }
                On::Touch(a, b) => {
                    let n = self.objs.len();
                    for i in 0..n {
                        for j in 0..n {
                            let (oi, oj) = (&self.objs[i], &self.objs[j]);
                            if i == j || !oi.alive || !oj.alive || oi.kind != a || oj.kind != b {
                                continue;
                            }
                            if !overlap(oi.rect(), oj.rect()) {
                                continue;
                            }
                            let key = (oi.id, oj.id, r);
                            touching.push(key);
                            if !self.touching.contains(&key) {
                                self.run(&p, r, Ctx { this: Some(i), other: Some(j) });
                            }
                        }
                    }
                }
            }
        }
        self.touching = touching;
        self.sweep();
        self.screen == Screen::Playing
    }
    /// A `tick`/`every` rule: once, or once for each copy.
    fn run_each(&mut self, p: &Program, r: usize) {
        match p.rules[r].each {
            None => self.run(p, r, Ctx::default()),
            Some(k) => {
                let n = self.objs.len();
                for i in 0..n {
                    if self.objs[i].alive && self.objs[i].kind == k {
                        self.run(p, r, Ctx { this: Some(i), other: None });
                    }
                }
            }
        }
    }
    /// Drop removed objects (and their touches).
    fn sweep(&mut self) {
        if self.objs.iter().all(|o| o.alive) {
            return;
        }
        self.objs.retain(|o| o.alive);
        let ids: Vec<u32> = self.objs.iter().map(|o| o.id).collect();
        self.touching.retain(|t| ids.contains(&t.0) && ids.contains(&t.1));
    }
    fn live(&self) -> usize {
        self.objs.iter().filter(|o| o.alive).count()
    }
    fn spawn(&mut self, p: &Program, k: usize, at: Option<[f64; 2]>) {
        if self.live() >= MAX_OBJECTS {
            return;
        }
        let d = &p.kinds[k];
        let ctx = Ctx::default();
        let mut o = Obj {
            kind: k,
            id: self.next_id,
            x: 0.,
            y: 0.,
            w: 0.,
            h: 0.,
            vx: 0.,
            vy: 0.,
            hidden: d.hidden,
            image: d.image,
            alive: true,
        };
        self.next_id = self.next_id.wrapping_add(1);
        let [x, y] = match at {
            Some(a) => a,
            None => [self.eval(&d.x, ctx, 0), self.eval(&d.y, ctx, 0)],
        };
        o.set(Field::X, x);
        o.set(Field::Y, y);
        let (w, h, vx, vy) = (self.eval(&d.w, ctx, 0), self.eval(&d.h, ctx, 0), self.eval(&d.vx, ctx, 0), self.eval(&d.vy, ctx, 0));
        o.set(Field::W, w);
        o.set(Field::H, h);
        o.set(Field::Vx, vx);
        o.set(Field::Vy, vy);
        self.objs.push(o);
    }
    fn run(&mut self, p: &Program, r: usize, ctx: Ctx) {
        let rule = &p.rules[r];
        if let Some(c) = &rule.cond
            && self.eval(c, ctx, 0) == 0.
        {
            return;
        }
        for a in &rule.actions {
            if self.budget == 0 || self.screen != Screen::Playing {
                return;
            }
            self.budget -= 1;
            self.act(p, a, ctx);
        }
    }
    /// The objects `who` means here.
    fn whom(&self, who: Who, ctx: Ctx) -> Vec<usize> {
        let all: Vec<usize> = match who {
            Who::This => ctx.this.into_iter().collect(),
            Who::Other => ctx.other.into_iter().collect(),
            Who::Kind(k) => (0..self.objs.len()).filter(|&i| self.objs[i].alive && self.objs[i].kind == k).collect(),
        };
        all.into_iter()
        .filter(|&i| self.objs.get(i).is_some_and(|o| o.alive))
        .collect()
    }
    fn act(&mut self, p: &Program, a: &Action, ctx: Ctx) {
        match a {
            Action::Set(t, op, e) => {
                let v = self.eval(e, ctx, 0);
                let apply = |old: f64| {
                    let n = match op {
                        Assign::Set => v,
                        Assign::Add => old + v,
                        Assign::Sub => old - v,
                        Assign::Mul => old * v,
                        Assign::Div if v == 0. => 0.,
                        Assign::Div => old / v,
                    };
                    if n.is_finite() { n.clamp(-1e12, 1e12) } else { 0. }
                };
                match *t {
                    Target::Score => self.score = apply(self.score),
                    Target::Value(k) => self.values[k] = apply(self.values[k]),
                    Target::Field(who, f) => {
                        for i in self.whom(who, ctx) {
                            let old = self.objs[i].get(f);
                            self.objs[i].set(f, apply(old));
                        }
                    }
                }
            }
            Action::Spawn(k, at) => {
                let at = at.as_ref().map(|(x, y)| [self.eval(x, ctx, 0), self.eval(y, ctx, 0)]);
                self.spawn(p, *k, at);
            }
            Action::Remove(who) => {
                for i in self.whom(*who, ctx) {
                    self.objs[i].alive = false;
                }
            }
            Action::Image(who, pic) => {
                for i in self.whom(*who, ctx) {
                    self.objs[i].image = Some(*pic);
                }
            }
            Action::Sound(s) => {
                if self.sounds.len() < 4 {
                    self.sounds.push(*s);
                }
            }
            Action::End | Action::Win => {
                self.won = matches!(a, Action::Win);
                self.screen = Screen::Over;
                self.best = self.best.max(self.score());
                self.held = 0;
                if self.won && self.sounds.len() < 4 {
                    self.sounds.push(Sound::Win);
                }
            }
        }
    }
    /// An expression's value here (0 for anything not a number).
    pub fn eval_expr(&mut self, e: &Expr) -> f64 {
        self.eval(e, Ctx::default(), 0)
    }
    fn eval(&mut self, e: &Expr, ctx: Ctx, depth: usize) -> f64 {
        if depth > MAX_DEPTH * 2 {
            return 0.;
        }
        let d = depth + 1;
        let v = match e {
            Expr::Num(n) => *n,
            Expr::Value(k) => self.values.get(*k).copied().unwrap_or(0.),
            Expr::Builtin(b) => {
                let world = self.program.as_ref().map_or([0., 0.], |p| p.world);
                match b {
                    Builtin::Score => self.score,
                    Builtin::Best => f64::from(self.best),
                    Builtin::Time => self.time,
                    Builtin::Dt => self.dt,
                    Builtin::Width => world[0],
                    Builtin::Height => world[1],
                    Builtin::MouseX => self.mouse[0],
                    Builtin::MouseY => self.mouse[1],
                }
            }
            Expr::Field(who, f) => self.whom(*who, ctx).first().map_or(0., |&i| self.objs[i].get(*f)),
            Expr::Count(k) => self.objs.iter().filter(|o| o.alive && o.kind == *k).count() as f64,
            Expr::Neg(a) => -self.eval(a, ctx, d),
            Expr::Not(a) => f64::from(u8::from(self.eval(a, ctx, d) == 0.)),
            Expr::Bin(op, a, b) => {
                let x = self.eval(a, ctx, d);
                // `and`/`or` look at the right side only when needed.
                match op {
                    Op::And if x == 0. => return 0.,
                    Op::Or if x != 0. => return 1.,
                    _ => {}
                }
                let y = self.eval(b, ctx, d);
                let t = |c: bool| f64::from(u8::from(c));
                match op {
                    Op::Add => x + y,
                    Op::Sub => x - y,
                    Op::Mul => x * y,
                    Op::Div if y == 0. => 0.,
                    Op::Div => x / y,
                    Op::Rem if y == 0. => 0.,
                    Op::Rem => x.rem_euclid(y),
                    Op::Eq => t((x - y).abs() < 1e-9),
                    Op::Ne => t((x - y).abs() >= 1e-9),
                    Op::Lt => t(x < y),
                    Op::Le => t(x <= y),
                    Op::Gt => t(x > y),
                    Op::Ge => t(x >= y),
                    Op::And | Op::Or => t(y != 0.),
                }
            }
            Expr::Call(f, args) => {
                let mut a = [0.; 3];
                for (k, e) in args.iter().enumerate().take(3) {
                    a[k] = self.eval(e, ctx, d);
                }
                match f {
                    Func::Random => {
                        let (lo, hi) = (a[0].min(a[1]), a[0].max(a[1]));
                        lo + (hi - lo) * self.random()
                    }
                    Func::RandInt => {
                        let (lo, hi) = (a[0].min(a[1]).ceil(), a[0].max(a[1]).floor());
                        if hi < lo { lo } else { (lo + ((hi - lo + 1.) * self.random()).floor()).min(hi) }
                    }
                    Func::Min => a[0].min(a[1]),
                    Func::Max => a[0].max(a[1]),
                    Func::Abs => a[0].abs(),
                    Func::Floor => a[0].floor(),
                    Func::Ceil => a[0].ceil(),
                    Func::Round => a[0].round(),
                    Func::Sqrt => a[0].max(0.).sqrt(),
                    Func::Sin => a[0].sin(),
                    Func::Cos => a[0].cos(),
                    Func::Clamp => a[0].max(a[1]).min(a[2].max(a[1])),
                    Func::Sign => {
                        if a[0] > 0. {
                            1.
                        } else if a[0] < 0. {
                            -1.
                        } else {
                            0.
                        }
                    }
                }
            }
        };
        if v.is_finite() { v } else { 0. }
    }
    fn text(&mut self, parts: &[Part]) -> String {
        let mut s = String::new();
        for part in parts {
            match part {
                Part::Text(t) => s.push_str(t),
                Part::Expr(e) => {
                    let v = self.eval(e, Ctx::default(), 0);
                    if (v - v.round()).abs() < 1e-9 {
                        s.push_str(&format!("{}", v.round() as i64));
                    } else {
                        s.push_str(&format!("{v:.1}"));
                    }
                }
            }
        }
        s
    }
}

// ---------------------------------------------------------------- view --

/// The world's rectangle in viewport `vp` (DIP) and its scale (DIP per
/// game unit): the world keeps its shape, under the score line.
pub fn world_rect(p: &Program, vp: [f64; 4]) -> ([f64; 4], f64) {
    let area = [vp[0] + MARGIN, vp[1] + TOP, vp[2] - MARGIN, vp[3] - MARGIN];
    let (aw, ah) = ((area[2] - area[0]).max(1.), (area[3] - area[1]).max(1.));
    let k = (aw / p.world[0]).min(ah / p.world[1]);
    let (w, h) = (p.world[0] * k, p.world[1] * k);
    let x = area[0] + (aw - w) / 2.;
    let y = area[1] + (ah - h) / 2.;
    ([x, y, x + w, y + h], k)
}
pub fn close_rect(vp: [f64; 4]) -> [f64; 4] {
    crate::snake::close_rect(vp)
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hit {
    Close,
    /// A press in the world, at this world point.
    World([f64; 2]),
}
pub fn hit(game: &Game, vp: [f64; 4], x: f64, y: f64) -> Option<Hit> {
    let p = game.program.as_ref().filter(|_| game.open())?;
    let inside = |r: [f64; 4]| x >= r[0] && x < r[2] && y >= r[1] && y < r[3];
    if inside(close_rect(vp)) {
        return Some(Hit::Close);
    }
    let (r, k) = world_rect(p, vp);
    inside(r).then(|| Hit::World([(x - r[0]) / k, (y - r[1]) / k]))
}
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub rect: [f32; 4],
    pub color: [f32; 4],
    pub image: Option<usize>,
    pub round: bool,
    /// A text object's words (drawn in its box, `size` pixels high).
    pub text: Option<String>,
    pub size: f32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub screen: Screen,
    pub scale: f32,
    pub field: [f32; 4],
    pub world: [f32; 4],
    pub background: [f32; 4],
    pub items: Vec<Item>,
    pub score: String,
    pub best: u32,
    pub won: bool,
    pub title: String,
    pub hint: String,
    pub title_rect: [f32; 4],
    pub detail_rect: [f32; 4],
    pub close: [f32; 4],
    pub close_hover: bool,
    pub dot: bool,
    /// Decoded pictures, by the program's image index (set by the app).
    pub images: Option<Arc<Vec<Option<crate::extensions::Sprite>>>>,
}
pub fn view(game: &mut Game, vp: [f64; 4], scale: f32, dot: bool, close_hover: bool) -> Option<View> {
    let p = game.program.clone().filter(|_| game.open())?;
    let s = f64::from(scale);
    let px = |r: [f64; 4]| r.map(|v| (v * s) as f32);
    let (wr, k) = world_rect(&p, vp);
    let mut items = Vec::new();
    if game.screen != Screen::Ready {
        for i in 0..game.objs.len() {
            let o = game.objs[i].clone();
            if !o.alive || o.hidden {
                continue;
            }
            let d = &p.kinds[o.kind];
            let r = o.rect();
            let rect = [wr[0] + r[0] * k, wr[1] + r[1] * k, wr[0] + r[2] * k, wr[1] + r[3] * k];
            let text = d.text.as_ref().map(|t| game.text(t));
            items.push(Item {
                rect: px(rect),
                color: d.color,
                image: if text.is_some() { None } else { o.image },
                round: d.round,
                text,
                size: ((r[3] - r[1]) * k * s * 0.8) as f32,
            });
        }
    }
    let cy = wr[1] + (wr[3] - wr[1]) * 0.30;
    Some(View {
        screen: game.screen,
        scale,
        field: px(vp),
        world: px(wr),
        background: p.background,
        items,
        score: format!("{:03}", game.score()),
        best: game.best,
        won: game.won,
        title: p.title.clone(),
        hint: p.hint.clone(),
        title_rect: px([vp[0], cy, vp[2], cy + 24.]),
        detail_rect: px([vp[0], cy + 24., vp[2], cy + 44.]),
        close: px(close_rect(vp)),
        close_hover,
        dot,
        images: None,
    })
}
/// The sounds as WAV bytes (synthesized, original).
pub fn wav(sound: Sound) -> Vec<u8> {
    use crate::runner::tones;
    match sound {
        Sound::Point => tones(&[(880., 1320., 0.06)]),
        Sound::Hit => tones(&[(220., 110., 0.12)]),
        Sound::Jump => tones(&[(420., 760., 0.08)]),
        Sound::Win => tones(&[(660., 660., 0.08), (880., 880., 0.08), (1320., 1320., 0.14)]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn program(v: Value) -> Program {
        parse(&v, "TEST").unwrap()
    }
    fn playing(v: Value) -> Game {
        let mut g = Game::default();
        g.load(Arc::new(program(v)), 0, 7);
        g.start();
        g
    }
    fn calc(src: &str) -> f64 {
        let values = vec![("lives".to_owned(), 3.), ("speed".to_owned(), 80.)];
        let kinds = vec!["ball".to_owned()];
        let e = parse_expr(src, &Names { values: &values, kinds: &kinds }).unwrap();
        let mut g = playing(json!({
            "world": [200, 100], "values": {"lives": 3, "speed": 80},
            "objects": [{"name": "ball", "x": 20, "y": 30, "w": 10, "h": 4}], "rules": []
        }));
        g.eval_expr(&e)
    }

    /// AWL_155 M1: the parser takes every block and refuses bad ones.
    #[test]
    fn m1_parse() {
        let good = json!({
            "world": [240, 320], "background": "#101828", "hint": "Arrows to move",
            "images": {"coin": "coin.png"}, "values": {"lives": 3},
            "objects": [
                {"name": "pad", "x": 120, "y": 300, "w": 40, "h": 10, "round": true},
                {"name": "coin", "x": "random(10, width - 10)", "y": 0, "vy": "60 + score * 2", "image": "coin", "at_start": false},
                {"name": "floor", "x": 120, "y": 330, "w": 240, "h": 20, "hidden": true},
                {"name": "label", "x": 40, "y": 12, "w": 60, "h": 12, "text": "Lives {lives}"}
            ],
            "rules": [
                {"on": "start", "do": ["lives = 3"]},
                {"on": "tick", "object": "coin", "if": "self.y > height", "do": "remove self"},
                {"on": "every", "seconds": 0.8, "do": ["spawn coin", "spawn coin at pad.x, 0"]},
                {"on": "press", "key": "space", "do": ["sound jump"]},
                {"on": "hold", "key": "left", "do": ["pad.x -= 150 * dt"]},
                {"on": "click", "object": "coin", "do": ["remove self", "score += 1"]},
                {"on": "click", "do": ["pad.x = mouse_x"]},
                {"on": "touch", "object": "pad", "other": "coin", "do": ["score += 1", "remove other", "sound point", "image pad coin"]},
                {"on": "touch", "object": "floor", "other": "coin", "do": ["lives -= 1", "remove other"]},
                {"on": "tick", "if": "lives <= 0", "do": ["end"]},
                {"on": "tick", "if": "score >= 50 and not (lives < 1)", "do": ["win"]}
            ]
        });
        let p = program(good.clone());
        assert_eq!((p.kinds.len(), p.rules.len(), p.images.len()), (4, 11, 1));
        assert_eq!(p.keys, (1 << SPACE) | (1 << key_index("left").unwrap()));
        let bad = |path: &str, v: Value| {
            let mut g = good.clone();
            let mut at = &mut g;
            let parts: Vec<&str> = path.split('/').collect();
            for part in &parts[..parts.len() - 1] {
                at = match part.parse::<usize>() {
                    Ok(i) => &mut at[i],
                    Err(_) => &mut at[*part],
                };
            }
            let last = parts[parts.len() - 1];
            match last.parse::<usize>() {
                Ok(i) => at[i] = v,
                Err(_) => at[last] = v,
            }
            assert!(parse(&g, "T").is_err(), "{path} = {:?} should be refused", g);
        };
        bad("rules/0/on", json!("sometimes"));
        bad("rules/3/key", json!("f13"));
        bad("rules/0/do/0", json!("explode"));
        bad("rules/0/do/0", json!("lives == 3"));
        bad("rules/4/do/0", json!("pad.z -= 1"));
        bad("rules/2/do/0", json!("spawn rock"));
        bad("rules/7/do/3", json!("image pad gem"));
        bad("rules/0/do/0", json!("hearts = 3"));
        bad("rules/1/if", json!("self.y > (height"));
        bad("rules/1/if", json!("self.y >> 2"));
        bad("rules/1/if", json!("sqrt(1, 2)"));
        bad("rules/2/seconds", json!(0.0));
        bad("rules/8/other", json!("rock"));
        bad("images/coin", json!("coin.gif"));
        bad("images/coin", json!("../coin.png"));
        bad("world", json!([10, 320]));
        bad("world", json!([240]));
        bad("background", json!("blue"));
        bad("objects/0/name", json!("score"));
        bad("objects/1/name", json!("pad"));
        bad("objects/1/image", json!("gem"));
        bad("objects/3/text", json!("Lives {lives"));
        let mut many = good.clone();
        many["rules"] = Value::Array(vec![json!({"on": "start", "do": []}); MAX_RULES + 1]);
        assert!(parse(&many, "T").is_err());
        let mut many = good.clone();
        many["rules"] = json!([]);
        many["objects"] = Value::Array((0..MAX_KINDS).map(|k| json!({"name": format!("o{k}")})).collect());
        assert!(parse(&many, "T").is_ok(), "{MAX_KINDS} objects are fine");
        many["objects"] = Value::Array((0..=MAX_KINDS).map(|k| json!({"name": format!("o{k}")})).collect());
        assert!(parse(&many, "T").is_err());
        let deep = format!("{}1{}", "(".repeat(40), ")".repeat(40));
        assert!(parse_expr(&deep, &Names { values: &[], kinds: &[] }).is_err(), "too deep");
    }

    /// AWL_155 M2: basic math.
    #[test]
    fn m2_math() {
        assert_eq!(calc("1 + 2 * 3"), 7.);
        assert_eq!(calc("(1 + 2) * 3"), 9.);
        assert_eq!(calc("-2 * -3 + 10 / 4"), 8.5);
        assert_eq!(calc("7 % 3"), 1.);
        assert_eq!(calc("-1 % 3"), 2.);
        assert_eq!(calc("5 / 0"), 0.);
        assert_eq!(calc("5 % 0"), 0.);
        assert_eq!(calc("sqrt(0 - 4)"), 0.);
        assert_eq!(calc("lives * speed"), 240.);
        assert_eq!(calc("ball.x + ball.w"), 30.);
        assert_eq!(calc("count(ball)"), 1.);
        assert_eq!(calc("width + height"), 300.);
        assert_eq!(calc("min(2, 5) + max(2, 5) + abs(-3)"), 10.);
        assert_eq!(calc("floor(2.7) + ceil(2.1) + round(2.5)"), 8.);
        assert_eq!(calc("sqrt(16) + sign(-9) + sign(0)"), 3.);
        assert_eq!(calc("clamp(15, 0, 10) + clamp(-5, 0, 10)"), 10.);
        assert!((calc("sin(0) + cos(0)") - 1.).abs() < 1e-12);
        assert_eq!(calc("1 < 2 and 2 <= 2 and 3 > 2 and 3 >= 4"), 0.);
        assert_eq!(calc("1 == 1 && 1 != 2 || 0"), 1.);
        assert_eq!(calc("(not 0) + (not 5)"), 1.);
        assert_eq!(calc("not 0 + 1"), 0., "not takes the whole comparison");
        assert_eq!(calc("!(lives == 3)"), 0.);
        assert_eq!(calc("true + false"), 1.);
        // Random stays in range and repeats for one seed.
        let names = Names { values: &[], kinds: &[] };
        let r = parse_expr("random(10, 20)", &names).unwrap();
        let ri = parse_expr("randint(1, 6)", &names).unwrap();
        let world = json!({"world": [100, 100], "objects": [{"name": "a"}], "rules": []});
        let run = |seed: u64| {
            let mut g = Game::default();
            g.load(Arc::new(program(world.clone())), 0, seed);
            g.start();
            (0..500).map(|_| (g.eval_expr(&r), g.eval_expr(&ri))).collect::<Vec<_>>()
        };
        let a = run(42);
        assert_eq!(a, run(42), "one seed, one sequence");
        assert_ne!(a, run(43));
        assert!(a.iter().all(|(x, d)| (10. ..20.).contains(x) && (1. ..=6.).contains(d) && d.fract() == 0.));
        for face in 1..=6 {
            assert!(a.iter().any(|(_, d)| *d == f64::from(face)), "every face comes up");
        }
    }

    /// AWL_155 M3: rules fire as described.
    #[test]
    fn m3_rules() {
        let mut g = playing(json!({
            "world": [200, 200], "values": {"started": 0, "ticks": 0, "every": 0, "jumps": 0, "held": 0, "clicks": 0, "hits": 0, "zoned": 0},
            "objects": [
                {"name": "pad", "x": 100, "y": 180, "w": 40, "h": 10},
                {"name": "ball", "x": 100, "y": 100, "w": 10, "h": 10, "at_start": false},
                {"name": "zone", "x": 100, "y": 20, "w": 200, "h": 20, "hidden": true},
                {"name": "pic", "image": "a"}
            ],
            "images": {"a": "a.png", "b": "b.png"},
            "rules": [
                {"on": "start", "do": ["started += 1", "spawn ball at 100, 150"]},
                {"on": "tick", "do": ["ticks += 1"]},
                {"on": "every", "seconds": 0.1, "do": ["every += 1"]},
                {"on": "press", "key": "up", "do": ["jumps += 1"]},
                {"on": "hold", "key": "left", "if": "pad.x > 50", "do": ["pad.x -= 10", "held += 1"]},
                {"on": "click", "object": "ball", "do": ["clicks += 1", "self.vy = -1000"]},
                {"on": "touch", "object": "pad", "other": "ball", "do": ["hits += 1", "other.w = 12"]},
                {"on": "touch", "object": "zone", "other": "ball", "do": ["zoned += 1", "remove other", "image pic b"]}
            ]
        }));
        let v = |g: &Game, n: &str| {
            let p = g.program.clone().unwrap();
            g.values[p.values.iter().position(|x| x.0 == n).unwrap()]
        };
        assert_eq!((v(&g, "started"), g.objs.len()), (1., 4), "start ran once and spawned");
        for _ in 0..10 {
            g.advance(0.025);
        }
        assert_eq!(v(&g, "ticks"), 10.);
        assert_eq!(v(&g, "every"), 2., "0.25 s at 0.1 s");
        g.press(2);
        g.press(2);
        g.advance(0.01);
        assert_eq!(v(&g, "jumps"), 2., "each press once");
        g.set_held(1 << 0);
        for _ in 0..8 {
            g.advance(0.01);
        }
        assert_eq!((v(&g, "held"), g.objs[0].x), (5., 50.), "hold runs each frame while `if` holds");
        g.set_held(0);
        // The ball falls onto the pad: touch fires once while they overlap.
        let ball = g.objs.iter().position(|o| o.kind == 1).unwrap();
        g.objs[ball].x = 50.;
        g.objs[ball].vy = 400.;
        for _ in 0..12 {
            g.advance(0.01);
        }
        assert_eq!(v(&g, "hits"), 1., "touch fires once per overlap start");
        assert_eq!(g.objs[ball].w, 12., "other is the ball");
        // A click on the ball sends it up into the hidden zone.
        g.objs[ball].vy = 0.;
        let at = [g.objs[ball].x, g.objs[ball].y];
        g.click([0., 0.]);
        g.advance(0.01);
        assert_eq!(v(&g, "clicks"), 0., "a click off the ball");
        g.click(at);
        g.advance(0.01);
        assert_eq!(v(&g, "clicks"), 1.);
        for _ in 0..20 {
            g.advance(0.02);
        }
        assert_eq!(v(&g, "zoned"), 1., "the hidden trigger box fired");
        assert!(g.objs.iter().all(|o| o.kind != 1), "the ball was removed");
        assert_eq!(g.objs.iter().find(|o| o.kind == 3).unwrap().image, Some(1), "image changed");
        // Each copy, as self.
        let mut g = playing(json!({
            "world": [100, 100],
            "objects": [{"name": "dot", "at_start": false}],
            "rules": [
                {"on": "start", "do": ["spawn dot at 10, 10", "spawn dot at 20, 10", "spawn dot at 90, 10"]},
                {"on": "tick", "object": "dot", "if": "self.x > 50", "do": ["remove self"]},
                {"on": "tick", "object": "dot", "do": ["self.y += 1"]}
            ]
        }));
        g.advance(0.01);
        let xs: Vec<f64> = g.objs.iter().map(|o| o.x).collect();
        assert_eq!(xs, vec![10., 20.]);
        assert!(g.objs.iter().all(|o| o.y == 11.));
        // Setting `name.field` moves every copy; reading takes the first.
        let mut g = playing(json!({
            "world": [100, 100], "values": {"first": 0},
            "objects": [{"name": "dot", "at_start": false}],
            "rules": [
                {"on": "start", "do": ["spawn dot at 1, 1", "spawn dot at 2, 2", "dot.y = 50", "first = dot.x"]}
            ]
        }));
        g.advance(0.01);
        assert!(g.objs.iter().all(|o| o.y == 50.));
        assert_eq!(g.values[0], 1.);
    }

    /// AWL_155 M4: score, best, game over and playing again.
    #[test]
    fn m4_score_and_best() {
        let world = json!({
            "world": [100, 100], "values": {"lives": 2},
            "objects": [{"name": "a"}],
            "rules": [
                {"on": "press", "key": "space", "do": ["score += 5", "lives -= 1"]},
                {"on": "tick", "if": "lives <= 0", "do": ["end"]},
                {"on": "press", "key": "w", "do": ["score = 99", "win"]}
            ]
        });
        let mut g = Game::default();
        g.load(Arc::new(program(world)), 7, 1);
        assert_eq!(g.screen, Screen::Ready);
        assert!(!g.advance(0.016), "Ready does not advance");
        g.press(SPACE);
        assert!(g.running());
        g.press(SPACE);
        g.advance(0.01);
        g.press(SPACE);
        g.advance(0.01);
        assert_eq!((g.screen, g.score(), g.best), (Screen::Over, 10, 10));
        assert!(!g.won);
        g.press(SPACE);
        assert!(g.running(), "Space plays again");
        assert_eq!((g.score(), g.values[0]), (0, 2.), "from the start values");
        g.press(key_index("w").unwrap());
        g.advance(0.01);
        assert_eq!((g.screen, g.won, g.best), (Screen::Over, true, 99));
        assert_eq!(g.take_sound(), Some(Sound::Win));
        // A lower score keeps the best.
        g.start();
        g.press(SPACE);
        g.press(SPACE);
        g.advance(0.01);
        assert_eq!(g.best, 99);
    }

    /// AWL_155 M5: runaway rules are bounded.
    #[test]
    fn m5_bounds() {
        let mut g = playing(json!({
            "world": [100, 100], "values": {"n": 0},
            "objects": [{"name": "a", "vx": "1 / 0", "vy": "sqrt(-1)"}],
            "rules": [
                {"on": "tick", "do": ["spawn a", "spawn a", "spawn a"]},
                {"on": "tick", "object": "a", "do": ["n += 1", "n += 1", "n += 1", "n += 1", "n += 1", "n += 1", "n += 1", "n += 1", "n += 1", "n += 1", "n += 1", "n += 1", "n += 1", "n += 1", "n += 1", "n += 1", "n += 1", "n += 1", "n += 1", "n += 1", "n += 1", "n += 1", "n += 1", "n += 1", "n += 1", "n += 1", "n += 1", "n += 1", "n += 1", "n += 1", "n += 1", "n += 1"]},
                {"on": "tick", "do": ["a.x = (a.x + 1) * 1000000000"]}
            ]
        }));
        for _ in 0..100 {
            let before = g.values[0];
            g.advance(0.016);
            assert!(g.values[0] - before <= ACTION_BUDGET as f64, "the action budget holds");
            assert!(g.objs.len() <= MAX_OBJECTS);
            assert!(g.objs.iter().all(|o| o.x.is_finite() && o.y.is_finite() && o.vx.is_finite()));
        }
        assert_eq!(g.objs.len(), MAX_OBJECTS);
        assert!(g.advance(1e9), "a huge dt is cut to MAX_DT");
        assert!(g.time < 100. * 0.016 + MAX_DT + 1e-9);
    }

    /// AWL_155 M6: nothing advances outside play.
    #[test]
    fn m6_idle() {
        let mut g = Game::default();
        assert!(!g.open() && !g.running() && !g.advance(0.016) && g.keys() == 0);
        let p = Arc::new(program(json!({"world": [100, 100], "objects": [{"name": "a", "vx": 10}], "rules": []})));
        g.load(p, 0, 1);
        assert!(g.open() && !g.running() && !g.advance(0.016));
        g.start();
        assert!(g.advance(0.01));
        g.objs[0].vx = 0.;
        g.screen = Screen::Over;
        let t = g.time;
        assert!(!g.running() && !g.advance(0.016));
        assert_eq!(g.time, t);
        g.close();
        assert_eq!(g.keys(), 0);
    }

    /// AWL_155 M7: only the game's keys, and only plain presses.
    #[test]
    fn m7_keys() {
        let mask = (1 << SPACE) | (1 << key_index("left").unwrap()) | (1 << key_index("w").unwrap());
        assert_eq!(key_route(0x20, mask, false, false), Some(SPACE));
        assert_eq!(key_route(0x25, mask, false, false), Some(0));
        assert_eq!(key_route(0x57, mask, false, false), key_index("w"));
        assert_eq!(key_route(0x27, mask, false, false), None, "right isn't used");
        assert_eq!(key_route(0x41, mask, false, false), None);
        assert_eq!(key_route(0x20, mask, true, false), None, "injected");
        assert_eq!(key_route(0x20, mask, false, true), None, "with a modifier");
        assert_eq!(key_route(0x20, 0, false, false), None, "no game open");
        for k in 0..KEYS.len() as u8 {
            assert_eq!(key_route(key_vk(k), u64::MAX, false, false), Some(k), "{}", KEYS[k as usize]);
        }
    }

    /// AWL_155: the world keeps its shape, and presses map back to it.
    #[test]
    fn view_and_hit() {
        let p = program(json!({"world": [200, 100], "objects": [{"name": "a", "x": 50, "y": 50, "w": 20, "h": 20}], "rules": []}));
        let vp = [0., 0., 424., 600.];
        let (r, k) = world_rect(&p, vp);
        assert!(((r[2] - r[0]) / (r[3] - r[1]) - 2.).abs() < 1e-9);
        assert!(r[0] >= vp[0] + MARGIN - 1e-9 && r[2] <= vp[2] - MARGIN + 1e-9 && r[1] >= vp[1] + TOP - 1e-9);
        let mut g = Game::default();
        g.load(Arc::new(p), 0, 1);
        assert!(view(&mut g, vp, 1., false, false).unwrap().items.is_empty(), "Ready shows no objects");
        g.start();
        let v = view(&mut g, vp, 2., false, false).unwrap();
        assert_eq!(v.items.len(), 1);
        let want = [(r[0] + 40. * k) * 2., (r[1] + 40. * k) * 2.];
        assert!((f64::from(v.items[0].rect[0]) - want[0]).abs() < 1e-3);
        assert!((f64::from(v.items[0].rect[1]) - want[1]).abs() < 1e-3);
        match hit(&g, vp, r[0] + 50. * k, r[1] + 25. * k) {
            Some(Hit::World(w)) => assert!((w[0] - 50.).abs() < 1e-9 && (w[1] - 25.).abs() < 1e-9),
            other => panic!("{other:?}"),
        }
        let c = close_rect(vp);
        assert_eq!(hit(&g, vp, c[0] + 1., c[1] + 1.), Some(Hit::Close));
        g.close();
        assert_eq!(hit(&g, vp, r[0] + 1., r[1] + 1.), None);
    }

    /// AWL_155 M8: the repo's Coin Catch, driven by fake keys and a fixed
    /// seed: a basket that follows the lowest coin scores and the game
    /// ends; one left alone loses its lives to the hidden floor.
    #[test]
    fn m8_coin_catch() {
        let src = include_str!("../../../extensions/coin-catch/extension.json");
        let m = crate::extensions::parse_manifest(src).unwrap();
        let p = m.game.unwrap().custom.unwrap();
        assert_eq!(p.title, "COIN CATCH");
        let left = 1u64 << key_index("left").unwrap();
        let right = 1u64 << key_index("right").unwrap();
        assert_eq!(p.keys & (left | right), left | right);
        let kind = |n: &str| p.kinds.iter().position(|k| k.name == n).unwrap();
        let (basket, coin) = (kind("basket"), kind("coin"));
        let play = |follow: bool| {
            let mut g = Game::default();
            g.load(p.clone(), 0, 2026);
            g.press(SPACE);
            let mut frames = 0;
            while g.running() && frames < 60 * 600 {
                let b = g.objs.iter().find(|o| o.kind == basket).map_or(0., |o| o.x);
                let target = g.objs.iter().filter(|o| o.kind == coin).max_by(|a, c| a.y.total_cmp(&c.y)).map(|o| o.x);
                let held = match target {
                    Some(t) if follow && t < b - 4. => left,
                    Some(t) if follow && t > b + 4. => right,
                    _ => 0,
                };
                g.set_held(held);
                g.advance(1. / 60.);
                frames += 1;
                assert!(g.objs.len() <= MAX_OBJECTS);
            }
            (g.screen, g.score(), g.best, frames)
        };
        let (screen, score, best, _) = play(true);
        assert_eq!(screen, Screen::Over, "the game ends");
        assert!(score >= 10 && best == score, "a following basket scores ({score})");
        let (screen, score, _, frames) = play(false);
        assert_eq!(screen, Screen::Over, "lives run out");
        assert!(score < 5 && frames < 60 * 60, "left alone it loses ({score}, {frames} frames)");
        assert_eq!(play(true), play(true), "one seed, one game");
    }
}
