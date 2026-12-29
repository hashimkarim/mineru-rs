//! Reads the options of a command line.

use std::ffi::{OsStr, OsString};
use std::fmt;
use std::ops::Deref;
use std::path::PathBuf;

use crate::{End, misuse};

/// An option by its spellings, and whether a value follows it.
pub struct Opt {
    pub names: &'static [&'static str],
    pub has_value: bool,
}

/// Something that was given. Names of files need not be text.
#[derive(Debug, Default, PartialEq)]
pub struct Word {
    /// The same with a sign for what is no text.
    shown: String,
    own: OsString,
}

impl Word {
    pub fn new(own: &OsStr) -> Self {
        Self { shown: own.to_string_lossy().into_owned(), own: own.into() }
    }

    /// The file or folder that this names.
    pub fn path(&self) -> PathBuf {
        self.own.to_str().map_or_else(|| self.own.clone().into(), config::expand)
    }
}

impl fmt::Display for Word {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(self)
    }
}

impl Deref for Word {
    type Target = str;

    fn deref(&self) -> &str {
        &self.shown
    }
}

/// A part of a name, from after or up to a piece of text.
pub fn part(bytes: &[u8]) -> &OsStr {
    // SAFETY: names may be cut where a piece of text begins or ends.
    unsafe { OsStr::from_encoded_bytes_unchecked(bytes) }
}

/// Options that were given, by their last spelling, and what is no option.
#[derive(Debug, Default, PartialEq)]
pub struct Args {
    options: Vec<(&'static str, Word)>,
    pub rest: Vec<Word>,
}

impl Args {
    pub fn read(words: &[impl AsRef<OsStr>], known: &[Opt]) -> Result<Args, End> {
        let find = |name: &str| {
            let option = known.iter().find(|o| o.names.contains(&name));
            option.ok_or_else(|| misuse(format!("No such option: {name}")))
        };
        let mut out = Args::default();
        let mut words = words.iter();
        while let Some(given) = words.next() {
            let given = given.as_ref();
            // What an option holds after its name, if it holds that at all.
            let word = &*given.to_string_lossy();
            let after = |name: usize| {
                let own = given.as_encoded_bytes().get(name..).unwrap_or_default();
                Word { shown: String::from_utf8_lossy(own).into_owned(), own: part(own).into() }
            };
            if word == "--" {
                out.rest.extend(words.by_ref().map(|word| Word::new(word.as_ref())));
            } else if word.starts_with("--") {
                let (name, has_value) = word.split_once('=').map_or((word, false), |(name, _)| (name, true));
                // From here on the name is text, and as long as it is shown.
                let option = find(name)?;
                let value = has_value.then(|| after(name.len() + 1));
                let value = match (option.has_value, value) {
                    (true, Some(value)) => value,
                    (true, None) => {
                        let next = words.next();
                        Word::new(
                            next.ok_or_else(|| misuse(format!("Option '{name}' requires an argument.")))?.as_ref(),
                        )
                    }
                    (false, None) => Word::default(),
                    (false, Some(_)) => return Err(misuse(format!("Option '{name}' does not take a value."))),
                };
                out.put(option, value);
            } else if word.starts_with('-') && word.len() > 1 {
                // `-v`, `-vo out` and `-oout`
                for (at, letter) in word.char_indices().skip(1) {
                    let name = format!("-{letter}");
                    let option = find(&name)?;
                    if !option.has_value {
                        out.put(option, Word::default());
                        continue;
                    }
                    let own = after(at + letter.len_utf8());
                    let value = if own.is_empty() {
                        let next = words.next();
                        Word::new(
                            next.ok_or_else(|| misuse(format!("Option '{name}' requires an argument.")))?.as_ref(),
                        )
                    } else {
                        own
                    };
                    out.put(option, value);
                    break;
                }
            } else {
                out.rest.push(Word::new(given));
            }
        }
        Ok(out)
    }

    fn put(&mut self, option: &Opt, value: Word) {
        self.options.push((option.names[option.names.len() - 1], value));
    }

    /// The value given last.
    pub fn value(&self, name: &str) -> Option<&str> {
        self.word(name).map(|value| &**value)
    }

    pub fn word(&self, name: &str) -> Option<&Word> {
        self.options.iter().rev().find(|(n, _)| *n == name).map(|(_, value)| value)
    }

    /// All values that were given, in their order.
    pub fn values(&self, name: &str) -> impl Iterator<Item = &str> {
        self.options.iter().filter(move |(n, _)| *n == name).map(|(_, value)| &**value)
    }

    /// Which of some options was given last.
    pub fn last(&self, names: &[&str]) -> Option<&'static str> {
        self.options.iter().rev().map(|(name, _)| *name).find(|name| names.contains(name))
    }

    pub fn has(&self, name: &str) -> bool {
        self.value(name).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KNOWN: &[Opt] =
        &[Opt { names: &["-o", "--output"], has_value: true }, Opt { names: &["-v", "--verbose"], has_value: false }];

    #[test]
    fn spellings_of_options() {
        for words in
            [&["a", "-o", "x", "-v"][..], &["-vox", "a"], &["--output=x", "a", "--verbose"], &["-ox", "-v", "a"]]
        {
            let args = Args::read(words, KNOWN).unwrap();
            assert_eq!(
                (args.value("--output"), args.has("--verbose"), args.rest.iter().map(|word| &**word).collect()),
                (Some("x"), true, vec!["a"])
            );
        }
        assert_eq!(&*Args::read(&["--", "-v"], KNOWN).unwrap().rest[0], "-v");
    }

    #[cfg(unix)]
    #[test]
    fn names_that_are_no_text() {
        use std::os::unix::ffi::OsStrExt;
        let odd = OsStr::from_bytes(b"b\xe9");
        let args = Args::read(&[odd, "-o".as_ref(), odd], KNOWN).unwrap();
        assert_eq!([args.rest[0].path(), args.word("--output").unwrap().path()], [odd, odd]);
        assert_eq!(Args::read(&[OsStr::from_bytes(b"-ob\xe9")], KNOWN).unwrap().word("--output").unwrap().path(), odd);
    }

    #[test]
    fn mistakes() {
        for words in [&["-o"][..], &["--no"], &["--verbose=1"], &["-x"]] {
            assert!(Args::read(words, KNOWN).is_err(), "{words:?}");
        }
    }
}
