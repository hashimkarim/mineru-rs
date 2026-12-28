//! What MinerU keeps about usage data. This port never collects or sends any,
//! as MinerU does not if the environment forbids it. The choice of the user is
//! kept, for a MinerU that uses the same database.

use rusqlite::params;
use serde_json::{Value, json};

use crate::fault::{Fault, Result};
use crate::store::{Store, now};

const HOUR: i64 = 60 * 60 * 1000;

fn time(ms: i64) -> String {
    let (days, rest) = (ms.div_euclid(24 * HOUR), ms.rem_euclid(24 * HOUR));
    let (year, month, day) = pyext::date::civil_from_days(days);
    let seconds = rest / 1000;
    let (hour, minute, second) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{:03}Z", rest % 1000)
}

impl Store {
    /// Fills in what is missing, and takes over the choice from older
    /// versions.
    pub fn init_usage(&self) -> Result<()> {
        let mut id = [0; 16];
        getrandom::fill(&mut id).map_err(Fault::internal)?;
        let id: String = id.iter().map(|byte| format!("{byte:02x}")).collect();
        let now = now();
        self.change(|change| {
            let mut select = change.prepare("SELECT key, value FROM telemetry_state")?;
            let known = select.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
            let known: Vec<(String, String)> = known.collect::<rusqlite::Result<_>>()?;
            let value = |key: &str| known.iter().find(|(name, _)| name == key).map(|(_, value)| value.as_str());
            let (state, source) = match (value("telemetry_state"), value("consent_state")) {
                (Some(state), _) => (state, value("state_source").unwrap_or("error")),
                (None, Some("unset")) => ("enabled", "default"),
                (None, Some("enabled")) => ("enabled", "user"),
                (None, Some("disabled")) => ("disabled", "user"),
                (None, None) if known.is_empty() => ("enabled", "default"),
                _ => ("disabled", "error"),
            };
            let id = format!("inst_{id}");
            for (key, value) in [
                ("telemetry_state", state),
                ("state_source", source),
                ("installation_id", &id),
                ("last_flush_at", "0"),
                ("flush_locked_at", "0"),
                ("notice_shown", "0"),
            ] {
                let sql = "INSERT OR IGNORE INTO telemetry_state (key, value, updated_at) VALUES (?, ?, ?)";
                change.execute(sql, params![key, value, now])?;
            }
            if value("telemetry_state").is_none() {
                let sql = "UPDATE telemetry_state SET value=?, updated_at=? WHERE key='state_source'";
                change.execute(sql, params![source, now])?;
            }
            change.execute("DELETE FROM telemetry_state WHERE key='consent_state'", [])?;
            if state == "disabled" {
                change.execute("DELETE FROM telemetry_aggregates", [])?;
            }
            Ok(())
        })
    }

    fn usage_value(&self, key: &str) -> Result<String> {
        let sql = "SELECT value FROM telemetry_state WHERE key=?";
        Ok(self.row(sql, [key], |row| row.get(0))?.unwrap_or_default())
    }

    fn set_usage_value(&self, key: &str, value: &str) -> Result<()> {
        let sql = "INSERT INTO telemetry_state (key, value, updated_at) VALUES (?, ?, ?) \
                   ON CONFLICT(key) DO UPDATE SET value=excluded.value, updated_at=excluded.updated_at";
        self.run(sql, params![key, value, now()]).map(|_| ())
    }

    /// Whether usage data is sent, which is never so.
    pub fn usage(&self) -> Result<Value> {
        let periods = "SELECT COUNT(DISTINCT period_start || ':' || period_end) FROM telemetry_aggregates";
        Ok(json!({
            "state": "disabled",
            "source": "environment",
            "notice_shown": self.usage_value("notice_shown")? == "1",
            "installation_id": self.usage_value("installation_id")?,
            "pending_periods": self.number(periods, [])?,
            "pending_metrics": self.number("SELECT COUNT(*) FROM telemetry_aggregates", [])?,
            "last_flush_at": self.usage_value("last_flush_at")?.parse::<i64>().ok(),
        }))
    }

    /// What would be sent: nothing but what the program is.
    pub fn usage_body(&self) -> Result<Value> {
        let start = now() / HOUR * HOUR;
        Ok(json!({"body": {
            "api_version": "v2",
            "batch_id": "tb_preview",
            "schema_version": "1",
            "installation_id": self.usage_value("installation_id")?,
            "period_start": time(start),
            "period_end": time(start + HOUR),
            "context": {
                "app": "mineru",
                "app_version": blocks::document::VERSION,
                "os": std::env::consts::OS,
                "arch": std::env::consts::ARCH,
            },
            "metrics": [],
        }}))
    }

    /// Does what a user wants with usage data. `None` for unknown actions.
    pub fn act_on_usage(&self, action: &str) -> Result<Option<Value>> {
        let (executed, reason) = match action {
            "enable" | "disable" => {
                self.set_usage_value("telemetry_state", if action == "enable" { "enabled" } else { "disabled" })?;
                self.set_usage_value("state_source", "user")?;
                if action == "disable" {
                    self.run("DELETE FROM telemetry_aggregates", [])?;
                }
                (true, (action == "enable").then_some("environment_override"))
            }
            "notice-shown" => {
                self.set_usage_value("notice_shown", "1")?;
                (true, None)
            }
            "flush" => (false, Some("telemetry_not_enabled")),
            _ => return Ok(None),
        };
        Ok(Some(json!({
            "action": action,
            "state": "disabled",
            "source": "environment",
            "installation_id": self.usage_value("installation_id")?,
            "accepted": true,
            "executed": executed,
            "reason": reason,
            "flush_result": null,
        })))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn times() {
        assert_eq!(super::time(1_700_000_000_123), "2023-11-14T22:13:20.123Z");
    }
}
