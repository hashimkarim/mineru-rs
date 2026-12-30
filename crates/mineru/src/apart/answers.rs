//! Questions about models: how a process that reads a file asks them, and how
//! the one that has the models answers.

use std::path::PathBuf;

use vision::{Error, Result, elsewhere};
use vlm::{Engine, Request};
use wire::{Broken, bytes_of, value_of};

use crate::models::Models;

/// Where a file of the small models is, after it was fetched if need be.
const FILE: u8 = elsewhere::FREE;
/// Whether the models run on a graphics card.
const HAS_CARD: u8 = elsewhere::FREE + 1;
/// Whether there is a large model, and how it reads.
const READER: u8 = elsewhere::FREE + 2;
/// Something for the large model.
const READ: u8 = elsewhere::FREE + 3;
/// Whether PaddleOCR-VL is there.
const PADDLE: u8 = elsewhere::FREE + 4;
/// Something for it.
const READ_PADDLE: u8 = elsewhere::FREE + 5;

// These ask, and give `None` if the models are in this process.

pub fn file(path: &str) -> Option<Result<PathBuf>> {
    let found: Result<String> = elsewhere::ask(FILE, &String::from(path))?;
    Some(found.map(PathBuf::from))
}

pub fn has_card() -> Option<bool> {
    let known: Result<bool> = elsewhere::ask(HAS_CARD, &())?;
    Some(known.unwrap_or(false))
}

/// A model in the other process, by the kind of its questions.
pub struct Elsewhere(u8);

impl Engine for Elsewhere {
    fn answer(&self, requests: Vec<Request>) -> Result<Vec<String>> {
        elsewhere::ask(self.0, &requests).unwrap_or_else(|| Err(Broken.into()))
    }
}

pub fn reader() -> Option<Result<vlm::Reader>> {
    let writes_codes: Result<bool> = elsewhere::ask(READER, &())?;
    Some(writes_codes.map(|writes_codes| {
        let mut reader = vlm::Reader::new(Box::new(Elsewhere(READ)));
        reader.writes_codes = writes_codes;
        reader
    }))
}

pub fn paddle() -> Option<Result<Elsewhere>> {
    let is_there: Result<()> = elsewhere::ask(PADDLE, &())?;
    Some(is_there.map(|()| Elsewhere(READ_PADDLE)))
}

/// The answer to a question of another process.
pub fn answer(models: &Models, kind: u8, question: Vec<u8>) -> Result<Vec<u8>> {
    Ok(match kind {
        FILE => {
            let path: String = value_of(&question)?;
            bytes_of(&models.place(&path)?.to_string_lossy().into_owned())
        }
        HAS_CARD => bytes_of(&models.has_card()),
        READER => bytes_of(&models.reader()?.writes_codes),
        READ | READ_PADDLE => {
            let requests: Vec<Request> = value_of(&question)?;
            drop(question);
            let engine = if kind == READ { models.reader()?.engine.as_ref() } else { models.paddle()? };
            bytes_of(&engine.answer(requests)?)
        }
        PADDLE => bytes_of(&models.paddle().map(drop)?),
        kind if kind < elsewhere::FREE => return elsewhere::answer(kind, question),
        _ => return Err(Error::from(Broken)),
    })
}
