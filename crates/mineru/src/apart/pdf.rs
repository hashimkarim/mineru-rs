//! Small tasks with a PDF, done in a process of their own like conversions.

use blocks::document::Properties;
use cores::Content;
use pdfdoc::Document;

use super::{Held, Task, ask, is_possible};
use crate::error::Result;
use crate::pdf::Stop;
use crate::properties;

/// The same in this process.
pub(super) mod here {
    use super::*;

    pub fn count(data: Content) -> Result<usize> {
        Ok(Document::open(data)?.page_count())
    }

    pub fn properties(data: Content) -> Result<Properties> {
        Ok(properties::read(&Document::open(data)?))
    }

    pub fn divide(data: Content, long: &paginate::Options) -> Result<Option<(Vec<u8>, String)>> {
        let division = paginate::divide_long_pages(&Document::open(data)?, None, long)?;
        Ok(division.map(|division| (division.pdf, division.plan.to_string())))
    }
}

/// The number of pages.
pub fn count(file: Held) -> Result<usize> {
    if is_possible() { ask(&Task::Count, file, None, &Stop::default()) } else { here::count(file.content()?) }
}

/// What the file says about itself.
pub fn properties(file: Held) -> Result<Properties> {
    if is_possible() { ask(&Task::Properties, file, None, &Stop::default()) } else { here::properties(file.content()?) }
}

/// The file with its long pages divided, and the plan of that. `None` if there
/// are no such pages.
pub fn divide(file: Held, long: &paginate::Options) -> Result<Option<(Vec<u8>, String)>> {
    if is_possible() {
        ask(&Task::Divide(long.clone()), file, None, &Stop::default())
    } else {
        here::divide(file.content()?, long)
    }
}
