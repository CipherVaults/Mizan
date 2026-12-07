use mizan_core::{AppLock, Ledger, Result};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use std::path::PathBuf;

pub struct Store {
    db: Connection,
    revision: i64,
}
impl Store {
    pub fn has_saved_ledger(&self) -> bool {
        self.revision > 0
    }

    pub fn open() -> Result<(Self, Ledger)> {
        let directory = std::env::var_os("LOCALAPPDATA")
            .or_else(|| std::env::var_os("XDG_DATA_HOME"))
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".local/share")))
            .ok_or("Could not locate the local application-data folder.")?
            .join("Mizan");
        std::fs::create_dir_all(&directory).map_err(|e| e.to_string())?;
        Self::at(directory.join("ledger.sqlite3"))
    }
    pub fn at(path: PathBuf) -> Result<(Self, Ledger)> {
        let db = Connection::open(path).map_err(|e| e.to_string())?;
        db.busy_timeout(std::time::Duration::from_secs(3))
            .map_err(|e| e.to_string())?;
        db.execute_batch(
            "PRAGMA journal_mode=WAL;
             CREATE TABLE IF NOT EXISTS ledger (id INTEGER PRIMARY KEY CHECK(id = 1), revision INTEGER NOT NULL, payload TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS local_link (token TEXT PRIMARY KEY, personal INTEGER NOT NULL, payload TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS app_lock (id INTEGER PRIMARY KEY CHECK(id = 1), verifier TEXT NOT NULL);",
        )
            .map_err(|e|e.to_string())?;
        let existing = db
            .query_row("SELECT revision,payload FROM ledger WHERE id=1", [], |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
            })
            .optional()
            .map_err(|e| e.to_string())?;
        let (revision, json) = existing.unwrap_or_else(|| (0, include_str!("starter.json").into()));
        Ok((Self { db, revision }, Ledger::from_json(&json)?))
    }
    pub fn put_link(
        &self,
        token: &str,
        personal: bool,
        target: &crate::reporting::LocalTarget,
    ) -> Result<()> {
        let payload = serde_json::to_string(target).map_err(crate::stringify)?;
        self.db
            .execute(
                "INSERT INTO local_link(token,personal,payload) VALUES (?1,?2,?3)",
                params![token, personal, payload],
            )
            .map_err(crate::stringify)?;
        Ok(())
    }

    pub fn get_link(&self, token: &str, personal: bool) -> Result<crate::reporting::LocalTarget> {
        let payload: String = self
            .db
            .query_row(
                "SELECT payload FROM local_link WHERE token=?1 AND personal=?2",
                params![token, personal],
                |row| row.get(0),
            )
            .optional()
            .map_err(crate::stringify)?
            .ok_or("This link is unavailable in the current local ledger.")?;
        serde_json::from_str(&payload).map_err(crate::stringify)
    }
    pub fn save(&mut self, ledger: &Ledger) -> Result<()> {
        ledger.validate()?;
        let data = serde_json::to_string(ledger).map_err(|e| e.to_string())?;
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| e.to_string())?;
        let saved = tx
            .query_row("SELECT revision FROM ledger WHERE id=1", [], |r| {
                r.get::<_, i64>(0)
            })
            .optional()
            .map_err(|e| e.to_string())?
            .unwrap_or(0);
        if saved != self.revision {
            return Err("Another Mizan window saved changes. Reopen the app before saving.".into());
        }
        tx.execute("INSERT INTO ledger(id,revision,payload) VALUES (1,?1,?2) ON CONFLICT(id) DO UPDATE SET revision=excluded.revision,payload=excluded.payload",params![saved+1,data])
            .map_err(|e|e.to_string())?;
        tx.commit().map_err(|e| e.to_string())?;
        self.revision = saved + 1;
        Ok(())
    }

    pub fn app_lock(&self) -> Result<Option<AppLock>> {
        let value: Option<String> = self
            .db
            .query_row("SELECT verifier FROM app_lock WHERE id=1", [], |row| {
                row.get(0)
            })
            .optional()
            .map_err(crate::stringify)?;
        value
            .map(|value| serde_json::from_str(&value).map_err(crate::stringify))
            .transpose()
    }

    pub fn save_app_lock(&self, current: &str, password: Option<&str>) -> Result<()> {
        let mut salt = [0; 16];
        getrandom::fill(&mut salt).map_err(crate::stringify)?;
        let existing: Option<String> = self
            .db
            .query_row("SELECT verifier FROM app_lock WHERE id=1", [], |row| {
                row.get(0)
            })
            .optional()
            .map_err(crate::stringify)?;
        if let Some(value) = &existing {
            let lock: AppLock = serde_json::from_str(value).map_err(crate::stringify)?;
            if !lock.verifies(current) {
                return Err("Incorrect current password.".into());
            }
        }
        let changed = if let Some(password) = password {
            let lock =
                serde_json::to_string(&AppLock::new(password, salt)?).map_err(crate::stringify)?;
            self.db
                .execute(
                    "INSERT INTO app_lock(id,verifier) SELECT 1,?1 WHERE ?2 IS NULL
                 ON CONFLICT(id) DO NOTHING",
                    params![&lock, &existing],
                )
                .and_then(|changed| {
                    if existing.is_none() {
                        Ok(changed)
                    } else {
                        self.db.execute(
                            "UPDATE app_lock SET verifier=?1 WHERE id=1 AND verifier=?2",
                            params![&lock, &existing],
                        )
                    }
                })
                .map_err(crate::stringify)?
        } else if let Some(existing) = existing {
            self.db
                .execute(
                    "DELETE FROM app_lock WHERE id=1 AND verifier=?1",
                    [existing],
                )
                .map_err(crate::stringify)?
        } else {
            1
        };
        if changed == 0 {
            return Err("Another window changed App lock. Reopen Settings and try again.".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Store;

    #[test]
    fn stale_instance_cannot_overwrite_a_saved_ledger() {
        let path =
            std::env::temp_dir().join(format!("mizan-test-{}.sqlite3", uuid::Uuid::new_v4()));
        {
            let (mut writer, mut ledger) = Store::at(path.clone()).unwrap();
            let (mut stale, mut stale_ledger) = Store::at(path.clone()).unwrap();
            ledger
                .notes
                .insert("2026-11".into(), "Saved version".into());
            writer.save(&ledger).unwrap();
            stale_ledger
                .notes
                .insert("2026-11".into(), "Old version".into());
            assert!(stale.save(&stale_ledger).is_err());
            let (_, reopened) = Store::at(path.clone()).unwrap();
            assert_eq!(reopened, ledger);
        }
        std::fs::remove_file(path).unwrap();
    }
}
