//! Reads the objects of a PDF file: what MinerU's reference takes from pypdf
//! where PDFium has no call for it, such as resources, structure trees and
//! embedded fonts. Pages, text and rendering come from PDFium.

pub mod build;
mod crypt;
mod file;
mod filters;
mod lexer;
mod object;
mod strings;
mod write;

pub use file::{File, Page};
pub use lexer::{Lexer, Token};
pub use object::{Dict, Id, Object, Stream};
pub use strings::text;
pub use write::write;

/// The operators of a content stream with their operands. An inline
/// image is one `BI` without its data.
pub fn operations(data: &[u8], mut each: impl FnMut(&[u8], Vec<Object>)) {
    let mut lexer = Lexer::new(data, 0);
    let mut operands = Vec::new();
    while let Some(token) = lexer.token(false) {
        match token {
            Token::Object(object) => operands.push(object),
            Token::Word(word) if word == b"BI" => {
                while let Some(token) = lexer.token(false) {
                    if matches!(token, Token::Word(word) if word == b"ID") {
                        break;
                    }
                }
                skip_image(&mut lexer);
                operands.clear();
                each(b"BI", Vec::new());
            }
            Token::Word(word) => each(&word, std::mem::take(&mut operands)),
        }
    }
}

/// Goes past the `EI` that ends an inline image.
fn skip_image(lexer: &mut Lexer) {
    let data = lexer.data;
    let mut at = lexer.at + 1;
    while at + 2 <= data.len() {
        let after = data.get(at + 2).is_none_or(|b| lexer::white(*b));
        if &data[at..at + 2] == b"EI" && lexer::white(data[at - 1]) && after {
            // The data itself may hold the same letters.
            let next = &data[at + 2..(at + 22).min(data.len())];
            if next.iter().all(|b| lexer::white(*b) || (0x20..0x7F).contains(b)) {
                lexer.at = at + 2;
                return;
            }
        }
        at += 1;
    }
    lexer.at = data.len();
}
