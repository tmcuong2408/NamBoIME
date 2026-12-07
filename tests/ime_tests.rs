use nambo_ime::dialect::DialectConfig;
use nambo_ime::engine::{convert_telex_text, EditAction, ImeEngine};

fn to_nambo(telex: &str) -> String {
    convert_telex_text(telex, &DialectConfig::default())
}

#[test]
fn test_qu_to_w() {
    assert_eq!(to_nambo("qua"), "wa");
    assert_eq!(to_nambo("quas"), "wá");
    assert_eq!(to_nambo("quee"), "wê");
    assert_eq!(to_nambo("quaanf"), "wằng");
    assert_eq!(to_nambo("Quas"), "Wá");
    assert_eq!(to_nambo("QUAS"), "WÁ");
    assert_eq!(to_nambo("quoocs"), "wôốc");
    assert_eq!(to_nambo("quy"), "wi");
}

#[test]
fn test_final_n_to_ng() {
    assert_eq!(to_nambo("banj"), "bạng");
    assert_eq!(to_nambo("awn"), "ăng");
    assert_eq!(to_nambo("leen"), "lêêng");
    assert_eq!(to_nambo("tieenf"), "tiêềng");
    assert_eq!(to_nambo("con"), "coong");
    assert_eq!(to_nambo("bunf"), "bùng");
    assert_eq!(to_nambo("BANJ"), "BẠNG");
    // Initial 'n' stays 'n'
    assert_eq!(to_nambo("nam"), "nam");
    assert_eq!(to_nambo("nuowcs"), "nước");
    // 'nh' and 'ng' codas stay 'nh' and 'ng'
    assert_eq!(to_nambo("banhs"), "bánh");
    assert_eq!(to_nambo("ddang"), "đang");
}

#[test]
fn test_nga_to_hoi() {
    assert_eq!(to_nambo("cux"), "củ");
    assert_eq!(to_nambo("nghix"), "nghỉ");
    assert_eq!(to_nambo("sex"), "sẻ");
    assert_eq!(to_nambo("mooix"), "mủi");
    assert_eq!(to_nambo("ddax"), "đả");
    assert_eq!(to_nambo("baox"), "bảo");
    assert_eq!(to_nambo("ngax"), "ngả");
}

#[test]
fn test_final_t_to_c() {
    assert_eq!(to_nambo("mats"), "mác");
    assert_eq!(to_nambo("mawts"), "mắc");
    assert_eq!(to_nambo("nhaats"), "nhắc");
    assert_eq!(to_nambo("toots"), "tôốc");
    assert_eq!(to_nambo("buts"), "búc");
    assert_eq!(to_nambo("muwts"), "mức");
    assert_eq!(to_nambo("heets"), "hêếc");
    assert_eq!(to_nambo("bieets"), "biêếc");
    assert_eq!(to_nambo("uowts"), "ước");
    assert_eq!(to_nambo("its"), "íc");
    assert_eq!(to_nambo("quaats"), "wắc");
}

#[test]
fn test_v_to_d_default() {
    assert_eq!(to_nambo("veef"), "dề");
    assert_eq!(to_nambo("vaayj"), "dặi");
    assert_eq!(to_nambo("vieets"), "diêếc");
    assert_eq!(to_nambo("Vaof"), "Dào");
    assert_eq!(to_nambo("VUX"), "DỦ");
}

#[test]
fn test_oi_hat_to_ui() {
    assert_eq!(to_nambo("tooi"), "tui");
    assert_eq!(to_nambo("rooif"), "rùi");
    assert_eq!(to_nambo("ngooif"), "ngùi");
    assert_eq!(to_nambo("mooix"), "mủi");
    assert_eq!(to_nambo("Toois"), "Túi");
    // "uôi" (3 vowels) should not turn into "uui"
    assert_eq!(to_nambo("buooir"), "buôổi");
}

#[test]
fn test_om_hat_to_um() {
    assert_eq!(to_nambo("hoom"), "hum");
    assert_eq!(to_nambo("ooms"), "úm");
    assert_eq!(to_nambo("toom"), "tum");
    assert_eq!(to_nambo("choomf"), "chùm");
    assert_eq!(to_nambo("troomj"), "trụm");
    assert_eq!(to_nambo("Hoom"), "Hum");
}

#[test]
fn test_a_hat_to_breve() {
    assert_eq!(to_nambo("caanf"), "cằng");
    assert_eq!(to_nambo("taam"), "tăm");
    assert_eq!(to_nambo("raats"), "rắc");
    assert_eq!(to_nambo("banj"), "bạng");
    assert_eq!(to_nambo("ddaaum"), "đăum");
    assert_eq!(to_nambo("ddaau"), "đău");
}

#[test]
fn test_y_to_i() {
    // End of word
    assert_eq!(to_nambo("lys"), "lí");
    assert_eq!(to_nambo("myx"), "mỉ");
    assert_eq!(to_nambo("thuys"), "thúi");
    assert_eq!(to_nambo("quys"), "wí");
    assert_eq!(to_nambo("quy"), "wi");
    assert_eq!(to_nambo("hay"), "hai");
    assert_eq!(to_nambo("nayf"), "nài");
    assert_eq!(to_nambo("ddaay"), "đăi");
    // Middle of word
    assert_eq!(to_nambo("khuya"), "khuia");
    assert_eq!(to_nambo("tuyeen"), "tuiêêng");
    // Start of word stays 'y'
    assert_eq!(to_nambo("ys"), "ý");
    assert_eq!(to_nambo("yeeu"), "yêêu");
    assert_eq!(to_nambo("yeen"), "yêêng");
}

#[test]
fn test_double_mid_vowels() {
    // Middle of word: â (when a_hat_to_breve=false), ê, o, ô are doubled
    assert_eq!(to_nambo("con"), "coong");
    assert_eq!(to_nambo("leen"), "lêêng");
    assert_eq!(to_nambo("toots"), "tôốc");
    let mut cfg = DialectConfig::default();
    cfg.a_hat_to_breve = false;
    assert_eq!(convert_telex_text("caan", &cfg), "cââng");
    // Start or end of word: NOT doubled
    assert_eq!(to_nambo("coo"), "cô");
    assert_eq!(to_nambo("cho"), "cho");
    assert_eq!(to_nambo("mee"), "mê");
    assert_eq!(to_nambo("oong"), "ông");
}

#[test]
fn test_combined_sentences() {
    let input = "Hoom nay troiwf mats quas, banj cux muoons ddi chowi khoong?";
    let expected = "Hum nai trời mác wá, bạng củ muôống đi chơi khôông?";
    assert_eq!(to_nambo(input), expected);

    let input2 = "Tooi bieets banj nghix gif maf, queeng ddi.";
    let expected2 = "Tui biêếc bạng nghỉ gì mà, wêêng đi.";
    assert_eq!(to_nambo(input2), expected2);
}

#[test]
fn test_optional_dialect_rules() {
    let cfg = DialectConfig {
        final_nh_to_n: true,
        final_ch_to_t: true,
        v_to_d: true,
        tr_to_ch: true,
        ..DialectConfig::default()
    };
    assert_eq!(convert_telex_text("minhf", &cfg), "mìn");
    assert_eq!(convert_telex_text("lichj", &cfg), "lịt");
    assert_eq!(convert_telex_text("veef", &cfg), "dề");
    assert_eq!(convert_telex_text("troiwf", &cfg), "chời");
}

#[test]
fn test_incremental_engine_diff_and_backspace() {
    let mut eng = ImeEngine::new();
    // Type "quas" -> "wá"
    assert_eq!(eng.process_char('q'), None); // "q"
    assert_eq!(
        eng.process_char('u'),
        Some(EditAction {
            backspaces: 1,
            text: "w".to_string()
        })
    );
    assert_eq!(eng.process_char('a'), None); // "wa"
    assert_eq!(
        eng.process_char('s'),
        Some(EditAction {
            backspaces: 1,
            text: "á".to_string()
        })
    );
    assert_eq!(eng.current_word(), "wá");

    // Backspace 1: "quas" ("wá") -> "qua" ("wa")
    assert_eq!(
        eng.process_backspace(),
        Some(EditAction {
            backspaces: 1,
            text: "a".to_string()
        })
    );
    assert_eq!(eng.current_word(), "wa");

    // Backspace 2: "qua" ("wa") -> "qu" ("w") -> OS normal backspace handles "wa" -> "w"
    assert_eq!(eng.process_backspace(), None);
    assert_eq!(eng.current_word(), "w");
}

#[test]
fn test_non_vietnamese_words_preserved() {
    assert_eq!(to_nambo("system"), "system");
    assert_eq!(to_nambo("string"), "string");
    assert_eq!(to_nambo("const"), "const");
}
