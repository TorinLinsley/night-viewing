// 快捷键的解析与文本化
pub const M_ALT: u32 = 0x0001;
pub const M_CTRL: u32 = 0x0002;
pub const M_SHIFT: u32 = 0x0004;
pub const M_WIN: u32 = 0x0008;

pub fn key_name(vk: u32) -> String {
    let s = match vk {
        0x26 => "↑".to_string(),
        0x28 => "↓".to_string(),
        0x25 => "←".to_string(),
        0x27 => "→".to_string(),
        0x21 => "PageUp".to_string(),
        0x22 => "PageDown".to_string(),
        0x24 => "Home".to_string(),
        0x23 => "End".to_string(),
        0x2D => "Insert".to_string(),
        0x2E => "Delete".to_string(),
        0x20 => "Space".to_string(),
        0x09 => "Tab".to_string(),
        0x0D => "Enter".to_string(),
        0x08 => "Backspace".to_string(),
        0x13 => "Pause".to_string(),
        0x2C => "PrintScreen".to_string(),
        0x10 => "Shift".to_string(),
        0x11 => "Ctrl".to_string(),
        0x12 => "Alt".to_string(),
        0x5B => "Win".to_string(),
        v if (0x30..=0x39).contains(&v) => ((b'0' + (v - 0x30) as u8) as char).to_string(),
        v if (0x41..=0x5A).contains(&v) => ((b'A' + (v - 0x41) as u8) as char).to_string(),
        v if (0x60..=0x69).contains(&v) => format!("Num{}", v - 0x60),
        v if v == 0x6A => "Num*".to_string(),
        v if v == 0x6B => "Num+".to_string(),
        v if v == 0x6D => "Num-".to_string(),
        v if v == 0x6E => "Num.".to_string(),
        v if v == 0x6F => "Num/".to_string(),
        v if v == 0x14 => "CapsLock".to_string(),
        v if v == 0x90 => "NumLock".to_string(),
        v if v == 0x91 => "ScrollLock".to_string(),
        v if (0x70..=0x87).contains(&v) => format!("F{}", v - 0x6F),
        v if v == 0xBA => ";".to_string(),
        v if v == 0xBB => "=".to_string(),
        v if v == 0xBC => ",".to_string(),
        v if v == 0xBD => "-".to_string(),
        v if v == 0xBE => ".".to_string(),
        v if v == 0xBF => "/".to_string(),
        v if v == 0xC0 => "`".to_string(),
        v if v == 0xDB => "[".to_string(),
        v if v == 0xDC => "\\".to_string(),
        v if v == 0xDD => "]".to_string(),
        v if v == 0xDE => "'".to_string(),
        v => format!("0x{v:02X}"),
    };
    s
}

pub fn parse(spec: &str) -> Option<(u32, u32)> {
    let mut mods = 0u32;
    let mut vk = None;
    for part in spec.split('+') {
        let p = part.trim();
        if p.is_empty() {
            continue;
        }
        let low = p.to_ascii_lowercase();
        match low.as_str() {
            "ctrl" | "control" => mods |= M_CTRL,
            "alt" => mods |= M_ALT,
            "shift" => mods |= M_SHIFT,
            "win" | "super" | "meta" => mods |= M_WIN,
            _ => vk = vk_from(&low),
        }
    }
    let key = vk?;
    if mods == 0 {
        return None;
    }
    Some((mods, key))
}

fn vk_from(low: &str) -> Option<u32> {
    let v = match low {
        "up" | "↑" => 0x26,
        "down" | "↓" => 0x28,
        "left" | "←" => 0x25,
        "right" | "→" => 0x27,
        "pageup" | "pgup" => 0x21,
        "pagedown" | "pgdn" => 0x22,
        "home" => 0x24,
        "end" => 0x23,
        "insert" | "ins" => 0x2D,
        "delete" | "del" => 0x2E,
        "space" => 0x20,
        "tab" => 0x09,
        "enter" | "return" => 0x0D,
        "backspace" => 0x08,
        "pause" => 0x13,
        "printscreen" => 0x2C,
        ";" => 0xBA,
        "=" => 0xBB,
        "," => 0xBC,
        "-" => 0xBD,
        "." => 0xBE,
        "/" => 0xBF,
        "`" => 0xC0,
        "[" => 0xDB,
        "\\" => 0xDC,
        "]" => 0xDD,
        "'" => 0xDE,
        other => {
            let chars: Vec<char> = other.chars().collect();
            if chars.len() == 1 {
                let c = chars[0];
                if c.is_ascii_digit() {
                    return Some(0x30 + (c as u32 - '0' as u32));
                }
                if c.is_ascii_alphabetic() {
                    return Some(0x41 + (c.to_ascii_uppercase() as u32 - 'A' as u32));
                }
            }
            if let Some(hex) = other.strip_prefix("0x") {
                if let Ok(v) = u32::from_str_radix(hex, 16) {
                    if (0x08..=0xFE).contains(&v) {
                        return Some(v);
                    }
                }
            }
            if let Some(num) = other.strip_prefix("num") {
                let v = match num {
                    "0" => Some(0x60u32),
                    "1" => Some(0x61),
                    "2" => Some(0x62),
                    "3" => Some(0x63),
                    "4" => Some(0x64),
                    "5" => Some(0x65),
                    "6" => Some(0x66),
                    "7" => Some(0x67),
                    "8" => Some(0x68),
                    "9" => Some(0x69),
                    "*" => Some(0x6A),
                    "+" => Some(0x6B),
                    "-" => Some(0x6D),
                    "." => Some(0x6E),
                    "/" => Some(0x6F),
                    _ => None,
                };
                if v.is_some() {
                    return v;
                }
            }
            let named = match other {
                "capslock" => Some(0x14u32),
                "numlock" => Some(0x90),
                "scrolllock" => Some(0x91),
                _ => None,
            };
            if named.is_some() {
                return named;
            }
            if let Some(num) = other.strip_prefix('f') {
                if let Ok(n) = num.parse::<u32>() {
                    if (1..=24).contains(&n) {
                        return Some(0x6F + n);
                    }
                }
            }
            return None;
        }
    };
    Some(v)
}

pub fn format(mods: u32, vk: u32) -> String {
    let mut out = String::new();
    if mods & M_CTRL != 0 {
        out.push_str("Ctrl+");
    }
    if mods & M_ALT != 0 {
        out.push_str("Alt+");
    }
    if mods & M_SHIFT != 0 {
        out.push_str("Shift+");
    }
    if mods & M_WIN != 0 {
        out.push_str("Win+");
    }
    out.push_str(&key_name(vk));
    out
}

pub const VK_SHIFT: u32 = 0x10;
pub const VK_CTRL: u32 = 0x11;
pub const VK_ALT: u32 = 0x12;
pub const VK_WIN: u32 = 0x5B;

pub fn canon(vk: u32) -> u32 {
    match vk {
        0xA0 | 0xA1 => VK_SHIFT,
        0xA2 | 0xA3 => VK_CTRL,
        0xA4 | 0xA5 => VK_ALT,
        0x5C => VK_WIN,
        v => v,
    }
}

pub fn is_mod(vk: u32) -> bool {
    matches!(canon(vk), VK_CTRL | VK_ALT | VK_SHIFT | VK_WIN)
}

pub fn parse_seq(spec: &str) -> Option<Vec<u32>> {
    let mut seq: Vec<u32> = Vec::new();
    for part in spec.split('+') {
        let p = part.trim();
        if p.is_empty() {
            continue;
        }
        let low = p.to_ascii_lowercase();
        let vk = match low.as_str() {
            "ctrl" | "control" => VK_CTRL,
            "alt" => VK_ALT,
            "shift" => VK_SHIFT,
            "win" | "super" | "meta" => VK_WIN,
            _ => vk_from(&low)?,
        };
        let c = canon(vk);
        if seq.last() != Some(&c) {
            seq.push(c);
        }
    }
    if seq.is_empty() {
        None
    } else {
        Some(seq)
    }
}

pub fn format_seq(seq: &[u32]) -> String {
    seq.iter()
        .map(|v| key_name(*v))
        .collect::<Vec<String>>()
        .join("+")
}

pub fn standard(spec: &str) -> Option<(u32, u32)> {
    let seq = parse_seq(spec)?;
    if seq.len() < 2 {
        return None;
    }
    let (last, head) = seq.split_last()?;
    if is_mod(*last) {
        return None;
    }
    let mut mods = 0u32;
    for v in head {
        mods |= match *v {
            VK_CTRL => M_CTRL,
            VK_ALT => M_ALT,
            VK_SHIFT => M_SHIFT,
            VK_WIN => M_WIN,
            _ => return None,
        };
    }
    Some((mods, *last))
}

pub fn normalize(spec: &str) -> String {
    match parse_seq(spec) {
        Some(seq) => format_seq(&seq),
        None => spec.to_string(),
    }
}
