//! Files that hold other files.

mod office;
pub mod ole;
pub mod path;
mod zip;

pub use office::{Kind as OfficeKind, check as check_office};
pub use zip::{Entry, Writer, Zip};

/// Why a file, or something in it, cannot be used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// It is more than any document should need.
    Limit(String),
    /// Its parts do not fit together.
    Corrupted(String),
    /// It can be opened, but not used for this reason.
    Unusable(String),
    /// Something in it was packed wrongly. Python stops at this where it goes
    /// on after the others.
    Packing(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (Self::Limit(why) | Self::Corrupted(why) | Self::Unusable(why) | Self::Packing(why)) = self;
        f.write_str(why)
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

/// Checks the list of a package against limits before anything is read: the
/// names, the packing and the sizes.
pub fn check_entries(package: &Zip, max_entry: u64, max_total: u64, max_count: usize) -> Result<()> {
    let refuse = |why: String| Err(Error::Unusable(why));
    if package.entries.len() > max_count {
        return refuse("the package has too many members".into());
    }
    let mut total = 0u64;
    let mut names = std::collections::HashSet::new();
    for entry in &package.entries {
        let name = &entry.name;
        total = total.saturating_add(entry.size);
        if !path::is_safe(name) || !names.insert(name) {
            return refuse(format!("the member {name:?} has no usable name"));
        }
        if entry.is_encrypted() || !entry.is_common() {
            return refuse(format!("the member {name:?} cannot be read"));
        }
        if entry.size > max_entry || total > max_total {
            return refuse(format!("the member {name:?} makes the package too large"));
        }
    }
    Ok(())
}

/// Reads whole numbers from the start of `data`.
fn u16_at(data: &[u8], at: usize) -> u64 {
    data.get(at..at + 2).map_or(0, |b| u64::from(u16::from_le_bytes([b[0], b[1]])))
}

fn u32_at(data: &[u8], at: usize) -> u64 {
    u16_at(data, at) | u16_at(data, at + 2) << 16
}

fn u64_at(data: &[u8], at: usize) -> u64 {
    u32_at(data, at) | u32_at(data, at + 4) << 32
}
