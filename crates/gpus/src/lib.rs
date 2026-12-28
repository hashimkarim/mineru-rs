//! Which graphics cards this computer has. The system, Vulkan, ONNX Runtime
//! and the driver each have their own list, so this also tells which entries
//! are the same card: the port of `gpu.py`, `intel_gpu.py` and `vulkan.py`.

pub mod intel;
pub mod vulkan;

/// Who makes the cards, by their numbers on the PCI bus.
pub mod vendor {
    pub const INTEL: u32 = 0x8086;
    pub const NVIDIA: u32 = 0x10de;
    pub const AMD: u32 = 0x1002;

    /// The usual name of the three large ones.
    pub fn name(vendor: u32) -> Option<&'static str> {
        match vendor {
            INTEL => Some("Intel"),
            NVIDIA => Some("NVIDIA"),
            AMD => Some("AMD"),
            _ => None,
        }
    }
}

/// How a card belongs to its computer. The first are used first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Discrete,
    Integrated,
    Virtual,
    #[default]
    Unknown,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Discrete => "discrete",
            Kind::Integrated => "integrated",
            Kind::Virtual => "virtual",
            Kind::Unknown => "unknown",
        }
    }
}

/// A place on the PCI bus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    domain: u32,
    bus: u32,
    device: u32,
    function: u32,
}

impl Place {
    /// Reads `0000:2d:00.0`, with any number of zeros.
    fn read(text: &str) -> Option<Self> {
        let number = |text| u32::from_str_radix(text, 16).ok();
        let mut parts = text.split(':');
        let (domain, bus, rest) = (parts.next()?, parts.next()?, parts.next()?);
        let (device, function) = rest.split_once('.')?;
        let is_whole = parts.next().is_none();
        let place =
            Self { domain: number(domain)?, bus: number(bus)?, device: number(device)?, function: number(function)? };
        is_whole.then_some(place)
    }
}

/// What one list says about a card.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Identity {
    /// Who made it, and which of their models it is.
    pub model: Option<(u32, u32)>,
    pub place: Option<String>,
    pub name: Option<String>,
}

/// How sure it is that two entries are the same card, from the weakest.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Likeness {
    Name,
    Model,
    Place,
}

impl Identity {
    fn likeness(&self, other: &Self, by_name: bool) -> Option<Likeness> {
        let both_models = self.model.zip(other.model);
        if both_models.is_some_and(|(a, b)| a != b) {
            return None;
        }
        if let Some((a, b)) = self.place.as_deref().zip(other.place.as_deref()) {
            let is_same = match (Place::read(a), Place::read(b)) {
                (Some(a), Some(b)) => a == b,
                _ => a.eq_ignore_ascii_case(b),
            };
            return is_same.then_some(Likeness::Place);
        }
        if both_models.is_some() {
            return Some(Likeness::Model);
        }
        (by_name && self.name.is_some() && self.name == other.name).then_some(Likeness::Name)
    }

    /// Whether both may be the same card.
    pub fn matches(&self, other: &Self) -> bool {
        self.likeness(other, false).is_some()
    }

    /// The same, also if only the names tell.
    pub fn matches_by_name(&self, other: &Self) -> bool {
        self.likeness(other, true).is_some()
    }
}

/// For each entry of a list the one of another list that is the same card, if
/// there is no doubt.
pub fn pair(these: &[Identity], those: &[Identity], by_name: bool) -> Vec<Option<usize>> {
    let best = |one: &Identity| {
        let found: Vec<_> = those.iter().map(|other| one.likeness(other, by_name)).collect();
        let most = found.iter().max().copied().flatten();
        (0..those.len()).filter(|i| most.is_some() && found[*i] == most).collect()
    };
    let all: Vec<Vec<usize>> = these.iter().map(best).collect();
    let is_only = |at: &usize| all.iter().filter(|places| places.contains(at)).count() == 1;
    all.iter().map(|places| <[usize; 1]>::try_from(&places[..]).ok().map(|[at]| at).filter(is_only)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(model: Option<(u32, u32)>, place: Option<&str>, name: Option<&str>) -> Identity {
        Identity { model, place: place.map(String::from), name: name.map(String::from) }
    }

    #[test]
    fn places_count_most() {
        let (a, b) = (Some((1, 2)), Some((1, 3)));
        let driver = card(None, Some("00000000:2D:00.0"), Some("x"));
        assert!(driver.matches(&card(a, Some("0000:2d:00.0"), None)));
        assert!(!driver.matches(&card(a, Some("0000:2e:00.0"), Some("x"))));
        assert!(!card(a, None, None).matches(&card(b, None, None)));
        assert!(!card(None, None, Some("x")).matches(&card(a, None, Some("x"))));
        assert!(card(None, None, Some("x")).matches_by_name(&card(a, None, Some("x"))));
    }

    #[test]
    fn pairs_only_without_doubt() {
        let (a, b) = (Some((1, 2)), Some((1, 3)));
        let two = [card(a, Some("0000:01:00.0"), None), card(a, Some("0000:02:00.0"), None)];
        assert_eq!(pair(&[card(a, None, None)], &two, false), [None]);
        assert_eq!(pair(&[card(a, Some("0:2:0.0"), None), card(b, None, None)], &two, false), [Some(1), None]);
        // two that could be the same one
        assert_eq!(pair(&[card(a, None, None), card(a, None, None)], &two[..1], false), [None, None]);
        assert_eq!(pair(&[card(a, None, None)], &[], false), [None]);
    }
}
