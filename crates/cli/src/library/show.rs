//! Tables and boxes for the terminal, as `rich` sets them.

use std::fmt::Write as _;
use std::io::IsTerminal;

use unicode_width::UnicodeWidthStr;

/// Something to print.
pub enum Show {
    Text(String),
    Table(Table),
    Box { title: String, text: String },
}

impl From<String> for Show {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

impl From<Table> for Show {
    fn from(table: Table) -> Self {
        Self::Table(table)
    }
}

/// Codes of the terminal.
pub const DIM: &str = "2";
pub const RED: &str = "31";
const GREEN: &str = "32";
const CYAN: &str = "36";

/// How a column is set.
#[derive(Clone, Default)]
pub struct Column {
    title: String,
    color: &'static str,
    is_right: bool,
    /// Its cells are never broken.
    is_whole: bool,
    /// Its cells lose their start if they are too long.
    is_cut: bool,
}

impl Column {
    pub fn new(title: String) -> Self {
        Self { title, ..Self::default() }
    }

    pub fn cyan(self) -> Self {
        Self { color: CYAN, ..self }
    }

    pub fn green(self) -> Self {
        Self { color: GREEN, ..self }
    }

    pub fn red(self) -> Self {
        Self { color: RED, ..self }
    }

    pub fn dim(self) -> Self {
        Self { color: DIM, ..self }
    }

    pub fn right(self) -> Self {
        Self { is_right: true, ..self }
    }

    pub fn whole(self) -> Self {
        Self { is_whole: true, ..self }
    }

    pub fn cut(self) -> Self {
        Self { is_cut: true, ..self }
    }
}

pub struct Table {
    title: String,
    columns: Vec<Column>,
    has_header: bool,
    /// Whether it is as wide as the terminal.
    is_wide: bool,
    rows: Vec<Vec<String>>,
}

/// Where something is printed.
#[derive(Clone, Copy)]
pub struct Screen {
    is_terminal: bool,
    width: usize,
}

impl Screen {
    fn new(is_terminal: bool) -> Self {
        let given = std::env::var("COLUMNS").ok().and_then(|text| text.parse().ok());
        Self { is_terminal, width: given.or_else(terminal_width).unwrap_or(80) }
    }

    pub fn output() -> Self {
        Self::new(std::io::stdout().is_terminal())
    }

    pub fn errors() -> Self {
        Self::new(std::io::stderr().is_terminal())
    }

    /// One that has this many columns.
    pub fn fixed(width: usize) -> Self {
        Self { is_terminal: false, width }
    }

    /// A text in a colour, if the terminal has any.
    pub fn colored(&self, text: &str, color: &str) -> String {
        if self.is_terminal && !color.is_empty() && !text.is_empty() && std::env::var_os("NO_COLOR").is_none() {
            format!("\x1b[{color}m{text}\x1b[0m")
        } else {
            text.into()
        }
    }

    /// Breaks a text between words.
    pub fn wrapped(&self, text: &str) -> Vec<String> {
        wrapped(text, self.width)
    }
}

#[cfg(unix)]
fn terminal_width() -> Option<usize> {
    [0, 1, 2].into_iter().find_map(|file| {
        let mut size = std::mem::MaybeUninit::<libc::winsize>::zeroed();
        // SAFETY: the pointer is valid for what is written, and zeroes are a
        // valid size.
        let (result, size) = unsafe { (libc::ioctl(file, libc::TIOCGWINSZ, size.as_mut_ptr()), size.assume_init()) };
        (result == 0 && size.ws_col > 0).then_some(size.ws_col.into())
    })
}

#[cfg(windows)]
fn terminal_width() -> Option<usize> {
    use windows_sys::Win32::System::Console::{
        CONSOLE_SCREEN_BUFFER_INFO, GetConsoleScreenBufferInfo, GetStdHandle, STD_ERROR_HANDLE, STD_OUTPUT_HANDLE,
    };
    [STD_OUTPUT_HANDLE, STD_ERROR_HANDLE].into_iter().find_map(|which| {
        // SAFETY: the pointer is valid for what is written, and zeroes are valid.
        // A handle that is no console is refused.
        let window = unsafe {
            let mut about: CONSOLE_SCREEN_BUFFER_INFO = std::mem::zeroed();
            (GetConsoleScreenBufferInfo(GetStdHandle(which), &mut about) != 0).then_some(about.srWindow)
        }?;
        usize::try_from(window.Right - window.Left + 1).ok()
    })
}

/// Divides a word that is wider than a line.
fn divided(word: &str, width: usize) -> Vec<String> {
    let mut parts = vec![String::new()];
    let mut used = 0;
    for c in word.chars() {
        let own = c.to_string().width();
        if used + own > width && used > 0 {
            parts.push(String::new());
            used = 0;
        }
        used += own;
        parts.last_mut().expect("there is one").push(c);
    }
    parts
}

fn wrapped(text: &str, width: usize) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.split('\n') {
        let mut current = String::new();
        // Each word with the spaces after it, and the first with those before
        let mut words: Vec<&str> = Vec::new();
        let mut start = 0;
        let mut has_word = false;
        for (at, c) in line.char_indices() {
            if !c.is_whitespace() {
                if has_word && line[..at].ends_with(char::is_whitespace) {
                    words.push(&line[start..at]);
                    start = at;
                }
                has_word = true;
            }
        }
        words.push(&line[start..]);
        for word in words {
            let own = word.trim_end().width();
            if current.width() + own <= width {
                current += word;
            } else if own > width {
                if !current.is_empty() {
                    out.push(std::mem::take(&mut current));
                }
                let mut parts = divided(word, width);
                current = parts.pop().unwrap_or_default();
                out.append(&mut parts);
            } else {
                if !current.is_empty() {
                    out.push(std::mem::take(&mut current));
                }
                current = word.into();
            }
        }
        out.push(current);
    }
    out.iter().map(|line| line.trim_end().into()).collect()
}

/// The end of a path, after a mark that there is more.
fn shortened(path: &str, width: usize) -> String {
    if path.width() <= width {
        return path.into();
    }
    let mut left = width.saturating_sub(1);
    let mut start = path.len();
    for (at, c) in path.char_indices().rev() {
        let own = c.to_string().width();
        if own > left {
            break;
        }
        left -= own;
        start = at;
    }
    format!("…{}", &path[start..])
}

impl Table {
    pub fn new(title: String, columns: Vec<Column>) -> Self {
        Self { title, columns, has_header: true, is_wide: false, rows: Vec::new() }
    }

    /// Names and values without a header.
    pub fn pairs(title: String) -> Self {
        let columns = vec![Column::default().cyan().whole(), Column::default().green()];
        Self { has_header: false, ..Self::new(title, columns) }
    }

    /// Names and numbers without a header.
    pub fn counts(title: String) -> Self {
        let columns = vec![Column::default().cyan().whole(), Column::default().green().right().whole()];
        Self { has_header: false, ..Self::new(title, columns) }
    }

    pub fn wide(self) -> Self {
        Self { is_wide: true, ..self }
    }

    pub fn add(&mut self, cells: impl Into<Vec<String>>) {
        self.rows.push(cells.into());
    }

    pub fn pair(&mut self, name: String, value: impl ToString) {
        self.add([name, value.to_string()]);
    }

    fn widths(&self, most: usize) -> Vec<usize> {
        let widest = |text: &str| text.split('\n').map(UnicodeWidthStr::width).max().unwrap_or(0);
        let mut widths: Vec<usize> = Vec::new();
        for (at, column) in self.columns.iter().enumerate() {
            let cells = self.rows.iter().map(|row| widest(&row[at])).max().unwrap_or(0);
            let header = if self.has_header { widest(&column.title) } else { 0 };
            widths.push(cells.max(header));
        }
        let gaps = 2 * self.columns.len().saturating_sub(1);
        while widths.iter().sum::<usize>() + gaps > most {
            let can_shrink = |at: &usize| !self.columns[*at].is_whole && widths[*at] > 1;
            let Some(widest) = (0..widths.len()).filter(can_shrink).max_by_key(|at| widths[*at]) else { break };
            widths[widest] -= 1;
        }
        widths
    }

    fn lines(&self, screen: Screen) -> String {
        let most = if screen.is_terminal { screen.width } else { usize::MAX };
        let widths = self.widths(most);
        let own = widths.iter().sum::<usize>() + 2 * widths.len().saturating_sub(1);
        let width = if self.is_wide { own.max(screen.width) } else { own };
        let mut out = String::new();
        if !self.title.is_empty() {
            for line in wrapped(&self.title, width.max(1)) {
                let _ = writeln!(out, "{}", screen.colored(&line, "3"));
            }
        }
        let mut write = |cells: &[&str], is_header: bool| {
            let cells: Vec<Vec<String>> = (cells.iter().zip(&self.columns).zip(&widths))
                .map(|((cell, column), width)| match column {
                    _ if column.is_whole && !is_header || !screen.is_terminal => {
                        cell.split('\n').map(Into::into).collect()
                    }
                    _ if column.is_cut && !is_header => vec![shortened(cell, *width)],
                    _ => wrapped(cell, (*width).max(1)),
                })
                .collect();
            for at in 0..cells.iter().map(Vec::len).max().unwrap_or(0) {
                let mut line = String::new();
                for ((cell, column), width) in cells.iter().zip(&self.columns).zip(&widths) {
                    let text = cell.get(at).map_or("", String::as_str);
                    let space = " ".repeat(width.saturating_sub(text.width()));
                    let text = screen.colored(text, if is_header { "1" } else { column.color });
                    line += &if column.is_right { space + &text } else { text + &space };
                    line += "  ";
                }
                let _ = writeln!(out, "{}", line.trim_end());
            }
        };
        if self.has_header {
            write(&self.columns.iter().map(|column| column.title.as_str()).collect::<Vec<_>>(), true);
        }
        for row in &self.rows {
            write(&row.iter().map(String::as_str).collect::<Vec<_>>(), false);
        }
        out
    }
}

fn boxed(title: &str, text: &str, screen: Screen) -> String {
    let title = format!(" {title} ");
    let space = screen.width.saturating_sub(4 + title.width());
    let (left, right) = ("─".repeat(space / 2), "─".repeat(space - space / 2));
    let mut out = screen.colored(&format!("╭─{left}{title}{right}─╮"), DIM) + "\n";
    let inner = screen.width.saturating_sub(4).max(1);
    let side = screen.colored("│", DIM);
    for line in wrapped(text, inner) {
        let space = " ".repeat(inner.saturating_sub(line.width()));
        let _ = writeln!(out, "{side} {line}{space} {side}");
    }
    let line = "─".repeat(screen.width.saturating_sub(2));
    out + &screen.colored(&format!("╰{line}╯"), DIM) + "\n"
}

impl Show {
    pub fn print(&self) {
        let screen = Screen::output();
        match self {
            Self::Text(text) => println!("{text}"),
            Self::Table(table) => print!("{}", table.lines(screen)),
            Self::Box { title, text } => print!("{}", boxed(title, text, screen)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_in_lines() {
        assert_eq!(wrapped("Parses (1 total)", 8), ["Parses", "(1", "total)"]);
        assert_eq!(wrapped("a bcdefgh  i\n", 3), ["a", "bcd", "efg", "h", "i", ""]);
        assert_eq!(shortened("/a/bc/d", 4), "…c/d");
    }

    #[test]
    fn tables() {
        let columns = vec![Column::new("ID".into()).right(), Column::new("Path".into())];
        let mut table = Table::new("All of them".into(), columns);
        table.add(["1".into(), "/a".into()]);
        table.add(["200".into(), "/long/path".into()]);
        let plain = Screen { is_terminal: false, width: 80 };
        assert_eq!(table.lines(plain), "All of them\n ID  Path\n  1  /a\n200  /long/path\n");
    }
}
