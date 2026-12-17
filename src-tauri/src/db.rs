use crate::seed::{DEFAULT_DRUG_COMBOS, DEFAULT_LOCATIONS, DEFAULT_MEDICINES, DEFAULT_SYMPTOM_KEYWORDS};
use chrono::Local;
use regex::Regex;
use rusqlite::{params, params_from_iter, types::Value, Connection, OptionalExtension, Transaction};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;
use unicode_normalization::UnicodeNormalization;

#[derive(Serialize)]
pub struct Location {
    pub id: i64,
    pub name: String,
    pub name_norm: String,
    pub category: String,
}

#[derive(Serialize)]
pub struct Medicine {
    pub id: i64,
    pub name: String,
    pub name_norm: String,
    pub is_active: i64,
}

#[derive(Serialize)]
pub struct Patient {
    pub id: i64,
    pub full_name: String,
    pub phone: String,
    pub birth_year: i64,
    pub address: String,
    pub visit_count: i64,
    pub last_visit_date: String,
    pub last_symptoms: String,
    pub last_drugs_text: String,
    pub last_protocol: String,
    pub recent_symptoms: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ComboItem {
    pub medicine_name: String,
    pub quantity: i64,
}

#[derive(Serialize)]
pub struct DrugCombo {
    pub id: i64,
    pub name: String,
    pub items: Vec<ComboItem>,
    pub sort_order: i64,
}

#[derive(Serialize)]
pub struct MinedCombo {
    pub label: String,
    pub items: Vec<ComboItem>,
    pub count: usize,
    pub percentage: f64,
}

#[derive(Serialize)]
pub struct SymptomKeyword {
    pub id: i64,
    pub kind: String,
    pub label: String,
    pub category: String,
    pub sort_order: i64,
    pub is_auto: i64,
}

#[derive(Serialize)]
pub struct MinedSymptomKeyword {
    pub label: String,
    pub category: String,
    pub count: usize,
    pub in_keywords: bool,
}

#[derive(Deserialize)]
pub struct VisitInput {
    pub visit_date: String,
    pub phone: String,
    pub full_name: String,
    pub birth_year: i64,
    pub address: String,
    pub symptoms: String,
    pub drugs_text: String,
    pub protocol: String,
}

#[derive(Serialize)]
pub struct VisitRow {
    pub id: i64,
    pub patient_id: i64,
    pub visit_date: String,
    pub phone: String,
    pub full_name: String,
    pub birth_year: i64,
    pub address: String,
    pub symptoms: String,
    pub drugs_text: String,
    pub protocol: String,
}

#[derive(Serialize)]
pub struct VisitsPage {
    pub items: Vec<VisitRow>,
    pub total: i64,
}

#[derive(Serialize)]
pub struct RecentImport {
    pub id: i64,
    pub import_date: String,
    pub medicine_name: String,
    pub quantity: i64,
}

#[derive(Serialize)]
pub struct DrugTotal {
    pub medicine_id: i64,
    pub medicine_name: String,
    pub total_quantity: i64,
}

#[derive(Serialize)]
pub struct DrugBalance {
    pub medicine_id: i64,
    pub medicine_name: String,
    pub total_import: i64,
    pub total_export: i64,
    pub remainder: i64,
}

#[derive(Serialize)]
pub struct SystemInfo {
    pub engine: String,
    pub db_path: String,
    pub json_dir: String,
    pub json_file_count: usize,
    pub has_encrypted_bundle: bool,
    pub patient_count: i64,
    pub visit_count: i64,
    pub prescription_count: i64,
    pub location_count: i64,
}

#[derive(Serialize)]
pub struct EncryptedBundleResult {
    pub enc_path: String,
}

#[derive(Serialize)]
pub struct SyncJsonResult {
    pub files_written: usize,
}

fn deserialize_birth_year<'de, D>(deserializer: D) -> Result<i64, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let val = serde_json::Value::deserialize(deserializer)?;
    match val {
        serde_json::Value::Number(n) => Ok(n.as_i64().filter(|&x| x > 0).unwrap_or(2000)),
        serde_json::Value::String(s) => Ok(s.trim().parse::<i64>().ok().filter(|&x| x > 0).unwrap_or(2000)),
        _ => Ok(2000),
    }
}

#[derive(Serialize, Deserialize)]
struct JsonVisitRecord {
    visit_date: String,
    phone: String,
    full_name: String,
    #[serde(deserialize_with = "deserialize_birth_year")]
    birth_year: i64,
    address: String,
    symptoms: String,
    drugs_text: String,
    protocol: String,
}

#[derive(Serialize, Deserialize)]
struct MonthlyVisitsFile {
    year_month: String,
    count: usize,
    updated_at: String,
    visits: Vec<JsonVisitRecord>,
}

#[derive(Serialize, Deserialize)]
struct JsonDrugImportRecord {
    import_date: String,
    medicine_name: String,
    quantity: i64,
}

#[derive(Serialize, Deserialize)]
struct MonthlyImportsFile {
    year_month: String,
    count: usize,
    updated_at: String,
    imports: Vec<JsonDrugImportRecord>,
}

#[derive(Serialize)]
pub struct ImportCSVResult {
    pub imported: i64,
    pub skipped: i64,
}

#[derive(Serialize)]
pub struct BatchImportResult {
    pub inserted: i64,
}

#[derive(Serialize)]
pub struct BackupResult {
    pub backup_path: String,
}

pub struct Store {
    pub conn: Connection,
    pub db_path: PathBuf,
}

fn multi_space_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\s+").unwrap())
}

fn drug_global_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)([^\n]+?)\s+x\s*(\d+)(?:\s*(?:viên|vien|gói|goi|chai|cuộn|cuon|tuýp|tuyp|ống|ong|hộp|hop|lọ|lo|v)\b)?")
            .unwrap()
    })
}

fn leading_sep_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^[\s,;:\-/\.\+]+").unwrap())
}

pub fn clean_spaces(s: &str) -> String {
    multi_space_re().replace_all(s.trim(), " ").to_string()
}

pub fn normalize_vi(s: &str) -> String {
    let replaced = s.replace('đ', "d").replace('Đ', "D");
    let stripped: String = replaced
        .nfd()
        .filter(|c| !unicode_normalization::char::is_combining_mark(*c))
        .collect();
    clean_spaces(&stripped).to_lowercase()
}

pub fn parse_date_to_iso(raw: &str) -> String {
    let s = raw.trim();
    if s.is_empty() {
        return Local::now().format("%Y-%m-%d").to_string();
    }
    if s.len() >= 10 && s.as_bytes()[4] == b'-' && s.as_bytes()[7] == b'-' {
        return s[..10].to_string();
    }
    if s.contains('/') {
        let date_part = s.split_whitespace().next().unwrap_or(s);
        let parts: Vec<&str> = date_part.split('/').collect();
        if parts.len() == 3 {
            if let (Ok(d), Ok(m), Ok(mut y)) = (
                parts[0].parse::<u32>(),
                parts[1].parse::<u32>(),
                parts[2].parse::<u32>(),
            ) {
                if y < 100 {
                    y += 2000;
                }
                return format!("{:04}-{:02}-{:02}", y, m, d);
            }
        }
    }
    Local::now().format("%Y-%m-%d").to_string()
}

fn parse_drug_lines(raw: &str) -> Vec<(String, i64)> {
    let mut out = Vec::new();
    let re = drug_global_re();
    let sep = leading_sep_re();
    for line in raw.replace("\r\n", "\n").lines() {
        let trimmed = line.trim();
        if trimmed.is_empty()
            || trimmed.eq_ignore_ascii_case("không")
            || trimmed.eq_ignore_ascii_case("khong")
            || trimmed.eq_ignore_ascii_case("k")
        {
            continue;
        }
        for caps in re.captures_iter(trimmed) {
            let raw_name = caps.get(1).map(|m| m.as_str()).unwrap_or("");
            let stripped = sep.replace(raw_name, "");
            let name = clean_spaces(&stripped);
            if name.is_empty()
                || name.eq_ignore_ascii_case("không")
                || name.eq_ignore_ascii_case("khong")
                || name.eq_ignore_ascii_case("k")
            {
                continue;
            }
            if let Ok(qty) = caps
                .get(2)
                .map(|m| m.as_str())
                .unwrap_or("0")
                .parse::<i64>()
            {
                if qty > 0 {
                    out.push((name, qty));
                }
            }
        }
    }
    out
}

fn resolve_db_path(custom_path: Option<PathBuf>) -> Result<PathBuf, String> {
    if let Some(p) = custom_path {
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        return Ok(p);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let portable_dir = dir.join("data");
            if fs::create_dir_all(&portable_dir).is_ok() {
                let test_file = portable_dir.join(".write_check");
                if fs::write(&test_file, b"ok").is_ok() {
                    let _ = fs::remove_file(&test_file);
                    return Ok(portable_dir.join("clinic.db"));
                }
            }
        }
    }
    let fallback = dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("ClinicOfflineTauri");
    fs::create_dir_all(&fallback).map_err(|e| e.to_string())?;
    Ok(fallback.join("clinic.db"))
}

impl Store {
    pub fn open(custom_path: Option<PathBuf>) -> Result<Self, String> {
        let db_path = resolve_db_path(custom_path)?;
        let conn = Connection::open(&db_path).map_err(|e| format!("Mở SQLite thất bại: {}", e))?;

        conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            PRAGMA foreign_keys = ON;
            PRAGMA synchronous = NORMAL;
            PRAGMA busy_timeout = 5000;
            PRAGMA temp_store = MEMORY;
            PRAGMA cache_size = -16000;
            ",
        )
        .map_err(|e| format!("Cấu hình PRAGMA thất bại: {}", e))?;

        let mut store = Store { conn, db_path };
        store.migrate_and_seed()?;
        store.bootstrap_from_json_if_empty()?;
        Ok(store)
    }

    fn migrate_and_seed(&mut self) -> Result<(), String> {
        let mut version: i64 = self
            .conn
            .query_row("PRAGMA user_version;", [], |row| row.get(0))
            .map_err(|e| e.to_string())?;
        if version < 1 {
            self.migrate_v1()?;
            version = 1;
        }
        if version < 2 {
            self.migrate_v2()?;
            version = 2;
        }
        if version < 3 {
            self.migrate_v3()?;
        }
        Ok(())
    }

    fn migrate_v3(&mut self) -> Result<(), String> {
        let tx = self.conn.transaction().map_err(|e| e.to_string())?;
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS symptom_keywords (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                kind TEXT NOT NULL,
                label TEXT NOT NULL,
                label_norm TEXT NOT NULL,
                category TEXT NOT NULL DEFAULT 'organ',
                sort_order INTEGER NOT NULL DEFAULT 100,
                is_auto INTEGER NOT NULL DEFAULT 0,
                is_hidden INTEGER NOT NULL DEFAULT 0,
                UNIQUE(kind, label_norm)
            );",
        )
        .map_err(|e| e.to_string())?;

        let existing: i64 = tx
            .query_row("SELECT COUNT(*) FROM symptom_keywords", [], |r| r.get(0))
            .unwrap_or(0);
        if existing == 0 {
            let mut stmt = tx
                .prepare(
                    "INSERT OR IGNORE INTO symptom_keywords(kind, label, label_norm, category, sort_order, is_auto, is_hidden)
                     VALUES (?1, ?2, ?3, ?4, ?5, 0, 0)",
                )
                .map_err(|e| e.to_string())?;
            for kw in DEFAULT_SYMPTOM_KEYWORDS {
                stmt.execute(params![
                    kw.kind,
                    kw.label,
                    normalize_vi(kw.label),
                    kw.category,
                    kw.sort_order
                ])
                .map_err(|e| e.to_string())?;
            }
        }
        tx.execute_batch("PRAGMA user_version = 3;")
            .map_err(|e| e.to_string())?;
        tx.commit().map_err(|e| e.to_string())?;
        Ok(())
    }

    fn migrate_v2(&mut self) -> Result<(), String> {
        let tx = self.conn.transaction().map_err(|e| e.to_string())?;
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS drug_combos (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL UNIQUE,
                items_json TEXT NOT NULL,
                sort_order INTEGER NOT NULL DEFAULT 100
            );",
        )
        .map_err(|e| e.to_string())?;

        let existing: i64 = tx
            .query_row("SELECT COUNT(*) FROM drug_combos", [], |r| r.get(0))
            .unwrap_or(0);
        if existing == 0 {
            let mut stmt = tx
                .prepare("INSERT OR IGNORE INTO drug_combos(name, items_json, sort_order) VALUES (?1, ?2, ?3)")
                .map_err(|e| e.to_string())?;
            for c in DEFAULT_DRUG_COMBOS {
                let items: Vec<ComboItem> = c
                    .items
                    .iter()
                    .map(|(n, q)| ComboItem {
                        medicine_name: (*n).to_string(),
                        quantity: *q,
                    })
                    .collect();
                let json_str = serde_json::to_string(&items).map_err(|e| e.to_string())?;
                stmt.execute(params![c.name, json_str, c.sort_order])
                    .map_err(|e| e.to_string())?;
            }
        }
        tx.execute_batch("PRAGMA user_version = 2;")
            .map_err(|e| e.to_string())?;
        tx.commit().map_err(|e| e.to_string())?;
        Ok(())
    }

    fn migrate_v1(&mut self) -> Result<(), String> {

        let tx = self.conn.transaction().map_err(|e| e.to_string())?;
        tx.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS locations (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL UNIQUE,
                name_norm TEXT NOT NULL,
                category TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_locations_norm ON locations(name_norm);

            CREATE TABLE IF NOT EXISTS medicines (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL UNIQUE,
                name_norm TEXT NOT NULL UNIQUE,
                is_active INTEGER NOT NULL DEFAULT 1
            );
            CREATE INDEX IF NOT EXISTS idx_medicines_norm ON medicines(name_norm);

            CREATE TABLE IF NOT EXISTS patients (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                full_name TEXT NOT NULL,
                full_name_norm TEXT NOT NULL,
                phone TEXT NOT NULL,
                birth_year INTEGER NOT NULL DEFAULT 2000,
                address TEXT NOT NULL DEFAULT 'Không',
                address_norm TEXT NOT NULL DEFAULT 'khong',
                created_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
            );
            CREATE INDEX IF NOT EXISTS idx_patients_phone ON patients(phone);
            CREATE INDEX IF NOT EXISTS idx_patients_name_norm ON patients(full_name_norm);

            CREATE TABLE IF NOT EXISTS visits (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                patient_id INTEGER NOT NULL,
                visit_date TEXT NOT NULL,
                year_month TEXT NOT NULL,
                phone TEXT NOT NULL,
                full_name TEXT NOT NULL,
                full_name_norm TEXT NOT NULL,
                birth_year INTEGER NOT NULL DEFAULT 2000,
                address TEXT NOT NULL DEFAULT 'Không',
                address_norm TEXT NOT NULL DEFAULT 'khong',
                symptoms TEXT NOT NULL DEFAULT 'Không',
                drugs_text TEXT NOT NULL DEFAULT 'Không',
                drugs_norm TEXT NOT NULL DEFAULT 'khong',
                protocol TEXT NOT NULL DEFAULT 'Không',
                updated_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
                FOREIGN KEY (patient_id) REFERENCES patients(id)
            );
            CREATE INDEX IF NOT EXISTS idx_visits_date ON visits(visit_date DESC, id DESC);
            CREATE INDEX IF NOT EXISTS idx_visits_ym ON visits(year_month);
            CREATE INDEX IF NOT EXISTS idx_visits_name_norm ON visits(full_name_norm);
            CREATE INDEX IF NOT EXISTS idx_visits_phone ON visits(phone);

            CREATE TABLE IF NOT EXISTS prescription_items (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                visit_id INTEGER NOT NULL,
                medicine_id INTEGER NOT NULL,
                quantity INTEGER NOT NULL,
                visit_date TEXT NOT NULL,
                year_month TEXT NOT NULL,
                FOREIGN KEY (visit_id) REFERENCES visits(id) ON DELETE CASCADE,
                FOREIGN KEY (medicine_id) REFERENCES medicines(id)
            );
            CREATE INDEX IF NOT EXISTS idx_presc_date_cover ON prescription_items(visit_date, medicine_id, quantity);
            CREATE INDEX IF NOT EXISTS idx_presc_visit ON prescription_items(visit_id);

            CREATE TABLE IF NOT EXISTS drug_imports (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                import_date TEXT NOT NULL,
                year_month TEXT NOT NULL,
                medicine_id INTEGER NOT NULL,
                quantity INTEGER NOT NULL,
                created_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
                FOREIGN KEY (medicine_id) REFERENCES medicines(id)
            );
            CREATE INDEX IF NOT EXISTS idx_import_date_cover ON drug_imports(import_date, medicine_id, quantity);

            CREATE TABLE IF NOT EXISTS monthly_drug_stats (
                year_month TEXT NOT NULL,
                medicine_id INTEGER NOT NULL,
                total_import INTEGER NOT NULL DEFAULT 0,
                total_export INTEGER NOT NULL DEFAULT 0,
                PRIMARY KEY (year_month, medicine_id),
                FOREIGN KEY (medicine_id) REFERENCES medicines(id)
            );

            CREATE TRIGGER IF NOT EXISTS trg_presc_insert AFTER INSERT ON prescription_items
            BEGIN
                INSERT INTO monthly_drug_stats(year_month, medicine_id, total_import, total_export)
                VALUES (NEW.year_month, NEW.medicine_id, 0, NEW.quantity)
                ON CONFLICT(year_month, medicine_id)
                DO UPDATE SET total_export = total_export + NEW.quantity;
            END;

            CREATE TRIGGER IF NOT EXISTS trg_presc_delete AFTER DELETE ON prescription_items
            BEGIN
                UPDATE monthly_drug_stats
                SET total_export = total_export - OLD.quantity
                WHERE year_month = OLD.year_month AND medicine_id = OLD.medicine_id;
            END;

            CREATE TRIGGER IF NOT EXISTS trg_import_insert AFTER INSERT ON drug_imports
            BEGIN
                INSERT INTO monthly_drug_stats(year_month, medicine_id, total_import, total_export)
                VALUES (NEW.year_month, NEW.medicine_id, NEW.quantity, 0)
                ON CONFLICT(year_month, medicine_id)
                DO UPDATE SET total_import = total_import + NEW.quantity;
            END;

            CREATE TRIGGER IF NOT EXISTS trg_import_delete AFTER DELETE ON drug_imports
            BEGIN
                UPDATE monthly_drug_stats
                SET total_import = total_import - OLD.quantity
                WHERE year_month = OLD.year_month AND medicine_id = OLD.medicine_id;
            END;
            ",
        )
        .map_err(|e| format!("Tạo schema lỗi: {}", e))?;

        {
            let mut stmt = tx
                .prepare("INSERT OR IGNORE INTO locations(name, name_norm, category) VALUES (?1, ?2, ?3)")
                .map_err(|e| e.to_string())?;
            for loc in DEFAULT_LOCATIONS {
                stmt.execute(params![loc.name, normalize_vi(loc.name), loc.category])
                    .map_err(|e| e.to_string())?;
            }
        }
        {
            let mut stmt = tx
                .prepare("INSERT OR IGNORE INTO medicines(name, name_norm, is_active) VALUES (?1, ?2, 1)")
                .map_err(|e| e.to_string())?;
            for m in DEFAULT_MEDICINES {
                let c = clean_spaces(m);
                stmt.execute(params![c, normalize_vi(&c)])
                    .map_err(|e| e.to_string())?;
            }
        }
        tx.execute_batch("PRAGMA user_version = 1;")
            .map_err(|e| e.to_string())?;
        tx.commit().map_err(|e| e.to_string())?;
        Ok(())
    }

    fn ensure_medicine_tx(tx: &Transaction, name: &str) -> Result<i64, String> {
        let cleaned = clean_spaces(name);
        let norm_name = normalize_vi(&cleaned);
        if let Some(id) = tx
            .query_row(
                "SELECT id FROM medicines WHERE name_norm = ?1",
                params![norm_name],
                |row| row.get::<_, i64>(0),
            )
            .optional()
            .map_err(|e| e.to_string())?
        {
            return Ok(id);
        }
        tx.execute(
            "INSERT INTO medicines(name, name_norm, is_active) VALUES (?1, ?2, 1)",
            params![cleaned, norm_name],
        )
        .map_err(|e| e.to_string())?;
        Ok(tx.last_insert_rowid())
    }

    fn upsert_patient_tx(
        tx: &Transaction,
        full_name: &str,
        phone: &str,
        birth_year: i64,
        address: &str,
    ) -> Result<i64, String> {
        let name_clean = clean_spaces(full_name);
        let name_norm = normalize_vi(&name_clean);
        let phone_clean = phone.trim();
        let addr_clean = {
            let c = clean_spaces(address);
            if c.is_empty() {
                "Không".to_string()
            } else {
                c
            }
        };
        let addr_norm = normalize_vi(&addr_clean);

        if let Some(id) = tx
            .query_row(
                "SELECT id FROM patients WHERE phone = ?1 AND full_name_norm = ?2 LIMIT 1",
                params![phone_clean, name_norm],
                |row| row.get::<_, i64>(0),
            )
            .optional()
            .map_err(|e| e.to_string())?
        {
            tx.execute(
                "UPDATE patients SET full_name = ?1, birth_year = ?2, address = ?3, address_norm = ?4 WHERE id = ?5",
                params![name_clean, birth_year, addr_clean, addr_norm, id],
            )
            .map_err(|e| e.to_string())?;
            return Ok(id);
        }

        tx.execute(
            "INSERT INTO patients(full_name, full_name_norm, phone, birth_year, address, address_norm) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![name_clean, name_norm, phone_clean, birth_year, addr_clean, addr_norm],
        )
        .map_err(|e| e.to_string())?;
        Ok(tx.last_insert_rowid())
    }

    pub fn list_locations(&self) -> Result<Vec<Location>, String> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, name_norm, category FROM locations ORDER BY id ASC")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| {
                Ok(Location {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    name_norm: row.get(2)?,
                    category: row.get(3)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn list_medicines(&self) -> Result<Vec<Medicine>, String> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, name_norm, is_active FROM medicines ORDER BY name ASC")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| {
                Ok(Medicine {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    name_norm: row.get(2)?,
                    is_active: row.get(3)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn add_medicine(&self, name: &str) -> Result<i64, String> {
        let cleaned = clean_spaces(name);
        if cleaned.is_empty() {
            return Err("Tên thuốc không được để trống".into());
        }
        let norm_name = normalize_vi(&cleaned);
        self.conn
            .execute(
                "INSERT INTO medicines(name, name_norm, is_active) VALUES (?1, ?2, 1)",
                params![cleaned, norm_name],
            )
            .map_err(|_| format!("Thuốc '{}' đã tồn tại", cleaned))?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn rename_medicine(&self, id: i64, name: &str) -> Result<(), String> {
        let cleaned = clean_spaces(name);
        if cleaned.is_empty() {
            return Err("Tên thuốc không được để trống".into());
        }
        self.conn
            .execute(
                "UPDATE medicines SET name = ?1, name_norm = ?2 WHERE id = ?3",
                params![cleaned, normalize_vi(&cleaned), id],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn search_patients(&self, query: &str) -> Result<Vec<Patient>, String> {
        let q_norm = format!("%{}%", normalize_vi(query));
        let q_raw = format!("%{}%", query.trim());
        let mut stmt = self
            .conn
            .prepare(
                "SELECT
                    p.id,
                    p.full_name,
                    p.phone,
                    p.birth_year,
                    p.address,
                    (SELECT COUNT(*) FROM visits v WHERE v.patient_id = p.id) AS visit_count,
                    COALESCE((SELECT v.visit_date FROM visits v WHERE v.patient_id = p.id ORDER BY v.visit_date DESC, v.id DESC LIMIT 1), '') AS last_date,
                    COALESCE((SELECT v.symptoms FROM visits v WHERE v.patient_id = p.id ORDER BY v.visit_date DESC, v.id DESC LIMIT 1), '') AS last_sym,
                    COALESCE((SELECT v.drugs_text FROM visits v WHERE v.patient_id = p.id ORDER BY v.visit_date DESC, v.id DESC LIMIT 1), '') AS last_drugs,
                    COALESCE((SELECT v.protocol FROM visits v WHERE v.patient_id = p.id ORDER BY v.visit_date DESC, v.id DESC LIMIT 1), '') AS last_proto
                 FROM patients p
                 WHERE p.full_name_norm LIKE ?1 OR p.phone LIKE ?2
                 ORDER BY last_date DESC, p.id DESC
                 LIMIT 20",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![q_norm, q_raw], |row| {
                Ok(Patient {
                    id: row.get(0)?,
                    full_name: row.get(1)?,
                    phone: row.get(2)?,
                    birth_year: row.get(3)?,
                    address: row.get(4)?,
                    visit_count: row.get(5)?,
                    last_visit_date: row.get(6)?,
                    last_symptoms: row.get(7)?,
                    last_drugs_text: row.get(8)?,
                    last_protocol: row.get(9)?,
                    recent_symptoms: Vec::new(),
                })
            })
            .map_err(|e| e.to_string())?;
        let mut list = rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?;
        drop(stmt);

        let mut sym_stmt = self
            .conn
            .prepare(
                "SELECT symptoms FROM visits
                 WHERE patient_id = ?1 AND TRIM(COALESCE(symptoms, '')) != '' AND LOWER(TRIM(symptoms)) != 'không'
                 ORDER BY visit_date DESC, id DESC
                 LIMIT 10",
            )
            .map_err(|e| e.to_string())?;

        for p in list.iter_mut() {
            let mut seen = std::collections::HashSet::new();
            let mut rec = Vec::new();
            if let Ok(srows) = sym_stmt.query_map(params![p.id], |r| r.get::<_, String>(0)) {
                for s in srows.flatten() {
                    let trimmed = s.trim().to_string();
                    let key = normalize_vi(&trimmed);
                    if !trimmed.is_empty() && key != "khong" && seen.insert(key) {
                        rec.push(trimmed);
                        if rec.len() >= 6 {
                            break;
                        }
                    }
                }
            }
            p.recent_symptoms = rec;
        }
        Ok(list)
    }

    pub fn list_drug_combos(&self) -> Result<Vec<DrugCombo>, String> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, items_json, sort_order FROM drug_combos ORDER BY sort_order ASC, id ASC")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| {
                let raw: String = row.get(2)?;
                let items: Vec<ComboItem> = serde_json::from_str(&raw).unwrap_or_default();
                Ok(DrugCombo {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    items,
                    sort_order: row.get(3)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn save_drug_combo(
        &self,
        id: i64,
        name: &str,
        items: &[ComboItem],
        sort_order: i64,
    ) -> Result<i64, String> {
        let cleaned = clean_spaces(name);
        if cleaned.is_empty() {
            return Err("Tên combo không được để trống".into());
        }
        let valid: Vec<ComboItem> = items
            .iter()
            .filter_map(|it| {
                let mn = clean_spaces(&it.medicine_name);
                if !mn.is_empty() && it.quantity > 0 {
                    Some(ComboItem {
                        medicine_name: mn,
                        quantity: it.quantity,
                    })
                } else {
                    None
                }
            })
            .collect();
        if valid.is_empty() {
            return Err("Combo phải có ít nhất 1 loại thuốc với số lượng > 0".into());
        }
        let order = if sort_order > 0 { sort_order } else { 50 };
        let json_str = serde_json::to_string(&valid).map_err(|e| e.to_string())?;
        if id > 0 {
            self.conn
                .execute(
                    "UPDATE drug_combos SET name = ?1, items_json = ?2, sort_order = ?3 WHERE id = ?4",
                    params![cleaned, json_str, order, id],
                )
                .map_err(|e| e.to_string())?;
            Ok(id)
        } else {
            self.conn
                .execute(
                    "INSERT INTO drug_combos(name, items_json, sort_order) VALUES (?1, ?2, ?3)",
                    params![cleaned, json_str, order],
                )
                .map_err(|_| format!("Combo '{}' đã tồn tại hoặc lỗi dữ liệu", cleaned))?;
            Ok(self.conn.last_insert_rowid())
        }
    }

    pub fn delete_drug_combo(&self, id: i64) -> Result<(), String> {
        self.conn
            .execute("DELETE FROM drug_combos WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn mine_top_combos(&self, limit: usize) -> Result<Vec<MinedCombo>, String> {
        let lim = if limit == 0 || limit > 40 { 20 } else { limit };
        let mut stmt = self
            .conn
            .prepare(
                "SELECT p.visit_id, m.name, p.quantity
                 FROM prescription_items p
                 JOIN medicines m ON m.id = p.medicine_id
                 ORDER BY p.visit_id ASC, m.name ASC",
            )
            .map_err(|e| e.to_string())?;

        let mut visit_agg: HashMap<i64, BTreeMap<String, i64>> = HashMap::new();
        let rows = stmt
            .query_map([], |row| {
                Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?, row.get::<_, i64>(2)?))
            })
            .map_err(|e| e.to_string())?;
        for r in rows {
            let (vid, mname, qty) = r.map_err(|e| e.to_string())?;
            let entry = visit_agg.entry(vid).or_default();
            *entry.entry(mname).or_insert(0) += qty;
        }

        let total_visits = visit_agg.len();
        if total_visits == 0 {
            return Ok(Vec::new());
        }

        let mut counts: HashMap<String, (Vec<ComboItem>, usize)> = HashMap::new();
        for (_, m_map) in visit_agg {
            let mut items = Vec::with_capacity(m_map.len());
            let mut parts = Vec::with_capacity(m_map.len());
            for (n, q) in m_map {
                parts.push(format!("{} x {}", n, q));
                items.push(ComboItem {
                    medicine_name: n,
                    quantity: q,
                });
            }
            let key = parts.join(" + ");
            let e = counts.entry(key).or_insert((items, 0));
            e.1 += 1;
        }

        let mut list: Vec<MinedCombo> = counts
            .into_iter()
            .filter(|(_, (_, cnt))| *cnt >= 2)
            .map(|(label, (items, count))| {
                let pct = ((count as f64) * 1000.0 / (total_visits as f64)).round() / 10.0;
                MinedCombo {
                    label,
                    items,
                    count,
                    percentage: pct,
                }
            })
            .collect();
        list.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.label.cmp(&b.label)));
        list.truncate(lim);
        Ok(list)
    }

    fn create_visit_tx(tx: &Transaction, input: &VisitInput) -> Result<i64, String> {
        let visit_date = parse_date_to_iso(&input.visit_date);
        let ym = visit_date[..7].to_string();
        let birth_year = if input.birth_year > 0 { input.birth_year } else { 2000 };
        let address = if input.address.trim().is_empty() {
            "Không".to_string()
        } else {
            clean_spaces(&input.address)
        };
        let symptoms = if input.symptoms.trim().is_empty() {
            "Không".to_string()
        } else {
            input.symptoms.trim().to_string()
        };
        let drugs_text = if input.drugs_text.trim().is_empty() {
            "Không".to_string()
        } else {
            input.drugs_text.trim().to_string()
        };
        let protocol = if input.protocol.trim().is_empty() {
            "Không".to_string()
        } else {
            input.protocol.trim().to_string()
        };

        let patient_id = Self::upsert_patient_tx(tx, &input.full_name, &input.phone, birth_year, &address)?;
        let name_clean = clean_spaces(&input.full_name);

        tx.execute(
            "INSERT INTO visits(
                patient_id, visit_date, year_month, phone, full_name, full_name_norm,
                birth_year, address, address_norm, symptoms, drugs_text, drugs_norm, protocol
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                patient_id,
                visit_date,
                ym,
                input.phone.trim(),
                name_clean,
                normalize_vi(&name_clean),
                birth_year,
                address,
                normalize_vi(&address),
                symptoms,
                drugs_text,
                normalize_vi(&drugs_text),
                protocol
            ],
        )
        .map_err(|e| e.to_string())?;
        let visit_id = tx.last_insert_rowid();

        for (med_name, qty) in parse_drug_lines(&drugs_text) {
            let med_id = Self::ensure_medicine_tx(tx, &med_name)?;
            tx.execute(
                "INSERT INTO prescription_items(visit_id, medicine_id, quantity, visit_date, year_month)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![visit_id, med_id, qty, visit_date, ym],
            )
            .map_err(|e| e.to_string())?;
        }
        Ok(visit_id)
    }

    pub fn create_visit(&mut self, input: &VisitInput) -> Result<i64, String> {
        let tx = self.conn.transaction().map_err(|e| e.to_string())?;
        let id = Self::create_visit_tx(&tx, input)?;
        tx.commit().map_err(|e| e.to_string())?;
        let ym = parse_date_to_iso(&input.visit_date)[..7].to_string();
        let _ = self.sync_visit_month_json(&ym);
        self.auto_learn_symptom_keywords(&input.symptoms);
        Ok(id)
    }

    pub fn update_visit(&mut self, id: i64, input: &VisitInput) -> Result<(), String> {
        let old_ym = self.get_visit_ym(id);
        let tx = self.conn.transaction().map_err(|e| e.to_string())?;
        let visit_date = parse_date_to_iso(&input.visit_date);
        let ym = visit_date[..7].to_string();
        let birth_year = if input.birth_year > 0 { input.birth_year } else { 2000 };
        let address = if input.address.trim().is_empty() {
            "Không".to_string()
        } else {
            clean_spaces(&input.address)
        };
        let name_clean = clean_spaces(&input.full_name);
        let symptoms = input.symptoms.trim().to_string();
        let drugs_text = input.drugs_text.trim().to_string();
        let protocol = input.protocol.trim().to_string();

        let patient_id = Self::upsert_patient_tx(&tx, &name_clean, &input.phone, birth_year, &address)?;

        tx.execute(
            "UPDATE visits
             SET patient_id = ?1, visit_date = ?2, year_month = ?3, phone = ?4, full_name = ?5,
                 full_name_norm = ?6, birth_year = ?7, address = ?8, address_norm = ?9,
                 symptoms = ?10, drugs_text = ?11, drugs_norm = ?12, protocol = ?13,
                 updated_at = datetime('now', 'localtime')
             WHERE id = ?14",
            params![
                patient_id,
                visit_date,
                ym,
                input.phone.trim(),
                name_clean,
                normalize_vi(&name_clean),
                birth_year,
                address,
                normalize_vi(&address),
                symptoms,
                drugs_text,
                normalize_vi(&drugs_text),
                protocol,
                id
            ],
        )
        .map_err(|e| e.to_string())?;

        tx.execute("DELETE FROM prescription_items WHERE visit_id = ?1", params![id])
            .map_err(|e| e.to_string())?;

        for (med_name, qty) in parse_drug_lines(&drugs_text) {
            let med_id = Self::ensure_medicine_tx(&tx, &med_name)?;
            tx.execute(
                "INSERT INTO prescription_items(visit_id, medicine_id, quantity, visit_date, year_month)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![id, med_id, qty, visit_date, ym],
            )
            .map_err(|e| e.to_string())?;
        }

        tx.commit().map_err(|e| e.to_string())?;
        let _ = self.sync_visit_month_json(&ym);
        if let Some(oym) = old_ym {
            if oym != ym {
                let _ = self.sync_visit_month_json(&oym);
            }
        }
        self.auto_learn_symptom_keywords(&input.symptoms);
        Ok(())
    }

    pub fn delete_visit(&mut self, id: i64) -> Result<(), String> {
        let old_ym = self.get_visit_ym(id);
        let tx = self.conn.transaction().map_err(|e| e.to_string())?;
        tx.execute("DELETE FROM prescription_items WHERE visit_id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        tx.execute("DELETE FROM visits WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        tx.commit().map_err(|e| e.to_string())?;
        if let Some(oym) = old_ym {
            let _ = self.sync_visit_month_json(&oym);
        }
        Ok(())
    }

    pub fn list_visits(
        &self,
        query: &str,
        from_date: &str,
        to_date: &str,
        page: i64,
        page_size: i64,
    ) -> Result<VisitsPage, String> {
        let page = if page < 1 { 1 } else { page };
        let page_size = if page_size < 1 || page_size > 100000 { 50 } else { page_size };

        let mut clauses: Vec<String> = vec!["1=1".to_string()];
        let mut values: Vec<Value> = Vec::new();

        if !from_date.trim().is_empty() {
            clauses.push("visit_date >= ?".to_string());
            values.push(Value::Text(parse_date_to_iso(from_date)));
        }
        if !to_date.trim().is_empty() {
            clauses.push("visit_date <= ?".to_string());
            values.push(Value::Text(parse_date_to_iso(to_date)));
        }
        if !query.trim().is_empty() {
            let norm = normalize_vi(query);
            for term in norm.split_whitespace() {
                let like = format!("%{}%", term);
                clauses.push(
                    "(full_name_norm LIKE ? OR phone LIKE ? OR address_norm LIKE ? OR drugs_norm LIKE ? OR symptoms LIKE ?)"
                        .to_string(),
                );
                for _ in 0..5 {
                    values.push(Value::Text(like.clone()));
                }
            }
        }

        let where_sql = clauses.join(" AND ");
        let count_sql = format!("SELECT COUNT(*) FROM visits WHERE {}", where_sql);
        let total: i64 = self
            .conn
            .query_row(&count_sql, params_from_iter(values.iter()), |row| row.get(0))
            .map_err(|e| e.to_string())?;

        let offset = (page - 1) * page_size;
        let mut list_vals = values;
        list_vals.push(Value::Integer(page_size));
        list_vals.push(Value::Integer(offset));

        let list_sql = format!(
            "SELECT id, patient_id, visit_date, phone, full_name, birth_year, address, symptoms, drugs_text, protocol
             FROM visits
             WHERE {}
             ORDER BY visit_date DESC, id DESC
             LIMIT ? OFFSET ?",
            where_sql
        );

        let mut stmt = self.conn.prepare(&list_sql).map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params_from_iter(list_vals.iter()), |row| {
                Ok(VisitRow {
                    id: row.get(0)?,
                    patient_id: row.get(1)?,
                    visit_date: row.get(2)?,
                    phone: row.get(3)?,
                    full_name: row.get(4)?,
                    birth_year: row.get(5)?,
                    address: row.get(6)?,
                    symptoms: row.get(7)?,
                    drugs_text: row.get(8)?,
                    protocol: row.get(9)?,
                })
            })
            .map_err(|e| e.to_string())?;
        let items = rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?;
        Ok(VisitsPage { items, total })
    }

    pub fn import_drugs_batch(&mut self, import_date: &str, raw_text: &str) -> Result<i64, String> {
        let items = parse_drug_lines(raw_text);
        if items.is_empty() {
            return Err("Không nhận diện được dòng thuốc hợp lệ (cần dạng: Tên thuốc x Số lượng)".into());
        }
        let iso_date = parse_date_to_iso(import_date);
        let ym = iso_date[..7].to_string();

        let tx = self.conn.transaction().map_err(|e| e.to_string())?;
        for (med_name, qty) in &items {
            let med_id = Self::ensure_medicine_tx(&tx, med_name)?;
            tx.execute(
                "INSERT INTO drug_imports(import_date, year_month, medicine_id, quantity) VALUES (?1, ?2, ?3, ?4)",
                params![iso_date, ym, med_id, qty],
            )
            .map_err(|e| e.to_string())?;
        }
        tx.commit().map_err(|e| e.to_string())?;
        let _ = self.sync_import_month_json(&ym);
        Ok(items.len() as i64)
    }

    pub fn list_recent_imports(&self, limit: i64) -> Result<Vec<RecentImport>, String> {
        let lim = if limit <= 0 || limit > 200 { 40 } else { limit };
        let mut stmt = self
            .conn
            .prepare(
                "SELECT di.id, di.import_date, m.name, di.quantity
                 FROM drug_imports di
                 JOIN medicines m ON m.id = di.medicine_id
                 ORDER BY di.import_date DESC, di.id DESC
                 LIMIT ?1",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![lim], |row| {
                Ok(RecentImport {
                    id: row.get(0)?,
                    import_date: row.get(1)?,
                    medicine_name: row.get(2)?,
                    quantity: row.get(3)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn delete_drug_import(&self, id: i64) -> Result<(), String> {
        let old_ym = self.get_import_ym(id);
        self.conn
            .execute("DELETE FROM drug_imports WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        if let Some(oym) = old_ym {
            let _ = self.sync_import_month_json(&oym);
        }
        Ok(())
    }

    pub fn drug_export_totals(&self, start_date: &str, end_date: &str) -> Result<Vec<DrugTotal>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT m.id, m.name, SUM(p.quantity) AS total_qty
                 FROM prescription_items p
                 JOIN medicines m ON m.id = p.medicine_id
                 WHERE p.visit_date BETWEEN ?1 AND ?2
                 GROUP BY m.id, m.name
                 ORDER BY total_qty DESC, m.name ASC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(
                params![parse_date_to_iso(start_date), parse_date_to_iso(end_date)],
                |row| {
                    Ok(DrugTotal {
                        medicine_id: row.get(0)?,
                        medicine_name: row.get(1)?,
                        total_quantity: row.get(2)?,
                    })
                },
            )
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn drug_import_totals(&self, start_date: &str, end_date: &str) -> Result<Vec<DrugTotal>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT m.id, m.name, SUM(d.quantity) AS total_qty
                 FROM drug_imports d
                 JOIN medicines m ON m.id = d.medicine_id
                 WHERE d.import_date BETWEEN ?1 AND ?2
                 GROUP BY m.id, m.name
                 ORDER BY total_qty DESC, m.name ASC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(
                params![parse_date_to_iso(start_date), parse_date_to_iso(end_date)],
                |row| {
                    Ok(DrugTotal {
                        medicine_id: row.get(0)?,
                        medicine_name: row.get(1)?,
                        total_quantity: row.get(2)?,
                    })
                },
            )
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn drug_remainder(&self, start_date: &str, end_date: &str) -> Result<Vec<DrugBalance>, String> {
        let s = parse_date_to_iso(start_date);
        let e = parse_date_to_iso(end_date);
        let mut stmt = self
            .conn
            .prepare(
                "WITH imp AS (
                    SELECT medicine_id, SUM(quantity) AS total_in
                    FROM drug_imports
                    WHERE import_date BETWEEN ?1 AND ?2
                    GROUP BY medicine_id
                 ),
                 exp AS (
                    SELECT medicine_id, SUM(quantity) AS total_out
                    FROM prescription_items
                    WHERE visit_date BETWEEN ?3 AND ?4
                    GROUP BY medicine_id
                 )
                 SELECT
                    m.id,
                    m.name,
                    COALESCE(imp.total_in, 0) AS total_in,
                    COALESCE(exp.total_out, 0) AS total_out,
                    COALESCE(imp.total_in, 0) - COALESCE(exp.total_out, 0) AS remainder
                 FROM medicines m
                 LEFT JOIN imp ON imp.medicine_id = m.id
                 LEFT JOIN exp ON exp.medicine_id = m.id
                 WHERE COALESCE(imp.total_in, 0) > 0 OR COALESCE(exp.total_out, 0) > 0
                 ORDER BY m.name ASC",
            )
            .map_err(|err| err.to_string())?;
        let rows = stmt
            .query_map(params![s, e, s, e], |row| {
                Ok(DrugBalance {
                    medicine_id: row.get(0)?,
                    medicine_name: row.get(1)?,
                    total_import: row.get(2)?,
                    total_export: row.get(3)?,
                    remainder: row.get(4)?,
                })
            })
            .map_err(|err| err.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|err| err.to_string())
    }

    pub fn drug_period_report(&self, mode: &str, period: &str) -> Result<Vec<DrugBalance>, String> {
        if mode == "year" {
            let start_ym = format!("{}-01", period);
            let end_ym = format!("{}-12", period);
            let mut stmt = self
                .conn
                .prepare(
                    "SELECT
                        m.id,
                        m.name,
                        SUM(s.total_import) AS total_in,
                        SUM(s.total_export) AS total_out,
                        SUM(s.total_import - s.total_export) AS remainder
                     FROM monthly_drug_stats s
                     JOIN medicines m ON m.id = s.medicine_id
                     WHERE s.year_month BETWEEN ?1 AND ?2
                     GROUP BY m.id, m.name
                     HAVING total_in > 0 OR total_out > 0
                     ORDER BY total_out DESC, m.name ASC",
                )
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map(params![start_ym, end_ym], |row| {
                    Ok(DrugBalance {
                        medicine_id: row.get(0)?,
                        medicine_name: row.get(1)?,
                        total_import: row.get(2)?,
                        total_export: row.get(3)?,
                        remainder: row.get(4)?,
                    })
                })
                .map_err(|e| e.to_string())?;
            rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
        } else {
            let mut stmt = self
                .conn
                .prepare(
                    "SELECT
                        m.id,
                        m.name,
                        s.total_import,
                        s.total_export,
                        s.total_import - s.total_export AS remainder
                     FROM monthly_drug_stats s
                     JOIN medicines m ON m.id = s.medicine_id
                     WHERE s.year_month = ?1 AND (s.total_import > 0 OR s.total_export > 0)
                     ORDER BY s.total_export DESC, m.name ASC",
                )
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map(params![period], |row| {
                    Ok(DrugBalance {
                        medicine_id: row.get(0)?,
                        medicine_name: row.get(1)?,
                        total_import: row.get(2)?,
                        total_export: row.get(3)?,
                        remainder: row.get(4)?,
                    })
                })
                .map_err(|e| e.to_string())?;
            rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
        }
    }

    pub fn rebuild_monthly_stats(&mut self) -> Result<(), String> {
        let tx = self.conn.transaction().map_err(|e| e.to_string())?;
        tx.execute_batch(
            "
            DELETE FROM monthly_drug_stats;
            INSERT INTO monthly_drug_stats(year_month, medicine_id, total_import, total_export)
            SELECT year_month, medicine_id, SUM(quantity), 0
            FROM drug_imports
            GROUP BY year_month, medicine_id;

            INSERT INTO monthly_drug_stats(year_month, medicine_id, total_import, total_export)
            SELECT year_month, medicine_id, 0, SUM(quantity)
            FROM prescription_items
            GROUP BY year_month, medicine_id
            ON CONFLICT(year_month, medicine_id)
            DO UPDATE SET total_export = excluded.total_export;
            ",
        )
        .map_err(|e| e.to_string())?;
        tx.commit().map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn import_visits_csv(&mut self, csv_text: &str) -> Result<ImportCSVResult, String> {
        let cleaned = csv_text.trim_start_matches('\u{feff}');
        let mut rdr = csv::ReaderBuilder::new()
            .has_headers(false)
            .flexible(true)
            .from_reader(cleaned.as_bytes());

        let tx = self.conn.transaction().map_err(|e| e.to_string())?;
        let mut imported = 0i64;
        let mut skipped = 0i64;

        for (idx, rec_res) in rdr.records().enumerate() {
            let rec = match rec_res {
                Ok(r) => r,
                Err(_) => {
                    skipped += 1;
                    continue;
                }
            };
            if rec.len() < 3 {
                skipped += 1;
                continue;
            }
            let get_col = |i: usize| rec.get(i).unwrap_or("").trim().to_string();
            if idx == 0 {
                let c0 = normalize_vi(&get_col(0));
                let c2 = normalize_vi(&get_col(2));
                if c0.contains("ngay") || c2.contains("ho va ten") {
                    continue;
                }
            }
            let phone = get_col(1);
            let full_name = get_col(2);
            if phone.is_empty() && full_name.is_empty() {
                skipped += 1;
                continue;
            }
            let birth_year = get_col(3).parse::<i64>().unwrap_or(2000);
            let input = VisitInput {
                visit_date: get_col(0),
                phone,
                full_name,
                birth_year,
                address: get_col(4),
                symptoms: get_col(5),
                drugs_text: get_col(6),
                protocol: get_col(7),
            };
            Self::create_visit_tx(&tx, &input)?;
            imported += 1;
        }
        tx.commit().map_err(|e| e.to_string())?;
        let _ = self.sync_all_json();
        Ok(ImportCSVResult { imported, skipped })
    }

    pub fn json_base_dir(&self) -> PathBuf {
        self.db_path
            .parent()
            .unwrap_or_else(|| std::path::Path::new("."))
            .join("json")
    }

    fn get_visit_ym(&self, id: i64) -> Option<String> {
        self.conn
            .query_row("SELECT year_month FROM visits WHERE id = ?1", params![id], |r| {
                r.get::<_, String>(0)
            })
            .optional()
            .ok()
            .flatten()
    }

    fn get_import_ym(&self, id: i64) -> Option<String> {
        self.conn
            .query_row(
                "SELECT year_month FROM drug_imports WHERE id = ?1",
                params![id],
                |r| r.get::<_, String>(0),
            )
            .optional()
            .ok()
            .flatten()
    }

    fn atomic_write_json<T: Serialize>(dest: &PathBuf, value: &T) -> Result<(), String> {
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let bytes = serde_json::to_vec_pretty(value).map_err(|e| e.to_string())?;
        let tmp = dest.with_extension("json.tmp");
        fs::write(&tmp, bytes).map_err(|e| e.to_string())?;
        fs::rename(&tmp, dest).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn sync_visit_month_json(&self, year_month: &str) -> Result<(), String> {
        if year_month.len() < 7 {
            return Ok(());
        }
        let year = &year_month[..4];
        let dest = self
            .json_base_dir()
            .join(year)
            .join(format!("{}.json", year_month));
        let mut stmt = self
            .conn
            .prepare(
                "SELECT visit_date, phone, full_name, birth_year, address, symptoms, drugs_text, protocol
                 FROM visits
                 WHERE year_month = ?1
                 ORDER BY visit_date ASC, id ASC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![year_month], |r| {
                Ok(JsonVisitRecord {
                    visit_date: r.get(0)?,
                    phone: r.get(1)?,
                    full_name: r.get(2)?,
                    birth_year: r.get(3)?,
                    address: r.get(4)?,
                    symptoms: r.get(5)?,
                    drugs_text: r.get(6)?,
                    protocol: r.get(7)?,
                })
            })
            .map_err(|e| e.to_string())?;
        let visits: Vec<JsonVisitRecord> =
            rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?;
        if visits.is_empty() {
            let _ = fs::remove_file(&dest);
            return Ok(());
        }
        let payload = MonthlyVisitsFile {
            year_month: year_month.to_string(),
            count: visits.len(),
            updated_at: Local::now().to_rfc3339(),
            visits,
        };
        Self::atomic_write_json(&dest, &payload)
    }

    pub fn sync_import_month_json(&self, year_month: &str) -> Result<(), String> {
        if year_month.len() < 7 {
            return Ok(());
        }
        let year = &year_month[..4];
        let dest = self
            .json_base_dir()
            .join("imports")
            .join(year)
            .join(format!("{}.json", year_month));
        let mut stmt = self
            .conn
            .prepare(
                "SELECT di.import_date, m.name, di.quantity
                 FROM drug_imports di
                 JOIN medicines m ON m.id = di.medicine_id
                 WHERE di.year_month = ?1
                 ORDER BY di.import_date ASC, di.id ASC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![year_month], |r| {
                Ok(JsonDrugImportRecord {
                    import_date: r.get(0)?,
                    medicine_name: r.get(1)?,
                    quantity: r.get(2)?,
                })
            })
            .map_err(|e| e.to_string())?;
        let imports: Vec<JsonDrugImportRecord> =
            rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?;
        if imports.is_empty() {
            let _ = fs::remove_file(&dest);
            return Ok(());
        }
        let payload = MonthlyImportsFile {
            year_month: year_month.to_string(),
            count: imports.len(),
            updated_at: Local::now().to_rfc3339(),
            imports,
        };
        Self::atomic_write_json(&dest, &payload)
    }

    pub fn sync_all_json(&self) -> Result<SyncJsonResult, String> {
        let mut written = 0usize;
        let visit_months: Vec<String> = {
            let mut stmt = self
                .conn
                .prepare("SELECT DISTINCT year_month FROM visits ORDER BY year_month ASC")
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map([], |r| r.get::<_, String>(0))
                .map_err(|e| e.to_string())?;
            rows.filter_map(|x| x.ok()).collect()
        };
        for ym in visit_months {
            self.sync_visit_month_json(&ym)?;
            written += 1;
        }
        let import_months: Vec<String> = {
            let mut stmt = self
                .conn
                .prepare("SELECT DISTINCT year_month FROM drug_imports ORDER BY year_month ASC")
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map([], |r| r.get::<_, String>(0))
                .map_err(|e| e.to_string())?;
            rows.filter_map(|x| x.ok()).collect()
        };
        for ym in import_months {
            self.sync_import_month_json(&ym)?;
            written += 1;
        }
        Ok(SyncJsonResult {
            files_written: written,
        })
    }

    fn collect_json_files(dir: &PathBuf, out: &mut Vec<PathBuf>) {
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    Self::collect_json_files(&p, out);
                } else if p
                    .extension()
                    .and_then(|s| s.to_str())
                    .map(|s| s.eq_ignore_ascii_case("json"))
                    .unwrap_or(false)
                {
                    out.push(p);
                }
            }
        }
    }

    pub fn count_json_partition_files(&self) -> usize {
        let base = self.json_base_dir();
        if !base.exists() {
            return 0;
        }
        let mut files = Vec::new();
        Self::collect_json_files(&base, &mut files);
        files.len()
    }

    fn bootstrap_from_json_if_empty(&mut self) -> Result<(), String> {
        let existing: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM visits", [], |r| r.get(0))
            .unwrap_or(0);
        if existing > 0 {
            return Ok(());
        }
        let base = self.json_base_dir();
        if !base.exists() {
            return Ok(());
        }
        let mut all_files = Vec::new();
        Self::collect_json_files(&base, &mut all_files);
        if all_files.is_empty() {
            return Ok(());
        }
        all_files.sort();

        let imports_dir = base.join("imports");
        let mut visit_files = Vec::new();
        let mut import_files = Vec::new();
        for f in all_files {
            if f.starts_with(&imports_dir) {
                import_files.push(f);
            } else {
                visit_files.push(f);
            }
        }

        let tx = self.conn.transaction().map_err(|e| e.to_string())?;
        for f in visit_files {
            let Ok(raw) = fs::read_to_string(&f) else { continue };
            let recs: Vec<JsonVisitRecord> = if let Ok(w) = serde_json::from_str::<MonthlyVisitsFile>(&raw) {
                w.visits
            } else if let Ok(v) = serde_json::from_str::<Vec<JsonVisitRecord>>(&raw) {
                v
            } else {
                continue;
            };
            for r in recs {
                if r.full_name.trim().is_empty() && r.phone.trim().is_empty() {
                    continue;
                }
                let input = VisitInput {
                    visit_date: r.visit_date,
                    phone: r.phone,
                    full_name: r.full_name,
                    birth_year: r.birth_year,
                    address: r.address,
                    symptoms: r.symptoms,
                    drugs_text: r.drugs_text,
                    protocol: r.protocol,
                };
                Self::create_visit_tx(&tx, &input)?;
            }
        }
        for f in import_files {
            let Ok(raw) = fs::read_to_string(&f) else { continue };
            let recs: Vec<JsonDrugImportRecord> = if let Ok(w) = serde_json::from_str::<MonthlyImportsFile>(&raw) {
                w.imports
            } else if let Ok(v) = serde_json::from_str::<Vec<JsonDrugImportRecord>>(&raw) {
                v
            } else {
                continue;
            };
            for r in recs {
                if r.medicine_name.trim().is_empty() || r.quantity <= 0 {
                    continue;
                }
                let iso_date = parse_date_to_iso(&r.import_date);
                let ym = iso_date[..7].to_string();
                let med_id = Self::ensure_medicine_tx(&tx, &r.medicine_name)?;
                tx.execute(
                    "INSERT INTO drug_imports(import_date, year_month, medicine_id, quantity) VALUES (?1, ?2, ?3, ?4)",
                    params![iso_date, ym, med_id, r.quantity],
                )
                .map_err(|e| e.to_string())?;
            }
        }
        tx.commit().map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn backup_database(&self) -> Result<BackupResult, String> {
        let backup_dir = self
            .db_path
            .parent()
            .unwrap_or_else(|| std::path::Path::new("."))
            .join("backups");
        fs::create_dir_all(&backup_dir).map_err(|e| e.to_string())?;
        let filename = format!("clinic_backup_{}.db", Local::now().format("%Y%m%d_%H%M%S"));
        let dest = backup_dir.join(filename);
        let dest_str = dest.to_string_lossy().replace('\'', "''");
        self.conn
            .execute_batch(&format!("VACUUM INTO '{}';", dest_str))
            .map_err(|e| e.to_string())?;
        Ok(BackupResult {
            backup_path: dest.to_string_lossy().to_string(),
        })
    }

    pub fn encrypted_bundle_path(&self) -> PathBuf {
        self.db_path
            .parent()
            .unwrap_or_else(|| std::path::Path::new("."))
            .join("clinic_data.enc")
    }

    pub fn has_encrypted_bundle(&self) -> bool {
        let p = self.encrypted_bundle_path();
        fs::metadata(&p)
            .map(|m| m.is_file() && m.len() > 52)
            .unwrap_or(false)
    }

    pub fn export_encrypted_bundle(&self, password: &str, custom_out: Option<PathBuf>) -> Result<EncryptedBundleResult, String> {
        let out_path = custom_out.unwrap_or_else(|| self.encrypted_bundle_path());
        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let tmp_snap = out_path.with_extension("snap.db");
        let _ = fs::remove_file(&tmp_snap);
        let escaped = tmp_snap.to_string_lossy().replace('\'', "''");
        self.conn
            .execute_batch(&format!("VACUUM INTO '{}';", escaped))
            .map_err(|e| format!("Tạo ảnh chụp DB thất bại: {}", e))?;

        let plain = fs::read(&tmp_snap).map_err(|e| e.to_string())?;
        let _ = fs::remove_file(&tmp_snap);
        let enc_bytes = crate::crypto::encrypt_bytes_clncenc1(&plain, password)?;
        let tmp_enc = out_path.with_extension("enc.tmp");
        fs::write(&tmp_enc, enc_bytes).map_err(|e| e.to_string())?;
        fs::rename(&tmp_enc, &out_path).map_err(|e| e.to_string())?;
        Ok(EncryptedBundleResult {
            enc_path: out_path.to_string_lossy().to_string(),
        })
    }

    pub fn unlock_encrypted_bundle(&mut self, password: &str, custom_in: Option<PathBuf>) -> Result<SystemInfo, String> {
        let in_path = custom_in.unwrap_or_else(|| self.encrypted_bundle_path());
        let blob = fs::read(&in_path)
            .map_err(|_| format!("Không tìm thấy file mã hóa tại {}", in_path.to_string_lossy()))?;
        let plain_db = crate::crypto::decrypt_bytes_clncenc1(&blob, password)?;

        let target_db = self.db_path.clone();
        // Temporarily swap to an in-memory SQLite handle so Windows releases the file lock on target_db
        self.conn = Connection::open_in_memory().map_err(|e| e.to_string())?;
        let _ = fs::remove_file(format!("{}-wal", target_db.to_string_lossy()));
        let _ = fs::remove_file(format!("{}-shm", target_db.to_string_lossy()));

        let tmp_db = target_db.with_extension("dec.tmp");
        fs::write(&tmp_db, plain_db).map_err(|e| e.to_string())?;
        fs::rename(&tmp_db, &target_db).map_err(|e| e.to_string())?;

        let reopened = Store::open(Some(target_db))?;
        self.conn = reopened.conn;
        self.db_path = reopened.db_path;
        let _ = self.sync_all_json();
        self.system_info()
    }

    pub fn system_info(&self) -> Result<SystemInfo, String> {
        let patient_count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM patients", [], |r| r.get(0))
            .unwrap_or(0);
        let visit_count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM visits", [], |r| r.get(0))
            .unwrap_or(0);
        let prescription_count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM prescription_items", [], |r| r.get(0))
            .unwrap_or(0);
        let location_count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM locations", [], |r| r.get(0))
            .unwrap_or(0);
        Ok(SystemInfo {
            engine: "Tauri v2 + Rust SQLite Static (Phương án B)".to_string(),
            db_path: self.db_path.to_string_lossy().to_string(),
            json_dir: self.json_base_dir().to_string_lossy().to_string(),
            json_file_count: self.count_json_partition_files(),
            has_encrypted_bundle: self.has_encrypted_bundle(),
            patient_count,
            visit_count,
            prescription_count,
            location_count,
        })
    }

    pub fn auto_learn_symptom_keywords(&self, symptoms: &str) {
        let phrases = extract_symptom_organ_phrases(symptoms);
        if phrases.is_empty() {
            return;
        }
        let mut candidates: HashMap<String, String> = HashMap::new();
        for p in phrases {
            let norm = normalize_vi(&p);
            let exists: i64 = self
                .conn
                .query_row(
                    "SELECT COUNT(*) FROM symptom_keywords WHERE kind = 'organ' AND label_norm = ?1",
                    params![norm],
                    |r| r.get(0),
                )
                .unwrap_or(0);
            if exists == 0 {
                candidates.insert(norm, p);
            }
        }
        if candidates.is_empty() {
            return;
        }

        let mut stmt = match self
            .conn
            .prepare("SELECT symptoms FROM visits WHERE TRIM(COALESCE(symptoms, '')) != ''")
        {
            Ok(s) => s,
            Err(_) => return,
        };
        let mut counts: HashMap<String, usize> = HashMap::new();
        if let Ok(rows) = stmt.query_map([], |r| r.get::<_, String>(0)) {
            for sym in rows.flatten() {
                for ph in extract_symptom_organ_phrases(&sym) {
                    let n = normalize_vi(&ph);
                    if candidates.contains_key(&n) {
                        *counts.entry(n).or_insert(0) += 1;
                    }
                }
            }
        }
        for (norm, label) in candidates {
            if *counts.get(&norm).unwrap_or(&0) >= 2 {
                let cat = infer_organ_category(&norm);
                let _ = self.conn.execute(
                    "INSERT OR IGNORE INTO symptom_keywords(kind, label, label_norm, category, sort_order, is_auto, is_hidden)
                     VALUES ('organ', ?1, ?2, ?3, 200, 1, 0)",
                    params![label, norm, cat],
                );
            }
        }
    }

    pub fn list_symptom_keywords(&self) -> Result<Vec<SymptomKeyword>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, kind, label, category, sort_order, is_auto
                 FROM symptom_keywords
                 WHERE is_hidden = 0
                 ORDER BY kind ASC, sort_order ASC, id ASC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok(SymptomKeyword {
                    id: r.get(0)?,
                    kind: r.get(1)?,
                    label: r.get(2)?,
                    category: r.get(3)?,
                    sort_order: r.get(4)?,
                    is_auto: r.get(5)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn save_symptom_keyword(
        &self,
        id: i64,
        kind: &str,
        label: &str,
        category: &str,
        sort_order: i64,
    ) -> Result<i64, String> {
        let k_low = kind.trim().to_lowercase();
        let kind_clean = if k_low == "method" { "method" } else { "organ" };
        let label_clean = clean_spaces(label);
        if label_clean.is_empty() {
            return Err("Tên từ khóa không được để trống".to_string());
        }
        let norm = normalize_vi(&label_clean);
        let c_low = category.trim().to_lowercase();
        let cat_clean = if kind_clean == "method" {
            "method".to_string()
        } else if c_low == "k" || c_low == "neck" || c_low == "organ" {
            c_low
        } else {
            infer_organ_category(&norm).to_string()
        };
        let ord = if sort_order > 0 { sort_order } else { 100 };

        if id > 0 {
            self.conn
                .execute(
                    "UPDATE symptom_keywords
                     SET kind = ?1, label = ?2, label_norm = ?3, category = ?4, sort_order = ?5, is_auto = 0, is_hidden = 0
                     WHERE id = ?6",
                    params![kind_clean, label_clean, norm, cat_clean, ord, id],
                )
                .map_err(|e| e.to_string())?;
            return Ok(id);
        }

        if let Ok(Some(existing_id)) = self
            .conn
            .query_row(
                "SELECT id FROM symptom_keywords WHERE kind = ?1 AND label_norm = ?2",
                params![kind_clean, norm],
                |r| r.get::<_, i64>(0),
            )
            .optional()
        {
            self.conn
                .execute(
                    "UPDATE symptom_keywords
                     SET label = ?1, category = ?2, sort_order = ?3, is_auto = 0, is_hidden = 0
                     WHERE id = ?4",
                    params![label_clean, cat_clean, ord, existing_id],
                )
                .map_err(|e| e.to_string())?;
            return Ok(existing_id);
        }

        self.conn
            .execute(
                "INSERT INTO symptom_keywords(kind, label, label_norm, category, sort_order, is_auto, is_hidden)
                 VALUES (?1, ?2, ?3, ?4, ?5, 0, 0)",
                params![kind_clean, label_clean, norm, cat_clean, ord],
            )
            .map_err(|e| e.to_string())?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn delete_symptom_keyword(&self, id: i64) -> Result<(), String> {
        self.conn
            .execute(
                "UPDATE symptom_keywords SET is_hidden = 1 WHERE id = ?1",
                params![id],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn mine_symptom_keywords(
        &self,
        min_count: usize,
        limit: usize,
    ) -> Result<Vec<MinedSymptomKeyword>, String> {
        let min_c = if min_count == 0 { 2 } else { min_count };
        let lim = if limit == 0 { 40 } else { limit };

        let mut active_set = std::collections::HashSet::new();
        if let Ok(mut kstmt) = self
            .conn
            .prepare("SELECT label_norm FROM symptom_keywords WHERE kind = 'organ' AND is_hidden = 0")
        {
            if let Ok(rows) = kstmt.query_map([], |r| r.get::<_, String>(0)) {
                for n in rows.flatten() {
                    active_set.insert(n);
                }
            }
        }

        let mut stmt = self
            .conn
            .prepare("SELECT symptoms FROM visits WHERE TRIM(COALESCE(symptoms, '')) != ''")
            .map_err(|e| e.to_string())?;
        let mut stats: HashMap<String, (usize, HashMap<String, usize>)> = HashMap::new();
        let rows = stmt
            .query_map([], |r| r.get::<_, String>(0))
            .map_err(|e| e.to_string())?;
        for sym in rows.flatten() {
            for ph in extract_symptom_organ_phrases(&sym) {
                let n = normalize_vi(&ph);
                let entry = stats.entry(n).or_insert_with(|| (0, HashMap::new()));
                entry.0 += 1;
                *entry.1.entry(ph).or_insert(0) += 1;
            }
        }

        let mut out: Vec<MinedSymptomKeyword> = Vec::new();
        for (norm, (cnt, variants)) in stats {
            if cnt < min_c {
                continue;
            }
            let best_label = variants
                .into_iter()
                .max_by_key(|(_, vc)| *vc)
                .map(|(k, _)| k)
                .unwrap_or_else(|| norm.clone());
            out.push(MinedSymptomKeyword {
                label: best_label,
                category: infer_organ_category(&norm).to_string(),
                count: cnt,
                in_keywords: active_set.contains(&norm),
            });
        }
        out.sort_by(|a, b| {
            a.in_keywords
                .cmp(&b.in_keywords)
                .then_with(|| b.count.cmp(&a.count))
                .then_with(|| a.label.cmp(&b.label))
        });
        if out.len() > lim {
            out.truncate(lim);
        }
        Ok(out)
    }
}

fn sym_lead_prefix_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)^\s*(t\.?k\.?|tái\s*khám|tkhám|khám)\s*[-:.,]*\s*").unwrap())
}

fn sym_lead_method_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)^\s*(thay\s*băng|lấy\s*thuốc|sau\s*mổ|mổ|tiểu\s*phẫu|cắt\s*chỉ|rạch|hút\s*dịch|chọc\s*hút|lấy\s*kq(\s*(fna|gpb|hmmd))?|g[ởử]i\s*gpb|fna|siêu\s*âm|tư\s*vấn\s*mổ\s*bv)\s*[-:.,]*\s*")
            .unwrap()
    })
}

fn sym_trail_method_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)\s*\+?\s*(g[ởử]i\s*gpb|lấy\s*kq(\s*(fna|gpb|hmmd))?|lấy\s*thuốc|xét\s*nghiệm\s*fna|fna|hút\s*dịch)\s*$")
            .unwrap()
    })
}

fn sym_inner_tk_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)\b(tk|t\.?k\.?|tkhám)\b").unwrap())
}

fn sym_split_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"[+,;]+").unwrap())
}

fn is_ignored_symptom_norm(norm: &str) -> bool {
    matches!(
        norm,
        "" | "khong"
            | "k"
            | "tk"
            | "kham"
            | "tkham"
            | "thay bang"
            | "lay thuoc"
            | "mo"
            | "sau mo"
            | "cat chi"
            | "fna"
            | "lay kq"
            | "lay kq fna"
            | "lay kq gpb"
            | "lay kq hmmd"
            | "goi gpb"
            | "gui gpb"
            | "hut dich"
            | "sieu am"
            | "va hmmd"
            | "xem kq fna"
            | "zalo"
            | "tu van mo bv"
            | "da mo"
            | "bv"
    )
}

fn extract_symptom_organ_phrases(raw: &str) -> Vec<String> {
    let s0 = clean_spaces(raw);
    if s0.is_empty() || normalize_vi(&s0) == "khong" {
        return Vec::new();
    }
    let s1 = sym_lead_prefix_re().replace_all(&s0, "");
    let s2 = sym_lead_method_re().replace_all(&s1, "");
    let s3 = sym_trail_method_re().replace_all(&s2, "");
    let s4 = sym_inner_tk_re().replace_all(&s3, " ");
    let s5 = s4.replace(['(', ')'], " ");

    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for part in sym_split_re().split(&s5) {
        let p1 = clean_spaces(part)
            .trim_matches(|c: char| "-:.,;+ ".contains(c))
            .to_string();
        let p2 = sym_lead_method_re().replace_all(&p1, "");
        let c = clean_spaces(&p2)
            .trim_matches(|c: char| "-:.,;+ ".contains(c))
            .to_string();
        let char_len = c.chars().count();
        let norm = normalize_vi(&c);
        if char_len < 2 || char_len > 36 || is_ignored_symptom_norm(&norm) {
            continue;
        }
        if seen.insert(norm) {
            out.push(c);
        }
    }
    out
}

fn infer_organ_category(norm: &str) -> &'static str {
    if norm.starts_with("k ") {
        return "k";
    }
    for kw in ["giap", "buou co", "hach", "sau gay", "mang tai", "u co"] {
        if norm.contains(kw) {
            return "neck";
        }
    }
    "organ"
}
