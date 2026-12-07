//! Stateful IME session engine that tracks the current word buffer
//! and computes minimal backspace + Unicode text replacement actions.

use crate::dialect::{apply_dialect, DialectConfig};
use crate::telex::compose_telex;

/// Minimal edit instruction to update the active window's text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditAction {
    /// Number of characters to delete before inserting `text`.
    pub backspaces: usize,
    /// Unicode text to type after backspaces.
    pub text: String,
}

/// Stateful Nam Bộ IME engine.
#[derive(Debug, Clone)]
pub struct ImeEngine {
    pub enabled: bool,
    pub dialect: DialectConfig,
    raw: String,
    rendered: String,
}

impl Default for ImeEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl ImeEngine {
    pub fn new() -> Self {
        Self {
            enabled: true,
            dialect: DialectConfig::default(),
            raw: String::new(),
            rendered: String::new(),
        }
    }

    pub fn with_dialect(dialect: DialectConfig) -> Self {
        Self {
            enabled: true,
            dialect,
            raw: String::new(),
            rendered: String::new(),
        }
    }

    /// Clear the current word buffer (call on Space, Enter, Tab, punctuation, mouse click, etc.).
    pub fn reset(&mut self) {
        self.raw.clear();
        self.rendered.clear();
    }

    /// Current rendered word in the buffer.
    pub fn current_word(&self) -> &str {
        &self.rendered
    }

    /// Process an ASCII letter keystroke (`a-z`, `A-Z`).
    ///
    /// Returns `Some(EditAction)` if the IME wants to intercept and replace text,
    /// or `None` if the keystroke should be passed through untouched.
    pub fn process_char(&mut self, ch: char) -> Option<EditAction> {
        if !self.enabled {
            return None;
        }
        if !ch.is_ascii_alphabetic() {
            self.reset();
            return None;
        }

        self.raw.push(ch);
        let mut syl = compose_telex(&self.raw);
        apply_dialect(&mut syl, &self.dialect);
        let new_rendered = syl.render();

        let action = compute_diff(&self.rendered, &new_rendered);
        self.rendered = new_rendered;

        // Optimization: if no backspaces and text is just the single typed ASCII char,
        // let the OS handle it natively for zero-latency feel!
        if action.backspaces == 0 && action.text.len() == 1 && action.text.starts_with(ch) {
            return None;
        }

        Some(action)
    }

    /// Process a Backspace keystroke.
    ///
    /// Returns `Some(EditAction)` if the IME updated the word (e.g. `wá` -> `w`),
    /// or `None` if the buffer was empty / OS should handle backspace normally.
    pub fn process_backspace(&mut self) -> Option<EditAction> {
        if !self.enabled || self.raw.is_empty() {
            self.reset();
            return None;
        }

        self.raw.pop();
        if self.raw.is_empty() {
            self.rendered.clear();
            return None;
        }

        let mut syl = compose_telex(&self.raw);
        apply_dialect(&mut syl, &self.dialect);
        let new_rendered = syl.render();

        // Simulate what the OS would do if 1 char was backspaced from `self.rendered`
        let mut after_os_bs = self.rendered.clone();
        after_os_bs.pop();

        if after_os_bs == new_rendered {
            // Letting the OS do normal Backspace produces the exact desired state!
            self.rendered = new_rendered;
            return None;
        }

        let action = compute_diff(&self.rendered, &new_rendered);
        self.rendered = new_rendered;
        Some(action)
    }
}

/// Compute minimal `EditAction` (backspaces + inserted text) to transform `old` into `new`.
pub fn compute_diff(old: &str, new: &str) -> EditAction {
    let common_chars = old
        .chars()
        .zip(new.chars())
        .take_while(|(a, b)| a == b)
        .count();

    let old_char_count = old.chars().count();
    let backspaces = old_char_count - common_chars;
    let text: String = new.chars().skip(common_chars).collect();

    EditAction { backspaces, text }
}

/// Convert a full Telex-encoded string (multiple words with spaces/punctuation)
/// into Southern Vietnamese text. Useful for CLI testing and batch conversion.
pub fn convert_telex_text(input: &str, cfg: &DialectConfig) -> String {
    let mut engine = ImeEngine::with_dialect(*cfg);
    let mut out = String::new();

    for ch in input.chars() {
        if ch.is_ascii_alphabetic() {
            match engine.process_char(ch) {
                Some(action) => {
                    for _ in 0..action.backspaces {
                        out.pop();
                    }
                    out.push_str(&action.text);
                }
                None => {
                    out.push(ch);
                }
            }
        } else {
            engine.reset();
            out.push(ch);
        }
    }
    out
}
