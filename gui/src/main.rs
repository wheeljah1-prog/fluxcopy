// No console window in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering::Relaxed},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};

use fluxcopy::{Algo, Conflict, CopyOptions, Counters, Report, StorageKind};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State};

#[derive(Default)]
struct AppState {
    /// Counters of the running job, if any (also its cancel switch).
    current: Mutex<Option<Arc<Counters>>>,
    /// Requests from Explorer's right-click menu (this launch, and later ones
    /// forwarded by the single-instance plugin), waiting for the window.
    launches: Mutex<Vec<Launch>>,
}

/// What one launch asked for.
///
/// - `fluxcopy-gui --paste <folder>`: copy the files on the clipboard (Ctrl+C in
///   Explorer) into the folder, right away.
/// - `fluxcopy-gui --copy-to <path>`: copy this item to a folder the user picks.
///   Explorer starts one process per selected item; the window gathers them.
/// - `fluxcopy-gui <paths>...`: add the paths to the source list.
#[derive(Serialize, Clone)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum Launch {
    #[serde(rename_all = "camelCase")]
    Paste { dest: String, sources: Vec<String>, was_cut: bool },
    CopyTo { sources: Vec<String> },
    Add { sources: Vec<String> },
}

/// Explorer passes a drive root as `"E:\"`, and Windows' argument rules read
/// `\"` as a literal quote, so it arrives as `E:"`. Undo that.
fn clean_path(arg: &str) -> String {
    let mut p = arg.trim_end_matches('"').to_owned();
    if p.ends_with(':') {
        p.push('\\');
    }
    p
}

fn parse_launch(args: impl IntoIterator<Item = String>) -> Option<Launch> {
    let args: Vec<String> = args.into_iter().map(|a| clean_path(&a)).collect();
    match args.first().map(String::as_str) {
        Some("--paste") => {
            let dest = args.get(1)?.clone();
            let (sources, was_cut) = clipboard::files().unwrap_or_default();
            Some(Launch::Paste { dest, sources, was_cut })
        }
        Some("--copy-to") => Some(Launch::CopyTo { sources: args[1..].to_vec() }),
        Some(_) => Some(Launch::Add { sources: args }),
        None => None,
    }
}

/// Hand the window the requests received so far, and forget them.
#[tauri::command]
fn take_launches(state: State<'_, AppState>) -> Vec<Launch> {
    state.launches.lock().map(|mut l| std::mem::take(&mut *l)).unwrap_or_default()
}

/// Files that Explorer put on the clipboard (Copy or Cut).
mod clipboard {
    #[cfg(windows)]
    pub fn files() -> Option<(Vec<String>, bool)> {
        use std::{ffi::OsString, os::windows::ffi::OsStringExt, ptr::null_mut};
        use windows_sys::Win32::{
            System::{
                DataExchange::{
                    CloseClipboard, GetClipboardData, IsClipboardFormatAvailable, OpenClipboard,
                    RegisterClipboardFormatW,
                },
                Memory::{GlobalLock, GlobalUnlock},
            },
            UI::Shell::DragQueryFileW,
        };
        const CF_HDROP: u32 = 15;
        const DROPEFFECT_MOVE: u32 = 2;

        unsafe {
            if IsClipboardFormatAvailable(CF_HDROP) == 0 {
                return None;
            }
            // Explorer may hold the clipboard for a moment; retry briefly.
            let mut opened = false;
            for _ in 0..10 {
                if OpenClipboard(null_mut()) != 0 {
                    opened = true;
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(30));
            }
            if !opened {
                return None;
            }
            let mut files = Vec::new();
            let drop = GetClipboardData(CF_HDROP);
            if !drop.is_null() {
                let count = DragQueryFileW(drop, u32::MAX, null_mut(), 0);
                for i in 0..count {
                    let len = DragQueryFileW(drop, i, null_mut(), 0);
                    let mut buf = vec![0u16; len as usize + 1];
                    DragQueryFileW(drop, i, buf.as_mut_ptr(), buf.len() as u32);
                    buf.truncate(len as usize);
                    files.push(OsString::from_wide(&buf).to_string_lossy().into_owned());
                }
            }
            let name: Vec<u16> = "Preferred DropEffect\0".encode_utf16().collect();
            let effect = GetClipboardData(RegisterClipboardFormatW(name.as_ptr()));
            let mut was_cut = false;
            if !effect.is_null() {
                let p = GlobalLock(effect) as *const u32;
                if !p.is_null() {
                    was_cut = *p & DROPEFFECT_MOVE != 0;
                    GlobalUnlock(effect);
                }
            }
            CloseClipboard();
            Some((files, was_cut))
        }
    }

    #[cfg(not(windows))]
    pub fn files() -> Option<(Vec<String>, bool)> {
        None
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct JobRequest {
    sources: Vec<String>,
    dest: String,
    /// auto | none | xxh3 | blake3 | sha256
    verify: String,
    /// skip | overwrite | newer
    conflict: String,
    excludes: Vec<String>,
}

#[derive(Serialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
struct Progress {
    /// scanning | copying | done
    phase: &'static str,
    files_done: u64,
    files_total: u64,
    bytes_done: u64,
    bytes_total: u64,
    mib_per_s: f64,
    eta_secs: Option<f64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PathInfo {
    path: String,
    name: String,
    is_dir: bool,
    exists: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DestInfo {
    storage: StorageKind,
    auto_verify: Algo,
}

/// Name and kind of each dropped or picked path.
#[tauri::command]
fn describe(paths: Vec<String>) -> Vec<PathInfo> {
    paths
        .into_iter()
        .map(|p| {
            let meta = std::fs::metadata(&p).ok();
            let name = Path::new(&p)
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| p.clone());
            PathInfo {
                is_dir: meta.as_ref().is_some_and(|m| m.is_dir()),
                exists: meta.is_some(),
                name,
                path: p,
            }
        })
        .collect()
}

/// Drive type of a destination and what "auto" verification will do there.
#[tauri::command]
fn dest_info(path: String) -> DestInfo {
    let storage = fluxcopy::storage::detect(Path::new(&path));
    DestInfo { storage, auto_verify: fluxcopy::auto_verify(storage) }
}

/// Language picked in the installer, if the app was installed: the NSIS hook
/// writes the Windows language ID (e.g. 1042 Korean, 1033 English) next to the exe.
#[tauri::command]
fn installer_language() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    let text = std::fs::read_to_string(exe.parent()?.join("language.ini")).ok()?;
    let lcid: u32 = text.trim().parse().ok()?;
    Some(if lcid & 0x3ff == 0x12 { "ko" } else { "en" }.to_owned())
}

#[tauri::command]
async fn start_copy(
    app: AppHandle,
    state: State<'_, AppState>,
    req: JobRequest,
) -> Result<Report, String> {
    let counters = Arc::new(Counters::default());
    {
        let mut current = state.current.lock().map_err(|e| e.to_string())?;
        if current.is_some() {
            return Err("A copy is already running".into());
        }
        *current = Some(counters.clone());
    }
    let job = {
        let (app, counters) = (app.clone(), counters.clone());
        tauri::async_runtime::spawn_blocking(move || run_job(&app, &req, &counters))
    };
    let result = job.await;
    if let Ok(mut current) = state.current.lock() {
        *current = None;
    }
    match result {
        Ok(Ok(report)) => Ok(report),
        Ok(Err(e)) => Err(format!("{e:#}")),
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
fn cancel_copy(state: State<'_, AppState>) {
    if let Ok(current) = state.current.lock() {
        if let Some(c) = current.as_ref() {
            c.cancel.store(true, Relaxed);
        }
    }
}

fn run_job(app: &AppHandle, req: &JobRequest, counters: &Arc<Counters>) -> anyhow::Result<Report> {
    let sources: Vec<PathBuf> = req.sources.iter().map(PathBuf::from).collect();
    let dest = PathBuf::from(&req.dest);
    let opts = CopyOptions {
        verify: parse_verify(&req.verify),
        conflict: parse_conflict(&req.conflict),
        excludes: req.excludes.iter().filter(|s| !s.trim().is_empty()).cloned().collect(),
        ..Default::default()
    };

    let _ = app.emit("progress", Progress { phase: "scanning", ..Default::default() });
    let plan = fluxcopy::prepare(&sources, &dest, &opts)?;
    let (files_total, bytes_total) = (plan.files.len() as u64, plan.total_bytes);

    let done = Arc::new(AtomicBool::new(false));
    let ticker = {
        let (app, counters, done) = (app.clone(), counters.clone(), done.clone());
        thread::spawn(move || {
            let start = Instant::now();
            while !done.load(Relaxed) {
                let _ = app.emit(
                    "progress",
                    snapshot(&counters, files_total, bytes_total, start, "copying"),
                );
                thread::sleep(Duration::from_millis(150));
            }
            let _ = app.emit("progress", snapshot(&counters, files_total, bytes_total, start, "done"));
        })
    };
    let report = fluxcopy::execute(&plan, &sources, &dest, &opts, counters);
    done.store(true, Relaxed);
    let _ = ticker.join();
    report
}

fn snapshot(
    c: &Counters,
    files_total: u64,
    bytes_total: u64,
    start: Instant,
    phase: &'static str,
) -> Progress {
    let bytes_done = c.bytes_done.load(Relaxed).min(bytes_total);
    let files_done =
        c.files_copied.load(Relaxed) + c.files_skipped.load(Relaxed) + c.files_failed.load(Relaxed);
    let secs = start.elapsed().as_secs_f64();
    let mib_per_s = if secs > 0.2 { bytes_done as f64 / 1_048_576.0 / secs } else { 0.0 };
    let eta_secs = (mib_per_s > 0.0 && phase == "copying")
        .then(|| (bytes_total - bytes_done) as f64 / 1_048_576.0 / mib_per_s);
    Progress { phase, files_done, files_total, bytes_done, bytes_total, mib_per_s, eta_secs }
}

fn parse_verify(s: &str) -> Option<Algo> {
    match s {
        "none" => Some(Algo::None),
        "xxh3" => Some(Algo::Xxh3),
        "blake3" => Some(Algo::Blake3),
        "sha256" => Some(Algo::Sha256),
        _ => None, // auto
    }
}

fn parse_conflict(s: &str) -> Conflict {
    match s {
        "overwrite" => Conflict::Overwrite,
        "newer" => Conflict::Newer,
        _ => Conflict::Skip,
    }
}

fn main() {
    let state = AppState::default();
    if let (Some(first), Ok(mut launches)) =
        (parse_launch(std::env::args().skip(1)), state.launches.lock())
    {
        launches.push(first);
    }
    tauri::Builder::default()
        // Must come first: a second launch (e.g. right-clicking more files)
        // passes its request to the window already open instead of opening another.
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            if let Some(launch) = parse_launch(argv.into_iter().skip(1)) {
                if let Ok(mut launches) = app.state::<AppState>().launches.lock() {
                    launches.push(launch);
                }
            }
            let _ = app.emit("launch-args", ());
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.unminimize();
                let _ = win.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            describe,
            dest_info,
            installer_language,
            take_launches,
            start_copy,
            cancel_copy
        ])
        .run(tauri::generate_context!())
        .expect("failed to start FluxCopy");
}
