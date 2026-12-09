//! The search section's Calculator (AWL_070.md): a sum typed or clicked,
//! evaluated with the usual rules. Pure; the view lays out the keypad.

/// A keypad key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Digit(u8),
    Point,
    Add,
    Sub,
    Mul,
    Div,
    Open,
    Close,
    Square,
    Root,
    Clear,
    Back,
    Equals,
}
impl Key {
    pub fn label(self) -> &'static str {
        match self {
            Key::Digit(d) => ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"][d as usize % 10],
            Key::Point => ".",
            Key::Add => "+",
            Key::Sub => "−",
            Key::Mul => "×",
            Key::Div => "÷",
            Key::Open => "(",
            Key::Close => ")",
            Key::Square => "x²",
            Key::Root => "√",
            Key::Clear => "C",
            Key::Back => "⌫",
            Key::Equals => "=",
        }
    }
    /// Operators and functions are drawn as accented keys; digits plain.
    pub fn is_digit(self) -> bool {
        matches!(self, Key::Digit(_) | Key::Point)
    }
    /// The text a key adds to the sum, if it adds any.
    fn text(self) -> Option<&'static str> {
        Some(match self {
            Key::Digit(_) | Key::Point => self.label(),
            Key::Add => "+",
            Key::Sub => "−",
            Key::Mul => "×",
            Key::Div => "÷",
            Key::Open => "(",
            Key::Close => ")",
            Key::Square => "²",
            Key::Root => "√",
            _ => return None,
        })
    }
}

/// The keypad: (key, column, row, columns wide) on a 5 × 5 grid.
pub const KEYS: [(Key, u8, u8, u8); 22] = [
    (Key::Clear, 0, 0, 1),
    (Key::Open, 1, 0, 1),
    (Key::Close, 2, 0, 1),
    (Key::Back, 3, 0, 1),
    (Key::Div, 4, 0, 1),
    (Key::Digit(7), 0, 1, 1),
    (Key::Digit(8), 1, 1, 1),
    (Key::Digit(9), 2, 1, 1),
    (Key::Root, 3, 1, 1),
    (Key::Mul, 4, 1, 1),
    (Key::Digit(4), 0, 2, 1),
    (Key::Digit(5), 1, 2, 1),
    (Key::Digit(6), 2, 2, 1),
    (Key::Square, 3, 2, 1),
    (Key::Sub, 4, 2, 1),
    (Key::Digit(1), 0, 3, 1),
    (Key::Digit(2), 1, 3, 1),
    (Key::Digit(3), 2, 3, 1),
    (Key::Point, 3, 3, 1),
    (Key::Add, 4, 3, 1),
    (Key::Digit(0), 0, 4, 3),
    (Key::Equals, 3, 4, 2),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    DivideByZero,
    Invalid,
    TooLarge,
}
impl Error {
    pub fn message(self) -> &'static str {
        match self {
            Error::DivideByZero => "Can't divide by zero",
            Error::Invalid => "Invalid input",
            Error::TooLarge => "Too large",
        }
    }
}

/// What a key or Backspace asked of the search section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Stay,
    /// Backspace on an empty sum: back to the command list.
    Leave,
}

/// The sum being edited and the one before the last "=".
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Calc {
    pub expr: String,
    /// "12 × 3 =" after an "=".
    pub previous: Option<String>,
    /// The sum is an answer just given: a digit starts a new sum.
    fresh: bool,
    /// The last "=" failed with this error (until the sum changes).
    pub failed: Option<Error>,
}
impl Calc {
    pub fn press(&mut self, key: Key) -> Outcome {
        match key {
            Key::Clear => {
                self.expr.clear();
                self.previous = None;
                self.fresh = false;
                self.failed = None;
            }
            Key::Back => return self.backspace(),
            Key::Equals => self.equals(),
            k => {
                let text = k.text().unwrap_or_default();
                if self.fresh && matches!(k, Key::Digit(_) | Key::Point | Key::Root | Key::Open) {
                    self.expr.clear();
                }
                self.fresh = false;
                self.failed = None;
                if self.expr.chars().count() < 120 {
                    self.expr.push_str(text);
                }
            }
        }
        Outcome::Stay
    }
    pub fn backspace(&mut self) -> Outcome {
        if self.expr.is_empty() {
            return Outcome::Leave;
        }
        self.expr.pop();
        self.fresh = false;
        self.failed = None;
        Outcome::Stay
    }
    /// Typed text: each character that means a key presses it; "=" gives
    /// the answer; anything else is ignored.
    pub fn type_text(&mut self, s: &str) {
        for c in s.chars() {
            let key = match c {
                '0'..='9' => Key::Digit(c as u8 - b'0'),
                '.' | ',' => Key::Point,
                '+' => Key::Add,
                '-' | '−' => Key::Sub,
                '*' | 'x' | 'X' | '×' => Key::Mul,
                '/' | '÷' => Key::Div,
                '(' => Key::Open,
                ')' => Key::Close,
                '²' => Key::Square,
                'r' | 'R' | '√' => Key::Root,
                '=' => Key::Equals,
                '^' => {
                    self.fresh = false;
                    self.failed = None;
                    self.expr.push('^');
                    continue;
                }
                _ => continue,
            };
            self.press(key);
        }
    }
    /// AWL_148: typed text at the caret. Characters map as in `type_text`
    /// ("x" is ×, "r" is √); "=" gives the answer.
    pub fn type_at(&mut self, caret: &mut crate::text_edit::Caret, s: &str) {
        for c in s.chars() {
            let key = match c {
                '0'..='9' => Key::Digit(c as u8 - b'0'),
                '.' | ',' => Key::Point,
                '+' => Key::Add,
                '-' | '−' => Key::Sub,
                '*' | 'x' | 'X' | '×' => Key::Mul,
                '/' | '÷' => Key::Div,
                '(' => Key::Open,
                ')' => Key::Close,
                '²' => Key::Square,
                'r' | 'R' | '√' => Key::Root,
                '=' => {
                    self.equals();
                    continue;
                }
                '^' => Key::Clear,
                _ => continue,
            };
            let text = if c == '^' { "^" } else { key.text().unwrap_or_default() };
            if self.fresh && matches!(key, Key::Digit(_) | Key::Point | Key::Root | Key::Open) {
                self.expr.clear();
            }
            self.edited();
            caret.insert(&mut self.expr, text, 120, |_| true);
        }
    }
    /// The sum was edited (AWL_148): no answer or error is held over.
    pub fn edited(&mut self) {
        self.fresh = false;
        self.failed = None;
    }
    /// The live answer while typing (None for an empty sum).
    pub fn answer(&self) -> Option<Result<f64, Error>> {
        (!self.expr.trim().is_empty()).then(|| evaluate(&self.expr))
    }
    pub fn equals(&mut self) {
        match self.answer() {
            None => {}
            Some(Ok(v)) => {
                self.previous = Some(format!("{} =", self.expr));
                self.expr = format(v);
                self.fresh = true;
                self.failed = None;
            }
            Some(Err(e)) => self.failed = Some(e),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Token {
    Num(f64),
    Plus,
    Minus,
    Times,
    Divide,
    Power,
    Square,
    Root,
    Open,
    Close,
}

fn tokens(s: &str) -> Result<Vec<Token>, Error> {
    let chars: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let t = match c {
            ' ' => {
                i += 1;
                continue;
            }
            '0'..='9' | '.' => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                    i += 1;
                }
                // An exponent from a formatted answer: 1.5e20, 2e−7.
                if i < chars.len() && chars[i] == 'e' {
                    let mut j = i + 1;
                    if j < chars.len() && matches!(chars[j], '-' | '−' | '+') {
                        j += 1;
                    }
                    if j < chars.len() && chars[j].is_ascii_digit() {
                        while j < chars.len() && chars[j].is_ascii_digit() {
                            j += 1;
                        }
                        i = j;
                    }
                }
                let text: String = chars[start..i]
                    .iter()
                    .map(|c| if *c == '−' { '-' } else { *c })
                    .collect();
                let v: f64 = text.parse().map_err(|_| Error::Invalid)?;
                out.push(Token::Num(v));
                continue;
            }
            '+' => Token::Plus,
            '-' | '−' => Token::Minus,
            '*' | '×' | 'x' => Token::Times,
            '/' | '÷' => Token::Divide,
            '^' => Token::Power,
            '²' => Token::Square,
            '√' => Token::Root,
            '(' => Token::Open,
            ')' => Token::Close,
            _ => return Err(Error::Invalid),
        };
        out.push(t);
        i += 1;
    }
    Ok(out)
}

struct Parser {
    t: Vec<Token>,
    at: usize,
}
impl Parser {
    fn peek(&self) -> Option<Token> {
        self.t.get(self.at).copied()
    }
    fn next(&mut self) -> Option<Token> {
        let t = self.peek();
        self.at += 1;
        t
    }
    fn expr(&mut self) -> Result<f64, Error> {
        let mut v = self.term()?;
        while let Some(t @ (Token::Plus | Token::Minus)) = self.peek() {
            self.at += 1;
            let r = self.term()?;
            v = if t == Token::Plus { v + r } else { v - r };
        }
        Ok(v)
    }
    fn term(&mut self) -> Result<f64, Error> {
        let mut v = self.unary()?;
        loop {
            match self.peek() {
                Some(Token::Times) => {
                    self.at += 1;
                    v *= self.unary()?;
                }
                Some(Token::Divide) => {
                    self.at += 1;
                    let r = self.unary()?;
                    if r == 0. {
                        return Err(Error::DivideByZero);
                    }
                    v /= r;
                }
                // A number, bracket or root right after: multiply.
                Some(Token::Num(_) | Token::Open | Token::Root) => v *= self.unary()?,
                _ => return Ok(v),
            }
        }
    }
    fn unary(&mut self) -> Result<f64, Error> {
        match self.peek() {
            Some(Token::Minus) => {
                self.at += 1;
                Ok(-self.unary()?)
            }
            Some(Token::Plus) => {
                self.at += 1;
                self.unary()
            }
            _ => self.root(),
        }
    }
    fn root(&mut self) -> Result<f64, Error> {
        if self.peek() == Some(Token::Root) {
            self.at += 1;
            let v = self.root()?;
            if v < 0. {
                return Err(Error::Invalid);
            }
            return Ok(v.sqrt());
        }
        self.power()
    }
    fn power(&mut self) -> Result<f64, Error> {
        let base = self.postfix()?;
        if self.peek() == Some(Token::Power) {
            self.at += 1;
            let e = self.unary()?;
            let v = base.powf(e);
            if v.is_nan() {
                return Err(Error::Invalid);
            }
            return Ok(v);
        }
        Ok(base)
    }
    fn postfix(&mut self) -> Result<f64, Error> {
        let mut v = self.primary()?;
        while self.peek() == Some(Token::Square) {
            self.at += 1;
            v *= v;
        }
        Ok(v)
    }
    fn primary(&mut self) -> Result<f64, Error> {
        match self.next() {
            Some(Token::Num(v)) => Ok(v),
            Some(Token::Open) => {
                let v = self.expr()?;
                match self.next() {
                    Some(Token::Close) => Ok(v),
                    // Missing closing brackets are added at the end.
                    None => {
                        self.at = self.t.len();
                        Ok(v)
                    }
                    _ => Err(Error::Invalid),
                }
            }
            _ => Err(Error::Invalid),
        }
    }
}

/// Evaluate a sum (AWL_070.md "Rules").
pub fn evaluate(s: &str) -> Result<f64, Error> {
    let t = tokens(s)?;
    if t.is_empty() {
        return Err(Error::Invalid);
    }
    let mut p = Parser { t, at: 0 };
    let v = p.expr()?;
    if p.at < p.t.len() {
        return Err(Error::Invalid);
    }
    if !v.is_finite() {
        return Err(Error::TooLarge);
    }
    Ok(v)
}

/// An answer with up to 12 significant digits; very large or small ones in
/// e-notation; minus as "−".
pub fn format(v: f64) -> String {
    if v == 0. {
        return "0".into();
    }
    let a = v.abs();
    let text = if !(1e-9..1e15).contains(&a) {
        let s = format!("{a:.11e}");
        let (m, e) = s.split_once('e').unwrap_or((&s, "0"));
        let m = m.trim_end_matches('0').trim_end_matches('.');
        let e = e.replace('-', "−");
        format!("{m}e{e}")
    } else {
        let digits = a.log10().floor() as i32 + 1;
        let decimals = (12 - digits).clamp(0, 15) as usize;
        let s = format!("{a:.decimals$}");
        if s.contains('.') {
            s.trim_end_matches('0').trim_end_matches('.').to_owned()
        } else {
            s
        }
    };
    if v < 0. { format!("−{text}") } else { text }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// H4: the evaluator table.
    #[test]
    fn h4_evaluator_table() {
        let ok: &[(&str, &str)] = &[
            ("1+2", "3"),
            ("2+3×4", "14"),
            ("(2+3)×4", "20"),
            ("2*3", "6"),
            ("8/2", "4"),
            ("8÷4÷2", "1"),
            ("10−4−3", "3"),
            ("2-3", "−1"),
            ("−5+2", "−3"),
            ("−2²", "−4"),
            ("(−2)²", "4"),
            ("3²", "9"),
            ("2²²", "16"),
            ("2^10", "1024"),
            ("2^3^2", "512"),
            ("2^−1", "0.5"),
            ("√9", "3"),
            ("√(16+9)", "5"),
            ("√2²", "2"),
            ("√√16", "2"),
            ("2√9", "6"),
            ("2(3)", "6"),
            ("(2)(3)", "6"),
            ("(1+2)(3+4)", "21"),
            ("3(2+1)²", "27"),
            ("(2+3", "5"),
            ("((2+3)×2", "10"),
            ("0.1+0.2", "0.3"),
            (".5×4", "2"),
            ("1/3", "0.333333333333"),
            ("2/3", "0.666666666667"),
            ("100000×100000", "10000000000"),
            ("10^15", "1e15"),
            ("10^−10", "1e−10"),
            ("1.5e20×2", "3e20"),
            ("2e−7×1", "0.0000002"),
            ("12.50", "12.5"),
            ("−0", "0"),
        ];
        for (s, want) in ok {
            let got = evaluate(s).map(format);
            assert_eq!(got.as_deref(), Ok(*want), "{s}");
        }
        let bad: &[(&str, Error)] = &[
            ("1/0", Error::DivideByZero),
            ("5÷(2−2)", Error::DivideByZero),
            ("√(−4)", Error::Invalid),
            ("√−4", Error::Invalid),
            ("1+", Error::Invalid),
            ("×2", Error::Invalid),
            ("2)", Error::Invalid),
            ("1.2.3", Error::Invalid),
            (".", Error::Invalid),
            ("()", Error::Invalid),
            ("abc", Error::Invalid),
            ("", Error::Invalid),
            ("10^400", Error::TooLarge),
            ("(−8)^0.5", Error::Invalid),
        ];
        for (s, want) in bad {
            assert_eq!(evaluate(s), Err(*want), "{s}");
        }
    }

    /// H5: keys and typing build the same sums; "=" keeps the previous sum.
    #[test]
    fn h5_keys_and_typing_agree() {
        let mut typed = Calc::default();
        typed.type_text("(2+3)*4-r9/x");
        let mut clicked = Calc::default();
        for k in [
            Key::Open,
            Key::Digit(2),
            Key::Add,
            Key::Digit(3),
            Key::Close,
            Key::Mul,
            Key::Digit(4),
            Key::Sub,
            Key::Root,
            Key::Digit(9),
            Key::Div,
            Key::Mul,
        ] {
            clicked.press(k);
        }
        assert_eq!(typed.expr, clicked.expr);
        assert_eq!(typed.expr, "(2+3)×4−√9÷×");
        typed.backspace();
        typed.backspace();
        assert_eq!(typed.answer(), Some(Ok(17.)));
        typed.type_text("=");
        assert_eq!(typed.expr, "17");
        assert_eq!(typed.previous.as_deref(), Some("(2+3)×4−√9 ="));
        // A digit after an answer starts a new sum; an operator continues it.
        typed.press(Key::Digit(5));
        assert_eq!(typed.expr, "5");
        typed.equals();
        typed.press(Key::Square);
        assert_eq!(typed.expr, "5²");
        // An error keeps the sum and shows the message.
        let mut c = Calc::default();
        c.type_text("1/0=");
        assert_eq!(
            (c.expr.as_str(), c.failed),
            ("1÷0", Some(Error::DivideByZero))
        );
        assert_eq!(c.answer(), Some(Err(Error::DivideByZero)));
        c.press(Key::Clear);
        assert_eq!(c, Calc::default());
        assert_eq!(c.backspace(), Outcome::Leave);
        // 22 keys, each once, filling the 5 × 5 grid.
        let real = &KEYS[..];
        for (i, a) in real.iter().enumerate() {
            for b in &real[i + 1..] {
                assert_ne!(a.0, b.0);
            }
        }
        assert!(real.iter().all(|k| k.3 >= 1 && k.1 + k.3 <= 5 && k.2 < 5));
        let cells: u32 = real.iter().map(|k| u32::from(k.3)).sum();
        assert_eq!(cells, 25, "the grid is full");
    }
}
