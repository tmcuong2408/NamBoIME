//! Core Vietnamese Telex composition engine.
//!
//! Parses a sequence of ASCII keystrokes into a Vietnamese syllable
//! (onset, vowel nucleus, coda, tone) with case preservation,
//! supporting standard Telex vowel modifiers (`aa`, `aw`, `ee`, `oo`, `ow`, `uw`, `uow`, `dd`)
//! and tone keys (`s`, `f`, `r`, `x`, `j`, `z`), plus undo on repeated modifier keys.

/// Vietnamese lexical tones.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// Thanh ngang (no mark)
    None,
    /// Thanh sắc (´)
    Sac,
    /// Thanh huyền (`)
    Huyen,
    /// Thanh hỏi (?)
    Hoi,
    /// Thanh ngã (~)
    Nga,
    /// Thanh nặng (.)
    Nang,
}

/// A single character with its original case preserved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CasedChar {
    pub ch: char,
    pub upper: bool,
}

impl CasedChar {
    pub fn new(ch: char, upper: bool) -> Self {
        Self {
            ch: ch.to_ascii_lowercase(),
            upper,
        }
    }

    pub fn from_char(c: char) -> Self {
        Self {
            ch: c.to_ascii_lowercase(),
            upper: c.is_uppercase(),
        }
    }

    pub fn to_char(self) -> char {
        if self.upper {
            self.ch.to_uppercase().next().unwrap_or(self.ch)
        } else {
            self.ch
        }
    }
}

/// A decomposed Vietnamese syllable ready for dialect transformation and rendering.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Syllable {
    /// Initial consonant(s), e.g. `qu`, `ngh`, `đ`, `t`, or empty.
    pub onset: Vec<CasedChar>,
    /// Vowel nucleus (1 to 3 vowels, possibly with circumflex/breve/horn).
    pub vowels: Vec<CasedChar>,
    /// Final consonant(s), e.g. `c`, `ch`, `m`, `n`, `ng`, `nh`, `p`, `t`, or empty.
    pub coda: Vec<CasedChar>,
    /// Lexical tone of the syllable.
    pub tone: Tone,
    /// Whether this syllable is a valid Vietnamese syllable structure.
    pub is_valid_vi: bool,
}

impl Syllable {
    /// Render the syllable back into a Unicode string with proper tone placement.
    pub fn render(&self) -> String {
        let mut out = String::new();
        for c in &self.onset {
            out.push(c.to_char());
        }

        let tone_idx = self.tone_target_index();
        for (i, v) in self.vowels.iter().enumerate() {
            let ch = if Some(i) == tone_idx && self.tone != Tone::None {
                apply_tone(v.ch, self.tone)
            } else {
                v.ch
            };
            if v.upper {
                for uc in ch.to_uppercase() {
                    out.push(uc);
                }
            } else {
                out.push(ch);
            }
        }

        for c in &self.coda {
            out.push(c.to_char());
        }
        out
    }

    /// Determine which vowel in `self.vowels` receives the tone mark.
    fn tone_target_index(&self) -> Option<usize> {
        let len = self.vowels.len();
        if len == 0 {
            return None;
        }
        if len == 1 {
            return Some(0);
        }

        // If any vowel has a diacritic (â, ă, ê, ô, ơ, ư), prefer it.
        // For "ươ" (e.g. "nước", "mười"), the tone goes on 'ơ' (the second vowel).
        let marked: Vec<usize> = self
            .vowels
            .iter()
            .enumerate()
            .filter(|(_, c)| is_diacritic_vowel(c.ch))
            .map(|(i, _)| i)
            .collect();
        if marked.len() == 1 {
            return Some(marked[0]);
        }
        if marked.len() >= 2 {
            // e.g. ươ -> place on ơ
            return Some(marked[1]);
        }

        if len == 3 {
            // e.g. oai, oay, uya -> middle vowel
            return Some(1);
        }

        // len == 2, no diacritic vowels
        let onset_str: String = self.onset.iter().map(|c| c.ch).collect();
        let v0 = self.vowels[0].ch;
        let v1 = self.vowels[1].ch;

        // If there is a coda (closed syllable), tone goes on the second vowel.
        if !self.coda.is_empty() {
            return Some(1);
        }

        // Open syllable with 2 vowels:
        // Modern Unikey placement ("đặt dấu oà, uý"):
        // oa, oe, uy -> 2nd vowel; others (ai, ao, au, ay, eo, ia, iu, oi, ua, ui, ưa) -> 1st vowel.
        // Note: if onset was "gi" and vowels start with something, "gi" is already in onset.
        // If onset is "q" / "qu" / "w", "u" was already in onset if "qu" was parsed as onset.
        let _ = onset_str;
        if (v0 == 'o' && (v1 == 'a' || v1 == 'e')) || (v0 == 'u' && v1 == 'y') {
            Some(1)
        } else {
            Some(0)
        }
    }
}

fn is_diacritic_vowel(c: char) -> bool {
    matches!(c, 'â' | 'ă' | 'ê' | 'ô' | 'ơ' | 'ư')
}

fn is_base_vowel(c: char) -> bool {
    matches!(
        c,
        'a' | 'e' | 'i' | 'o' | 'u' | 'y' | 'â' | 'ă' | 'ê' | 'ô' | 'ơ' | 'ư'
    )
}

/// Apply a Vietnamese tone to an already-diacritic-resolved lowercase vowel.
pub fn apply_tone(vowel: char, tone: Tone) -> char {
    if tone == Tone::None {
        return vowel;
    }
    let idx = match tone {
        Tone::None => return vowel,
        Tone::Sac => 0,
        Tone::Huyen => 1,
        Tone::Hoi => 2,
        Tone::Nga => 3,
        Tone::Nang => 4,
    };
    let table: &[(char, [char; 5])] = &[
        ('a', ['á', 'à', 'ả', 'ã', 'ạ']),
        ('ă', ['ắ', 'ằ', 'ẳ', 'ẵ', 'ặ']),
        ('â', ['ấ', 'ầ', 'ẩ', 'ẫ', 'ậ']),
        ('e', ['é', 'è', 'ẻ', 'ẽ', 'ẹ']),
        ('ê', ['ế', 'ề', 'ể', 'ễ', 'ệ']),
        ('i', ['í', 'ì', 'ỉ', 'ĩ', 'ị']),
        ('o', ['ó', 'ò', 'ỏ', 'õ', 'ọ']),
        ('ô', ['ố', 'ồ', 'ổ', 'ỗ', 'ộ']),
        ('ơ', ['ớ', 'ờ', 'ở', 'ỡ', 'ợ']),
        ('u', ['ú', 'ù', 'ủ', 'ũ', 'ụ']),
        ('ư', ['ứ', 'ừ', 'ử', 'ữ', 'ự']),
        ('y', ['ý', 'ỳ', 'ỷ', 'ỹ', 'ỵ']),
    ];
    for &(base, forms) in table {
        if vowel == base {
            return forms[idx];
        }
    }
    vowel
}

fn is_valid_onset(s: &str) -> bool {
    matches!(
        s,
        "" | "b"
            | "c"
            | "ch"
            | "d"
            | "đ"
            | "g"
            | "gh"
            | "gi"
            | "h"
            | "k"
            | "kh"
            | "l"
            | "m"
            | "n"
            | "ng"
            | "ngh"
            | "nh"
            | "p"
            | "ph"
            | "qu"
            | "r"
            | "s"
            | "t"
            | "th"
            | "tr"
            | "v"
            | "x"
    )
}

fn is_valid_coda(s: &str) -> bool {
    matches!(s, "" | "c" | "ch" | "m" | "n" | "ng" | "nh" | "p" | "t")
}

/// Compose a sequence of raw ASCII keystrokes using Telex rules into a `Syllable`.
///
/// If the keystrokes do not form a valid Vietnamese syllable structure,
/// `is_valid_vi` is `false` and `onset` holds the raw characters so it renders unchanged.
pub fn compose_telex(raw: &str) -> Syllable {
    if raw.is_empty() {
        return Syllable {
            onset: Vec::new(),
            vowels: Vec::new(),
            coda: Vec::new(),
            tone: Tone::None,
            is_valid_vi: false,
        };
    }

    let chars: Vec<CasedChar> = raw.chars().map(CasedChar::from_char).collect();

    // State machine: build onset, vowels, coda, tone, and track undo flags.
    let mut onset: Vec<CasedChar> = Vec::new();
    let mut vowels: Vec<CasedChar> = Vec::new();
    let mut coda: Vec<CasedChar> = Vec::new();
    let mut tone = Tone::None;
    let mut in_coda = false;
    let mut raw_fallback = false;

    let mut i = 0;
    while i < chars.len() {
        let cc = chars[i];
        let lc = cc.ch;

        // 1. Handle 'd' + 'd' -> 'đ' at onset (even if typed later in the syllable, e.g. "duowcjd" or "ddi")
        if lc == 'd' && !vowels.is_empty() && onset.len() == 1 && onset[0].ch == 'd' {
            onset[0].ch = 'đ';
            i += 1;
            continue;
        }
        if lc == 'd' && !vowels.is_empty() && onset.len() == 1 && onset[0].ch == 'đ' {
            // Undo đ -> dd
            raw_fallback = true;
            break;
        }

        // 2. If we haven't started vowels yet, we are in the onset phase.
        if vowels.is_empty() {
            // Check 'd' + 'd' -> 'đ' at start
            if lc == 'd' && onset.len() == 1 && onset[0].ch == 'd' {
                onset[0].ch = 'đ';
                i += 1;
                continue;
            }
            if lc == 'd' && onset.len() == 1 && onset[0].ch == 'đ' {
                // Undo đ -> dd
                raw_fallback = true;
                break;
            }

            // Special case: "qu" is onset, so 'u' after 'q' stays in onset
            if lc == 'u' && onset.len() == 1 && onset[0].ch == 'q' {
                onset.push(cc);
                i += 1;
                continue;
            }

            // Special case: "gi" followed by another vowel -> "gi" is onset.
            // If "gi" is NOT followed by another vowel (e.g. "gì", "gin"), 'i' is a vowel!
            if lc == 'i'
                && onset.len() == 1
                && onset[0].ch == 'g'
                && i + 1 < chars.len()
                && is_telex_vowel_or_w(chars[i + 1].ch)
            {
                onset.push(cc);
                i += 1;
                continue;
            }

            // Check if this char starts the vowel nucleus
            if is_base_vowel(lc) {
                vowels.push(cc);
                i += 1;
                continue;
            }

            // Standalone 'w' after onset (or at start) -> 'ư' (if not preceded by 'q')
            if lc == 'w' {
                vowels.push(CasedChar::new('ư', cc.upper));
                i += 1;
                continue;
            }

            onset.push(cc);
            i += 1;
            continue;
        }

        // 3. We already have at least one vowel. Check Telex tone keys!
        if let Some(new_tone) = char_to_tone(lc) {
            if tone == new_tone {
                // Pressing the same tone key again undoes it and falls back to raw
                raw_fallback = true;
                break;
            }
            tone = new_tone;
            i += 1;
            continue;
        }
        if lc == 'z' {
            if tone != Tone::None {
                tone = Tone::None;
                i += 1;
                continue;
            } else {
                raw_fallback = true;
                break;
            }
        }

        // 4. Check Telex vowel modifiers (aa -> â, ee -> ê, oo -> ô, aw -> ă, ow -> ơ, uw -> ư, uow -> ươ)
        if try_apply_vowel_modifier(&mut vowels, lc) {
            i += 1;
            continue;
        }

        // 5. If it's a base vowel and we haven't entered coda yet, append to vowels
        if is_base_vowel(lc) && !in_coda {
            // If previous vowel is 'ư' and user types 'o', auto-form 'ươ' (e.g. "duwocj" -> "được")
            if lc == 'o' && vowels.last().map(|c| c.ch) == Some('ư') {
                vowels.push(CasedChar::new('ơ', cc.upper));
            } else {
                vowels.push(cc);
            }
            i += 1;
            continue;
        }

        // 6. Otherwise, it's a consonant -> enters coda
        in_coda = true;
        coda.push(cc);
        i += 1;
    }

    if raw_fallback {
        return Syllable {
            onset: chars,
            vowels: Vec::new(),
            coda: Vec::new(),
            tone: Tone::None,
            is_valid_vi: false,
        };
    }

    let onset_str: String = onset.iter().map(|c| c.ch).collect();
    let coda_str: String = coda.iter().map(|c| c.ch).collect();

    // Allow partial "q" at the very end when user hasn't typed 'u' yet
    let valid_onset = is_valid_onset(&onset_str) || (onset_str == "q" && vowels.is_empty());
    let valid_coda = is_valid_coda(&coda_str);
    let valid_vowels = vowels.len() <= 3;

    if valid_onset && valid_coda && valid_vowels {
        let is_valid_vi = !vowels.is_empty() || onset_str == "qu" || onset_str == "đ";
        Syllable {
            onset,
            vowels,
            coda,
            tone,
            is_valid_vi,
        }
    } else {
        Syllable {
            onset: chars,
            vowels: Vec::new(),
            coda: Vec::new(),
            tone: Tone::None,
            is_valid_vi: false,
        }
    }
}

fn is_telex_vowel_or_w(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y' | 'w')
}

fn char_to_tone(c: char) -> Option<Tone> {
    match c {
        's' => Some(Tone::Sac),
        'f' => Some(Tone::Huyen),
        'r' => Some(Tone::Hoi),
        'x' => Some(Tone::Nga),
        'j' => Some(Tone::Nang),
        _ => None,
    }
}

/// Try applying Telex vowel modifiers (`a`, `e`, `o`, `w`) to `vowels`.
/// Returns `true` if `lc` was consumed as a modifier.
fn try_apply_vowel_modifier(vowels: &mut Vec<CasedChar>, lc: char) -> bool {
    match lc {
        'a' => {
            if let Some(pos) = vowels.iter().rposition(|c| c.ch == 'a') {
                vowels[pos].ch = 'â';
                return true;
            }
        }
        'e' => {
            if let Some(pos) = vowels.iter().rposition(|c| c.ch == 'e') {
                vowels[pos].ch = 'ê';
                return true;
            }
        }
        'o' => {
            if let Some(pos) = vowels.iter().rposition(|c| c.ch == 'o') {
                vowels[pos].ch = 'ô';
                return true;
            }
        }
        'w' => {
            // Special case: "uo" + 'w' -> "ươ" (e.g. "duowc" -> "được", "muowif" -> "mười")
            if vowels.len() >= 2 {
                for idx in 0..vowels.len() - 1 {
                    if (vowels[idx].ch == 'u' || vowels[idx].ch == 'ư')
                        && (vowels[idx + 1].ch == 'o' || vowels[idx + 1].ch == 'ơ')
                    {
                        if vowels[idx].ch == 'u' || vowels[idx + 1].ch == 'o' {
                            vowels[idx].ch = 'ư';
                            vowels[idx + 1].ch = 'ơ';
                            return true;
                        }
                    }
                }
            }
            // Otherwise modify the last a/o/u
            if let Some(pos) = vowels
                .iter()
                .rposition(|c| matches!(c.ch, 'a' | 'o' | 'u'))
            {
                vowels[pos].ch = match vowels[pos].ch {
                    'a' => 'ă',
                    'o' => 'ơ',
                    'u' => 'ư',
                    other => other,
                };
                return true;
            }
        }
        _ => {}
    }
    false
}
