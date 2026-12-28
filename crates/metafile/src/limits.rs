//! What a drawing may cost.

use crate::{Error, Result};

pub const MAX_SVG_BYTES: usize = 64 << 20;
pub const MAX_FILE_BYTES: usize = 128 << 20;
pub const MAX_RECORDS: usize = 1_000_000;
pub const MAX_POINTS_PER_RECORD: usize = 1_000_000;
const MAX_POINTS: usize = 5_000_000;
const MAX_COMMANDS: usize = 100_000;
pub const MAX_OBJECTS: usize = 65_536;
pub const MAX_STATES: usize = 64;
pub const MAX_CLIPS: usize = 64;
const MAX_ALL_CLIPS: usize = 100_000;
pub const MAX_SIDE: usize = 8_192;
pub const MAX_PIXELS: usize = 16_000_000;
pub const MAX_WORK: usize = 512_000_000;
pub const MAX_PICTURE_BYTES: usize = 128 << 20;
const MAX_FLAT_POINTS: usize = 5_000_000;

/// What has been used of the limits for a whole drawing.
#[derive(Default)]
pub struct Budget {
    points: usize,
    commands: usize,
    clips: usize,
    object_bytes: usize,
    picture_bytes: usize,
}

impl Budget {
    pub fn points(&mut self, count: usize) -> Result<()> {
        self.points += count;
        if count > MAX_POINTS_PER_RECORD || self.points > MAX_POINTS {
            return Err(Error::Limit("too many points"));
        }
        Ok(())
    }

    pub fn command(&mut self, clips: usize) -> Result<()> {
        self.commands += 1;
        self.clips += clips;
        if self.commands > MAX_COMMANDS || self.clips > MAX_ALL_CLIPS {
            return Err(Error::Limit("too many shapes"));
        }
        Ok(())
    }

    pub fn object_bytes(&mut self, count: usize) -> Result<()> {
        self.object_bytes += count;
        if self.object_bytes > MAX_FILE_BYTES { Err(Error::Limit("the objects are too large")) } else { Ok(()) }
    }

    pub fn picture_bytes(&mut self, count: usize) -> Result<()> {
        self.picture_bytes += count;
        if self.picture_bytes > MAX_PICTURE_BYTES { Err(Error::Limit("the pictures are too large")) } else { Ok(()) }
    }
}

/// How many points curves may still be divided into.
pub struct Flattening(usize);

impl Default for Flattening {
    fn default() -> Self {
        Self(MAX_FLAT_POINTS)
    }
}

impl Flattening {
    pub fn charge(&mut self) -> Result<()> {
        self.charge_all(1)
    }

    pub fn charge_all(&mut self, count: usize) -> Result<()> {
        self.0 = self.0.checked_sub(count).ok_or(Error::Limit("the curves have too many points"))?;
        Ok(())
    }
}
