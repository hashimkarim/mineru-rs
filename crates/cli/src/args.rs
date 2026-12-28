//! Reads the options of a command line.

use mineru::error::Result;

use crate::usage;

/// An option by its spellings, and whether a value follows it.
pub struct Opt {
    pub names: &'static [&'static str],
    pub has_value: bool,
}

/// Options that were given, by their last spelling, and what is no option.
#[derive(Debug, Default, PartialEq)]
pub struct Args {
    options: Vec<(&'static str, String)>,
    pub rest: Vec<String>,
}

impl Args {
    pub fn read(words: &[&str], known: &[Opt]) -> Result<Args> {
        let find = |name: &str| {
            let option = known.iter().find(|o| o.names.contains(&name));
            option.ok_or_else(|| usage(format!("No such option: {name}")))
        };
        let mut out = Args::default();
        let mut words = words.iter();
        while let Some(&word) = words.next() {
            if word == "--" {
                out.rest.extend(words.by_ref().map(|w| w.to_string()));
            } else if word.starts_with("--") {
                let (name, value) = word.split_once('=').map_or((word, None), |(name, value)| (name, Some(value)));
                let option = find(name)?;
                let value = match (option.has_value, value) {
                    (true, Some(value)) => value,
                    (true, None) => {
                        words.next().ok_or_else(|| usage(format!("Option '{name}' requires an argument.")))?
                    }
                    (false, None) => "",
                    (false, Some(_)) => return Err(usage(format!("Option '{name}' does not take a value."))),
                };
                out.put(option, value);
            } else if word.starts_with('-') && word.len() > 1 {
                // `-v`, `-vo out` and `-oout`
                for (at, letter) in word.char_indices().skip(1) {
                    let name = format!("-{letter}");
                    let option = find(&name)?;
                    if !option.has_value {
                        out.put(option, "");
                        continue;
                    }
                    let own = &word[at + letter.len_utf8()..];
                    let value = if own.is_empty() {
                        words.next().ok_or_else(|| usage(format!("Option '{name}' requires an argument.")))?
                    } else {
                        own
                    };
                    out.put(option, value);
                    break;
                }
            } else {
                out.rest.push(word.to_string());
            }
        }
        Ok(out)
    }

    fn put(&mut self, option: &Opt, value: &str) {
        self.options.push((option.names[option.names.len() - 1], value.to_string()));
    }

    /// The value given last.
    pub fn value(&self, name: &str) -> Option<&str> {
        self.options.iter().rev().find(|(n, _)| *n == name).map(|(_, value)| value.as_str())
    }

    /// All values that were given, in their order.
    pub fn values(&self, name: &str) -> impl Iterator<Item = &str> {
        self.options.iter().filter(move |(n, _)| *n == name).map(|(_, value)| value.as_str())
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
                (args.value("--output"), args.has("--verbose"), &args.rest[..]),
                (Some("x"), true, &["a".into()][..])
            );
        }
        assert_eq!(Args::read(&["--", "-v"], KNOWN).unwrap().rest, ["-v"]);
        for words in [&["-o"][..], &["--no"], &["--verbose=1"], &["-x"]] {
            assert!(Args::read(words, KNOWN).is_err(), "{words:?}");
        }
    }
}
