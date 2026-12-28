//! Days as dates.

/// Days since 1970-01-01 of a date.
pub fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let year = y.rem_euclid(400);
    let day = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    era * 146_097 + year * 365 + year / 4 - year / 100 + day - 719_468
}

/// The date of a number of days since 1970-01-01.
pub fn civil_from_days(days: i64) -> (i64, i64, i64) {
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

/// A time in UTC.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Time {
    pub year: i64,
    pub month: i64,
    pub day: i64,
    pub hour: i64,
    pub minute: i64,
    pub second: i64,
}

impl Time {
    /// The time this many seconds after the start of 1970.
    pub fn from_unix(seconds: i64) -> Self {
        let (days, rest) = (seconds.div_euclid(86_400), seconds.rem_euclid(86_400));
        let (year, month, day) = civil_from_days(days);
        Self { year, month, day, hour: rest / 3600, minute: rest / 60 % 60, second: rest % 60 }
    }

    pub fn now() -> Self {
        let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        Self::from_unix(since.map_or(0, |since| since.as_secs() as i64))
    }

    /// Reads a time as ISO 8601 writes it, `2026-01-31T10:20:30+08:00`. One
    /// without a zone is taken as it is.
    pub fn read(text: &str) -> Option<Self> {
        let found = crate::re!(
            r"^(\d{4})-(\d\d)-(\d\d)(?:[T ](\d\d):(\d\d)(?::(\d\d)(?:[.,]\d+)?)?)?(?:Z|([+-])(\d\d):?(\d\d))?$"
        )
        .captures(text)?;
        let number = |at: usize| found.get(at).map_or(Some(0), |part| part.as_str().parse::<i64>().ok());
        let days = days_from_civil(number(1)?, number(2)?, number(3)?);
        let (hour, minute, second) = (number(4)?, number(5)?, number(6)?);
        if civil_from_days(days) != (number(1)?, number(2)?, number(3)?) || hour > 23 || minute > 59 || second > 59 {
            return None;
        }
        let zone = (number(8)? * 60 + number(9)?) * 60;
        let zone = if found.get(7).is_some_and(|sign| sign.as_str() == "-") { -zone } else { zone };
        Some(Self::from_unix(days * 86_400 + hour * 3600 + minute * 60 + second - zone))
    }
}

/// `2020-01-02T03:04:05Z`
impl std::fmt::Display for Time {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self { year, month, day, hour, minute, second } = self;
        write!(f, "{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times() {
        assert_eq!(Time::from_unix(0).to_string(), "1970-01-01T00:00:00Z");
        assert_eq!(Time::from_unix(1_582_934_400).to_string(), "2020-02-29T00:00:00Z");
        assert_eq!(Time::from_unix(-1).to_string(), "1969-12-31T23:59:59Z");
        for (text, wanted) in [
            ("2026-01-01T01:20:30.5+08:00", "2025-12-31T17:20:30Z"),
            ("2026-02-28 23:59-00:01", "2026-03-01T00:00:00Z"),
            ("2026-01-01", "2026-01-01T00:00:00Z"),
            ("2026-01-01T00:00:00Z", "2026-01-01T00:00:00Z"),
        ] {
            assert_eq!(Time::read(text).unwrap().to_string(), wanted);
        }
        assert!(["", "2026-02-30", "soon", "2026-01-01T25:00"].iter().all(|text| Time::read(text).is_none()));
    }
}
