//! Excel's serial numbers and ISO texts as dates, times and durations, the way
//! openpyxl reads them: from marker-rs.

use std::fmt::{self, Display, Formatter};

const DAY_US: i64 = 86_400_000_000;

/// A point in time or a duration. Shown as Python's `str()` does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Moment {
    /// The days since 1970-01-01 and the microseconds of the day.
    DateTime(i64, i64),
    Date(i64),
    Time(i64),
    /// In microseconds.
    Duration(i128),
}

impl Moment {
    /// The same without its time, if that is midnight.
    pub fn short(self) -> Self {
        if let Self::DateTime(days, 0) = self { Self::Date(days) } else { self }
    }
}

impl Display for Moment {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let date = |days| {
            let (y, m, d) = civil_from_days(days);
            format!("{y:04}-{m:02}-{d:02}")
        };
        match *self {
            Self::DateTime(days, us) => write!(f, "{} {}", date(days), clock(us)),
            Self::Date(days) => f.write_str(&date(days)),
            Self::Time(us) => f.write_str(&clock(us)),
            Self::Duration(us) => f.write_str(&duration(us)),
        }
    }
}

/// The days before a workbook's day 0, from the year 1.
#[derive(Clone, Copy, PartialEq)]
pub enum Epoch {
    Windows,
    Mac,
}

/// Days since 1970-01-01 of a date.
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let year = y.rem_euclid(400);
    let day = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    era * 146_097 + year * 365 + year / 4 - year / 100 + day - 719_468
}

/// The date of a number of days since 1970-01-01.
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day = z.rem_euclid(146_097);
    let year = (day - day / 1460 + day / 36_524 - day / 146_096) / 365;
    let rest = day - (365 * year + year / 4 - year / 100);
    let m = (5 * rest + 2) / 153;
    let d = rest - (153 * m + 2) / 5 + 1;
    let m = if m < 10 { m + 3 } else { m - 9 };
    (year + era * 400 + i64::from(m <= 2), m, d)
}

fn clock(us: i64) -> String {
    let (s, us) = (us / 1_000_000, us % 1_000_000);
    let clock = format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60);
    if us == 0 { clock } else { format!("{clock}.{us:06}") }
}

/// A date and time, if the year is one Python has.
fn date_time(days: i64, us: i64) -> Option<Moment> {
    (1..=9999).contains(&civil_from_days(days).0).then_some(Moment::DateTime(days, us))
}

/// `from_excel(value)`; `None` if it is out of range.
pub fn from_serial(value: f64, epoch: Epoch) -> Option<Moment> {
    if !value.is_finite() {
        return None;
    }
    let mut day = value.div_euclid(1.0);
    let fraction = value.rem_euclid(1.0);
    let ms = (fraction * 86_400.0 * 1000.0).round_ties_even() as i64;
    let (extra, us) = (ms / 86_400_000, ms % 86_400_000 * 1000);
    if (0.0..1.0).contains(&value) && extra == 0 {
        return Some(Moment::Time(us));
    }
    if value > 0.0 && value < 60.0 && epoch == Epoch::Windows {
        day += 1.0;
    }
    if day.abs() > 999_999_999.0 {
        return None;
    }
    let start = match epoch {
        Epoch::Windows => days_from_civil(1899, 12, 30),
        Epoch::Mac => days_from_civil(1904, 1, 1),
    };
    date_time(start + day as i64 + extra, us)
}

/// `str(timedelta)`.
fn duration(us: i128) -> String {
    let day_us = i128::from(DAY_US);
    let (days, us) = (us.div_euclid(day_us), us.rem_euclid(day_us) as i64);
    let clock = clock(us);
    let clock = clock.strip_prefix('0').unwrap_or(&clock);
    match days {
        0 => clock.to_string(),
        1 | -1 => format!("{days} day, {clock}"),
        _ => format!("{days} days, {clock}"),
    }
}

/// `timedelta(days=value)` in microseconds.
fn microseconds(value: f64) -> Option<i128> {
    if value.is_nan() || value.abs() > 999_999_999.0 {
        return None;
    }
    let part = value.fract() * DAY_US as f64;
    let mut us = value.trunc() as i128 * i128::from(DAY_US) + part.trunc() as i128;
    let rest = part.fract();
    us += if rest.abs() == 0.5 {
        // To the even one of the two neighbours.
        if us % 2 == 0 { 0 } else { rest.signum() as i128 }
    } else {
        rest.round() as i128
    };
    Some(us)
}

/// The date and time that is a number of days after the start of 1899-12-31 or
/// 1904-01-01, without parts of a second.
pub fn after(value: f64, epoch: Epoch) -> Option<Date> {
    let start = match epoch {
        Epoch::Windows => days_from_civil(1899, 12, 31),
        Epoch::Mac => days_from_civil(1904, 1, 1),
    };
    let us = microseconds(value)?;
    let day_us = i128::from(DAY_US);
    let (year, month, day) = civil_from_days(start + us.div_euclid(day_us) as i64);
    let clock = clock((us.rem_euclid(day_us) as i64) / 1_000_000 * 1_000_000);
    (1..=9999).contains(&year).then(|| Date { day: format!("{year}-{month:02}-{day:02}"), clock })
}

/// A date as `2024-01-31`, and a time as `23:59:59`.
pub struct Date {
    pub day: String,
    pub clock: String,
}

/// `from_excel(value, timedelta=True)`.
pub fn duration_from_serial(value: f64) -> Option<Moment> {
    let mut us = microseconds(value)?;
    if us.rem_euclid(1_000_000) != 0 {
        let small = us.rem_euclid(1_000_000);
        us = us - small + ((small as f64 / 1000.0).round_ties_even() * 1000.0) as i128;
    }
    Some(Moment::Duration(us))
}

/// `from_ISO8601(text)`; `None` if Python has no such time.
pub fn from_iso(text: &str) -> Option<Moment> {
    let moment = pyext::re!(r"^((\d{4})-(\d{2})-(\d{2}))?T?((\d{2}):(\d{2})(:(\d{2})(\.\d{1,3})?)?)?Z?");
    if let Some(m) = moment.captures(text).filter(|m| m.get(1).or(m.get(5)).is_some()) {
        let number = |i| m.get(i).and_then(|m| pyext::parse_int(m.as_str())).unwrap_or(0);
        let [y, month, d] = [2, 3, 4].map(number);
        let [hour, minute, second] = [6, 7, 9].map(number);
        let fraction = m.get(10).and_then(|m| pyext::parse_float(m.as_str())).unwrap_or(0.0);
        if hour > 23 || minute > 59 || second > 59 {
            return None;
        }
        let us = (hour * 3600 + minute * 60 + second) * 1_000_000 + (fraction * 1e6) as i64;
        if m.get(1).is_none() {
            return Some(Moment::Time(us));
        }
        let days = days_from_civil(y, month, d);
        if y < 1 || !(1..=12).contains(&month) || civil_from_days(days) != (y, month, d) {
            return None;
        }
        return Some(if m.get(5).is_some() { Moment::DateTime(days, us) } else { Moment::Date(days) });
    }
    let m = pyext::re!(r"^PT((\d+)H)?((\d+)M)?((\d+(\.\d{1,3})?)S)?").captures(text)?;
    if [1, 3, 5].iter().all(|i| m.get(*i).is_none()) {
        return None;
    }
    let part = |i| m.get(i).and_then(|m| pyext::parse_float(m.as_str())).unwrap_or(0.0);
    let us = part(2) * 3.6e9 + part(4) * 6e7 + part(6) * 1e6;
    Some(Moment::Duration(us.round_ties_even() as i128))
}

/// Whether a number format shows dates or times.
pub fn is_date_format(format: &str) -> bool {
    let format = format.split(';').next().unwrap_or_default();
    let mut previous = ' ';
    let mut chars = format.chars();
    // What is in quotes or square brackets does not count, except for
    // hours, minutes and seconds in square brackets.
    while let Some(c) = chars.next() {
        let rest = chars.as_str();
        if c == '"'
            && let Some(end) = rest.find('"')
        {
            chars = rest[end + 1..].chars();
            continue;
        }
        if c == '['
            && let Some(end) = rest.find(']')
            && !["h", "hh", "m", "mm", "s", "ss"].contains(&&rest[..end])
        {
            chars = rest[end + 1..].chars();
            continue;
        }
        if "dmhysDMHYS".contains(c) && !matches!(previous, '_' | '\\') {
            return true;
        }
        previous = c;
    }
    false
}

/// Whether a number format shows a duration, like `[h]:mm`.
pub fn is_duration_format(format: &str) -> bool {
    let format = format.split(';').next().unwrap_or_default().to_lowercase();
    ["[h]", "[hh]", "[m]", "[mm]", "[s]", "[ss]"].iter().any(|p| format.contains(p))
}

/// The number formats that need no definition and show dates or times.
pub fn is_date_id(id: i64) -> bool {
    (14..=22).contains(&id) || (45..=47).contains(&id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serials() {
        let at = |v| from_serial(v, Epoch::Windows).unwrap().to_string();
        assert_eq!(at(1.0), "1900-01-01 00:00:00");
        assert_eq!(at(43831.75), "2020-01-01 18:00:00");
        assert_eq!(at(0.5), "12:00:00");
        assert_eq!(at(43831.123456), "2020-01-01 02:57:46.598000");
        assert_eq!(from_serial(3e6, Epoch::Windows), None);
        assert_eq!(from_serial(0.0, Epoch::Mac).unwrap().to_string(), "00:00:00");
        assert_eq!(duration_from_serial(1.5).unwrap().to_string(), "1 day, 12:00:00");
        assert_eq!(duration_from_serial(-0.25).unwrap().to_string(), "-1 day, 18:00:00");
    }

    #[test]
    fn iso_texts() {
        assert_eq!(from_iso("2020-02-29").unwrap().to_string(), "2020-02-29");
        assert_eq!(from_iso("2020-02-29T10:20:30.5Z").unwrap().to_string(), "2020-02-29 10:20:30.500000");
        assert_eq!(from_iso("10:20").unwrap().to_string(), "10:20:00");
        assert_eq!(from_iso("PT26H3M").unwrap().to_string(), "1 day, 2:03:00");
        assert_eq!(from_iso("2020-02-30"), None);
    }

    #[test]
    fn formats() {
        assert!(is_date_format("[$-409]d-mmm"));
        assert!(!is_date_format("0.00\"days\""));
        assert!(!is_date_format("0_d"));
        assert!(is_date_format("[h]:mm"));
        assert!(!is_date_format("[Red]0"));
    }
}
