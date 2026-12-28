//! How the items of lists are counted.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Marker {
    Decimal,
    Roman { is_upper: bool },
    Letter { is_upper: bool },
    Bullet,
    Nothing,
}

impl Marker {
    /// The one that Word has this number for.
    pub fn numbered(format: i64) -> Option<Self> {
        Some(match format {
            0 => Self::Decimal,
            1 | 2 => Self::Roman { is_upper: format == 1 },
            3 | 4 => Self::Letter { is_upper: format == 3 },
            23 => Self::Bullet,
            255 => Self::Nothing,
            _ => return None,
        })
    }

    pub fn is_ordered(self) -> bool {
        !matches!(self, Self::Bullet | Self::Nothing)
    }

    pub fn show(self, value: i64) -> String {
        let (upper, is_upper) = match self {
            Self::Roman { is_upper } => (roman(value), is_upper),
            Self::Letter { is_upper } => (letters(value), is_upper),
            _ => return value.to_string(),
        };
        if is_upper { upper } else { upper.to_lowercase() }
    }
}

fn roman(value: i64) -> String {
    if value < 1 {
        return value.to_string();
    }
    let signs = [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut out = String::new();
    let mut rest = value;
    for (number, sign) in signs {
        while rest >= number {
            out += sign;
            rest -= number;
        }
    }
    out
}

fn letters(value: i64) -> String {
    if value <= 0 {
        return value.to_string();
    }
    let mut out = Vec::new();
    let mut rest = value;
    while rest > 0 {
        out.push(char::from(b'A' + ((rest - 1) % 26) as u8));
        rest = (rest - 1) / 26;
    }
    out.iter().rev().collect()
}
