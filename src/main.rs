use std::io::{self, BufRead, Write};

use nambo_ime::dialect::DialectConfig;
use nambo_ime::engine::convert_telex_text;

fn print_help() {
    println!("NamboIME - Bộ gõ tiếng Việt phương ngữ Nam Bộ (Telex, tương tự Unikey)");
    println!();
    println!("Cách dùng:");
    println!("  nambo-ime                 Chạy bộ gõ toàn hệ thống (System Tray + phím tắt Alt+Z)");
    println!("  nambo-ime --cli           Chạy chế độ gõ thử (REPL) ngay trong terminal");
    println!("  nambo-ime --convert <txt> Chuyển chuỗi Telex sang tiếng Việt Nam Bộ");
    println!("  nambo-ime --help          Hiển thị hướng dẫn này");
    println!();
    println!("Quy tắc mặc định:");
    println!("  - qu -> w         (vd: quas -> wá, quee -> wê, qua -> wa)");
    println!("  - v -> d          (vd: veef -> dề, vaayj -> dặy, vieets -> diếc)");
    println!("  - ôi -> ui        (vd: tooi -> tui, rooif -> rùi, ngooif -> ngùi)");
    println!("  - ôm -> um        (vd: hoom -> hum, ooms -> úm, toom -> tum)");
    println!("  - â -> ă          (vd: nhaats -> nhắc, caanf -> cằng, taam -> tăm)");
    println!("  - y -> i          (giữa/cuối chữ: lys -> lí, hay -> hai, thuys -> thúi; đầu chữ giữ nguyên: yeeu -> yêu)");
    println!("  - nhân đôi giữa   (â, ê, o, ô ở giữa chữ: con -> coong, leen -> lêêng, toots -> tôốc)");
    println!("  - âm cuối n -> ng (vd: banj -> bạng, awn -> ăng, leen -> lêng)");
    println!("  - dấu ngã -> hỏi  (vd: cux -> củ, nghix -> nghỉ, sex -> sẻ)");
    println!("  - âm cuối t -> c  (vd: mats -> mác, toots -> tốc, bieets -> biếc)");
}

fn run_cli() {
    let cfg = DialectConfig::default();
    println!("=== NamboIME CLI (Telex -> Phương ngữ Nam Bộ) ===");
    println!("Nhập chuỗi Telex rồi nhấn Enter (gõ 'exit' để thoát):");

    let stdin = io::stdin();
    let mut stdout = io::stdout();
    loop {
        print!("> ");
        let _ = stdout.flush();
        let mut line = String::new();
        match stdin.lock().read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {
                let trimmed = line.trim_end_matches(&['\r', '\n'][..]);
                if trimmed.eq_ignore_ascii_case("exit") || trimmed.eq_ignore_ascii_case("quit") {
                    break;
                }
                let out = convert_telex_text(trimmed, &cfg);
                println!("{}", out);
            }
            Err(e) => {
                eprintln!("Lỗi đọc stdin: {}", e);
                break;
            }
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.iter().any(|a| a == "--help" || a == "-h") {
        print_help();
        return;
    }

    if args.iter().any(|a| a == "--cli") {
        run_cli();
        return;
    }

    if let Some(pos) = args.iter().position(|a| a == "--convert") {
        let input = args.get(pos + 1).map(|s| s.as_str()).unwrap_or("");
        let out = convert_telex_text(input, &DialectConfig::default());
        println!("{}", out);
        return;
    }

    #[cfg(windows)]
    {
        if let Err(e) = nambo_ime::win_ime::run_windows_ime() {
            eprintln!("Lỗi khởi động NamboIME: {}", e);
            std::process::exit(1);
        }
    }

    #[cfg(not(windows))]
    {
        eprintln!("Chế độ System Tray chỉ hỗ trợ Windows. Dùng `nambo-ime --cli` để thử nghiệm.");
    }
}
