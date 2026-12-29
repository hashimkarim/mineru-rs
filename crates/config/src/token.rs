//! The secret of the document library, which is made at its first start.

use crate::update::{make_folder, make_private, place, protect_home, write_private};
use crate::{Loaded, Result, yaml};

/// Whether a text can be a secret: long enough, and nothing that a header
/// cannot have.
pub fn is_token(token: &str) -> bool {
    token.len() >= 32 && token.bytes().all(|b| b.is_ascii_alphanumeric() || b"._~+/=-".contains(&b))
}

fn new_token() -> Result<String> {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut bytes = [0; 43];
    getrandom::fill(&mut bytes).map_err(|e| e.to_string())?;
    Ok(bytes.iter().map(|byte| char::from(LETTERS[usize::from(byte % 64)])).collect())
}

/// Loads the settings for the library, and makes its secret if it has none.
pub fn load_for_library() -> Result<Loaded> {
    let loaded = Loaded::load()?;
    let failed = |e: std::io::Error| format!("{}: {e}", loaded.file.display());
    if let Some(folder) = loaded.file.parent() {
        make_folder(folder).map_err(failed)?;
        if loaded.has_file || loaded.config.doclib.auth.token.is_none() {
            protect_home(folder).map_err(failed)?;
        }
    }
    let _lock = loaded.hold().map_err(failed)?;
    // Another program may have written it meanwhile.
    let loaded = Loaded::load()?;
    if loaded.has_file {
        make_private(&loaded.file).map_err(failed)?;
    }
    if let Some(token) = &loaded.config.doclib.auth.token {
        let message = "Doclib token must contain at least 32 ASCII Bearer-token characters.";
        return if is_token(token) { Ok(loaded) } else { Err(message.into()) };
    }
    let mut tree = loaded.raw()?;
    *place(&mut tree, &["doclib", "auth", "token"]) = new_token()?.into();
    write_private(&loaded.file, &yaml::write(&tree)).map_err(failed)?;
    Loaded::load()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens() {
        let token = new_token().unwrap();
        assert!(is_token(&token) && token.len() == 43 && token != new_token().unwrap());
        assert!(!is_token("short") && !is_token(&"ä".repeat(40)) && !is_token(&" ".repeat(40)));
    }
}
