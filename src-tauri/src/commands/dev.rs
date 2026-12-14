//! Geliştirici önbellekleri komutları: tarama, sonuç ve temizlik.

use crate::devcache::{self, CleanReport, CleanResult, DevScan, ScanCtl};
use crate::error::{AppError, AppResult};
use crate::jobs;
use crate::oplog::{self, Outcome};
use crate::state::AppState;
use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use tauri::{AppHandle, Manager, State};

type St<'a> = State<'a, Arc<AppState>>;

const LAST_KEY: &str = "devcache_last";

/// Tarama sonuçları bu süreden eskiyse temizlik yeniden tarama ister.
const MAX_SCAN_AGE_SECS: i64 = 60 * 60;

#[tauri::command]
pub async fn dev_scan_start(app: AppHandle, st: St<'_>, root: String) -> AppResult<String> {
    let root = crate::paths::check_local(root.trim())?;
    if !root.is_dir() {
        return Err(AppError::NotFound(format!("{} klasörü bulunamadı", root.display())));
    }
    let ctl = st.jobs.start("dev-scan")?;
    let id = ctl.id.clone();
    {
        let mut s = st.settings();
        s.dev_last_root = root.to_string_lossy().into_owned();
        if let Ok(s) = s.validate() {
            let _ = crate::settings::save(&st.db, &s);
            *st.settings.write() = s;
        }
    }
    std::thread::spawn(move || {
        let st = app.state::<Arc<AppState>>().inner().clone();
        let stop = jobs::spawn_reporter(app.clone(), ctl.clone(), None);
        let s = st.settings();
        let excluded: Vec<String> = s.exclusions.paths.iter().map(|p| crate::paths::normalize(p)).collect();
        let running = crate::cleanup::running_process_names();
        let phase_ctl = ctl.clone();
        let done_ctl = ctl.clone();
        let sctl = ScanCtl {
            cancel: &ctl.cancel,
            progress: &ctl.progress,
            set_phase: &move |p, total| phase_ctl.set_phase(p, total),
            add_done: &move |n| done_ctl.add_done(n),
        };
        let res = devcache::scan(&root, s.scan_threads, &excluded, s.dev_stale_days, &running, &sctl);
        stop.store(true, Ordering::Relaxed);
        st.jobs.finish(&ctl.id);
        match res {
            Ok(scan) => {
                let (stale_count, stale_size) = scan.stale_summary();
                let summary = serde_json::json!({
                    "ts": scan.created_at,
                    "root": scan.root,
                    "total": scan.total_size,
                    "projects": scan.projects.len(),
                    "projectSize": scan.projects.iter().map(|p| p.size).sum::<u64>(),
                    "globalSize": scan.global.iter().map(|g| g.size).sum::<u64>(),
                    "staleCount": stale_count,
                    "staleSize": stale_size,
                    "staleDays": scan.stale_days,
                    "cancelled": scan.cancelled,
                });
                if !scan.cancelled {
                    let _ = st.db.kv_set(LAST_KEY, &summary.to_string());
                }
                let status = if scan.cancelled { "cancelled" } else { "complete" };
                *st.dev_scan.write() = Some(Arc::new(scan));
                jobs::emit_done(&app, &ctl, status, None, summary);
            }
            Err(e) => jobs::emit_done(&app, &ctl, "failed", Some(e.to_string()), serde_json::Value::Null),
        }
    });
    Ok(id)
}

#[tauri::command]
pub async fn dev_scan_result(st: St<'_>) -> AppResult<Option<DevScan>> {
    Ok(st.dev_scan.read().as_ref().map(|s| (**s).clone()))
}

#[tauri::command]
pub async fn dev_last_summary(st: St<'_>) -> AppResult<Option<serde_json::Value>> {
    Ok(st.db.kv_get(LAST_KEY)?.and_then(|s| serde_json::from_str(&s).ok()))
}

/// Seçilen öğeleri siler (`mode = "delete"`) veya Geri Dönüşüm Kutusu'na
/// taşır (`mode = "recycle"`). Yalnızca son taramada bulunan klasörler kabul
/// edilir ve her biri silinmeden hemen önce yeniden doğrulanır.
#[tauri::command]
pub async fn dev_clean(app: AppHandle, st: St<'_>, ids: Vec<String>, mode: String) -> AppResult<String> {
    if ids.is_empty() {
        return Err(AppError::InvalidInput("temizlenecek öğe seçilmedi".into()));
    }
    if !matches!(mode.as_str(), "delete" | "recycle") {
        return Err(AppError::InvalidInput("geçersiz silme yöntemi".into()));
    }
    let scan = st.dev_scan.read().clone().ok_or_else(|| AppError::NotFound("önce bir tarama yapın".into()))?;
    if crate::db::now_ts() - scan.created_at > MAX_SCAN_AGE_SECS {
        return Err(AppError::Conflict("tarama sonuçları eskidi; lütfen yeniden tarayın".into()));
    }
    let chosen = scan.paths_for(&ids);
    if chosen.is_empty() {
        return Err(AppError::NotFound("seçilen öğeler son taramada bulunamadı".into()));
    }
    let ctl = st.jobs.start("dev-clean")?;
    let id = ctl.id.clone();
    std::thread::spawn(move || {
        let st = app.state::<Arc<AppState>>().inner().clone();
        let total: usize = chosen.iter().map(|(it, _)| it.paths.len()).sum();
        ctl.set_phase(if mode == "recycle" { "Geri Dönüşüm Kutusu'na taşınıyor" } else { "Siliniyor" }, total as u64);
        let stop = jobs::spawn_reporter(app.clone(), ctl.clone(), None);
        let mut report = CleanReport { mode: mode.clone(), ..Default::default() };
        let mut removed: Vec<String> = Vec::new();
        'outer: for (item, project) in &chosen {
            // Klasör başına boyut bilinmiyor; öğe toplamı klasörlere eşit bölünmez,
            // bu yüzden silmeden önce her klasör ölçülür (hızlı, yalnızca okuma).
            for path in &item.paths {
                if ctl.cancelled() {
                    report.cancelled = true;
                    break 'outer;
                }
                if let Some(mut c) = ctl.progress.current.try_lock() {
                    *c = path.clone();
                }
                let bytes = if item.paths.len() == 1 { item.size } else { quick_size(Path::new(path)) };
                let mut r = CleanResult {
                    path: path.clone(),
                    name: item.name.clone(),
                    project: project.clone(),
                    bytes,
                    ..Default::default()
                };
                match devcache::verify_before_delete(item, path, project.as_deref()) {
                    Err(e) => r.error = Some(e),
                    Ok(()) => {
                        let res = if mode == "recycle" {
                            crate::platform::move_dir_to_recycle_bin(path).map_err(|e| e.to_string())
                        } else {
                            devcache::delete_dir(Path::new(path)).map_err(|e| AppError::io(e, path).to_string())
                        };
                        match res {
                            Ok(()) if !Path::new(path).exists() => {
                                r.ok = true;
                                removed.push(path.clone());
                            }
                            Ok(()) => r.error = Some("Klasör tamamen silinemedi (kilitli dosyalar olabilir)".into()),
                            Err(e) => r.error = Some(e),
                        }
                    }
                }
                if r.ok {
                    report.total_bytes += r.bytes;
                } else {
                    report.failed += 1;
                }
                report.results.push(r);
                ctl.add_done(1);
            }
        }
        stop.store(true, Ordering::Relaxed);
        st.jobs.finish(&ctl.id);

        // Silinen klasörleri saklanan tarama sonucundan çıkar.
        let current = st.dev_scan.read().clone();
        if let Some(cur) = current {
            *st.dev_scan.write() = Some(Arc::new(without_paths(&cur, &removed)));
        }

        let ok = report.results.iter().filter(|r| r.ok).count();
        let outcome = if report.cancelled {
            Outcome::Cancelled
        } else if ok == 0 {
            Outcome::Failed
        } else if report.failed > 0 {
            Outcome::Partial
        } else {
            Outcome::Success
        };
        let verb = if mode == "recycle" { "Geri Dönüşüm Kutusu'na taşındı" } else { "silindi" };
        let _ = oplog::record(
            &st.db,
            "devcache",
            &format!("Geliştirici önbelleği: {ok} klasör {verb}"),
            outcome,
            false,
            serde_json::json!({
                "mode": mode,
                "bytes": report.total_bytes,
                "count": ok,
                "items": report.results.iter().filter(|r| r.ok).take(200).map(|r| &r.path).collect::<Vec<_>>(),
                "failed": report.results.iter().filter(|r| !r.ok).take(50)
                    .map(|r| (&r.path, r.error.as_deref().unwrap_or(""))).collect::<Vec<_>>(),
            }),
        );
        let status = if report.cancelled { "cancelled" } else { "complete" };
        jobs::emit_done(&app, &ctl, status, None, serde_json::to_value(&report).unwrap_or_default());
    });
    Ok(id)
}

fn quick_size(path: &Path) -> u64 {
    let cancel = std::sync::atomic::AtomicBool::new(false);
    let progress = crate::scan::walker::WalkProgress::default();
    let opts = crate::scan::walker::WalkOptions::new(2);
    let total = std::sync::atomic::AtomicU64::new(0);
    crate::scan::walker::walk(path, &opts, &cancel, &progress, &|v: crate::scan::walker::DirVisit| {
        total.fetch_add(v.files.iter().map(|f| f.size).sum::<u64>(), Ordering::Relaxed);
        0
    });
    total.into_inner()
}

/// Silinen klasörleri çıkarılmış bir tarama kopyası.
fn without_paths(scan: &DevScan, removed: &[String]) -> DevScan {
    let mut s = scan.clone();
    if removed.is_empty() {
        return s;
    }
    let gone = |p: &String| removed.contains(p);
    for proj in &mut s.projects {
        for it in &mut proj.items {
            if it.paths.iter().any(gone) {
                let left: Vec<String> = it.paths.iter().filter(|p| !gone(p)).cloned().collect();
                // Birden çok klasörlü öğelerde kalan boyut bilinmediği için yeniden ölçülür.
                it.size = left.iter().map(|p| quick_size(Path::new(p))).sum();
                it.paths = left;
            }
        }
        proj.items.retain(|it| !it.paths.is_empty() && it.size > 0);
        proj.size = proj.items.iter().map(|i| i.size).sum();
    }
    s.projects.retain(|p| !p.items.is_empty());
    s.global.retain(|g| !g.paths.iter().any(gone));
    s.total_size = s.projects.iter().map(|p| p.size).sum::<u64>() + s.global.iter().map(|g| g.size).sum::<u64>();
    s
}
