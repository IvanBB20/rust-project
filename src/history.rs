use std::path::PathBuf;
use std::sync::Mutex;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A single recorded run: which operation was applied to which uploaded
/// image, and where the result was saved. No user accounts involved -
/// this is a flat, append-only log shared by whoever uses the app.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: Uuid,
    pub timestamp: DateTime<Utc>,
    pub operation: String,
    pub input_image: String,
    pub output_image: String,
}

/// Disk-backed history log. Persisted as a single JSON file so it survives
/// server restarts without needing a database.
pub struct History {
    path: PathBuf,
    entries: Mutex<Vec<HistoryEntry>>,
}

impl History {
    pub fn load(path: PathBuf) -> anyhow::Result<Self> {
        let entries = if path.exists() {
            let data = std::fs::read_to_string(&path)?;
            serde_json::from_str(&data).unwrap_or_default()
        } else {
            Vec::new()
        };
        Ok(Self {
            path,
            entries: Mutex::new(entries),
        })
    }

    fn persist(&self, entries: &[HistoryEntry]) -> anyhow::Result<()> {
        std::fs::write(&self.path, serde_json::to_string_pretty(entries)?)?;
        Ok(())
    }

    pub fn record(
        &self,
        operation: &str,
        input_image: String,
        output_image: String,
    ) -> anyhow::Result<HistoryEntry> {
        let entry = HistoryEntry {
            id: Uuid::new_v4(),
            timestamp: Utc::now(),
            operation: operation.to_string(),
            input_image,
            output_image,
        };

        let snapshot = {
            let mut entries = self.entries.lock().unwrap();
            entries.push(entry.clone());
            entries.clone()
        };
        self.persist(&snapshot)?;

        Ok(entry)
    }

    /// Removes the entry with `id`, returning it so the caller can clean up
    /// the files it points at. Returns `None` if no such entry exists.
    pub fn remove(&self, id: Uuid) -> anyhow::Result<Option<HistoryEntry>> {
        let (removed, snapshot) = {
            let mut entries = self.entries.lock().unwrap();
            let removed = entries
                .iter()
                .position(|e| e.id == id)
                .map(|i| entries.remove(i));
            (removed, entries.clone())
        };
        if removed.is_some() {
            self.persist(&snapshot)?;
        }
        Ok(removed)
    }

    /// Removes every entry, returning them for file cleanup.
    pub fn clear(&self) -> anyhow::Result<Vec<HistoryEntry>> {
        let removed = {
            let mut entries = self.entries.lock().unwrap();
            std::mem::take(&mut *entries)
        };
        self.persist(&[])?;
        Ok(removed)
    }

    pub fn list(&self) -> Vec<HistoryEntry> {
        let mut entries = self.entries.lock().unwrap().clone();
        entries.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
        entries
    }
}
