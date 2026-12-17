pub mod crypto;
pub mod db;
pub mod seed;

use db::{
    BackupResult, BatchImportResult, ComboItem, DrugBalance, DrugCombo, DrugTotal,
    EncryptedBundleResult, ImportCSVResult, Location, Medicine, MinedCombo, MinedSymptomKeyword,
    Patient, RecentImport, Store, SymptomKeyword, SyncJsonResult, SystemInfo, VisitInput,
    VisitsPage,
};
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::State;

pub struct AppState(pub Mutex<Store>);

#[tauri::command(rename_all = "snake_case")]
fn list_locations(state: State<AppState>) -> Result<Vec<Location>, String> {
    state.0.lock().map_err(|e| e.to_string())?.list_locations()
}

#[tauri::command(rename_all = "snake_case")]
fn list_medicines(state: State<AppState>) -> Result<Vec<Medicine>, String> {
    state.0.lock().map_err(|e| e.to_string())?.list_medicines()
}

#[tauri::command(rename_all = "snake_case")]
fn add_medicine(state: State<AppState>, name: String) -> Result<i64, String> {
    state.0.lock().map_err(|e| e.to_string())?.add_medicine(&name)
}

#[tauri::command(rename_all = "snake_case")]
fn rename_medicine(state: State<AppState>, id: i64, name: String) -> Result<bool, String> {
    state.0.lock().map_err(|e| e.to_string())?.rename_medicine(id, &name)?;
    Ok(true)
}

#[tauri::command(rename_all = "snake_case")]
fn list_drug_combos(state: State<AppState>) -> Result<Vec<DrugCombo>, String> {
    state.0.lock().map_err(|e| e.to_string())?.list_drug_combos()
}

#[tauri::command(rename_all = "snake_case")]
fn save_drug_combo(
    state: State<AppState>,
    id: Option<i64>,
    name: String,
    items: Vec<ComboItem>,
    sort_order: Option<i64>,
) -> Result<i64, String> {
    state.0.lock().map_err(|e| e.to_string())?.save_drug_combo(
        id.unwrap_or(0),
        &name,
        &items,
        sort_order.unwrap_or(50),
    )
}

#[tauri::command(rename_all = "snake_case")]
fn delete_drug_combo(state: State<AppState>, id: i64) -> Result<bool, String> {
    state.0.lock().map_err(|e| e.to_string())?.delete_drug_combo(id)?;
    Ok(true)
}

#[tauri::command(rename_all = "snake_case")]
fn mine_top_combos(state: State<AppState>, limit: Option<usize>) -> Result<Vec<MinedCombo>, String> {
    state
        .0
        .lock()
        .map_err(|e| e.to_string())?
        .mine_top_combos(limit.unwrap_or(20))
}

#[tauri::command(rename_all = "snake_case")]
fn list_symptom_keywords(state: State<AppState>) -> Result<Vec<SymptomKeyword>, String> {
    state
        .0
        .lock()
        .map_err(|e| e.to_string())?
        .list_symptom_keywords()
}

#[tauri::command(rename_all = "snake_case")]
fn save_symptom_keyword(
    state: State<AppState>,
    id: Option<i64>,
    kind: String,
    label: String,
    category: Option<String>,
    sort_order: Option<i64>,
) -> Result<i64, String> {
    state
        .0
        .lock()
        .map_err(|e| e.to_string())?
        .save_symptom_keyword(
            id.unwrap_or(0),
            &kind,
            &label,
            category.as_deref().unwrap_or("organ"),
            sort_order.unwrap_or(100),
        )
}

#[tauri::command(rename_all = "snake_case")]
fn delete_symptom_keyword(state: State<AppState>, id: i64) -> Result<bool, String> {
    state
        .0
        .lock()
        .map_err(|e| e.to_string())?
        .delete_symptom_keyword(id)?;
    Ok(true)
}

#[tauri::command(rename_all = "snake_case")]
fn mine_symptom_keywords(
    state: State<AppState>,
    min_count: Option<usize>,
    limit: Option<usize>,
) -> Result<Vec<MinedSymptomKeyword>, String> {
    state
        .0
        .lock()
        .map_err(|e| e.to_string())?
        .mine_symptom_keywords(min_count.unwrap_or(2), limit.unwrap_or(40))
}

#[tauri::command(rename_all = "snake_case")]
fn search_patients(state: State<AppState>, query: String) -> Result<Vec<Patient>, String> {
    state.0.lock().map_err(|e| e.to_string())?.search_patients(&query)
}

#[tauri::command(rename_all = "snake_case")]
fn create_visit(state: State<AppState>, input: VisitInput) -> Result<i64, String> {
    state.0.lock().map_err(|e| e.to_string())?.create_visit(&input)
}

#[tauri::command(rename_all = "snake_case")]
fn update_visit(state: State<AppState>, id: i64, input: VisitInput) -> Result<bool, String> {
    state.0.lock().map_err(|e| e.to_string())?.update_visit(id, &input)?;
    Ok(true)
}

#[tauri::command(rename_all = "snake_case")]
fn delete_visit(state: State<AppState>, id: i64) -> Result<bool, String> {
    state.0.lock().map_err(|e| e.to_string())?.delete_visit(id)?;
    Ok(true)
}

#[tauri::command(rename_all = "snake_case")]
fn list_visits(
    state: State<AppState>,
    query: Option<String>,
    from_date: Option<String>,
    to_date: Option<String>,
    page: Option<i64>,
    page_size: Option<i64>,
) -> Result<VisitsPage, String> {
    state.0.lock().map_err(|e| e.to_string())?.list_visits(
        query.as_deref().unwrap_or(""),
        from_date.as_deref().unwrap_or(""),
        to_date.as_deref().unwrap_or(""),
        page.unwrap_or(1),
        page_size.unwrap_or(50),
    )
}

#[tauri::command(rename_all = "snake_case")]
fn import_drugs_batch(
    state: State<AppState>,
    import_date: String,
    raw_text: String,
) -> Result<BatchImportResult, String> {
    let inserted = state
        .0
        .lock()
        .map_err(|e| e.to_string())?
        .import_drugs_batch(&import_date, &raw_text)?;
    Ok(BatchImportResult { inserted })
}

#[tauri::command(rename_all = "snake_case")]
fn list_recent_imports(state: State<AppState>, limit: Option<i64>) -> Result<Vec<RecentImport>, String> {
    state
        .0
        .lock()
        .map_err(|e| e.to_string())?
        .list_recent_imports(limit.unwrap_or(40))
}

#[tauri::command(rename_all = "snake_case")]
fn delete_drug_import(state: State<AppState>, id: i64) -> Result<bool, String> {
    state.0.lock().map_err(|e| e.to_string())?.delete_drug_import(id)?;
    Ok(true)
}

#[tauri::command(rename_all = "snake_case")]
fn drug_export_totals(
    state: State<AppState>,
    start_date: String,
    end_date: String,
) -> Result<Vec<DrugTotal>, String> {
    state
        .0
        .lock()
        .map_err(|e| e.to_string())?
        .drug_export_totals(&start_date, &end_date)
}

#[tauri::command(rename_all = "snake_case")]
fn drug_import_totals(
    state: State<AppState>,
    start_date: String,
    end_date: String,
) -> Result<Vec<DrugTotal>, String> {
    state
        .0
        .lock()
        .map_err(|e| e.to_string())?
        .drug_import_totals(&start_date, &end_date)
}

#[tauri::command(rename_all = "snake_case")]
fn drug_remainder(
    state: State<AppState>,
    start_date: String,
    end_date: String,
) -> Result<Vec<DrugBalance>, String> {
    state
        .0
        .lock()
        .map_err(|e| e.to_string())?
        .drug_remainder(&start_date, &end_date)
}

#[tauri::command(rename_all = "snake_case")]
fn drug_period_report(
    state: State<AppState>,
    mode: String,
    period: String,
) -> Result<Vec<DrugBalance>, String> {
    state
        .0
        .lock()
        .map_err(|e| e.to_string())?
        .drug_period_report(&mode, &period)
}

#[tauri::command(rename_all = "snake_case")]
fn rebuild_monthly_stats(state: State<AppState>) -> Result<bool, String> {
    state.0.lock().map_err(|e| e.to_string())?.rebuild_monthly_stats()?;
    Ok(true)
}

#[tauri::command(rename_all = "snake_case")]
fn import_visits_csv(state: State<AppState>, csv_text: String) -> Result<ImportCSVResult, String> {
    state
        .0
        .lock()
        .map_err(|e| e.to_string())?
        .import_visits_csv(&csv_text)
}

#[tauri::command(rename_all = "snake_case")]
fn backup_database(state: State<AppState>) -> Result<BackupResult, String> {
    state.0.lock().map_err(|e| e.to_string())?.backup_database()
}

#[tauri::command(rename_all = "snake_case")]
fn sync_all_json(state: State<AppState>) -> Result<SyncJsonResult, String> {
    state.0.lock().map_err(|e| e.to_string())?.sync_all_json()
}

#[tauri::command(rename_all = "snake_case")]
fn export_encrypted_bundle(
    state: State<AppState>,
    password: String,
) -> Result<EncryptedBundleResult, String> {
    state
        .0
        .lock()
        .map_err(|e| e.to_string())?
        .export_encrypted_bundle(&password, None)
}

#[tauri::command(rename_all = "snake_case")]
fn unlock_encrypted_bundle(state: State<AppState>, password: String) -> Result<SystemInfo, String> {
    state
        .0
        .lock()
        .map_err(|e| e.to_string())?
        .unlock_encrypted_bundle(&password, None)
}

#[tauri::command(rename_all = "snake_case")]
fn system_info(state: State<AppState>) -> Result<SystemInfo, String> {
    state.0.lock().map_err(|e| e.to_string())?.system_info()
}

pub fn run_smoke_test(db_path: Option<PathBuf>) -> Result<(), String> {
    let mut store = Store::open(db_path)?;
    let locs = store.list_locations()?;
    if locs.len() != 104 {
        return Err(format!("Expected 104 locations, got {}", locs.len()));
    }
    let meds = store.list_medicines()?;
    if meds.len() != 43 {
        return Err(format!("Expected 43 medicines, got {}", meds.len()));
    }
    let visit_id = store.create_visit(&VisitInput {
        visit_date: "2026-04-15".into(),
        phone: "0901234567".into(),
        full_name: "Nguyễn Văn Kiểm Thử".into(),
        birth_year: 1990,
        address: "phường Trảng Dài".into(),
        symptoms: "Ho nhẹ".into(),
        drugs_text: "Cefalexin (viên) x 15 Meloxicam (viên) x 10\nNolvadex 20 mg  (viên) x 10".into(),
        protocol: "Uống 5 ngày".into(),
    })?;
    let visit_may_id = store.create_visit(&VisitInput {
        visit_date: "2026-05-02".into(),
        phone: "0901234567".into(),
        full_name: "Nguyễn Văn Kiểm Thử".into(),
        birth_year: 1990,
        address: "phường Trảng Dài".into(),
        symptoms: "Tái khám tháng 5".into(),
        drugs_text: "Panadol (viên) x 10".into(),
        protocol: "Không".into(),
    })?;
    if !store.json_base_dir().join("2026").join("2026-04.json").exists() {
        return Err("Missing 2026-04.json".into());
    }
    if !store.json_base_dir().join("2026").join("2026-05.json").exists() {
        return Err("Missing 2026-05.json".into());
    }
    let inserted = store.import_drugs_batch(
        "2026-04-01",
        "Cefalexin (viên) x 100\nNolvadex 20 mg (viên) x 50",
    )?;
    if inserted != 2 {
        return Err(format!("Expected 2 drug imports, got {}", inserted));
    }
    let month_rep = store.drug_period_report("month", "2026-04")?;
    let year_rep = store.drug_period_report("year", "2026")?;
    if month_rep.len() != 3 || year_rep.len() != 4 {
        return Err(format!("Period report mismatch: month={} year={}", month_rep.len(), year_rep.len()));
    }
    let rem = store.drug_remainder("2026-04-01", "2026-04-30")?;
    for r in &rem {
        if r.medicine_name == "Cefalexin (viên)" && r.remainder != 85 {
            return Err(format!("Cefalexin remainder expected 85, got {}", r.remainder));
        }
        if r.medicine_name == "Nolvadex 20 mg (viên)" && r.remainder != 40 {
            return Err(format!("Nolvadex remainder expected 40, got {}", r.remainder));
        }
    }
    let page = store.list_visits("kiem thu", "", "", 1, 50)?;
    if page.total != 2 {
        return Err(format!("Expected 2 search matches, got {}", page.total));
    }

    // Test fresh DB auto-bootstrap from data/json/YYYY/YYYY-MM.json!
    let saved_path = store.db_path.clone();
    drop(store);
    let _ = std::fs::remove_file(&saved_path);
    let _ = std::fs::remove_file(format!("{}-wal", saved_path.to_string_lossy()));
    let _ = std::fs::remove_file(format!("{}-shm", saved_path.to_string_lossy()));

    let mut store2 = Store::open(Some(saved_path))?;
    let info2 = store2.system_info()?;
    if info2.visit_count != 2 {
        return Err(format!("Expected 2 auto-bootstrapped visits from JSON, got {}", info2.visit_count));
    }
    store2.delete_visit(visit_id)?;
    store2.delete_visit(visit_may_id)?;
    let backup = store2.backup_database()?;
    println!(
        "TAURI_SMOKE_TEST_OK locations={} medicines={} json_files={} backup={}",
        locs.len(),
        meds.len(),
        store2.count_json_partition_files(),
        backup.backup_path
    );
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--smoke-test") {
        let custom_db = args
            .iter()
            .position(|a| a == "--db")
            .and_then(|i| args.get(i + 1))
            .map(PathBuf::from);
        if let Err(e) = run_smoke_test(custom_db) {
            eprintln!("SMOKE TEST FAILED: {}", e);
            std::process::exit(1);
        }
        return;
    }

    if let Some(pos) = args.iter().position(|a| a == "--test-decrypt") {
        let enc_path = args.get(pos + 1).map(PathBuf::from);
        let custom_db = args
            .iter()
            .position(|a| a == "--db")
            .and_then(|i| args.get(i + 1))
            .map(PathBuf::from);
        let password = args
            .iter()
            .position(|a| a == "--password")
            .and_then(|i| args.get(i + 1))
            .cloned()
            .unwrap_or_default();
        let mut store = Store::open(custom_db).unwrap_or_else(|e| {
            eprintln!("Open failed: {}", e);
            std::process::exit(1);
        });
        match store.unlock_encrypted_bundle(&password, enc_path) {
            Ok(info) => {
                if info.visit_count <= 0 {
                    eprintln!("Decrypted DB has 0 visits!");
                    std::process::exit(1);
                }
                println!("TAURI_DECRYPT_OK visits={}", info.visit_count);
                return;
            }
            Err(e) => {
                eprintln!("TAURI_DECRYPT_FAILED: {}", e);
                std::process::exit(1);
            }
        }
    }

    let store = Store::open(None).expect("Không thể khởi tạo cơ sở dữ liệu SQLite");

    tauri::Builder::default()
        .manage(AppState(Mutex::new(store)))
        .invoke_handler(tauri::generate_handler![
            list_locations,
            list_medicines,
            add_medicine,
            rename_medicine,
            list_drug_combos,
            save_drug_combo,
            delete_drug_combo,
            mine_top_combos,
            list_symptom_keywords,
            save_symptom_keyword,
            delete_symptom_keyword,
            mine_symptom_keywords,
            search_patients,
            create_visit,
            update_visit,
            delete_visit,
            list_visits,
            import_drugs_batch,
            list_recent_imports,
            delete_drug_import,
            drug_export_totals,
            drug_import_totals,
            drug_remainder,
            drug_period_report,
            rebuild_monthly_stats,
            import_visits_csv,
            backup_database,
            sync_all_json,
            export_encrypted_bundle,
            unlock_encrypted_bundle,
            system_info,
        ])
        .run(tauri::generate_context!())
        .expect("Lỗi khi chạy ứng dụng Tauri");
}
