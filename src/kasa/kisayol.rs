//! Kısayol yazımı: "Control+Alt+K", "F9", "MouseBack". Eski sürümle aynı biçim.
const DEGISTIRICI: [&str; 4] = ["Command", "Control", "Alt", "Shift"];
const YASAK: [&str; 6] = ["Escape", "Enter", "Tab", "Space", "Backspace", "Delete"];
const TUSLAR: &[(&str, &str)] = &[
    ("esc", "Escape"), ("escape", "Escape"), ("return", "Enter"), ("enter", "Enter"), ("space", "Space"), ("spacebar", "Space"),
    ("tab", "Tab"), ("backspace", "Backspace"), ("delete", "Delete"), ("del", "Delete"), ("insert", "Insert"), ("ins", "Insert"),
    ("home", "Home"), ("end", "End"), ("pageup", "PageUp"), ("pagedown", "PageDown"), ("up", "Up"), ("down", "Down"),
    ("left", "Left"), ("right", "Right"), ("arrowup", "Up"), ("arrowdown", "Down"), ("arrowleft", "Left"), ("arrowright", "Right"),
    ("capslock", "Capslock"), ("numlock", "Numlock"), ("scrolllock", "Scrolllock"), ("printscreen", "PrintScreen"),
    ("comma", "Comma"), (",", "Comma"), ("period", "Period"), (".", "Period"), ("slash", "Slash"), ("/", "Slash"),
    ("backslash", "Backslash"), ("\\", "Backslash"), ("minus", "Minus"), ("-", "Minus"), ("equal", "Equal"), ("=", "Equal"),
    ("semicolon", "Semicolon"), (";", "Semicolon"), ("quote", "Quote"), ("'", "Quote"), ("backquote", "Backquote"), ("`", "Backquote"),
    ("bracketleft", "BracketLeft"), ("[", "BracketLeft"), ("bracketright", "BracketRight"), ("]", "BracketRight"),
];
const FARE: &[(&str, &str)] = &[
    ("mousemiddle", "MouseMiddle"), ("middlemouse", "MouseMiddle"), ("middleclick", "MouseMiddle"), ("mouse3", "MouseMiddle"), ("button1", "MouseMiddle"),
    ("mouseback", "MouseBack"), ("backmouse", "MouseBack"), ("backbutton", "MouseBack"), ("mouse4", "MouseBack"), ("button3", "MouseBack"),
    ("mouseforward", "MouseForward"), ("forwardmouse", "MouseForward"), ("forwardbutton", "MouseForward"), ("mouse5", "MouseForward"), ("button4", "MouseForward"),
];

fn bul(t: &'static [(&'static str, &'static str)], k: &str) -> Option<&'static str> {
    t.iter().find(|x| x.0 == k).map(|x| x.1)
}
fn tus(p: &str) -> Option<String> {
    let k: String = p.to_lowercase().split_whitespace().collect();
    if let Some(n) = k.strip_prefix('f').filter(|n| !n.starts_with('0')).and_then(|n| n.parse::<u8>().ok()) {
        return (1..=24).contains(&n).then(|| format!("F{n}"));
    }
    if k.len() == 1 && k.as_bytes()[0].is_ascii_alphanumeric() {
        return Some(k.to_uppercase());
    }
    bul(TUSLAR, &k).map(str::to_string)
}

/// Boş metin için `Some("")`, geçersiz kısayol için `None`.
pub fn coz(s: &str) -> Option<String> {
    let s = s.trim();
    if s.is_empty() {
        return Some(String::new());
    }
    let sikisik: String = s.to_lowercase().chars().filter(|c| !c.is_whitespace() && !"+_-".contains(*c)).collect();
    if let Some(f) = bul(FARE, &sikisik) {
        return Some(f.into());
    }
    let (mut var, mut son) = ([false; 4], None);
    for p in s.replace(['(', ')'], "").split('+').map(str::trim).filter(|p| !p.is_empty()) {
        let k: String = p.to_lowercase().split_whitespace().collect();
        let d = match k.as_str() {
            "cmd" | "command" | "meta" | "super" => 0,
            "ctrl" | "control" => 1,
            "alt" | "option" => 2,
            "shift" => 3,
            _ if son.is_some() => return None,
            _ => {
                son = Some(tus(p)?);
                continue;
            }
        };
        var[d] = true;
    }
    let son = son.filter(|t| !YASAK.contains(&t.as_str()))?;
    let mut c: Vec<&str> = (0..4).filter(|i| var[*i]).map(|i| DEGISTIRICI[i]).collect();
    c.push(&son);
    Some(c.join("+"))
}

pub fn fare_mi(s: &str) -> bool {
    s.starts_with("Mouse")
}
/// Pencereyi açan genel kısayol: değiştirici tuş ya da tek başına F tuşu ister.
pub fn genel_olur(s: &str) -> bool {
    !fare_mi(s) && (s.contains('+') || s.strip_prefix('F').is_some_and(|n| n.parse::<u8>().is_ok()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kisayollar() {
        let c = |s| coz(s);
        assert_eq!(c("shift + ctrl+k").unwrap(), "Control+Shift+K");
        assert_eq!(c("f12").unwrap(), "F12");
        assert_eq!(c("Mouse4").unwrap(), "MouseBack");
        assert_eq!(c("F").unwrap(), "F");
        assert_eq!(c("alt+,").unwrap(), "Alt+Comma");
        assert_eq!(c("").unwrap(), "");
        for k in ["Ctrl+Enter", "a+b", "ctrl", "F25", "ş", "Escape"] {
            assert!(c(k).is_none(), "{k}");
        }
        assert!(genel_olur("F9") && genel_olur("Control+K") && !genel_olur("F") && !genel_olur("K"));
    }
}
