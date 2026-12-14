//! Geliştirici önbellekleri.
//!
//! Üç bölümden oluşur:
//! - **Proje önbellekleri:** seçilen klasör altında projeler bulunur ve
//!   `node_modules`, `target`, `obj` gibi yeniden oluşturulabilen klasörler
//!   listelenir. Bir klasör, yalnızca yanında ait olduğu projenin tanıtıcı
//!   dosyası (ör. `package.json`, `Cargo.toml`) varsa önbellek sayılır;
//!   böylece kullanıcının kendi `build` klasörü yanlışlıkla listelenmez.
//! - **Genel önbellekler:** npm, pip, Cargo gibi araçların kullanıcı
//!   profilindeki paket önbellekleri.
//! - **Sanal diskler:** WSL ve Docker'ın `.vhdx` dosyaları. Yalnızca
//!   raporlanır; asla silinmez.
//!
//! Tarama hiçbir şeyi değiştirmez. Silme yalnızca son taramada bulunan
//! yollar için, yeniden doğrulanarak yapılır.

use crate::cleanup::rules::{is_protected_path, is_protected_resolved};
use crate::error::{AppError, AppResult};
use crate::scan::walker::{self, DirVisit, WalkOptions, WalkProgress};
use rayon::prelude::*;
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

// ---------------------------------------------------------------------------
// Kurallar
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Risk {
    /// Araç tarafından her zaman yeniden oluşturulur.
    Safe,
    /// Yeniden oluşturulabilir ama içinde elle eklenmiş dosyalar olabilir
    /// veya yeniden kurulumu zahmetlidir (ör. sanal ortamlar).
    Review,
}

impl Risk {
    pub fn as_str(&self) -> &'static str {
        match self {
            Risk::Safe => "safe",
            Risk::Review => "review",
        }
    }
}

/// Klasörün içinde aranacak ek kanıt.
#[derive(Debug, Clone, Copy)]
pub enum Check {
    None,
    /// Klasörün içinde bu dosya bulunmalı (ör. Cargo'nun `CACHEDIR.TAG`'ı).
    Contains(&'static str),
}

#[derive(Debug)]
pub struct Rule {
    pub id: &'static str,
    /// Klasör adı (küçük harf).
    pub dir: &'static str,
    pub ecosystem: &'static str,
    /// Üst klasörde bunlardan en az biri bulunmalı. `*.uzantı` biçimi
    /// desteklenir. Boşsa klasör adı tek başına yeterlidir.
    pub markers: &'static [&'static str],
    pub check: Check,
    /// Yeniden oluşturma komutu (bilgi amaçlı).
    pub regen: &'static str,
    pub risk: Risk,
    pub description: &'static str,
}

const NODE: &[&str] = &["package.json"];
const DOTNET: &[&str] = &["*.csproj", "*.fsproj", "*.vbproj"];
const GRADLE: &[&str] = &["build.gradle", "build.gradle.kts", "settings.gradle", "settings.gradle.kts"];

pub const RULES: &[Rule] = &[
    Rule {
        id: "node_modules",
        dir: "node_modules",
        ecosystem: "Node.js",
        markers: NODE,
        check: Check::None,
        regen: "npm install (veya pnpm install / yarn install)",
        risk: Risk::Safe,
        description: "Projenin indirilen bağımlılıkları. Paket yöneticisi kilit dosyasından aynısını yeniden kurar.",
    },
    Rule {
        id: "next",
        dir: ".next",
        ecosystem: "Node.js",
        markers: NODE,
        check: Check::None,
        regen: "next build / next dev",
        risk: Risk::Safe,
        description: "Next.js derleme çıktısı ve önbelleği.",
    },
    Rule {
        id: "nuxt",
        dir: ".nuxt",
        ecosystem: "Node.js",
        markers: NODE,
        check: Check::None,
        regen: "nuxt build / nuxt dev",
        risk: Risk::Safe,
        description: "Nuxt'ın oluşturduğu geçici derleme dosyaları.",
    },
    Rule {
        id: "svelte-kit",
        dir: ".svelte-kit",
        ecosystem: "Node.js",
        markers: NODE,
        check: Check::None,
        regen: "svelte-kit sync / vite build",
        risk: Risk::Safe,
        description: "SvelteKit'in oluşturduğu türler ve derleme çıktısı.",
    },
    Rule {
        id: "turbo",
        dir: ".turbo",
        ecosystem: "Node.js",
        markers: NODE,
        check: Check::None,
        regen: "turbo run build",
        risk: Risk::Safe,
        description: "Turborepo görev önbelleği.",
    },
    Rule {
        id: "parcel-cache",
        dir: ".parcel-cache",
        ecosystem: "Node.js",
        markers: NODE,
        check: Check::None,
        regen: "parcel build",
        risk: Risk::Safe,
        description: "Parcel derleme önbelleği.",
    },
    Rule {
        id: "angular",
        dir: ".angular",
        ecosystem: "Angular",
        markers: &["angular.json"],
        check: Check::None,
        regen: "ng build",
        risk: Risk::Safe,
        description: "Angular CLI derleme önbelleği.",
    },
    Rule {
        id: "cargo-target",
        dir: "target",
        ecosystem: "Rust",
        markers: &["Cargo.toml"],
        check: Check::Contains("CACHEDIR.TAG"),
        regen: "cargo build",
        risk: Risk::Safe,
        description: "Cargo derleme çıktısı (hata ayıklama ve sürüm derlemeleri, ara dosyalar). `cargo clean` ile aynı etkiye sahiptir.",
    },
    Rule {
        id: "maven-target",
        dir: "target",
        ecosystem: "Java (Maven)",
        markers: &["pom.xml"],
        check: Check::None,
        regen: "mvn package",
        risk: Risk::Safe,
        description: "Maven derleme çıktısı. `mvn clean` ile aynı etkiye sahiptir.",
    },
    Rule {
        id: "dotnet-obj",
        dir: "obj",
        ecosystem: ".NET",
        markers: DOTNET,
        check: Check::None,
        regen: "dotnet build",
        risk: Risk::Safe,
        description: ".NET ara derleme dosyaları ve paket geri yükleme bilgisi.",
    },
    Rule {
        id: "dotnet-bin",
        dir: "bin",
        ecosystem: ".NET",
        markers: DOTNET,
        check: Check::None,
        regen: "dotnet build",
        risk: Risk::Review,
        description: ".NET derleme çıktısı. Derlemeye elle kopyalanmış dosyalar (ör. yapılandırma) içerebilir; seçmeden önce bakın.",
    },
    Rule {
        id: "gradle-build",
        dir: "build",
        ecosystem: "Java/Kotlin (Gradle)",
        markers: GRADLE,
        check: Check::None,
        regen: "gradle build",
        risk: Risk::Safe,
        description: "Gradle derleme çıktısı. `gradle clean` ile aynı etkiye sahiptir.",
    },
    Rule {
        id: "gradle-cache",
        dir: ".gradle",
        ecosystem: "Java/Kotlin (Gradle)",
        markers: GRADLE,
        check: Check::None,
        regen: "gradle build",
        risk: Risk::Safe,
        description: "Projeye özel Gradle önbelleği.",
    },
    Rule {
        id: "dart-tool",
        dir: ".dart_tool",
        ecosystem: "Flutter/Dart",
        markers: &["pubspec.yaml"],
        check: Check::None,
        regen: "flutter pub get",
        risk: Risk::Safe,
        description: "Dart paket ve derleme araçlarının önbelleği.",
    },
    Rule {
        id: "flutter-build",
        dir: "build",
        ecosystem: "Flutter/Dart",
        markers: &["pubspec.yaml"],
        check: Check::None,
        regen: "flutter build",
        risk: Risk::Safe,
        description: "Flutter derleme çıktısı. `flutter clean` ile aynı etkiye sahiptir.",
    },
    Rule {
        id: "cmake-build",
        dir: "build",
        ecosystem: "C/C++ (CMake)",
        markers: &["CMakeLists.txt"],
        check: Check::Contains("CMakeCache.txt"),
        regen: "cmake -B build && cmake --build build",
        risk: Risk::Safe,
        description: "CMake derleme klasörü.",
    },
    Rule {
        id: "pycache",
        dir: "__pycache__",
        ecosystem: "Python",
        markers: &[],
        check: Check::None,
        regen: "Python çalıştırıldığında kendiliğinden oluşur",
        risk: Risk::Safe,
        description: "Python'un derlenmiş bayt kodu (.pyc).",
    },
    Rule {
        id: "pytest-cache",
        dir: ".pytest_cache",
        ecosystem: "Python",
        markers: &[],
        check: Check::None,
        regen: "pytest",
        risk: Risk::Safe,
        description: "pytest'in son çalıştırma bilgileri.",
    },
    Rule {
        id: "mypy-cache",
        dir: ".mypy_cache",
        ecosystem: "Python",
        markers: &[],
        check: Check::None,
        regen: "mypy",
        risk: Risk::Safe,
        description: "mypy tür denetimi önbelleği.",
    },
    Rule {
        id: "ruff-cache",
        dir: ".ruff_cache",
        ecosystem: "Python",
        markers: &[],
        check: Check::None,
        regen: "ruff check",
        risk: Risk::Safe,
        description: "Ruff denetim önbelleği.",
    },
    Rule {
        id: "tox",
        dir: ".tox",
        ecosystem: "Python",
        markers: &["tox.ini"],
        check: Check::None,
        regen: "tox",
        risk: Risk::Safe,
        description: "tox test ortamları.",
    },
    Rule {
        id: "venv",
        dir: ".venv",
        ecosystem: "Python",
        markers: &[],
        check: Check::Contains("pyvenv.cfg"),
        regen: "python -m venv .venv ve pip install -r requirements.txt",
        risk: Risk::Review,
        description: "Python sanal ortamı. Yeniden kurulabilir ama hangi paketlerin kurulu olduğu bir dosyada (requirements.txt, pyproject.toml) yazılı değilse kaybolur.",
    },
    Rule {
        id: "venv",
        dir: "venv",
        ecosystem: "Python",
        markers: &[],
        check: Check::Contains("pyvenv.cfg"),
        regen: "python -m venv venv ve pip install -r requirements.txt",
        risk: Risk::Review,
        description: "Python sanal ortamı. Yeniden kurulabilir ama hangi paketlerin kurulu olduğu bir dosyada (requirements.txt, pyproject.toml) yazılı değilse kaybolur.",
    },
    Rule {
        id: "composer-vendor",
        dir: "vendor",
        ecosystem: "PHP (Composer)",
        markers: &["composer.json"],
        check: Check::None,
        regen: "composer install",
        risk: Risk::Review,
        description: "Composer bağımlılıkları. Bazı projeler bu klasörü bilerek depoda tutar; seçmeden önce bakın.",
    },
    Rule {
        id: "stack-work",
        dir: ".stack-work",
        ecosystem: "Haskell",
        markers: &["stack.yaml"],
        check: Check::None,
        regen: "stack build",
        risk: Risk::Safe,
        description: "Stack derleme çıktısı.",
    },
    Rule {
        id: "zig-cache",
        dir: ".zig-cache",
        ecosystem: "Zig",
        markers: &["build.zig"],
        check: Check::None,
        regen: "zig build",
        risk: Risk::Safe,
        description: "Zig derleme önbelleği.",
    },
    Rule {
        id: "mix-build",
        dir: "_build",
        ecosystem: "Elixir",
        markers: &["mix.exs"],
        check: Check::None,
        regen: "mix compile",
        risk: Risk::Safe,
        description: "Mix derleme çıktısı.",
    },
];

/// Proje kökünü gösteren ek dosyalar (önbelleği olmayan ama ad tabanlı
/// önbellekleri — `__pycache__` gibi — sahiplenen projeler için).
const EXTRA_PROJECT_MARKERS: &[&str] = &["pyproject.toml", "setup.py", "requirements.txt", "Pipfile", "go.mod"];

/// İçine hiç girilmeyen klasörler (küçük harf).
const SKIP_DIRS: &[&str] = &[
    ".git",
    ".hg",
    ".svn",
    "$recycle.bin",
    "system volume information",
    "windows",
    "program files",
    "program files (x86)",
    "programdata",
    "appdata",
    "recovery",
    "perflogs",
    "msocache",
    "$windows.~bt",
    "$windows.~ws",
    "$winreagent",
    "onedrivetemp",
];

/// Tarama derinlik sınırı (kökten itibaren).
const MAX_DEPTH: u16 = 24;

fn marker_present(names: &[String], marker: &str) -> bool {
    let m = marker.to_ascii_lowercase();
    if let Some(ext) = m.strip_prefix('*') {
        names.iter().any(|n| n.ends_with(ext) && n.len() > ext.len())
    } else {
        names.contains(&m)
    }
}

fn is_project_dir(file_names: &[String]) -> bool {
    RULES
        .iter()
        .flat_map(|r| r.markers.iter())
        .chain(EXTRA_PROJECT_MARKERS.iter())
        .any(|m| marker_present(file_names, m))
}

/// `dir` adlı alt klasör için, üst klasördeki dosya adlarına göre eşleşen
/// kuralı bulur. `Check` denetimi diske bakar.
pub fn match_rule(dir_name: &str, parent_files: &[String], dir_path: &Path) -> Option<&'static Rule> {
    let name = dir_name.to_ascii_lowercase();
    RULES.iter().find(|r| {
        r.dir == name
            && (r.markers.is_empty() || r.markers.iter().any(|m| marker_present(parent_files, m)))
            && match r.check {
                Check::None => true,
                Check::Contains(f) => dir_path.join(f).is_file(),
            }
    })
}

// ---------------------------------------------------------------------------
// Sonuç türleri
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DevItem {
    pub id: String,
    pub kind: String,
    pub name: String,
    pub ecosystem: String,
    /// Bu öğeye ait klasörler (`__pycache__` gibi öğelerde birden çok).
    pub paths: Vec<String>,
    pub size: u64,
    pub files: u64,
    pub regen: String,
    pub risk: String,
    pub description: String,
    /// Bu klasörü kullanabilecek süreçlerden çalışanlar.
    pub running: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DevProject {
    pub path: String,
    pub name: String,
    pub ecosystems: Vec<String>,
    /// Projedeki kaynak dosyalarının (önbellekler hariç) en son değişiklik
    /// zamanı; Git deposunda `.git\index` de hesaba katılır. Bilinmiyorsa 0.
    pub last_activity: i64,
    pub has_git: bool,
    pub size: u64,
    pub items: Vec<DevItem>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VirtualDisk {
    pub name: String,
    pub kind: String,
    pub path: String,
    pub size: u64,
    pub modified: i64,
    pub advice: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DevScan {
    pub root: String,
    pub created_at: i64,
    pub duration_ms: u64,
    pub cancelled: bool,
    pub projects: Vec<DevProject>,
    pub global: Vec<DevItem>,
    pub vdisks: Vec<VirtualDisk>,
    pub total_size: u64,
    pub error_count: u64,
    pub stale_days: u32,
}

impl DevScan {
    /// Kimliği verilen öğelerin klasörleri (yalnızca bu taramada bulunanlar).
    pub fn paths_for(&self, ids: &[String]) -> Vec<(DevItem, Option<String>)> {
        let mut out = Vec::new();
        for p in &self.projects {
            for it in &p.items {
                if ids.contains(&it.id) {
                    out.push((it.clone(), Some(p.path.clone())));
                }
            }
        }
        for it in &self.global {
            if ids.contains(&it.id) {
                out.push((it.clone(), None));
            }
        }
        out
    }

    /// Son etkinliği `stale_days`'ten eski projelerin önbellek toplamı.
    pub fn stale_summary(&self) -> (usize, u64) {
        let cutoff = self.created_at - self.stale_days as i64 * 86_400;
        let stale: Vec<&DevProject> =
            self.projects.iter().filter(|p| p.last_activity > 0 && p.last_activity < cutoff).collect();
        (stale.len(), stale.iter().map(|p| p.size).sum())
    }
}

// ---------------------------------------------------------------------------
// Keşif
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct Task {
    path: PathBuf,
    depth: u16,
    /// En yakın üst proje klasörü.
    project: Option<PathBuf>,
}

struct Found {
    project: PathBuf,
    rule: &'static Rule,
    path: PathBuf,
}

struct ProjectInfo {
    last_activity: i64,
    has_git: bool,
}

#[derive(Default)]
struct VisitOut {
    children: Vec<Task>,
    found: Vec<Found>,
    project: Option<(PathBuf, ProjectInfo)>,
}

fn mtime(md: &std::fs::Metadata) -> i64 {
    md.modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[cfg(windows)]
fn is_reparse(md: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    md.file_attributes() & walker::FILE_ATTRIBUTE_REPARSE_POINT != 0
}
#[cfg(not(windows))]
fn is_reparse(md: &std::fs::Metadata) -> bool {
    md.file_type().is_symlink()
}

fn visit_dir(task: &Task, excluded: &[String], errors: &AtomicU64) -> VisitOut {
    let mut out = VisitOut::default();
    let rd = match std::fs::read_dir(&task.path) {
        Ok(r) => r,
        Err(_) => {
            errors.fetch_add(1, Ordering::Relaxed);
            return out;
        }
    };
    let mut files: Vec<String> = Vec::new();
    // (ad, yol, değişiklik zamanı)
    let mut dirs: Vec<(String, PathBuf, i64)> = Vec::new();
    let mut newest_file = 0i64;
    for e in rd.flatten() {
        let Ok(md) = e.metadata() else { continue };
        let name = e.file_name().to_string_lossy().into_owned();
        if md.is_dir() {
            if is_reparse(&md) {
                continue; // junction ve sembolik bağlantılar izlenmez
            }
            dirs.push((name, e.path(), mtime(&md)));
        } else {
            newest_file = newest_file.max(mtime(&md));
            files.push(name.to_ascii_lowercase());
        }
    }

    let here_is_project = is_project_dir(&files);
    let project = if here_is_project { Some(task.path.clone()) } else { task.project.clone() };
    let mut has_git = false;
    let mut activity = newest_file;

    for (name, path, mt) in dirs {
        let lower = name.to_ascii_lowercase();
        if lower == ".git" {
            has_git = true;
            if let Ok(md) = std::fs::metadata(path.join("index")) {
                activity = activity.max(mtime(&md));
            }
            continue;
        }
        if let Some(rule) = match_rule(&name, &files, &path) {
            // Ad tabanlı kurallar (ör. __pycache__) en yakın projeye bağlanır;
            // proje yoksa yalnızca kendini tanıtan sanal ortamlar listelenir.
            let owner = if rule.markers.is_empty() {
                match (&project, rule.id) {
                    (Some(p), _) => Some(p.clone()),
                    (None, "venv") => Some(task.path.clone()),
                    (None, _) => None,
                }
            } else {
                Some(task.path.clone())
            };
            if let Some(owner) = owner {
                out.found.push(Found { project: owner, rule, path });
            }
            continue;
        }
        if lower == "node_modules" || SKIP_DIRS.contains(&lower.as_str()) {
            continue;
        }
        // Proje kökündeki diğer klasörlerin değişiklik zamanı, etkinliğe dahil.
        if here_is_project {
            activity = activity.max(mt);
        }
        let p = path.to_string_lossy();
        if is_protected_path(&p) || excluded.iter().any(|x| crate::paths::is_within(&p, x)) {
            continue;
        }
        if task.depth < MAX_DEPTH {
            out.children.push(Task { path, depth: task.depth + 1, project: project.clone() });
        }
    }
    if here_is_project {
        out.project = Some((task.path.clone(), ProjectInfo { last_activity: activity, has_git }));
    }
    out
}

/// Bir klasörün toplam boyutu ve dosya sayısı (bağlantılar izlenmez).
fn dir_size(path: &Path, opts: &WalkOptions, cancel: &AtomicBool, progress: &WalkProgress) -> (u64, u64) {
    let size = AtomicU64::new(0);
    let files = AtomicU64::new(0);
    walker::walk(path, opts, cancel, progress, &|v: DirVisit| {
        size.fetch_add(v.files.iter().map(|f| f.size).sum::<u64>(), Ordering::Relaxed);
        files.fetch_add(v.files.len() as u64, Ordering::Relaxed);
        0
    });
    (size.into_inner(), files.into_inner())
}

pub struct ScanCtl<'a> {
    pub cancel: &'a AtomicBool,
    pub progress: &'a WalkProgress,
    pub set_phase: &'a (dyn Fn(&str, u64) + Sync),
    pub add_done: &'a (dyn Fn(u64) + Sync),
}

pub fn scan(
    root: &Path,
    threads: usize,
    excluded: &[String],
    stale_days: u32,
    running: &std::collections::HashSet<String>,
    ctl: &ScanCtl,
) -> AppResult<DevScan> {
    let t0 = std::time::Instant::now();
    let created_at = crate::db::now_ts();
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(threads.clamp(1, 8))
        .build()
        .map_err(|e| AppError::System(e.to_string()))?;
    let errors = AtomicU64::new(0);

    // 1. Keşif: düzey düzey, her düzey paralel.
    (ctl.set_phase)("Projeler aranıyor", 0);
    let mut level = vec![Task { path: root.to_path_buf(), depth: 0, project: None }];
    let mut found: Vec<Found> = Vec::new();
    let mut projects: HashMap<PathBuf, ProjectInfo> = HashMap::new();
    while !level.is_empty() {
        if ctl.cancel.load(Ordering::Relaxed) {
            break;
        }
        let outs: Vec<VisitOut> = pool.install(|| {
            level
                .par_iter()
                .map(|t| {
                    if ctl.cancel.load(Ordering::Relaxed) {
                        return VisitOut::default();
                    }
                    ctl.progress.dirs.fetch_add(1, Ordering::Relaxed);
                    if let Some(mut c) = ctl.progress.current.try_lock() {
                        *c = t.path.to_string_lossy().into_owned();
                    }
                    visit_dir(t, excluded, &errors)
                })
                .collect()
        });
        level = Vec::new();
        for o in outs {
            level.extend(o.children);
            found.extend(o.found);
            if let Some((p, info)) = o.project {
                projects.insert(p, info);
            }
        }
    }

    // 2. Boyutlar.
    let opts = WalkOptions::new(threads.clamp(1, 8));
    let globals = global_caches();
    (ctl.set_phase)("Boyutlar hesaplanıyor", (found.len() + globals.len()) as u64);
    // Proje klasörü → kural kimliği → öğe
    let mut grouped: BTreeMap<PathBuf, BTreeMap<&'static str, (DevItem, &'static Rule)>> = BTreeMap::new();
    let mut seq = 0u32;
    for f in &found {
        if ctl.cancel.load(Ordering::Relaxed) {
            break;
        }
        let (size, files) = dir_size(&f.path, &opts, ctl.cancel, ctl.progress);
        (ctl.add_done)(1);
        let by_rule = grouped.entry(f.project.clone()).or_default();
        let entry = by_rule.entry(f.rule.id).or_insert_with(|| {
            seq += 1;
            (
                DevItem {
                    id: format!("p{seq}"),
                    kind: f.rule.id.into(),
                    name: f.rule.dir.into(),
                    ecosystem: f.rule.ecosystem.into(),
                    paths: vec![],
                    size: 0,
                    files: 0,
                    regen: f.rule.regen.into(),
                    risk: f.rule.risk.as_str().into(),
                    description: f.rule.description.into(),
                    running: running_for(f.rule.ecosystem, running),
                },
                f.rule,
            )
        });
        entry.0.paths.push(f.path.to_string_lossy().into_owned());
        entry.0.size += size;
        entry.0.files += files;
    }

    let mut out_projects: Vec<DevProject> = grouped
        .into_iter()
        .map(|(path, rules)| {
            let mut items: Vec<DevItem> = rules.into_values().map(|(it, _)| it).filter(|it| it.size > 0).collect();
            items.sort_by_key(|i| std::cmp::Reverse(i.size));
            let mut ecosystems: Vec<String> = items.iter().map(|i| i.ecosystem.clone()).collect();
            ecosystems.dedup();
            ecosystems.sort();
            ecosystems.dedup();
            let info = projects.get(&path);
            let last_activity = info
                .map(|i| i.last_activity)
                .filter(|&t| t > 0)
                .or_else(|| std::fs::metadata(&path).ok().map(|m| mtime(&m)))
                .unwrap_or(0);
            DevProject {
                name: project_name(root, &path),
                path: path.to_string_lossy().into_owned(),
                ecosystems,
                last_activity,
                has_git: info.map(|i| i.has_git).unwrap_or(false),
                size: items.iter().map(|i| i.size).sum(),
                items,
            }
        })
        .filter(|p| p.size > 0)
        .collect();
    out_projects.sort_by_key(|p| std::cmp::Reverse(p.size));

    let mut global = Vec::new();
    for g in globals {
        if ctl.cancel.load(Ordering::Relaxed) {
            break;
        }
        let (size, files) = dir_size(&g.path, &opts, ctl.cancel, ctl.progress);
        (ctl.add_done)(1);
        if size == 0 {
            continue;
        }
        global.push(DevItem {
            id: format!("g-{}", g.id),
            kind: g.id.into(),
            name: g.name.into(),
            ecosystem: g.ecosystem.into(),
            paths: vec![g.path.to_string_lossy().into_owned()],
            size,
            files,
            regen: g.regen.into(),
            risk: g.risk.as_str().into(),
            description: g.description.into(),
            running: g.procs.iter().filter(|p| running.contains(**p)).map(|p| p.to_string()).collect(),
        });
    }
    global.sort_by_key(|g| std::cmp::Reverse(g.size));

    let total_size = out_projects.iter().map(|p| p.size).sum::<u64>() + global.iter().map(|g| g.size).sum::<u64>();
    Ok(DevScan {
        root: root.to_string_lossy().into_owned(),
        created_at,
        duration_ms: t0.elapsed().as_millis() as u64,
        cancelled: ctl.cancel.load(Ordering::Relaxed),
        projects: out_projects,
        global,
        vdisks: virtual_disks(),
        total_size,
        error_count: errors.into_inner(),
        stale_days,
    })
}

/// Projenin tarama köküne göre yolu (iç içe projeler, ör. `app\\src-tauri`,
/// yalnızca klasör adıyla ayırt edilemez). Kökün kendisi klasör adını alır.
fn project_name(root: &Path, path: &Path) -> String {
    match path.strip_prefix(root) {
        Ok(rel) if !rel.as_os_str().is_empty() => rel.to_string_lossy().into_owned(),
        _ => path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.to_string_lossy().into_owned()),
    }
}

/// Bir ekosistemin önbelleklerini kullanabilecek, şu an çalışan süreçler.
fn running_for(ecosystem: &str, running: &std::collections::HashSet<String>) -> Vec<String> {
    let procs: &[&str] = match ecosystem {
        "Node.js" | "Angular" => &["node.exe", "bun.exe", "deno.exe"],
        "Rust" => &["cargo.exe", "rustc.exe", "rust-analyzer.exe"],
        ".NET" => &["dotnet.exe", "msbuild.exe", "devenv.exe"],
        "Java (Maven)" | "Java/Kotlin (Gradle)" => &["java.exe", "javaw.exe"],
        "Python" => &["python.exe", "pythonw.exe"],
        "Flutter/Dart" => &["dart.exe", "flutter.exe"],
        _ => &[],
    };
    procs.iter().filter(|p| running.contains(**p)).map(|p| p.to_string()).collect()
}

// ---------------------------------------------------------------------------
// Genel önbellekler
// ---------------------------------------------------------------------------

pub struct GlobalCache {
    pub id: &'static str,
    pub name: &'static str,
    pub ecosystem: &'static str,
    pub path: PathBuf,
    pub regen: &'static str,
    pub risk: Risk,
    pub description: &'static str,
    pub procs: &'static [&'static str],
}

/// Kimlik, ad, ekosistem, konum, yeniden oluşturma, risk, açıklama, süreçler.
type GlobalDef = (
    &'static str,
    &'static str,
    &'static str,
    Option<PathBuf>,
    &'static str,
    Risk,
    &'static str,
    &'static [&'static str],
);

pub fn global_caches() -> Vec<GlobalCache> {
    let local = dirs::data_local_dir();
    let home = dirs::home_dir();
    let l = |p: &str| local.as_ref().map(|d| d.join(p));
    let h = |p: &str| home.as_ref().map(|d| d.join(p));
    let defs: Vec<GlobalDef> = vec![
        ("npm", "npm önbelleği", "Node.js", l("npm-cache\\_cacache"), "Gerektiğinde yeniden indirilir (npm cache clean --force ile aynı etki).", Risk::Safe, "npm'in indirilen paketler için tuttuğu önbellek.", &["node.exe"]),
        ("yarn", "Yarn önbelleği", "Node.js", l("Yarn\\Cache"), "Gerektiğinde yeniden indirilir.", Risk::Safe, "Yarn paket önbelleği.", &["node.exe"]),
        ("pnpm", "pnpm deposu", "Node.js", l("pnpm\\store"), "pnpm install sırasında yeniden indirilir.", Risk::Safe, "pnpm'in içerik adresli paket deposu. Projelerdeki kurulu paketler sabit bağlantı olduğu için etkilenmez.", &["node.exe"]),
        ("bun", "Bun önbelleği", "Node.js", h(".bun\\install\\cache"), "bun install sırasında yeniden indirilir.", Risk::Safe, "Bun paket önbelleği.", &["bun.exe"]),
        ("pip", "pip önbelleği", "Python", l("pip\\Cache"), "Gerektiğinde yeniden indirilir (pip cache purge ile aynı etki).", Risk::Safe, "pip'in indirme ve derleme önbelleği.", &["pip.exe", "python.exe"]),
        ("uv", "uv önbelleği", "Python", l("uv\\cache"), "Gerektiğinde yeniden indirilir (uv cache clean ile aynı etki).", Risk::Safe, "uv paket önbelleği.", &["uv.exe", "python.exe"]),
        ("cargo-registry", "Cargo indirme önbelleği", "Rust", h(".cargo\\registry\\cache"), "Sonraki derlemede yeniden indirilir; çevrimdışı derleme yapıyorsanız gerekli olabilir.", Risk::Review, "Cargo'nun indirdiği sıkıştırılmış .crate dosyaları.", &["cargo.exe"]),
        ("cargo-src", "Cargo kaynak klasörü", "Rust", h(".cargo\\registry\\src"), "Sonraki derlemede .crate dosyalarından yeniden açılır.", Risk::Safe, "İndirilen paketlerin açılmış kaynak kodu.", &["cargo.exe"]),
        ("cargo-git", "Cargo Git bağımlılıkları", "Rust", h(".cargo\\git"), "Sonraki derlemede yeniden indirilir.", Risk::Review, "Git deposundan alınan Cargo bağımlılıkları.", &["cargo.exe"]),
        ("nuget-http", "NuGet HTTP önbelleği", ".NET", l("NuGet\\v3-cache"), "Gerektiğinde yeniden indirilir.", Risk::Safe, "NuGet'in paket kaynaklarından aldığı yanıtların önbelleği.", &["dotnet.exe", "devenv.exe"]),
        ("nuget-packages", "NuGet paketleri", ".NET", h(".nuget\\packages"), "dotnet restore sırasında yeniden indirilir.", Risk::Review, "Bilgisayardaki tüm .NET projelerinin ortak paket klasörü. Silinirse her proje ilk derlemede paketleri yeniden indirir.", &["dotnet.exe", "devenv.exe", "msbuild.exe"]),
        ("go-build", "Go derleme önbelleği", "Go", l("go-build"), "Gerektiğinde yeniden oluşturulur (go clean -cache ile aynı etki).", Risk::Safe, "Go derleyicisinin derleme önbelleği.", &["go.exe"]),
        ("gradle", "Gradle önbelleği", "Java/Kotlin (Gradle)", h(".gradle\\caches"), "Sonraki derlemede yeniden indirilir.", Risk::Review, "Gradle bağımlılıkları ve derleme önbelleği.", &["java.exe"]),
        ("maven", "Maven deposu", "Java (Maven)", h(".m2\\repository"), "Sonraki derlemede yeniden indirilir.", Risk::Review, "Maven'in yerel paket deposu. Yalnızca sizin kurduğunuz (mvn install) paketler de burada olabilir.", &["java.exe"]),
        ("pub", "Dart/Flutter paket önbelleği", "Flutter/Dart", l("Pub\\Cache"), "flutter pub get sırasında yeniden indirilir.", Risk::Review, "Dart ve Flutter paketlerinin ortak önbelleği.", &["dart.exe", "flutter.exe"]),
    ];
    defs.into_iter()
        .filter_map(|(id, name, ecosystem, path, regen, risk, description, procs)| {
            let path = path?;
            path.is_dir().then_some(GlobalCache { id, name, ecosystem, path, regen, risk, description, procs })
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Sanal diskler (yalnızca rapor)
// ---------------------------------------------------------------------------

const WSL_ADVICE: &str = "WSL sanal diski içindeki dosyalar silinse de kendiliğinden küçülmez. Küçültmek için WSL'yi kapatın (wsl --shutdown) ve dağıtımı seyrek diske çevirin: wsl --manage <dağıtım> --set-sparse true. Vinty bu dosyayı asla silmez.";
const DOCKER_ADVICE: &str = "Docker'ın sanal diski, imajlar ve kapsayıcılar silindikten sonra da büyük kalabilir. Önce kullanılmayan verileri temizleyin (docker system prune), ardından Docker Desktop > Troubleshoot > Clean / Purge data veya Resources > Disk image size ayarını kullanın. Vinty bu dosyayı asla silmez.";

fn vdisk(name: String, kind: &str, path: PathBuf, advice: &str) -> Option<VirtualDisk> {
    let md = std::fs::metadata(&path).ok()?;
    md.is_file().then(|| VirtualDisk {
        name,
        kind: kind.into(),
        path: path.to_string_lossy().into_owned(),
        size: md.len(),
        modified: mtime(&md),
        advice: advice.into(),
    })
}

pub fn virtual_disks() -> Vec<VirtualDisk> {
    let mut out: Vec<VirtualDisk> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut push = |d: Option<VirtualDisk>, out: &mut Vec<VirtualDisk>| {
        if let Some(d) = d {
            if seen.insert(crate::paths::normalize(&d.path)) {
                out.push(d);
            }
        }
    };
    // WSL dağıtımları: kayıt defterindeki BasePath değerleri.
    for (name, base) in wsl_distributions() {
        push(vdisk(name, "wsl", base.join("ext4.vhdx"), WSL_ADVICE), &mut out);
    }
    // Docker Desktop.
    if let Some(local) = dirs::data_local_dir() {
        let docker = local.join("Docker\\wsl");
        for sub in ["disk\\docker_data.vhdx", "data\\ext4.vhdx", "main\\ext4.vhdx", "distro\\ext4.vhdx"] {
            let p = docker.join(sub);
            let name = if sub.starts_with("main") || sub.starts_with("distro") {
                "Docker Desktop (sistem)"
            } else {
                "Docker Desktop (veri)"
            };
            push(vdisk(name.into(), "docker", p, DOCKER_ADVICE), &mut out);
        }
    }
    out.sort_by_key(|d| std::cmp::Reverse(d.size));
    out
}

#[cfg(windows)]
fn wsl_distributions() -> Vec<(String, PathBuf)> {
    use winreg::enums::*;
    let hkcu = winreg::RegKey::predef(HKEY_CURRENT_USER);
    let Ok(lxss) = hkcu.open_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Lxss") else { return vec![] };
    lxss.enum_keys()
        .flatten()
        .filter_map(|k| {
            let key = lxss.open_subkey(&k).ok()?;
            let name: String = key.get_value("DistributionName").ok()?;
            let base: String = key.get_value("BasePath").ok()?;
            // BasePath "\\?\C:\..." biçiminde olabilir.
            let base = base.trim_start_matches("\\\\?\\").to_string();
            Some((format!("WSL: {name}"), PathBuf::from(base)))
        })
        .collect()
}
#[cfg(not(windows))]
fn wsl_distributions() -> Vec<(String, PathBuf)> {
    vec![]
}

// ---------------------------------------------------------------------------
// Silme
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanResult {
    pub path: String,
    pub name: String,
    pub project: Option<String>,
    pub bytes: u64,
    pub ok: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanReport {
    pub mode: String,
    pub results: Vec<CleanResult>,
    pub total_bytes: u64,
    pub failed: usize,
    pub cancelled: bool,
}

/// Silmeden hemen önce yeniden doğrulama: yol hâlâ bir klasör, bağlantı
/// değil, korunan konumda değil ve (proje önbelleğiyse) kural hâlâ eşleşiyor.
pub fn verify_before_delete(item: &DevItem, path: &str, project: Option<&str>) -> Result<(), String> {
    let p = Path::new(path);
    if !p.is_absolute() || crate::paths::check_local(path).is_err() {
        return Err("Geçersiz yol".into());
    }
    if is_protected_resolved(path) {
        return Err("Korunan sistem konumu".into());
    }
    let md = std::fs::symlink_metadata(p).map_err(|_| "Klasör artık yok".to_string())?;
    if !md.is_dir() || is_reparse(&md) {
        return Err("Klasör değil veya bir bağlantı".into());
    }
    if let Some(project) = project {
        let parent = p.parent().ok_or("Üst klasör yok")?;
        if !crate::paths::is_within(&parent.to_string_lossy(), project) {
            return Err("Klasör projenin dışında".into());
        }
        let rule = RULES.iter().find(|r| r.id == item.kind).ok_or("Bilinmeyen tür")?;
        let names: Vec<String> = std::fs::read_dir(parent)
            .map_err(|e| e.to_string())?
            .flatten()
            .filter(|e| e.file_type().map(|t| t.is_file()).unwrap_or(false))
            .map(|e| e.file_name().to_string_lossy().to_ascii_lowercase())
            .collect();
        let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        match match_rule(&name, &names, p) {
            Some(r) if r.id == rule.id => {}
            _ => return Err("Proje dosyaları değişmiş; yeniden tarayın".into()),
        }
    }
    Ok(())
}

/// Klasörü kalıcı olarak siler. Salt okunur dosyalar (ör. bazı paket
/// yöneticilerinin bıraktıkları) ilk denemede silinemezse öznitelikleri
/// temizlenip yeniden denenir. Bağlantılar izlenmez: `remove_dir_all`
/// bağlantının kendisini siler, hedefine dokunmaz.
pub fn delete_dir(path: &Path) -> std::io::Result<()> {
    match std::fs::remove_dir_all(path) {
        Ok(()) => Ok(()),
        Err(first) => {
            clear_readonly(path);
            std::fs::remove_dir_all(path).map_err(|_| first)
        }
    }
}

fn clear_readonly(dir: &Path) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let Ok(md) = e.metadata() else { continue };
        if md.is_dir() && !is_reparse(&md) {
            clear_readonly(&e.path());
        } else if md.permissions().readonly() {
            let mut perm = md.permissions();
            #[allow(clippy::permissions_set_readonly_false)]
            perm.set_readonly(false);
            let _ = std::fs::set_permissions(e.path(), perm);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("vinty-devcache-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn write(p: &Path, bytes: usize) {
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, vec![b'x'; bytes]).unwrap();
    }

    fn run_scan(root: &Path) -> DevScan {
        let cancel = AtomicBool::new(false);
        let progress = WalkProgress::default();
        let ctl = ScanCtl { cancel: &cancel, progress: &progress, set_phase: &|_, _| {}, add_done: &|_| {} };
        let mut s = scan(root, 2, &[], 90, &Default::default(), &ctl).unwrap();
        s.global.clear(); // makinenin kendi önbellekleri testi etkilemesin
        s
    }

    /// Gerçek bir klasörde salt okunur tarama: `VINTY_SMOKE_ROOT=... cargo test -- --ignored smoke`.
    #[test]
    #[ignore]
    fn smoke_scan_real_folder() {
        let Ok(root) = std::env::var("VINTY_SMOKE_ROOT") else { return };
        let t0 = std::time::Instant::now();
        let cancel = AtomicBool::new(false);
        let progress = WalkProgress::default();
        let ctl = ScanCtl { cancel: &cancel, progress: &progress, set_phase: &|_, _| {}, add_done: &|_| {} };
        let s = scan(Path::new(&root), 4, &[], 90, &Default::default(), &ctl).unwrap();
        println!("{} ms, {} proje, toplam {} MB", t0.elapsed().as_millis(), s.projects.len(), s.total_size / 1_048_576);
        for p in &s.projects {
            let items: Vec<String> = p.items.iter().map(|i| format!("{} {} MB", i.name, i.size / 1_048_576)).collect();
            println!("  {} [{}] {:?}", p.name, p.ecosystems.join(","), items);
        }
        for g in &s.global {
            println!("  genel: {} {} MB", g.name, g.size / 1_048_576);
        }
        for d in &s.vdisks {
            println!("  sanal disk: {} {} MB", d.name, d.size / 1_048_576);
        }
    }

    #[test]
    fn project_names_are_relative_to_root() {
        let root = Path::new("C:\\p");
        assert_eq!(project_name(root, Path::new("C:\\p\\app\\src-tauri")), "app\\src-tauri");
        assert_eq!(project_name(root, root), "p");
    }

    #[test]
    fn marker_matching() {
        let names = vec!["package.json".to_string(), "app.csproj".to_string()];
        assert!(marker_present(&names, "package.json"));
        assert!(marker_present(&names, "*.csproj"));
        assert!(!marker_present(&names, "*.fsproj"));
        assert!(!marker_present(&[".csproj".to_string()], "*.csproj"));
    }

    #[test]
    fn finds_caches_only_next_to_their_project_files() {
        let root = tmp("find");
        // Node projesi
        write(&root.join("web\\package.json"), 10);
        write(&root.join("web\\node_modules\\a\\index.js"), 1000);
        write(&root.join("web\\node_modules\\b\\index.js"), 500);
        // Rust projesi: target yalnızca CACHEDIR.TAG varsa
        write(&root.join("cli\\Cargo.toml"), 10);
        write(&root.join("cli\\target\\CACHEDIR.TAG"), 10);
        write(&root.join("cli\\target\\debug\\x.rlib"), 2000);
        // Proje dosyası olmayan "build" ve "target" klasörleri dokunulmaz
        write(&root.join("photos\\build\\img.jpg"), 3000);
        write(&root.join("notes\\target\\plan.txt"), 3000);
        // Python: __pycache__ en yakın projeye bağlanır
        write(&root.join("py\\pyproject.toml"), 10);
        write(&root.join("py\\pkg\\__pycache__\\m.pyc"), 100);
        write(&root.join("py\\pkg\\sub\\__pycache__\\n.pyc"), 100);

        let s = run_scan(&root);
        let names: Vec<&str> = s.projects.iter().map(|p| p.name.as_str()).collect();
        assert!(names.contains(&"web") && names.contains(&"cli") && names.contains(&"py"), "{names:?}");
        assert!(!names.contains(&"photos") && !names.contains(&"notes"));

        let web = s.projects.iter().find(|p| p.name == "web").unwrap();
        assert_eq!(web.items.len(), 1);
        assert_eq!(web.items[0].kind, "node_modules");
        assert_eq!(web.items[0].size, 1500);
        assert_eq!(web.items[0].files, 2);

        let cli = s.projects.iter().find(|p| p.name == "cli").unwrap();
        assert_eq!(cli.items[0].kind, "cargo-target");
        assert_eq!(cli.items[0].size, 2010);

        let py = s.projects.iter().find(|p| p.name == "py").unwrap();
        assert_eq!(py.items.len(), 1);
        assert_eq!(py.items[0].paths.len(), 2);
        assert_eq!(py.items[0].size, 200);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn target_without_cachedir_tag_is_not_cargo_output() {
        let root = tmp("tag");
        write(&root.join("app\\Cargo.toml"), 10);
        write(&root.join("app\\target\\notes.txt"), 100);
        let s = run_scan(&root);
        assert!(s.projects.is_empty());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn nested_node_modules_are_not_scanned_separately() {
        let root = tmp("nested");
        write(&root.join("a\\package.json"), 10);
        write(&root.join("a\\node_modules\\dep\\package.json"), 10);
        write(&root.join("a\\node_modules\\dep\\node_modules\\x\\i.js"), 100);
        let s = run_scan(&root);
        assert_eq!(s.projects.len(), 1);
        assert_eq!(s.projects[0].items.len(), 1);
        assert_eq!(s.projects[0].items[0].size, 110);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn venv_needs_pyvenv_cfg_and_is_review() {
        let root = tmp("venv");
        write(&root.join("tool\\.venv\\pyvenv.cfg"), 10);
        write(&root.join("tool\\.venv\\Lib\\x.py"), 90);
        write(&root.join("other\\venv\\readme.txt"), 90);
        let s = run_scan(&root);
        assert_eq!(s.projects.len(), 1);
        assert_eq!(s.projects[0].items[0].risk, "review");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn verification_rejects_changed_projects() {
        let root = tmp("verify");
        write(&root.join("web\\package.json"), 10);
        write(&root.join("web\\node_modules\\a.js"), 10);
        let s = run_scan(&root);
        let p = &s.projects[0];
        let it = &p.items[0];
        assert!(verify_before_delete(it, &it.paths[0], Some(&p.path)).is_ok());
        // Proje dosyası kaldırılırsa artık önbellek sayılmaz.
        fs::remove_file(root.join("web\\package.json")).unwrap();
        assert!(verify_before_delete(it, &it.paths[0], Some(&p.path)).is_err());
        // Proje dışındaki bir yol reddedilir.
        assert!(verify_before_delete(it, &root.to_string_lossy(), Some(&p.path)).is_err());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn delete_dir_removes_readonly_files() {
        let root = tmp("delete");
        let f = root.join("nm\\a\\b.js");
        write(&f, 10);
        let mut perm = fs::metadata(&f).unwrap().permissions();
        perm.set_readonly(true);
        fs::set_permissions(&f, perm).unwrap();
        delete_dir(&root.join("nm")).unwrap();
        assert!(!root.join("nm").exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn stale_summary_uses_last_activity() {
        let mk = |name: &str, act: i64, size: u64| DevProject {
            path: name.into(),
            name: name.into(),
            ecosystems: vec![],
            last_activity: act,
            has_git: false,
            size,
            items: vec![],
        };
        let now = 1_000_000_000;
        let s = DevScan {
            root: String::new(),
            created_at: now,
            duration_ms: 0,
            cancelled: false,
            projects: vec![mk("old", now - 200 * 86_400, 50), mk("new", now - 86_400, 70), mk("unknown", 0, 5)],
            global: vec![],
            vdisks: vec![],
            total_size: 125,
            error_count: 0,
            stale_days: 90,
        };
        assert_eq!(s.stale_summary(), (1, 50));
    }
}
