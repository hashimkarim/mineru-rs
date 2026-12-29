//! Settings that the database keeps: the port of `config_defaults.py`,
//! `config_schema.py`, `remote_api.py` and part of `services/config_svc.py`.

use blocks::document::Tier;
use rusqlite::params;

use crate::fault::{Fault, Result};
use crate::names::{Local, Source};
use crate::store::Store;

pub const MODE: &str = "parse_server.local.mode";
pub const TIER: &str = "parse_server.local.managed_tier";
pub const OWN_URL: &str = "parse_server.local.self_hosted_url";
pub const OWN_KEY: &str = "parse_server.local.self_hosted_api_key";
pub const REMOTE_URL: &str = "parse_server.remote.url";
pub const REMOTE_KEY: &str = "parse_server.remote.api_key";

pub const DEFAULTS: [(&str, &str); 6] = [
    (MODE, "disabled"),
    (TIER, "standard"),
    (OWN_URL, ""),
    (OWN_KEY, ""),
    (REMOTE_URL, client::OFFICIAL),
    (REMOTE_KEY, ""),
];

fn default(key: &str) -> Result<&'static str> {
    let known = DEFAULTS.iter().find(|(known, _)| *known == key);
    known
        .map(|(_, value)| *value)
        .ok_or_else(|| Fault::new("invalid_config_key", format!("Unknown config key: {key}")).at("key"))
}

/// Whether a setting may have this value.
pub fn check(key: &str, value: &str) -> Result<()> {
    default(key)?;
    let is_page = |value: &str| {
        let url = pyext::url::Url::split(value);
        url.is_some_and(|url| ["http", "https"].contains(&&*url.scheme) && url.has_host())
    };
    let wanted = match key {
        MODE if Local::named(value).is_none() => "one of: disabled, managed, self_hosted",
        TIER if Tier::named(value).is_none_or(|tier| tier == Tier::Flash) => "one of: basic, standard, advanced",
        REMOTE_URL if !is_page(value) => "an http or https URL",
        OWN_URL if !value.is_empty() && !is_page(value) => "an http or https URL",
        _ => return Ok(()),
    };
    Err(Fault::new("invalid_config_value", format!("{key} must be {wanted}.")).at("value"))
}

/// A setting as it applies.
pub struct Setting {
    pub key: String,
    pub value: String,
    pub source: Source,
}

impl Setting {
    /// Without what others must not see.
    pub fn shown(&self) -> String {
        let key = self.key.to_lowercase();
        let is_secret = ["api_key", "token", "secret", "password"].iter().any(|word| key.contains(word));
        if !is_secret || self.value.is_empty() {
            return self.value.clone();
        }
        let length = pyext::len(&self.value);
        if length <= 12 {
            return "******".into();
        }
        format!("{}******{}", pyext::slice(&self.value, 0, 6), pyext::slice(&self.value, length - 6, length))
    }
}

impl Store {
    /// The value that was set, or the usual one.
    pub fn setting(&self, key: &str) -> Result<Setting> {
        let usual = default(key)?;
        let own = self.row("SELECT value FROM config WHERE key=?", [key], |row| row.get(0))?;
        let source = if own.is_some() { Source::Override } else { Source::Default };
        Ok(Setting { key: key.into(), value: own.unwrap_or_else(|| usual.into()), source })
    }

    pub fn value(&self, key: &str) -> Result<String> {
        Ok(self.setting(key)?.value)
    }

    /// The same, but the key of the remote server may also be in the
    /// environment.
    pub fn effective(&self, key: &str) -> Result<Setting> {
        let mut setting = self.setting(key)?;
        if key == REMOTE_KEY && setting.value.is_empty() {
            let key = pyext::env::var("MINERU_API_KEY").filter(|key| !key.is_empty());
            setting.source = if key.is_some() { Source::Environment } else { Source::Default };
            setting.value = key.unwrap_or_default();
        }
        Ok(setting)
    }

    pub fn remote_key(&self) -> Result<Option<String>> {
        Ok(Some(self.effective(REMOTE_KEY)?.value).filter(|key| !key.is_empty()))
    }

    /// Whether a remote server was set up: another than the usual one, a key
    /// for it, or a rule that has documents converted there.
    pub fn has_remote(&self) -> Result<bool> {
        if self.setting(REMOTE_URL)?.source == Source::Override || self.remote_key()?.is_some() {
            return Ok(true);
        }
        let sql = "SELECT EXISTS(SELECT 1 FROM parsing_rules WHERE remote)";
        Ok(self.row(sql, [], |row| row.get(0))?.unwrap_or(false))
    }

    pub fn mode(&self) -> Result<Local> {
        Ok(Local::named(&self.value(MODE)?).unwrap_or(Local::Disabled))
    }

    /// The best tier of a parse server that the library starts.
    pub fn managed_tier(&self) -> Result<Tier> {
        Ok(Tier::named(&self.value(TIER)?).filter(|tier| *tier != Tier::Flash).unwrap_or(Tier::Standard))
    }

    pub fn set(&self, key: &str, value: &str) -> Result<()> {
        check(key, value)?;
        if default(key)? == value {
            return self.unset(key).map(|_| ());
        }
        self.run("INSERT OR REPLACE INTO config (key, value) VALUES (?, ?)", params![key, value]).map(|_| ())
    }

    /// Goes back to the usual value, and says whether there was another.
    pub fn unset(&self, key: &str) -> Result<bool> {
        default(key)?;
        Ok(self.run("DELETE FROM config WHERE key=?", [key])? > 0)
    }

    /// All of them. Unknown ones that are in the database come last.
    pub fn all_settings(&self) -> Result<Vec<Setting>> {
        let mut out = DEFAULTS.iter().map(|(key, _)| self.effective(key)).collect::<Result<Vec<_>>>()?;
        let read = |row: &rusqlite::Row| Ok((row.get::<_, String>(0)?, row.get(1)?));
        for (key, value) in self.rows("SELECT key, value FROM config", [], read)? {
            if default(&key).is_err() {
                out.push(Setting { key, value, source: Source::Override });
            }
        }
        Ok(out)
    }
}
