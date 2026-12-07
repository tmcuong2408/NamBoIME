//! Windows Unikey-style global IME using `WH_KEYBOARD_LL`, `SendInput`, and a System Tray icon.

#![allow(non_snake_case, non_camel_case_types, clippy::upper_case_acronyms)]

use std::cell::RefCell;
use std::mem::{size_of, zeroed};
use std::ptr::null;

use crate::engine::{EditAction, ImeEngine};

type HWND = isize;
type HHOOK = isize;
type HICON = isize;
type HMENU = isize;
type HINSTANCE = isize;
type WPARAM = usize;
type LPARAM = isize;
type LRESULT = isize;
type BOOL = i32;

const WH_KEYBOARD_LL: i32 = 13;
const WM_KEYDOWN: u32 = 0x0100;
const WM_SYSKEYDOWN: u32 = 0x0104;
const WM_COMMAND: u32 = 0x0111;
const WM_DESTROY: u32 = 0x0002;
const WM_USER: u32 = 0x0400;
const WM_TRAYICON: u32 = WM_USER + 1;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_RBUTTONUP: u32 = 0x0205;

const LLKHF_INJECTED: u32 = 0x0000_0010;
const INPUT_KEYBOARD: u32 = 1;
const KEYEVENTF_KEYUP: u32 = 0x0002;
const KEYEVENTF_UNICODE: u32 = 0x0004;

const VK_BACK: u16 = 0x08;
const VK_TAB: u16 = 0x09;
const VK_RETURN: u16 = 0x0D;
const VK_SHIFT: i32 = 0x10;
const VK_CONTROL: i32 = 0x11;
const VK_MENU: i32 = 0x12; // Alt
const VK_CAPITAL: i32 = 0x14; // CapsLock
const VK_ESCAPE: u16 = 0x1B;
const VK_SPACE: u16 = 0x20;
const VK_PRIOR: u16 = 0x21;
const VK_DOWN: u16 = 0x28;
const VK_DELETE: u16 = 0x2E;
const VK_LWIN: i32 = 0x5B;
const VK_RWIN: i32 = 0x5C;

const NIM_ADD: u32 = 0x0000_0000;
const NIM_MODIFY: u32 = 0x0000_0001;
const NIM_DELETE: u32 = 0x0000_0002;
const NIF_MESSAGE: u32 = 0x0000_0001;
const NIF_ICON: u32 = 0x0000_0002;
const NIF_TIP: u32 = 0x0000_0004;

const MF_STRING: u32 = 0x0000_0000;
const MF_SEPARATOR: u32 = 0x0000_0800;
const MF_CHECKED: u32 = 0x0000_0008;
const MF_UNCHECKED: u32 = 0x0000_0000;
const TPM_RIGHTALIGN: u32 = 0x0008;
const TPM_BOTTOMALIGN: u32 = 0x0020;

const IDI_APPLICATION: usize = 32512;

/// Magic tag in `dwExtraInfo` to recognize our own `SendInput` events.
const NAMBO_EXTRA_INFO: usize = 0x4E41_4D42;

// Tray menu command IDs
const CMD_TOGGLE_ENABLE: usize = 1001;
const CMD_RULE_QU_W: usize = 1002;
const CMD_RULE_N_NG: usize = 1003;
const CMD_RULE_NGA_HOI: usize = 1004;
const CMD_RULE_T_C: usize = 1005;
const CMD_RULE_NH_N: usize = 1006;
const CMD_RULE_CH_T: usize = 1007;
const CMD_RULE_V_D: usize = 1008;
const CMD_RULE_TR_CH: usize = 1009;
const CMD_RULE_OI_UI: usize = 1010;
const CMD_RULE_A_BREVE: usize = 1011;
const CMD_RULE_OM_UM: usize = 1012;
const CMD_RULE_Y_I: usize = 1013;
const CMD_RULE_DOUBLE_MID: usize = 1014;
const CMD_EXIT: usize = 1099;

#[repr(C)]
struct KBDLLHOOKSTRUCT {
    vkCode: u32,
    scanCode: u32,
    flags: u32,
    time: u32,
    dwExtraInfo: usize,
}

#[repr(C)]
#[derive(Copy, Clone)]
struct MOUSEINPUT {
    dx: i32,
    dy: i32,
    mouseData: u32,
    dwFlags: u32,
    time: u32,
    dwExtraInfo: usize,
}

#[repr(C)]
#[derive(Copy, Clone)]
struct KEYBDINPUT {
    wVk: u16,
    wScan: u16,
    dwFlags: u32,
    time: u32,
    dwExtraInfo: usize,
}

#[repr(C)]
#[derive(Copy, Clone)]
struct HARDWAREINPUT {
    uMsg: u32,
    wParamL: u16,
    wParamH: u16,
}

#[repr(C)]
#[derive(Copy, Clone)]
union INPUT_UNION {
    mi: MOUSEINPUT,
    ki: KEYBDINPUT,
    hi: HARDWAREINPUT,
}

#[repr(C)]
#[derive(Copy, Clone)]
struct INPUT {
    r#type: u32,
    Anonymous: INPUT_UNION,
}

#[repr(C)]
struct POINT {
    x: i32,
    y: i32,
}

#[repr(C)]
struct MSG {
    hwnd: HWND,
    message: u32,
    wParam: WPARAM,
    lParam: LPARAM,
    time: u32,
    pt: POINT,
}

#[repr(C)]
struct WNDCLASSW {
    style: u32,
    lpfnWndProc: Option<unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT>,
    cbClsExtra: i32,
    cbWndExtra: i32,
    hInstance: HINSTANCE,
    hIcon: HICON,
    hCursor: isize,
    hbrBackground: isize,
    lpszMenuName: *const u16,
    lpszClassName: *const u16,
}

#[repr(C)]
struct NOTIFYICONDATAW {
    cbSize: u32,
    hWnd: HWND,
    uID: u32,
    uFlags: u32,
    uCallbackMessage: u32,
    hIcon: HICON,
    szTip: [u16; 128],
    dwState: u32,
    dwStateMask: u32,
    szInfo: [u16; 256],
    uTimeoutOrVersion: u32,
    szInfoTitle: [u16; 64],
    dwInfoFlags: u32,
    guidItem: [u8; 16],
    hBalloonIcon: HICON,
}

type HOOKPROC = unsafe extern "system" fn(i32, WPARAM, LPARAM) -> LRESULT;

#[link(name = "user32")]
extern "system" {
    fn SetWindowsHookExW(idHook: i32, lpfn: HOOKPROC, hMod: HINSTANCE, dwThreadId: u32) -> HHOOK;
    fn UnhookWindowsHookEx(hhk: HHOOK) -> BOOL;
    fn CallNextHookEx(hhk: HHOOK, nCode: i32, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    fn SendInput(cInputs: u32, pInputs: *const INPUT, cbSize: i32) -> u32;
    fn GetKeyState(nVirtKey: i32) -> i16;
    fn RegisterClassW(lpWndClass: *const WNDCLASSW) -> u16;
    fn CreateWindowExW(
        dwExStyle: u32,
        lpClassName: *const u16,
        lpWindowName: *const u16,
        dwStyle: u32,
        X: i32,
        Y: i32,
        nWidth: i32,
        nHeight: i32,
        hWndParent: HWND,
        hMenu: HMENU,
        hInstance: HINSTANCE,
        lpParam: *const core::ffi::c_void,
    ) -> HWND;
    fn DefWindowProcW(hWnd: HWND, Msg: u32, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    fn GetMessageW(lpMsg: *mut MSG, hWnd: HWND, wMsgFilterMin: u32, wMsgFilterMax: u32) -> BOOL;
    fn TranslateMessage(lpMsg: *const MSG) -> BOOL;
    fn DispatchMessageW(lpMsg: *const MSG) -> LRESULT;
    fn PostQuitMessage(nExitCode: i32);
    fn LoadIconW(hInstance: HINSTANCE, lpIconName: *const u16) -> HICON;
    fn CreatePopupMenu() -> HMENU;
    fn AppendMenuW(hMenu: HMENU, uFlags: u32, uIDNewItem: usize, lpNewItem: *const u16) -> BOOL;
    fn TrackPopupMenu(
        hMenu: HMENU,
        uFlags: u32,
        x: i32,
        y: i32,
        nReserved: i32,
        hWnd: HWND,
        prcRect: *const core::ffi::c_void,
    ) -> BOOL;
    fn DestroyMenu(hMenu: HMENU) -> BOOL;
    fn GetCursorPos(lpPoint: *mut POINT) -> BOOL;
    fn SetForegroundWindow(hWnd: HWND) -> BOOL;
}

#[link(name = "shell32")]
extern "system" {
    fn Shell_NotifyIconW(dwMessage: u32, lpData: *const NOTIFYICONDATAW) -> BOOL;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(lpModuleName: *const u16) -> HINSTANCE;
}

thread_local! {
    static ENGINE: RefCell<ImeEngine> = RefCell::new(ImeEngine::new());
    static TRAY_HWND: RefCell<HWND> = const { RefCell::new(0) };
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn is_key_down(vk: i32) -> bool {
    unsafe { (GetKeyState(vk) as u16 & 0x8000) != 0 }
}

fn is_caps_lock_on() -> bool {
    unsafe { (GetKeyState(VK_CAPITAL) & 1) != 0 }
}

/// Send backspaces and Unicode text via `SendInput`.
fn send_edit_action(action: &EditAction) {
    let mut inputs: Vec<INPUT> = Vec::with_capacity(action.backspaces * 2 + action.text.len() * 2);

    for _ in 0..action.backspaces {
        inputs.push(make_vk_input(VK_BACK, false));
        inputs.push(make_vk_input(VK_BACK, true));
    }

    for unit in action.text.encode_utf16() {
        inputs.push(make_unicode_input(unit, false));
        inputs.push(make_unicode_input(unit, true));
    }

    if !inputs.is_empty() {
        unsafe {
            SendInput(
                inputs.len() as u32,
                inputs.as_ptr(),
                size_of::<INPUT>() as i32,
            );
        }
    }
}

fn make_vk_input(vk: u16, key_up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_UNION {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: if key_up { KEYEVENTF_KEYUP } else { 0 },
                time: 0,
                dwExtraInfo: NAMBO_EXTRA_INFO,
            },
        },
    }
}

fn make_unicode_input(code_unit: u16, key_up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_UNION {
            ki: KEYBDINPUT {
                wVk: 0,
                wScan: code_unit,
                dwFlags: KEYEVENTF_UNICODE | if key_up { KEYEVENTF_KEYUP } else { 0 },
                time: 0,
                dwExtraInfo: NAMBO_EXTRA_INFO,
            },
        },
    }
}

unsafe extern "system" fn keyboard_hook_proc(
    n_code: i32,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    if n_code >= 0 {
        let kb = &*(l_param as *const KBDLLHOOKSTRUCT);

        // Ignore events injected by NamboIME or other synthetic senders
        if kb.dwExtraInfo == NAMBO_EXTRA_INFO || (kb.flags & LLKHF_INJECTED) != 0 {
            return CallNextHookEx(0, n_code, w_param, l_param);
        }

        let msg = w_param as u32;
        if msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN {
            let vk = kb.vkCode as u16;
            let ctrl = is_key_down(VK_CONTROL);
            let alt = is_key_down(VK_MENU);
            let win = is_key_down(VK_LWIN) || is_key_down(VK_RWIN);
            let shift = is_key_down(VK_SHIFT);

            // Hotkey: Alt + Z toggles IME ON/OFF
            if alt && !ctrl && !win && vk == b'Z' as u16 {
                let enabled = ENGINE.with(|e| {
                    let mut eng = e.borrow_mut();
                    eng.enabled = !eng.enabled;
                    eng.reset();
                    eng.enabled
                });
                TRAY_HWND.with(|h| update_tray_tooltip(*h.borrow(), enabled));
                println!(
                    "[NamboIME] Chế độ Tiếng Việt Nam Bộ: {}",
                    if enabled { "BẬT" } else { "TẮT" }
                );
                return 1; // swallow Alt+Z
            }

            // Any modifier shortcut (Ctrl+..., Alt+..., Win+...) resets the buffer and passes through
            if ctrl || alt || win {
                ENGINE.with(|e| e.borrow_mut().reset());
                return CallNextHookEx(0, n_code, w_param, l_param);
            }

            // Backspace handling
            if vk == VK_BACK {
                let action = ENGINE.with(|e| e.borrow_mut().process_backspace());
                if let Some(act) = action {
                    send_edit_action(&act);
                    return 1;
                }
                return CallNextHookEx(0, n_code, w_param, l_param);
            }

            // Word-boundary / navigation keys reset buffer
            if vk == VK_SPACE
                || vk == VK_RETURN
                || vk == VK_TAB
                || vk == VK_ESCAPE
                || vk == VK_DELETE
                || (vk >= VK_PRIOR && vk <= VK_DOWN)
            {
                ENGINE.with(|e| e.borrow_mut().reset());
                return CallNextHookEx(0, n_code, w_param, l_param);
            }

            // A-Z letter keys
            if vk >= b'A' as u16 && vk <= b'Z' as u16 {
                let uppercase = shift ^ is_caps_lock_on();
                let base = (vk as u8) as char;
                let ch = if uppercase {
                    base.to_ascii_uppercase()
                } else {
                    base.to_ascii_lowercase()
                };

                let action = ENGINE.with(|e| e.borrow_mut().process_char(ch));
                if let Some(act) = action {
                    send_edit_action(&act);
                    return 1; // swallow original keystroke
                }
                return CallNextHookEx(0, n_code, w_param, l_param);
            }

            // Punctuation / digits / other keys reset buffer
            // (Ignore pure Shift/CapsLock presses so they don't reset mid-word!)
            if vk != VK_SHIFT as u16
                && vk != VK_CAPITAL as u16
                && vk != 0xA0 // LSHIFT
                && vk != 0xA1
            // RSHIFT
            {
                ENGINE.with(|e| e.borrow_mut().reset());
            }
        }
    }
    CallNextHookEx(0, n_code, w_param, l_param)
}

fn update_tray_tooltip(hwnd: HWND, enabled: bool) {
    if hwnd == 0 {
        return;
    }
    let tip = if enabled {
        "NamboIME - Tiếng Việt Nam Bộ (BẬT) [Alt+Z]"
    } else {
        "NamboIME - Tiếng Anh (TẮT) [Alt+Z]"
    };
    let mut nid: NOTIFYICONDATAW = unsafe { zeroed() };
    nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = 1;
    nid.uFlags = NIF_TIP;
    let wide = to_wide(tip);
    let len = wide.len().min(nid.szTip.len());
    nid.szTip[..len].copy_from_slice(&wide[..len]);
    unsafe {
        Shell_NotifyIconW(NIM_MODIFY, &nid);
    }
}

fn show_tray_menu(hwnd: HWND) {
    unsafe {
        let menu = CreatePopupMenu();
        if menu == 0 {
            return;
        }

        let (enabled, cfg) = ENGINE.with(|e| {
            let eng = e.borrow();
            (eng.enabled, eng.dialect)
        });

        let flag = |b: bool| -> u32 {
            MF_STRING | if b { MF_CHECKED } else { MF_UNCHECKED }
        };

        let items: &[(u32, usize, &str)] = &[
            (flag(enabled), CMD_TOGGLE_ENABLE, "Bật Tiếng Việt Nam Bộ (Alt+Z)"),
            (MF_SEPARATOR, 0, ""),
            (flag(cfg.qu_to_w), CMD_RULE_QU_W, "Thay qu -> w (quá -> wá)"),
            (flag(cfg.v_to_d), CMD_RULE_V_D, "Thay v -> d (về -> dề)"),
            (flag(cfg.oi_hat_to_ui), CMD_RULE_OI_UI, "Thay ôi -> ui (tôi -> tui)"),
            (flag(cfg.om_hat_to_um), CMD_RULE_OM_UM, "Thay ôm -> um (hôm -> hum)"),
            (flag(cfg.a_hat_to_breve), CMD_RULE_A_BREVE, "Thay â -> ă (nhất -> nhắc)"),
            (flag(cfg.y_to_i), CMD_RULE_Y_I, "Thay y giữa/cuối -> i (lý -> lí, hay -> hai)"),
            (flag(cfg.double_mid_vowels), CMD_RULE_DOUBLE_MID, "Nhân đôi â, ê, o, ô giữa chữ (con -> coong)"),
            (flag(cfg.final_n_to_ng), CMD_RULE_N_NG, "Âm cuối n -> ng (bạn -> bạng)"),
            (flag(cfg.nga_to_hoi), CMD_RULE_NGA_HOI, "Dấu ngã -> dấu hỏi (cũ -> củ)"),
            (flag(cfg.final_t_to_c), CMD_RULE_T_C, "Âm cuối t -> c (mát -> mác)"),
            (MF_SEPARATOR, 0, ""),
            (flag(cfg.final_nh_to_n), CMD_RULE_NH_N, "Mở rộng: nh -> n (mình -> mìn)"),
            (flag(cfg.final_ch_to_t), CMD_RULE_CH_T, "Mở rộng: ch -> t (lịch -> lịt)"),
            (flag(cfg.tr_to_ch), CMD_RULE_TR_CH, "Mở rộng: tr -> ch (trời -> chời)"),
            (MF_SEPARATOR, 0, ""),
            (MF_STRING, CMD_EXIT, "Thoát NamboIME"),
        ];

        for &(flags, id, label) in items {
            if flags == MF_SEPARATOR {
                AppendMenuW(menu, MF_SEPARATOR, 0, null());
            } else {
                let w = to_wide(label);
                AppendMenuW(menu, flags, id, w.as_ptr());
            }
        }

        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);
        TrackPopupMenu(menu, TPM_RIGHTALIGN | TPM_BOTTOMALIGN, pt.x, pt.y, 0, hwnd, null());
        DestroyMenu(menu);
    }
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    match msg {
        WM_TRAYICON => {
            let mouse_msg = (l_param & 0xFFFF) as u32;
            if mouse_msg == WM_LBUTTONUP {
                let enabled = ENGINE.with(|e| {
                    let mut eng = e.borrow_mut();
                    eng.enabled = !eng.enabled;
                    eng.reset();
                    eng.enabled
                });
                update_tray_tooltip(hwnd, enabled);
            } else if mouse_msg == WM_RBUTTONUP {
                show_tray_menu(hwnd);
            }
            0
        }
        WM_COMMAND => {
            let cmd = w_param & 0xFFFF;
            match cmd {
                CMD_TOGGLE_ENABLE => {
                    let enabled = ENGINE.with(|e| {
                        let mut eng = e.borrow_mut();
                        eng.enabled = !eng.enabled;
                        eng.reset();
                        eng.enabled
                    });
                    update_tray_tooltip(hwnd, enabled);
                }
                CMD_RULE_QU_W => ENGINE.with(|e| e.borrow_mut().dialect.qu_to_w ^= true),
                CMD_RULE_N_NG => ENGINE.with(|e| e.borrow_mut().dialect.final_n_to_ng ^= true),
                CMD_RULE_NGA_HOI => ENGINE.with(|e| e.borrow_mut().dialect.nga_to_hoi ^= true),
                CMD_RULE_T_C => ENGINE.with(|e| e.borrow_mut().dialect.final_t_to_c ^= true),
                CMD_RULE_NH_N => ENGINE.with(|e| e.borrow_mut().dialect.final_nh_to_n ^= true),
                CMD_RULE_CH_T => ENGINE.with(|e| e.borrow_mut().dialect.final_ch_to_t ^= true),
                CMD_RULE_V_D => ENGINE.with(|e| e.borrow_mut().dialect.v_to_d ^= true),
                CMD_RULE_TR_CH => ENGINE.with(|e| e.borrow_mut().dialect.tr_to_ch ^= true),
                CMD_RULE_OI_UI => ENGINE.with(|e| e.borrow_mut().dialect.oi_hat_to_ui ^= true),
                CMD_RULE_OM_UM => ENGINE.with(|e| e.borrow_mut().dialect.om_hat_to_um ^= true),
                CMD_RULE_A_BREVE => ENGINE.with(|e| e.borrow_mut().dialect.a_hat_to_breve ^= true),
                CMD_RULE_Y_I => ENGINE.with(|e| e.borrow_mut().dialect.y_to_i ^= true),
                CMD_RULE_DOUBLE_MID => ENGINE.with(|e| e.borrow_mut().dialect.double_mid_vowels ^= true),
                CMD_EXIT => {
                    PostQuitMessage(0);
                }
                _ => {}
            }
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, w_param, l_param),
    }
}

/// Start the global Windows IME hook + system tray icon and block on the message loop.
pub fn run_windows_ime() -> Result<(), String> {
    unsafe {
        let hinstance = GetModuleHandleW(null());
        let class_name = to_wide("NamboIMEWindowClass");
        let win_title = to_wide("NamboIME");

        let wc = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: LoadIconW(0, IDI_APPLICATION as *const u16),
            hCursor: 0,
            hbrBackground: 0,
            lpszMenuName: null(),
            lpszClassName: class_name.as_ptr(),
        };

        if RegisterClassW(&wc) == 0 {
            return Err("Failed to register window class".to_string());
        }

        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            win_title.as_ptr(),
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            hinstance,
            null(),
        );
        if hwnd == 0 {
            return Err("Failed to create hidden IME window".to_string());
        }
        TRAY_HWND.with(|h| *h.borrow_mut() = hwnd);

        let mut nid: NOTIFYICONDATAW = zeroed();
        nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = hwnd;
        nid.uID = 1;
        nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        nid.uCallbackMessage = WM_TRAYICON;
        nid.hIcon = LoadIconW(0, IDI_APPLICATION as *const u16);
        let tip = to_wide("NamboIME - Tiếng Việt Nam Bộ (BẬT) [Alt+Z]");
        let len = tip.len().min(nid.szTip.len());
        nid.szTip[..len].copy_from_slice(&tip[..len]);
        Shell_NotifyIconW(NIM_ADD, &nid);

        let hook = SetWindowsHookExW(WH_KEYBOARD_LL, keyboard_hook_proc, hinstance, 0);
        if hook == 0 {
            Shell_NotifyIconW(NIM_DELETE, &nid);
            return Err("Failed to install WH_KEYBOARD_LL keyboard hook".to_string());
        }

        println!("NamboIME đang chạy ở khay hệ thống (System Tray)!");
        println!(" - Nhấn Alt + Z để BẬT/TẮT gõ tiếng Việt Nam Bộ.");
        println!(" - Nhấp chuột phải vào biểu tượng NamboIME ở khay hệ thống để bật/tắt từng quy tắc hoặc Thoát.");

        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        UnhookWindowsHookEx(hook);
        Shell_NotifyIconW(NIM_DELETE, &nid);
    }
    Ok(())
}
