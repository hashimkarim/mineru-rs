//! Texts for people, in English or Chinese: the port of `utils/i18n.py`.

use std::collections::HashMap;
use std::sync::LazyLock;

/// The language of the first variable that asks for one, or `None`.
fn is_chinese(variable: impl Fn(&str) -> Option<String>) -> Option<bool> {
    for name in ["MINERU_LANG", "LC_ALL", "LC_MESSAGES", "LANG"] {
        let text = variable(name).unwrap_or_default();
        let text = text.trim().split('@').next().unwrap_or_default();
        let (language, encoding) = text.split_once('.').unwrap_or((text, ""));
        match language.trim().to_lowercase().as_str() {
            "" => {}
            // `C.UTF-8` is set for the encoding alone.
            "c" | "posix" if !encoding.is_empty() => {}
            language => return Some(language.starts_with("zh")),
        }
    }
    None
}

/// Whether the system itself is in Chinese, where a terminal does not say it.
#[cfg(windows)]
fn has_chinese_system() -> bool {
    // SAFETY: has no conditions.
    let language = unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() };
    // The lower bits are the language, the others where it is spoken.
    language & 0x3ff == 4
}

#[cfg(target_os = "macos")]
fn has_chinese_system() -> bool {
    use std::ffi::{c_char, c_long, c_void};
    /// `kCFStringEncodingUTF8`
    const TEXT: u32 = 0x0800_0100;
    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFLocaleCopyCurrent() -> *const c_void;
        fn CFLocaleGetIdentifier(locale: *const c_void) -> *const c_void;
        fn CFStringGetCString(text: *const c_void, to: *mut c_char, size: c_long, encoding: u32) -> u8;
        fn CFRelease(object: *const c_void);
    }
    let mut name = [0u8; 256];
    // SAFETY: the name belongs to the locale, which is released after its use,
    // and the call gets the size of the buffer.
    unsafe {
        let locale = CFLocaleCopyCurrent();
        if locale.is_null() {
            return false;
        }
        let own = CFLocaleGetIdentifier(locale);
        let is_told = !own.is_null() && CFStringGetCString(own, name.as_mut_ptr().cast(), 256, TEXT) != 0;
        CFRelease(locale);
        is_told && name.to_ascii_lowercase().starts_with(b"zh")
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
fn has_chinese_system() -> bool {
    false
}

/// The Chinese texts, if they are wanted.
static CHINESE: LazyLock<Option<HashMap<String, String>>> = LazyLock::new(|| {
    is_chinese(|name| std::env::var(name).ok())
        .unwrap_or_else(has_chinese_system)
        .then(|| serde_json::from_str(include_str!("../assets/zh.json")).expect("the table is right"))
});

/// A text in the language of the user, with values in the place of their
/// names in braces.
pub fn told(text: &str, values: &[(&str, &str)]) -> String {
    let text = CHINESE.as_ref().and_then(|table| table.get(text)).map_or(text, String::as_str);
    fill(text, values)
}

/// What a help text says of an option, by the table: `[default: …]` and what
/// else stands in brackets at its end stays.
fn told_note(table: &HashMap<String, String>, note: &str) -> Option<String> {
    let whole = |note: &str| table.get(note).or_else(|| table.get(note.strip_suffix('.')?)).cloned();
    whole(note).or_else(|| {
        let (note, bracket) = note.rsplit_once(" [")?;
        Some(format!("{} [{bracket}", whole(note)?))
    })
}

/// A help text in the language of the user.
pub fn help(text: &str) -> String {
    CHINESE.as_ref().map_or_else(|| text.into(), |table| translated(text, table))
}

/// Puts each note into the other language, whose lines are not broken.
fn translated(text: &str, table: &HashMap<String, String>) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = String::new();
    let mut at = 0;
    while at < lines.len() {
        // `  --name TEXT  What it is for,` or `  What the command does`
        let line = lines[at];
        let start = line
            .strip_prefix("  ")
            .map(|rest| if rest.starts_with(' ') { 0 } else { rest.rfind("  ").map_or(2, |gap| gap + 4) });
        let Some(start) = start.filter(|start| *start > 0) else {
            out += line;
            out += "\n";
            at += 1;
            continue;
        };
        let goes_on = |line: &&&str| {
            let indent = line.len() - line.trim_start().len();
            !line.is_empty() && indent == start && (start > 2 || !line.trim_start().starts_with('-'))
        };
        let more = lines[at + 1..].iter().take_while(goes_on).count();
        let note: Vec<&str> = lines[at..=at + more].iter().map(|line| line[start..].trim_end()).collect();
        match told_note(table, &note.join(" ")) {
            Some(note) => out += &format!("{}{note}\n", &line[..start]),
            None => out.extend(lines[at..=at + more].iter().map(|line| format!("{line}\n"))),
        }
        at += more + 1;
    }
    out
}

fn fill(text: &str, values: &[(&str, &str)]) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('{') {
        out += before;
        let value = after.split_once('}').and_then(|(name, after)| {
            let value = values.iter().find(|value| value.0 == name)?;
            Some((value.1, after))
        });
        (out, rest) = match value {
            Some((value, after)) => (out + value, after),
            None => (out + "{", after),
        };
    }
    out + rest
}

/// `say!("Written to {path}", path)`
macro_rules! say {
    ($text:expr $(, $name:ident $(= $value:expr)?)* $(,)?) => {
        $crate::say::told($text, &[$((stringify!($name), &$crate::say::say!(@value $name $(= $value)?).to_string())),*])
    };
    (@value $name:ident) => { $name };
    (@value $name:ident = $value:expr) => { $value };
}
pub(crate) use say;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn languages() {
        let is_chinese = |values: &[(&str, &str)]| {
            super::is_chinese(|name| values.iter().find(|value| value.0 == name).map(|value| value.1.to_string()))
        };
        let [yes, no] = [Some(true), Some(false)];
        assert_eq!(is_chinese(&[("LANG", "zh_CN.UTF-8")]), yes);
        assert_eq!(is_chinese(&[("MINERU_LANG", "zh"), ("LC_ALL", "en_US")]), yes);
        assert_eq!(is_chinese(&[("LC_ALL", "C.UTF-8"), ("LANG", "zh_TW")]), yes);
        assert_eq!(is_chinese(&[("LC_ALL", "C"), ("LANG", "zh_TW")]), no);
        assert_eq!([is_chinese(&[]), is_chinese(&[("LC_ALL", "C.UTF-8")])], [None, None]);
    }

    #[test]
    fn help_texts() {
        let table = [("Reads files or folders.", "读取"), ("Where to", "到哪"), ("It ends", "结束")];
        let table = table.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
        let text = "Usage: x\n\n  Reads files or\n  folders.\n\nOptions:\n  -o A  Where\n        to [default: b]\n  -p    New\n  -q    It ends.\n";
        let expected = "Usage: x\n\n  读取\n\nOptions:\n  -o A  到哪 [default: b]\n  -p    New\n  -q    结束\n";
        assert_eq!(translated(text, &table), expected);
    }

    #[test]
    fn values_in_texts() {
        assert_eq!(fill("{a} and {b} {c}", &[("a", "{b}"), ("b", "2")]), "{b} and 2 {c}");
    }
}
