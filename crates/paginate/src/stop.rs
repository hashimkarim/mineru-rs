//! Why a page of a PDF file is not divided in some way.

use crate::Error;

#[derive(Debug)]
pub enum Stop {
    /// The page has something that this way cannot do. Another may.
    Unsupported(&'static str),
    /// How much the page needs cannot be told, so that it is left alone.
    Unmeasured(&'static str),
    /// A value is missing or not of its kind.
    Broken,
    Fatal(Error),
}

pub type Step<T> = std::result::Result<T, Stop>;

impl From<Error> for Stop {
    fn from(e: Error) -> Self {
        Stop::Fatal(e)
    }
}

pub fn unsupported<T>(why: &'static str) -> Step<T> {
    Err(Stop::Unsupported(why))
}

pub fn unmeasured<T>(why: &'static str) -> Step<T> {
    Err(Stop::Unmeasured(why))
}

pub fn limit<T>(why: &str) -> Step<T> {
    Err(Stop::Fatal(Error::Limit(why.into())))
}

pub fn invalid<T>(why: &str) -> Step<T> {
    Err(Stop::Fatal(Error::Invalid(why.into())))
}
