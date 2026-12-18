use std::fs;
use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};
use crate::types::{default_categories, AppSettings, Category, Transaction};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalDb {
    pub settings: AppSettings,
    pub categories: Vec<Category>,
    pub transactions: Vec<Transaction>,
}

impl Default for LocalDb {
    fn default() -> Self {
        Self {
            settings: AppSettings::default(),
            categories: default_categories(),
            transactions: Vec::new(),
        }
    }
}

pub fn default_db_path() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        PathBuf::from(appdata).join("DefisitHarian").join("data.json")
    } else if let Ok(home) = std::env::var("HOME") {
        PathBuf::from(home).join(".defisit-harian").join("data.json")
    } else {
        PathBuf::from("defisit-harian-data.json")
    }
}

pub fn load_db(path: &Path) -> Result<LocalDb, String> {
    if !path.exists() {
        return Ok(LocalDb::default());
    }
    let text = fs::read_to_string(path).map_err(|e| format!("Gagal membaca DB lokal: {e}"))?;
    let mut db: LocalDb =
        serde_json::from_str(&text).map_err(|e| format!("Data DB lokal rusak: {e}"))?;
    if db.categories.is_empty() {
        db.categories = default_categories();
    }
    Ok(db)
}

pub fn save_db(path: &Path, db: &LocalDb) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Gagal membuat folder data: {e}"))?;
    }
    let json = serde_json::to_string_pretty(db).map_err(|e| format!("Gagal serialisasi DB: {e}"))?;
    // Write to sibling temp file then rename for atomic local save (no leftover backups).
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json).map_err(|e| format!("Gagal menulis data: {e}"))?;
    fs::rename(&tmp, path).map_err(|e| format!("Gagal menyimpan data secara atomik: {e}"))?;
    Ok(())
}
