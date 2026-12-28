//! Colours as ReportLab reads them.

/// Red, green and blue from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color(pub [f64; 3]);

impl Color {
    pub const fn hex(value: u32) -> Color {
        let [_, red, green, blue] = value.to_be_bytes();
        Color([red as f64 / 255.0, green as f64 / 255.0, blue as f64 / 255.0])
    }

    /// A name, a number such as `#0b6fc2`, or `rgb(…)`.
    pub fn read(text: &str) -> Option<Color> {
        if let Some(found) = pyext::re!(r"^\s*rgb\(([^/()]*)\)\s*$").captures(text) {
            return function(&found[1]);
        }
        let name = text.to_lowercase();
        let mut lines = include_str!("data/colors.tsv").lines().map(|line| line.split('\t'));
        let named = lines.find_map(|mut fields| if fields.next() == Some(&name) { fields.next() } else { None });
        let text = named.unwrap_or(text);
        if let Some(numbers) = text.strip_prefix(['(', '[']).and_then(|rest| rest.strip_suffix([')', ']'])) {
            return numbers_between(numbers.split(','));
        }
        if named.is_none() && text.contains(',') {
            return numbers_between(text.split(','));
        }
        let (digits, radix) = match text.strip_prefix('#').or(text.strip_prefix("0x")) {
            Some(digits) => (digits, 16),
            None => (text, 10),
        };
        i64::from_str_radix(pyext::strip(digits), radix).ok().map(|value| Color::hex((value & 0xff_ffff) as u32))
    }
}

/// Three numbers from 0 to 1.
fn numbers_between<'a>(numbers: impl Iterator<Item = &'a str>) -> Option<Color> {
    let numbers: Vec<f64> = numbers.map(pyext::parse_float).collect::<Option<_>>()?;
    let numbers: [f64; 3] = numbers.try_into().ok()?;
    numbers.iter().all(|value| (0.0..=1.0).contains(value)).then_some(Color(numbers))
}

/// The arguments of `rgb(…)`: parts of 255, of 1 if there is a point, or percents.
fn function(arguments: &str) -> Option<Color> {
    let parts: Vec<&str> =
        if arguments.contains(',') { arguments.split(',').collect() } else { pyext::split_ws(arguments).collect() };
    let has_point = arguments.contains('.') && !arguments.contains('%');
    let value = |text: &&str| {
        let text = pyext::strip(text);
        if let Some(percent) = text.strip_suffix('%') {
            let value = pyext::parse_float(percent)?;
            return (0.0..=100.0).contains(&value).then(|| (value / 100.0 * 255.0 + 0.5).trunc() / 255.0);
        }
        let value = pyext::parse_float(text)?;
        let (most, value) = if has_point { (1.0, value) } else { (255.0, value) };
        (0.0..=most).contains(&value).then(|| if has_point { value } else { value.trunc() / 255.0 })
    };
    parts.iter().map(value).collect::<Option<Vec<f64>>>()?.try_into().ok().map(Color)
}
