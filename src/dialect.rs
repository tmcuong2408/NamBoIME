//! Southern Vietnamese ("Phương ngữ Nam Bộ") phonological & orthographic rules.
//!
//! Default enabled rules (matching the user's specification):
//! - `qu_to_w`: `qu` -> `w` (e.g., `quá` -> `wá`, `Quê` -> `Wê`, `quần` -> `wầng`)
//! - `final_n_to_ng`: âm cuối `n` -> `ng` (e.g., `bạn` -> `bạng`, `ăn` -> `ăng`, `lên` -> `lêng`)
//! - `nga_to_hoi`: dấu ngã (`~`) -> dấu hỏi (`?`) (e.g., `cũ` -> `củ`, `nghĩ` -> `nghỉ`)
//! - `final_t_to_c`: âm cuối `t` -> `c` (e.g., `mát` -> `mác`, `tốt` -> `tốc`, `biết` -> `biếc`)
//!
//! Optional extra Nam Bộ rules (toggleable):
//! - `final_nh_to_n`: âm cuối `nh` -> `n` (e.g., `mình` -> `mìn`, `bệnh` -> `bện`)
//! - `final_ch_to_t`: âm cuối `ch` -> `t` (e.g., `lịch` -> `lịt`, `sạch` -> `sặt`)
//! - `v_to_d`: phụ âm đầu `v` -> `d` (e.g., `về` -> `dề`, `vậy` -> `dậy`)
//! - `tr_to_ch`: phụ âm đầu `tr` -> `ch` (e.g., `trời` -> `chời`, `trà` -> `chà`)

use crate::telex::{CasedChar, Syllable, Tone};

/// Configuration for Southern Vietnamese dialect transformations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DialectConfig {
    /// Replace onset `qu` with `w` (e.g. `quá` -> `wá`).
    pub qu_to_w: bool,
    /// Replace final coda `n` with `ng` (e.g. `bạn` -> `bạng`, `lên` -> `lêng`).
    pub final_n_to_ng: bool,
    /// Convert tone ngã (`~`) to tone hỏi (`?`) (e.g. `cũ` -> `củ`).
    pub nga_to_hoi: bool,
    /// Replace final coda `t` with `c` (e.g. `mát` -> `mác`, `nhất` -> `nhắc`).
    pub final_t_to_c: bool,
    /// Replace diphthong `ôi` with `ui` (e.g. `tôi` -> `tui`, `rồi` -> `rùi`).
    pub oi_hat_to_ui: bool,
    /// Replace `ôm` with `um` (e.g. `hôm` -> `hum`, `ốm` -> `úm`, `tôm` -> `tum`).
    pub om_hat_to_um: bool,
    /// Replace vowel `â` with `ă` (e.g. `cần` -> `cằng`, `nhất` -> `nhắc`, `tâm` -> `tăm`).
    pub a_hat_to_breve: bool,
    /// Replace `y` with `i` in the middle or at the end of a word (e.g. `lý` -> `lí`, `hay` -> `hai`, `thúy` -> `thúi`; keeps initial `y` in `yêu`, `ý`).
    pub y_to_i: bool,
    /// Double `â`, `ê`, `o`, `ô` when in the middle of a word (e.g. `con` -> `coong`, `lên` -> `lêêng`, `tốt` -> `tôốc`).
    pub double_mid_vowels: bool,
    /// Optional: replace final coda `nh` with `n` (e.g. `mình` -> `mìn`).
    pub final_nh_to_n: bool,
    /// Optional: replace final coda `ch` with `t` (e.g. `lịch` -> `lịt`).
    pub final_ch_to_t: bool,
    /// Replace onset `v` with `d` (e.g. `về` -> `dề`).
    pub v_to_d: bool,
    /// Optional: replace onset `tr` with `ch` (e.g. `trời` -> `chời`).
    pub tr_to_ch: bool,
}

impl Default for DialectConfig {
    fn default() -> Self {
        Self {
            qu_to_w: true,
            final_n_to_ng: true,
            nga_to_hoi: true,
            final_t_to_c: true,
            oi_hat_to_ui: true,
            om_hat_to_um: true,
            a_hat_to_breve: true,
            y_to_i: true,
            double_mid_vowels: true,
            final_nh_to_n: false,
            final_ch_to_t: false,
            v_to_d: true,
            tr_to_ch: false,
        }
    }
}

/// Apply Southern Vietnamese dialect transformations to a composed `Syllable`.
pub fn apply_dialect(syllable: &mut Syllable, cfg: &DialectConfig) {
    if !syllable.is_valid_vi {
        return;
    }

    // 1. Dấu ngã -> dấu hỏi
    if cfg.nga_to_hoi && syllable.tone == Tone::Nga {
        syllable.tone = Tone::Hoi;
    }

    // 1b. Vần `ôi` -> `ui` (2 nguyên âm `ôi`, không đụng `uôi`)
    if cfg.oi_hat_to_ui
        && syllable.vowels.len() == 2
        && syllable.vowels[0].ch == 'ô'
        && syllable.vowels[1].ch == 'i'
    {
        syllable.vowels[0].ch = 'u';
    }

    // 1b2. Vần `ôm` -> `um` (vd: `hôm` -> `hum`, `ốm` -> `úm`, `tôm` -> `tum`)
    if cfg.om_hat_to_um
        && syllable.vowels.len() == 1
        && syllable.vowels[0].ch == 'ô'
        && syllable.coda.len() == 1
        && syllable.coda[0].ch == 'm'
    {
        syllable.vowels[0].ch = 'u';
    }

    // 1c. Nguyên âm `â` -> `ă`
    if cfg.a_hat_to_breve {
        for v in &mut syllable.vowels {
            if v.ch == 'â' {
                v.ch = 'ă';
            }
        }
    }

    // 1d. `y` dài ở giữa chữ và cuối chữ -> `i` ngắn (giữ nguyên `y` ở đầu chữ như `yêu`, `ý`)
    if cfg.y_to_i {
        let has_onset = !syllable.onset.is_empty();
        for idx in 0..syllable.vowels.len() {
            if syllable.vowels[idx].ch == 'y' && (has_onset || idx > 0) {
                syllable.vowels[idx].ch = 'i';
            }
        }
    }

    // 1e. Nhân đôi `â`, `ê`, `o`, `ô` nếu nằm ở giữa chữ
    if cfg.double_mid_vowels {
        let has_onset = !syllable.onset.is_empty();
        let has_coda = !syllable.coda.is_empty();
        let mut expanded = Vec::with_capacity(syllable.vowels.len() * 2);
        let len = syllable.vowels.len();
        for (idx, &v) in syllable.vowels.iter().enumerate() {
            let has_before = has_onset || idx > 0;
            let has_after = has_coda || idx + 1 < len;
            expanded.push(v);
            if has_before && has_after && matches!(v.ch, 'â' | 'ê' | 'o' | 'ô') {
                expanded.push(v);
            }
        }
        syllable.vowels = expanded;
    }

    // 2. Phụ âm đầu `qu` -> `w`
    if cfg.qu_to_w && syllable.onset.len() == 2 {
        if syllable.onset[0].ch == 'q' && syllable.onset[1].ch == 'u' {
            let upper = syllable.onset[0].upper;
            syllable.onset = vec![CasedChar::new('w', upper)];
        }
    }

    // 3. Optional onset rules: `v` -> `d`, `tr` -> `ch`
    if cfg.v_to_d && syllable.onset.len() == 1 && syllable.onset[0].ch == 'v' {
        syllable.onset[0].ch = 'd';
    }
    if cfg.tr_to_ch
        && syllable.onset.len() == 2
        && syllable.onset[0].ch == 't'
        && syllable.onset[1].ch == 'r'
    {
        syllable.onset[0].ch = 'c';
        syllable.onset[1].ch = 'h';
    }

    // 4. Âm cuối `t` -> `c`
    if cfg.final_t_to_c && syllable.coda.len() == 1 && syllable.coda[0].ch == 't' {
        syllable.coda[0].ch = 'c';
    }

    // 5. Âm cuối `n` -> `ng` (check `n` before optional `nh` -> `n` so `nh` doesn't turn into `ng`)
    if cfg.final_n_to_ng && syllable.coda.len() == 1 && syllable.coda[0].ch == 'n' {
        let upper = syllable.coda[0].upper;
        // Preserve ALL-CAPS style: if the vowel/syllable is uppercase, keep `G` uppercase too.
        let g_upper = upper
            || syllable
                .vowels
                .last()
                .map(|v| v.upper)
                .unwrap_or(false);
        syllable.coda = vec![CasedChar::new('n', upper), CasedChar::new('g', g_upper)];
    } else if cfg.final_nh_to_n
        && syllable.coda.len() == 2
        && syllable.coda[0].ch == 'n'
        && syllable.coda[1].ch == 'h'
    {
        let upper = syllable.coda[0].upper;
        syllable.coda = vec![CasedChar::new('n', upper)];
    }

    // 6. Optional: âm cuối `ch` -> `t`
    if cfg.final_ch_to_t
        && syllable.coda.len() == 2
        && syllable.coda[0].ch == 'c'
        && syllable.coda[1].ch == 'h'
    {
        let upper = syllable.coda[0].upper;
        syllable.coda = vec![CasedChar::new('t', upper)];
    }
}
