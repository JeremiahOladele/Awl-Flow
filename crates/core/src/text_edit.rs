//! AWL_148: the caret and selection for Awl's text boxes. A box keeps its
//! own `String`; its `Caret` (character indices) edits it like a Windows
//! text box. Text changed by Awl itself (a mode opens, a box clears) moves
//! the caret to the end.

/// The caret and the selection's other end, as character indices.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Caret {
    pub cursor: usize,
    pub anchor: Option<usize>,
    /// The text's length after the last edit; a different length means
    /// Awl changed the text, and the caret goes to the end.
    known: Option<usize>,
    /// Which box the caret is in; another box starts at its end.
    id: u8,
}
/// What the renderer needs: the caret and the selection (characters).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mark {
    pub caret: usize,
    pub selection: Option<(usize, usize)>,
}
impl Mark {
    /// The same mark after `n` characters drawn before the text.
    pub fn shifted(self, n: usize) -> Self {
        Self {
            caret: self.caret + n,
            selection: self.selection.map(|(a, b)| (a + n, b + n)),
        }
    }
}
/// What a key did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Key {
    /// The key was handled; `changed` says whether the text changed.
    Handled { changed: bool },
    /// Ctrl+C or Ctrl+X: put this on the clipboard (Ctrl+X already cut it).
    Copy(String),
    /// Ctrl+V: paste the clipboard with `insert`.
    Paste,
    /// Not a text key (Enter, Esc, Up, Down, Tab, Backspace on empty, …).
    Unhandled,
}
pub const VK_BACK: u16 = 0x08;
pub const VK_END: u16 = 0x23;
pub const VK_HOME: u16 = 0x24;
pub const VK_LEFT: u16 = 0x25;
pub const VK_RIGHT: u16 = 0x27;
pub const VK_DELETE: u16 = 0x2E;

fn count(text: &str) -> usize {
    text.chars().count()
}
fn byte(text: &str, chars: usize) -> usize {
    text.char_indices().nth(chars).map_or(text.len(), |(b, _)| b)
}
fn word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}
/// The start of the word before `at` (Ctrl+Left).
pub fn word_left(text: &str, at: usize) -> usize {
    let chars: Vec<char> = text.chars().collect();
    let mut i = at.min(chars.len());
    while i > 0 && !word(chars[i - 1]) {
        i -= 1;
    }
    while i > 0 && word(chars[i - 1]) {
        i -= 1;
    }
    i
}
/// The start of the next word after `at` (Ctrl+Right).
pub fn word_right(text: &str, at: usize) -> usize {
    let chars: Vec<char> = text.chars().collect();
    let mut i = at.min(chars.len());
    while i < chars.len() && word(chars[i]) {
        i += 1;
    }
    while i < chars.len() && !word(chars[i]) {
        i += 1;
    }
    i
}
impl Caret {
    /// A caret at the end of `text`.
    pub fn end(text: &str) -> Self {
        let n = count(text);
        Self { cursor: n, anchor: None, known: Some(n), id: 0 }
    }
    /// Follow box `id`: moving to another box puts the caret at its end.
    pub fn focus(&mut self, id: u8, text: &str) {
        if self.id != id {
            *self = Self { id, ..Self::end(text) };
        }
        self.sync(text);
    }
    /// The caret and selection for drawing `text`.
    pub fn mark(&self, text: &str) -> Mark {
        let mut c = *self;
        c.sync(text);
        Mark { caret: c.cursor, selection: c.selection() }
    }
    /// Follow changes Awl made to `text`: a new length puts the caret at
    /// the end; positions always stay inside the text.
    pub fn sync(&mut self, text: &str) {
        let n = count(text);
        if self.known != Some(n) {
            *self = Self { id: self.id, ..Self::end(text) };
        }
        self.cursor = self.cursor.min(n);
        self.anchor = self.anchor.map(|a| a.min(n)).filter(|a| *a != self.cursor);
    }
    /// The selection as (start, end) character indices, if any.
    pub fn selection(&self) -> Option<(usize, usize)> {
        self.anchor
            .filter(|a| *a != self.cursor)
            .map(|a| (a.min(self.cursor), a.max(self.cursor)))
    }
    pub fn selected<'a>(&self, text: &'a str) -> &'a str {
        match self.selection() {
            Some((a, b)) => &text[byte(text, a)..byte(text, b)],
            None => "",
        }
    }
    fn done(&mut self, text: &str) {
        self.known = Some(count(text));
    }
    fn delete_selection(&mut self, text: &mut String) -> bool {
        let Some((a, b)) = self.selection() else {
            return false;
        };
        text.replace_range(byte(text, a)..byte(text, b), "");
        self.cursor = a;
        self.anchor = None;
        true
    }
    fn move_to(&mut self, to: usize, shift: bool) {
        if shift {
            if self.anchor.is_none() {
                self.anchor = Some(self.cursor);
            }
        } else {
            self.anchor = None;
        }
        self.cursor = to;
        if self.anchor == Some(self.cursor) {
            self.anchor = None;
        }
    }
    /// Type or paste `s` at the caret, replacing the selection. Line breaks
    /// at its ends go; inside, control characters become spaces, then go if `keep`
    /// refuses them; the text never grows past `max` characters. True when
    /// the text changed.
    pub fn insert(&mut self, text: &mut String, s: &str, max: usize, keep: impl Fn(char) -> bool) -> bool {
        self.sync(text);
        let mut changed = self.delete_selection(text);
        let room = max.saturating_sub(count(text));
        let add: String = s
            .trim_matches(|c: char| c.is_control())
            .chars()
            .map(|c| if c.is_control() { ' ' } else { c })
            .filter(|c| keep(*c))
            .take(room)
            .collect();
        if !add.is_empty() {
            let at = byte(text, self.cursor);
            text.insert_str(at, &add);
            self.cursor += count(&add);
            changed = true;
        }
        self.done(text);
        changed
    }
    /// A key for the box (virtual-key code and modifiers).
    pub fn key(&mut self, text: &mut String, vk: u16, ctrl: bool, shift: bool) -> Key {
        self.sync(text);
        let n = count(text);
        let out = match vk {
            VK_LEFT => {
                let to = match (self.selection(), shift, ctrl) {
                    (Some((a, _)), false, false) => a,
                    (_, _, true) => word_left(text, self.cursor),
                    _ => self.cursor.saturating_sub(1),
                };
                self.move_to(to, shift);
                Key::Handled { changed: false }
            }
            VK_RIGHT => {
                let to = match (self.selection(), shift, ctrl) {
                    (Some((_, b)), false, false) => b,
                    (_, _, true) => word_right(text, self.cursor),
                    _ => (self.cursor + 1).min(n),
                };
                self.move_to(to, shift);
                Key::Handled { changed: false }
            }
            VK_HOME => {
                self.move_to(0, shift);
                Key::Handled { changed: false }
            }
            VK_END => {
                self.move_to(n, shift);
                Key::Handled { changed: false }
            }
            VK_BACK if n == 0 => Key::Unhandled,
            VK_BACK | VK_DELETE => {
                if !self.delete_selection(text) {
                    let (a, b) = if vk == VK_BACK {
                        let from = if ctrl { word_left(text, self.cursor) } else { self.cursor.saturating_sub(1) };
                        (from, self.cursor)
                    } else {
                        let to = if ctrl { word_right(text, self.cursor) } else { (self.cursor + 1).min(n) };
                        (self.cursor, to)
                    };
                    if a == b {
                        return Key::Handled { changed: false };
                    }
                    text.replace_range(byte(text, a)..byte(text, b), "");
                    self.cursor = a;
                    self.anchor = None;
                }
                Key::Handled { changed: true }
            }
            0x41 if ctrl => {
                self.anchor = (n > 0).then_some(0);
                self.cursor = n;
                Key::Handled { changed: false }
            }
            0x43 if ctrl => match self.selected(text) {
                "" => Key::Handled { changed: false },
                s => Key::Copy(s.to_owned()),
            },
            0x58 if ctrl => match self.selected(text).to_owned() {
                s if s.is_empty() => Key::Handled { changed: false },
                s => {
                    self.delete_selection(text);
                    Key::Copy(s)
                }
            },
            0x56 if ctrl => Key::Paste,
            _ => Key::Unhandled,
        };
        self.done(text);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn caret(text: &str, cursor: usize) -> Caret {
        let mut c = Caret::end(text);
        c.cursor = cursor;
        c
    }
    const ALL: fn(char) -> bool = |_| true;
    /// AWL_148 E1: moving by character, word and line; Shift selects and
    /// a plain move collapses the selection to its side; unicode is safe.
    #[test]
    fn e1_moves() {
        let mut t = String::from("héllo wörld, ok");
        let mut c = Caret::end(&t);
        assert_eq!(c.cursor, 15);
        c.key(&mut t, VK_LEFT, false, false);
        assert_eq!(c.cursor, 14);
        c.key(&mut t, VK_LEFT, true, false);
        assert_eq!(c.cursor, 13, "start of 'ok'");
        c.key(&mut t, VK_LEFT, true, false);
        assert_eq!(c.cursor, 6, "start of 'wörld'");
        c.key(&mut t, VK_RIGHT, true, false);
        assert_eq!(c.cursor, 13, "past 'wörld, '");
        c.key(&mut t, VK_HOME, false, false);
        assert_eq!(c.cursor, 0);
        c.key(&mut t, VK_RIGHT, false, true);
        c.key(&mut t, VK_RIGHT, true, true);
        assert_eq!(c.selection(), Some((0, 6)));
        assert_eq!(c.selected(&t), "héllo ");
        c.key(&mut t, VK_LEFT, false, false);
        assert_eq!((c.cursor, c.selection()), (0, None), "Left collapses to the start");
        c.key(&mut t, VK_END, false, true);
        assert_eq!(c.selection(), Some((0, 15)));
        c.key(&mut t, VK_RIGHT, false, false);
        assert_eq!((c.cursor, c.selection()), (15, None), "Right collapses to the end");
        c.key(&mut t, VK_RIGHT, false, false);
        assert_eq!(c.cursor, 15, "stays at the end");
        c.key(&mut t, VK_LEFT, false, true);
        c.key(&mut t, VK_RIGHT, false, true);
        assert_eq!(c.selection(), None, "back to where it began: nothing selected");
        assert_eq!(c.key(&mut t, 0x26, false, false), Key::Unhandled, "Up isn't a text key");
    }
    /// AWL_148 E2: insert, replace, limit, delete, Ctrl keys, outside changes.
    #[test]
    fn e2_editing() {
        let mut t = String::from("cats");
        let mut c = caret(&t, 1);
        assert!(c.insert(&mut t, "o", 64, ALL));
        assert_eq!((t.as_str(), c.cursor), ("coats", 2));
        assert!(c.insert(&mut t, "a\nb", 64, ALL));
        assert_eq!(t, "coa bats", "a line break becomes a space");
        // Limit.
        let mut t = String::from("abc");
        let mut c = Caret::end(&t);
        assert!(c.insert(&mut t, "defgh", 5, ALL));
        assert_eq!(t, "abcde");
        assert!(!c.insert(&mut t, "x", 5, ALL));
        // Replace the selection.
        c.key(&mut t, 0x41, true, false);
        assert_eq!(c.selection(), Some((0, 5)));
        assert!(c.insert(&mut t, "Z", 5, ALL));
        assert_eq!((t.as_str(), c.cursor), ("Z", 1));
        // Filter.
        let mut t = String::new();
        let mut c = Caret::end(&t);
        c.insert(&mut t, "a-1 b", 64, |ch| ch.is_ascii_alphanumeric());
        assert_eq!(t, "a1b");
        // Deleting.
        let mut t = String::from("one two three");
        let mut c = caret(&t, 7);
        assert_eq!(c.key(&mut t, VK_BACK, false, false), Key::Handled { changed: true });
        assert_eq!((t.as_str(), c.cursor), ("one tw three", 6));
        c.key(&mut t, VK_BACK, true, false);
        assert_eq!((t.as_str(), c.cursor), ("one  three", 4));
        c.key(&mut t, VK_DELETE, false, false);
        assert_eq!(t, "one three");
        c.key(&mut t, VK_DELETE, true, false);
        assert_eq!(t, "one ");
        assert_eq!(c.key(&mut t, VK_DELETE, false, false), Key::Handled { changed: false }, "nothing after");
        c.key(&mut t, VK_HOME, false, true);
        c.key(&mut t, VK_BACK, false, false);
        assert_eq!(t, "", "the selection goes");
        assert_eq!(c.key(&mut t, VK_BACK, false, false), Key::Unhandled, "empty: the box decides");
        // Copy, cut, paste, select all.
        let mut t = String::from("copy me");
        let mut c = Caret::end(&t);
        assert_eq!(c.key(&mut t, 0x43, true, false), Key::Handled { changed: false }, "nothing selected");
        c.key(&mut t, 0x41, true, false);
        assert_eq!(c.key(&mut t, 0x43, true, false), Key::Copy("copy me".into()));
        assert_eq!(t, "copy me");
        c.key(&mut t, VK_LEFT, true, true);
        let mut c2 = c;
        c2.key(&mut t, VK_END, false, false);
        c2.key(&mut t, VK_LEFT, true, true);
        assert_eq!(c2.key(&mut t, 0x58, true, false), Key::Copy("me".into()));
        assert_eq!(t, "copy ");
        assert_eq!(c2.key(&mut t, 0x56, true, false), Key::Paste);
        // Awl changes the text: the caret goes to the end.
        let mut t = String::from("ab");
        let mut c = caret(&t, 1);
        c.key(&mut t, VK_LEFT, false, false);
        assert_eq!(c.cursor, 0);
        t = ">calc".into();
        c.sync(&t);
        assert_eq!((c.cursor, c.selection()), (5, None));
        t.clear();
        c.sync(&t);
        assert_eq!(c.cursor, 0);
        // Another box of the same length starts at its end.
        let a = String::from("abc");
        let mut c = Caret::end(&a);
        c.focus(1, &a);
        let mut a2 = a.clone();
        c.key(&mut a2, VK_HOME, false, false);
        assert_eq!(c.mark(&a2), Mark { caret: 0, selection: None });
        c.focus(2, "xyz");
        assert_eq!(c.mark("xyz").caret, 3);
        assert_eq!(Mark { caret: 1, selection: Some((0, 1)) }.shifted(2), Mark { caret: 3, selection: Some((2, 3)) });
    }
}
