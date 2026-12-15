#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::Mutex;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{
    LogicalSize, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindowBuilder,
    WindowEvent,
};

const APP_URL: &str = "https://music.dimzhub.my.id/app";

struct SavedBounds {
    pos: Option<PhysicalPosition<i32>>,
    width: f64,
    height: f64,
}

struct IslandState(Mutex<SavedBounds>);

struct FullscreenInner {
    active: bool,
    saved_pos: Option<PhysicalPosition<i32>>,
    saved_width: f64,
    saved_height: f64,
    was_maximized: bool,
    last_toggle: Option<std::time::Instant>,
}

struct FullscreenState(Mutex<FullscreenInner>);

struct RepaintInner {
    generation: u64,
    last_size: Option<(u32, u32)>,
}

struct RepaintState(Mutex<RepaintInner>);

#[derive(Default)]
struct BgPrefs {
    keep_in_background: bool,
    keep_awake: bool,
    allow_on_battery: bool,
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    caffeinate_child: Option<std::process::Child>,
}

struct BgState(Mutex<BgPrefs>);

#[cfg(target_os = "windows")]
mod win_power {
    #[repr(C)]
    struct SystemPowerStatus {
        ac_line_status: u8,
        battery_flag: u8,
        battery_life_percent: u8,
        system_status_flag: u8,
        battery_life_time: u32,
        battery_full_life_time: u32,
    }

    const ES_CONTINUOUS: u32 = 0x8000_0000;
    const ES_SYSTEM_REQUIRED: u32 = 0x0000_0001;

    #[repr(C)]
    struct MemoryStatusEx {
        length: u32,
        memory_load: u32,
        total_phys: u64,
        avail_phys: u64,
        total_page_file: u64,
        avail_page_file: u64,
        total_virtual: u64,
        avail_virtual: u64,
        avail_extended_virtual: u64,
    }

    extern "system" {
        fn SetThreadExecutionState(es_flags: u32) -> u32;
        fn GetSystemPowerStatus(lp_system_power_status: *mut SystemPowerStatus) -> i32;
        fn GlobalMemoryStatusEx(lp_buffer: *mut MemoryStatusEx) -> i32;
    }

    pub fn total_memory_gb() -> f64 {
        let mut status = MemoryStatusEx {
            length: std::mem::size_of::<MemoryStatusEx>() as u32,
            memory_load: 0,
            total_phys: 0,
            avail_phys: 0,
            total_page_file: 0,
            avail_page_file: 0,
            total_virtual: 0,
            avail_virtual: 0,
            avail_extended_virtual: 0,
        };
        unsafe {
            if GlobalMemoryStatusEx(&mut status) != 0 && status.total_phys > 0 {
                return status.total_phys as f64 / 1_073_741_824.0;
            }
        }
        0.0
    }

    pub fn is_on_ac_power() -> bool {
        let mut status = SystemPowerStatus {
            ac_line_status: 1,
            battery_flag: 0,
            battery_life_percent: 255,
            system_status_flag: 0,
            battery_life_time: u32::MAX,
            battery_full_life_time: u32::MAX,
        };
        unsafe {
            if GetSystemPowerStatus(&mut status) != 0 {
                return status.ac_line_status == 1 || status.ac_line_status == 255;
            }
        }
        true
    }

    pub fn apply_keep_awake(enable: bool, allow_on_battery: bool) {
        let should_prevent = enable && (allow_on_battery || is_on_ac_power());
        unsafe {
            if should_prevent {
                SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED);
            } else {
                SetThreadExecutionState(ES_CONTINUOUS);
            }
        }
    }
}

fn apply_system_awake(prefs: &mut BgPrefs, playing: bool) {
    let active = prefs.keep_awake && playing;
    #[cfg(target_os = "windows")]
    {
        win_power::apply_keep_awake(active, prefs.allow_on_battery);
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(mut child) = prefs.caffeinate_child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        if active {
            let pid = std::process::id().to_string();
            let mut args = vec!["-i", "-w", &pid];
            if !prefs.allow_on_battery {
                args.insert(0, "-s");
            }
            if let Ok(child) = std::process::Command::new("caffeinate").args(&args).spawn() {
                prefs.caffeinate_child = Some(child);
            }
        }
    }
    #[cfg(target_os = "linux")]
    {
        if let Some(mut child) = prefs.caffeinate_child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        if active {
            let what = if prefs.allow_on_battery {
                "--what=sleep:idle"
            } else {
                "--what=idle"
            };
            let mut cmd = std::process::Command::new("systemd-inhibit");
            cmd.args([
                what,
                "--who=D-Music",
                "--why=Musik sedang berputar",
                "--mode=block",
            ]);
            if let Ok(child) = cmd.args(["sleep", "infinity"]).spawn() {
                prefs.caffeinate_child = Some(child);
            }
        }
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        let _ = (prefs, active);
    }
}

fn center_top_on_monitor(win: &tauri::WebviewWindow, logical_w: f64, top_margin_logical: f64) {
    let monitor = win
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| win.primary_monitor().ok().flatten());
    if let Some(mon) = monitor {
        let scale = mon.scale_factor();
        let mon_pos = mon.position();
        let mon_size = mon.size();
        let phys_w = (logical_w * scale).round() as i32;
        let x = mon_pos.x + ((mon_size.width as i32 - phys_w) / 2);
        let y = mon_pos.y + (top_margin_logical * scale).round() as i32;
        let _ = win.set_position(PhysicalPosition::new(x, y));
    }
}



#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Surface {
    Visible,
    Island,
    Tray,
}

impl Surface {
    fn as_str(&self) -> &'static str {
        match self {
            Surface::Visible => "visible",
            Surface::Island => "island",
            Surface::Tray => "tray",
        }
    }
    fn parse(s: &str) -> Option<Surface> {
        match s {
            "visible" => Some(Surface::Visible),
            "island" => Some(Surface::Island),
            "tray" => Some(Surface::Tray),
            _ => None,
        }
    }
}

struct RuntimeInner {
    surface: Surface,
    playing: bool,
    perf_mode: String,
    island_active: bool,
    suspended: bool,
    generation: u64,
}

struct RuntimeState(Mutex<RuntimeInner>);

fn valid_perf_mode(mode: &str) -> bool {
    matches!(mode, "light" | "normal" | "high")
}

fn perf_mode_file(app: Option<&tauri::AppHandle>) -> Option<PathBuf> {
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        if !local.is_empty() {
            return Some(PathBuf::from(local).join("D-Music").join("perf-mode"));
        }
    }
    app.and_then(|a| a.path().app_data_dir().ok())
        .map(|d| d.join("perf-mode"))
}

fn read_perf_mode(app: Option<&tauri::AppHandle>) -> String {
    if let Some(path) = perf_mode_file(app) {
        if let Ok(content) = std::fs::read_to_string(&path) {
            let mode = content.trim().to_lowercase();
            if valid_perf_mode(&mode) {
                return mode;
            }
        }
    }
    "normal".to_string()
}

fn eval_surface(win: &tauri::WebviewWindow, surface: Surface) {
    let _ = win.eval(format!(
        "window.__dmSurface && window.__dmSurface('{}')",
        surface.as_str()
    ));
}

#[cfg(windows)]
fn webview_apply_surface(app: &tauri::AppHandle, surface: Surface) {
    let Some(win) = app.get_webview_window("main") else {
        return;
    };
    let win_eval = win.clone();
    let app_state = app.clone();
    let _ = win.with_webview(move |platform| unsafe {
        use webview2_com::Microsoft::Web::WebView2::Win32::*;
        use windows::core::Interface;
        let controller = platform.controller();
        let core = controller.CoreWebView2().ok();
        match surface {
            Surface::Tray => {
                eval_surface(&win_eval, surface);
                let _ = controller.SetIsVisible(false);
                if let Some(core) = &core {
                    if let Ok(w19) = core.cast::<ICoreWebView2_19>() {
                        let _ = w19.SetMemoryUsageTargetLevel(
                            COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
                        );
                    }
                }
            }
            Surface::Visible | Surface::Island => {
                if let Some(core) = &core {
                    if let Ok(w3) = core.cast::<ICoreWebView2_3>() {
                        let mut suspended = windows::core::BOOL::default();
                        if w3.IsSuspended(&mut suspended).is_ok() && suspended.as_bool() {
                            let _ = w3.Resume();
                        }
                    }
                }
                if let Some(rt) = app_state.try_state::<RuntimeState>() {
                    if let Ok(mut guard) = rt.0.lock() {
                        guard.suspended = false;
                    }
                }
                let _ = controller.SetIsVisible(true);
                if let Some(core) = &core {
                    if let Ok(w19) = core.cast::<ICoreWebView2_19>() {
                        let _ = w19.SetMemoryUsageTargetLevel(
                            COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
                        );
                    }
                }
                eval_surface(&win_eval, surface);
            }
        }
    });
}

#[cfg(not(windows))]
fn webview_apply_surface(app: &tauri::AppHandle, surface: Surface) {
    if let Some(win) = app.get_webview_window("main") {
        eval_surface(&win, surface);
    }
}

fn schedule_suspend(app: &tauri::AppHandle, generation: u64) {
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(5 * 60));
        let still_idle = app
            .try_state::<RuntimeState>()
            .and_then(|rt| {
                rt.0.lock().ok().map(|g| {
                    g.generation == generation
                        && g.surface == Surface::Tray
                        && !g.playing
                        && !g.suspended
                })
            })
            .unwrap_or(false);
        if !still_idle {
            return;
        }
        #[cfg(windows)]
        {
            let Some(win) = app.get_webview_window("main") else {
                return;
            };
            let app_cb = app.clone();
            let _ = win.with_webview(move |platform| unsafe {
                use webview2_com::Microsoft::Web::WebView2::Win32::*;
                use windows::core::Interface;
                let still_idle = app_cb
                    .try_state::<RuntimeState>()
                    .and_then(|rt| {
                        rt.0.lock().ok().map(|g| {
                            g.generation == generation
                                && g.surface == Surface::Tray
                                && !g.playing
                                && !g.suspended
                        })
                    })
                    .unwrap_or(false);
                if !still_idle {
                    return;
                }
                let controller = platform.controller();
                let _ = controller.SetIsVisible(false);
                let Ok(core) = controller.CoreWebView2() else {
                    return;
                };
                if let Ok(w19) = core.cast::<ICoreWebView2_19>() {
                    let _ = w19.SetMemoryUsageTargetLevel(
                        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
                    );
                }
                if let Ok(w3) = core.cast::<ICoreWebView2_3>() {
                    let app_handler = app_cb.clone();
                    let handler = webview2_com::TrySuspendCompletedHandler::create(Box::new(
                        move |result, success| {
                            if result.is_ok() && success {
                                let restore = app_handler
                                    .try_state::<RuntimeState>()
                                    .and_then(|rt| {
                                        rt.0.lock().ok().map(|mut g| {
                                            g.suspended = true;
                                            if g.surface == Surface::Tray && !g.playing {
                                                None
                                            } else if g.island_active {
                                                Some(Surface::Island)
                                            } else {
                                                Some(Surface::Visible)
                                            }
                                        })
                                    })
                                    .unwrap_or(None);
                                if let Some(surface) = restore {
                                    apply_runtime(
                                        &app_handler,
                                        Some(surface),
                                        None,
                                        None,
                                        None,
                                    );
                                }
                            }
                            Ok(())
                        },
                    ));
                    let _ = w3.TrySuspend(&handler);
                }
            });
        }
    });
}

fn apply_runtime(
    app: &tauri::AppHandle,
    surface: Option<Surface>,
    playing: Option<bool>,
    perf_mode: Option<String>,
    island_active: Option<bool>,
) {
    let (snapshot_surface, snapshot_playing, generation, state_changed) = {
        let Some(rt) = app.try_state::<RuntimeState>() else {
            return;
        };
        let Ok(mut guard) = rt.0.lock() else {
            return;
        };
        let mut changed = false;
        if let Some(s) = surface {
            if guard.surface != s {
                guard.surface = s;
                changed = true;
            }
            match s {
                Surface::Island => guard.island_active = true,
                Surface::Visible => guard.island_active = false,
                Surface::Tray => {}
            }
        }
        if let Some(p) = playing {
            if guard.playing != p {
                guard.playing = p;
                changed = true;
            }
        }
        if let Some(mode) = perf_mode {
            if valid_perf_mode(&mode) {
                guard.perf_mode = mode;
            }
        }
        if let Some(active) = island_active {
            guard.island_active = active;
        }
        if changed {
            guard.generation += 1;
        }
        (guard.surface, guard.playing, guard.generation, changed)
    };
    if let Some(bg) = app.try_state::<BgState>() {
        if let Ok(mut guard) = bg.0.lock() {
            apply_system_awake(&mut guard, snapshot_playing);
        }
    }
    if surface.is_some() {
        webview_apply_surface(app, snapshot_surface);
    }
    if state_changed && snapshot_surface == Surface::Tray && !snapshot_playing {
        schedule_suspend(app, generation);
    }
}

fn current_playing(app: &tauri::AppHandle) -> bool {
    app.try_state::<RuntimeState>()
        .and_then(|rt| rt.0.lock().ok().map(|g| g.playing))
        .unwrap_or(false)
}

#[tauri::command]
async fn set_runtime_state(
    app: tauri::AppHandle,
    surface: String,
    playing: bool,
    perf_mode: String,
) -> Result<(), String> {
    let surface = Surface::parse(&surface)
        .ok_or_else(|| format!("surface tidak dikenal: {surface}"))?;
    let perf = if valid_perf_mode(&perf_mode) {
        Some(perf_mode)
    } else {
        None
    };
    apply_runtime(&app, Some(surface), Some(playing), perf, None);
    Ok(())
}

#[tauri::command]
async fn set_perf_mode(app: tauri::AppHandle, mode: String) -> Result<(), String> {
    let mode = mode.trim().to_lowercase();
    if !valid_perf_mode(&mode) {
        return Err(format!("mode performa tidak dikenal: {mode}"));
    }
    let path = perf_mode_file(Some(&app))
        .ok_or_else(|| "folder data aplikasi tidak ditemukan".to_string())?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(&path, &mode).map_err(|e| e.to_string())?;
    apply_runtime(&app, None, None, Some(mode), None);
    Ok(())
}

#[tauri::command]
async fn get_system_memory_gb() -> f64 {
    #[cfg(windows)]
    {
        win_power::total_memory_gb()
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(out) = std::process::Command::new("sysctl")
            .args(["-n", "hw.memsize"])
            .output()
        {
            if let Ok(bytes) = String::from_utf8_lossy(&out.stdout).trim().parse::<f64>() {
                return bytes / 1_073_741_824.0;
            }
        }
        0.0
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        if let Ok(info) = std::fs::read_to_string("/proc/meminfo") {
            for line in info.lines() {
                if let Some(rest) = line.strip_prefix("MemTotal:") {
                    if let Some(kb) = rest
                        .split_whitespace()
                        .next()
                        .and_then(|v| v.parse::<f64>().ok())
                    {
                        return kb * 1024.0 / 1_073_741_824.0;
                    }
                }
            }
        }
        0.0
    }
}


struct LocalEntry {
    path: PathBuf,
    folder: PathBuf,
}

struct LocalMediaState(Mutex<std::collections::HashMap<String, LocalEntry>>);

fn valid_video_id(id: &str) -> bool {
    id.len() == 11
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

fn media_extension_ok(path: &std::path::Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| {
            matches!(
                e.to_lowercase().as_str(),
                "mp3" | "m4a" | "opus" | "ogg" | "mp4" | "webm"
            )
        })
        .unwrap_or(false)
}

fn validate_local_media(
    video_id: &str,
    path: &str,
    folder: &str,
) -> Result<LocalEntry, String> {
    if !valid_video_id(video_id) {
        return Err("videoId tidak valid".to_string());
    }
    let folder_canon = std::fs::canonicalize(folder)
        .map_err(|_| "folder download tidak ditemukan".to_string())?;
    if !folder_canon.is_dir() {
        return Err("folder download bukan direktori".to_string());
    }
    let path_canon =
        std::fs::canonicalize(path).map_err(|_| "file lokal tidak ditemukan".to_string())?;
    if !path_canon.is_file() {
        return Err("path lokal bukan file".to_string());
    }
    if !path_canon.starts_with(&folder_canon) {
        return Err("file lokal di luar folder download".to_string());
    }
    if !media_extension_ok(&path_canon) {
        return Err("ekstensi file lokal tidak didukung".to_string());
    }
    let name_ok = path_canon
        .file_name()
        .and_then(|n| n.to_str())
        .map(|n| n.contains(&format!("[{video_id}]")))
        .unwrap_or(false);
    if !name_ok {
        return Err("nama file lokal tidak cocok dengan videoId".to_string());
    }
    Ok(LocalEntry {
        path: path_canon,
        folder: folder_canon,
    })
}

fn register_local_entry(app: &tauri::AppHandle, video_id: &str, entry: LocalEntry) {
    if let Some(state) = app.try_state::<LocalMediaState>() {
        if let Ok(mut guard) = state.0.lock() {
            guard.insert(video_id.to_string(), entry);
        }
    }
}

#[tauri::command]
async fn register_local_media(
    app: tauri::AppHandle,
    video_id: String,
    path: String,
    folder: String,
) -> bool {
    match validate_local_media(&video_id, &path, &folder) {
        Ok(entry) => {
            register_local_entry(&app, &video_id, entry);
            true
        }
        Err(_) => false,
    }
}

#[tauri::command]
async fn local_media_url(app: tauri::AppHandle, video_id: String) -> Option<String> {
    if !valid_video_id(&video_id) {
        return None;
    }
    let entry = {
        let state = app.try_state::<LocalMediaState>()?;
        let guard = state.0.lock().ok()?;
        guard.get(&video_id).map(|e| LocalEntry {
            path: e.path.clone(),
            folder: e.folder.clone(),
        })?
    };
    let checked = validate_local_media(
        &video_id,
        &entry.path.to_string_lossy(),
        &entry.folder.to_string_lossy(),
    );
    let entry = match checked {
        Ok(e) => e,
        Err(_) => {
            if let Some(state) = app.try_state::<LocalMediaState>() {
                if let Ok(mut guard) = state.0.lock() {
                    guard.remove(&video_id);
                }
            }
            return None;
        }
    };
    app.asset_protocol_scope().allow_file(&entry.path).ok()?;
    let win = app.get_webview_window("main")?;
    win.convert_file_src(&entry.path, None).ok()
}

fn scan_local_media(folder: &std::path::Path, video_id: &str, kind: Option<&str>) -> Option<PathBuf> {
    let needle = format!("[{video_id}]");
    let mut matches: Vec<PathBuf> = Vec::new();
    let mut stack: Vec<(PathBuf, usize)> = vec![(folder.to_path_buf(), 0)];
    let mut visited: usize = 0;
    while let Some((dir, depth)) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            visited += 1;
            if visited > 20_000 {
                break;
            }
            let path = entry.path();
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if file_type.is_dir() {
                if depth < 4 {
                    stack.push((path, depth + 1));
                }
            } else if file_type.is_file()
                && media_extension_ok(&path)
                && kind
                    .map(|k| {
                        let ext = path
                            .extension()
                            .and_then(|e| e.to_str())
                            .unwrap_or("")
                            .to_lowercase();
                        let is_video = matches!(ext.as_str(), "mp4" | "webm");
                        (k == "video") == is_video
                    })
                    .unwrap_or(true)
                && path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .map(|n| n.contains(&needle))
                    .unwrap_or(false)
            {
                matches.push(path);
            }
        }
        if visited > 20_000 {
            break;
        }
    }
    matches.sort();
    matches.into_iter().next()
}

#[tauri::command]
async fn find_local_media(
    app: tauri::AppHandle,
    video_id: String,
    folder: String,
    kind: Option<String>,
) -> Option<String> {
    if !valid_video_id(&video_id) {
        return None;
    }
    let folder_canon = std::fs::canonicalize(&folder).ok()?;
    if !folder_canon.is_dir() {
        return None;
    }
    let scan_folder = folder_canon.clone();
    let scan_id = video_id.clone();
    let found = tauri::async_runtime::spawn_blocking(move || {
        scan_local_media(&scan_folder, &scan_id, kind.as_deref().filter(|k| *k == "audio" || *k == "video"))
    })
    .await
    .ok()??;
    let entry = validate_local_media(
        &video_id,
        &found.to_string_lossy(),
        &folder_canon.to_string_lossy(),
    )
    .ok()?;
    let display = entry
        .path
        .to_string_lossy()
        .strip_prefix(r"\\?\")
        .map(|s| s.to_string())
        .unwrap_or_else(|| entry.path.to_string_lossy().to_string());
    register_local_entry(&app, &video_id, entry);
    Some(display)
}


#[cfg(windows)]
extern "system" fn nc_suppress_proc(
    hwnd: *mut std::ffi::c_void,
    msg: u32,
    wparam: usize,
    lparam: isize,
    _subclass_id: usize,
    _ref_data: usize,
) -> isize {
    extern "system" {
        fn DefSubclassProc(
            hwnd: *mut std::ffi::c_void,
            msg: u32,
            wparam: usize,
            lparam: isize,
        ) -> isize;
        fn RemoveWindowSubclass(
            hwnd: *mut std::ffi::c_void,
            proc_: extern "system" fn(
                *mut std::ffi::c_void,
                u32,
                usize,
                isize,
                usize,
                usize,
            ) -> isize,
            subclass_id: usize,
        ) -> i32;
        fn IsZoomed(hwnd: *mut std::ffi::c_void) -> i32;
    }
    const WM_NCCALCSIZE: u32 = 0x0083;
    const WM_NCPAINT: u32 = 0x0085;
    const WM_NCACTIVATE: u32 = 0x0086;
    const WM_NCDESTROY: u32 = 0x0082;
    const WM_NCUAHDRAWCAPTION: u32 = 0x00AE;
    const WM_NCUAHDRAWFRAME: u32 = 0x00AF;
    const SUBCLASS_ID: usize = 0xD149;
    unsafe {
        match msg {
            WM_NCPAINT | WM_NCUAHDRAWCAPTION | WM_NCUAHDRAWFRAME => 0,
            WM_NCACTIVATE => 1,
            WM_NCCALCSIZE => {
                if IsZoomed(hwnd) != 0 {
                    DefSubclassProc(hwnd, msg, wparam, lparam)
                } else {
                    0
                }
            }
            WM_NCDESTROY => {
                RemoveWindowSubclass(hwnd, nc_suppress_proc, SUBCLASS_ID);
                DefSubclassProc(hwnd, msg, wparam, lparam)
            }
            _ => DefSubclassProc(hwnd, msg, wparam, lparam),
        }
    }
}

#[cfg(windows)]
fn register_nc_suppression(app: &tauri::AppHandle) {
    use std::sync::atomic::{AtomicBool, Ordering};
    static INSTALLED: AtomicBool = AtomicBool::new(false);
    if INSTALLED.swap(true, Ordering::SeqCst) {
        return;
    }
    let Some(win) = app.get_webview_window("main") else {
        INSTALLED.store(false, Ordering::SeqCst);
        return;
    };
    let _ = win.with_webview(|platform| unsafe {
        extern "system" {
            fn GetParent(hwnd: *mut std::ffi::c_void) -> *mut std::ffi::c_void;
            fn SetWindowSubclass(
                hwnd: *mut std::ffi::c_void,
                proc_: extern "system" fn(
                    *mut std::ffi::c_void,
                    u32,
                    usize,
                    isize,
                    usize,
                    usize,
                ) -> isize,
                subclass_id: usize,
                ref_data: usize,
            ) -> i32;
        }
        let controller = platform.controller();
        let mut hwnd = windows::Win32::Foundation::HWND::default();
        if controller.ParentWindow(&mut hwnd).is_ok() && !hwnd.0.is_null() {
            let parent = GetParent(hwnd.0);
            let target = if parent.is_null() { hwnd.0 } else { parent };
            SetWindowSubclass(target, nc_suppress_proc, 0xD149, 0);
        }
    });
}

#[cfg(not(windows))]
fn register_nc_suppression(_app: &tauri::AppHandle) {}

#[cfg(windows)]
fn native_repaint(win: &tauri::WebviewWindow) {
    let _ = win.with_webview(|platform| unsafe {
        use webview2_com::Microsoft::Web::WebView2::Win32::*;
        use windows::core::Interface;
        let controller = platform.controller();
        if let Ok(controller2) = controller.cast::<ICoreWebView2Controller2>() {
            let _ = controller2.SetDefaultBackgroundColor(COREWEBVIEW2_COLOR {
                A: 0,
                R: 0,
                G: 0,
                B: 0,
            });
        }
        let _ = controller.NotifyParentWindowPositionChanged();
        let mut hwnd = windows::Win32::Foundation::HWND::default();
        if controller.ParentWindow(&mut hwnd).is_ok() && !hwnd.0.is_null() {
            extern "system" {
                fn InvalidateRect(
                    hwnd: *mut std::ffi::c_void,
                    rect: *const std::ffi::c_void,
                    erase: i32,
                ) -> i32;
                fn RedrawWindow(
                    hwnd: *mut std::ffi::c_void,
                    rect: *const std::ffi::c_void,
                    region: *mut std::ffi::c_void,
                    flags: u32,
                ) -> i32;
                fn DwmFlush() -> i32;
                fn GetParent(hwnd: *mut std::ffi::c_void) -> *mut std::ffi::c_void;
                fn EnumChildWindows(
                    hwnd: *mut std::ffi::c_void,
                    callback: extern "system" fn(*mut std::ffi::c_void, isize) -> i32,
                    lparam: isize,
                ) -> i32;
                fn DwmSetWindowAttribute(
                    hwnd: *mut std::ffi::c_void,
                    attribute: u32,
                    value: *const std::ffi::c_void,
                    value_size: u32,
                ) -> i32;
            }
            extern "system" fn invalidate_child(
                child: *mut std::ffi::c_void,
                _lparam: isize,
            ) -> i32 {
                extern "system" {
                    fn InvalidateRect(
                        hwnd: *mut std::ffi::c_void,
                        rect: *const std::ffi::c_void,
                        erase: i32,
                    ) -> i32;
                }
                unsafe { InvalidateRect(child, std::ptr::null(), 0) };
                1
            }
            let parent = GetParent(hwnd.0);
            if !parent.is_null() {
                const DWMWA_BORDER_COLOR: u32 = 34;
                let border_color: u32 = 0x0017_191C;
                DwmSetWindowAttribute(
                    parent,
                    DWMWA_BORDER_COLOR,
                    &border_color as *const u32 as *const std::ffi::c_void,
                    4,
                );
            }
            const FLAGS: u32 = 0x0001 | 0x0080 | 0x0100;
            if !parent.is_null() {
                InvalidateRect(parent, std::ptr::null(), 0);
            }
            InvalidateRect(hwnd.0, std::ptr::null(), 0);
            EnumChildWindows(hwnd.0, invalidate_child, 0);
            RedrawWindow(hwnd.0, std::ptr::null(), std::ptr::null_mut(), FLAGS);
            DwmFlush();
        }
    });
}

#[cfg(not(windows))]
fn native_repaint(_win: &tauri::WebviewWindow) {}

fn surface_is_tray(app: &tauri::AppHandle) -> bool {
    app.try_state::<RuntimeState>()
        .and_then(|rt| rt.0.lock().ok().map(|g| g.surface == Surface::Tray))
        .unwrap_or(false)
}

fn island_active(app: &tauri::AppHandle) -> bool {
    app.try_state::<RuntimeState>()
        .and_then(|rt| {
            rt.0.lock()
                .ok()
                .map(|g| g.island_active || g.surface == Surface::Island)
        })
        .unwrap_or(false)
}

fn schedule_repaint(app: &tauri::AppHandle, allow_nudge: bool) {
    let Some(win) = app.get_webview_window("main") else {
        return;
    };
    let captured = win.inner_size().ok().map(|sz| (sz.width, sz.height));
    let generation = {
        let Some(state) = app.try_state::<RepaintState>() else {
            return;
        };
        let Ok(mut guard) = state.0.lock() else {
            return;
        };
        guard.generation += 1;
        guard.generation
    };
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(140));
        let still_current = app
            .try_state::<RepaintState>()
            .and_then(|s| s.0.lock().ok().map(|g| g.generation == generation))
            .unwrap_or(false);
        if !still_current || surface_is_tray(&app) {
            return;
        }
        let Some(win) = app.get_webview_window("main") else {
            return;
        };
        if !win.is_visible().unwrap_or(false) || win.is_minimized().unwrap_or(false) {
            return;
        }
        native_repaint(&win);
        if !allow_nudge
            || win.is_maximized().unwrap_or(false)
            || win.is_fullscreen().unwrap_or(false)
        {
            return;
        }
        let Some((w, h)) = captured else { return };
        match win.inner_size() {
            Ok(sz) if sz.width == w && sz.height == h => {}
            _ => return,
        }
        if let Ok(Some(mon)) = win.current_monitor() {
            let ms = mon.size();
            if w * 100 >= ms.width * 95 && h * 100 >= ms.height * 95 {
                return;
            }
        }
        let _ = win.set_size(PhysicalSize::new(w, h + 1));
        std::thread::sleep(std::time::Duration::from_millis(70));
        if let Ok(sz) = win.inner_size() {
            if sz.width == w && sz.height == h + 1 {
                let _ = win.set_size(PhysicalSize::new(w, h));
            }
        }
        native_repaint(&win);
        std::thread::sleep(std::time::Duration::from_millis(380));
        let still_current = app
            .try_state::<RepaintState>()
            .and_then(|s| s.0.lock().ok().map(|g| g.generation == generation))
            .unwrap_or(false);
        if still_current && !surface_is_tray(&app) {
            if let Some(win) = app.get_webview_window("main") {
                if win.is_visible().unwrap_or(false) && !win.is_minimized().unwrap_or(false) {
                    native_repaint(&win);
                }
            }
        }
    });
}

fn shell_fullscreen_active(app: &tauri::AppHandle) -> bool {
    app.try_state::<FullscreenState>()
        .and_then(|s| s.0.lock().ok().map(|g| g.active))
        .unwrap_or(false)
}

fn notify_fullscreen(win: &tauri::WebviewWindow, active: bool) {
    let _ = win.eval(format!(
        "window.__dmSetFullscreen && window.__dmSetFullscreen({active})"
    ));
}

fn enter_shell_fullscreen(app: &tauri::AppHandle) -> bool {
    if island_active(app) || surface_is_tray(app) {
        return false;
    }
    let Some(win) = app.get_webview_window("main") else {
        return false;
    };
    if !win.is_visible().unwrap_or(false) || win.is_minimized().unwrap_or(false) {
        return false;
    }
    if shell_fullscreen_active(app) {
        return true;
    }
    if win.is_fullscreen().unwrap_or(false) {
        return false;
    }
    if let Some(state) = app.try_state::<FullscreenState>() {
        if let Ok(mut guard) = state.0.lock() {
            guard.saved_pos = win.outer_position().ok();
            if let Ok(sz) = win.inner_size() {
                let scale = win.scale_factor().unwrap_or(1.0);
                if scale > 0.0 {
                    guard.saved_width = sz.width as f64 / scale;
                    guard.saved_height = sz.height as f64 / scale;
                }
            }
            guard.was_maximized = win.is_maximized().unwrap_or(false);
            guard.active = true;
        }
    }
    let _ = win.set_fullscreen(true);
    notify_fullscreen(&win, true);
    schedule_repaint(app, true);
    true
}

fn exit_shell_fullscreen(app: &tauri::AppHandle) -> bool {
    let (saved_pos, saved_w, saved_h, was_maximized) = {
        let Some(state) = app.try_state::<FullscreenState>() else {
            return false;
        };
        let Ok(mut guard) = state.0.lock() else {
            return false;
        };
        if !guard.active {
            return false;
        }
        guard.active = false;
        (
            guard.saved_pos.take(),
            guard.saved_width,
            guard.saved_height,
            guard.was_maximized,
        )
    };
    let Some(win) = app.get_webview_window("main") else {
        return false;
    };
    let _ = win.set_fullscreen(false);
    notify_fullscreen(&win, false);
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(180));
        if shell_fullscreen_active(&app) || island_active(&app) || surface_is_tray(&app) {
            return;
        }
        if let Some(win) = app.get_webview_window("main") {
            if win.is_visible().unwrap_or(false) && !win.is_minimized().unwrap_or(false) {
                let maximized = win.is_maximized().unwrap_or(false);
                if was_maximized && !maximized {
                    let _ = win.maximize();
                } else if !was_maximized {
                    if maximized {
                        let _ = win.unmaximize();
                    }
                    let scale = win.scale_factor().unwrap_or(1.0);
                    let size_off = win
                        .inner_size()
                        .map(|sz| {
                            scale > 0.0
                                && (((sz.width as f64 / scale) - saved_w).abs() > 2.0
                                    || ((sz.height as f64 / scale) - saved_h).abs() > 2.0)
                        })
                        .unwrap_or(false);
                    if size_off && saved_w > 0.0 && saved_h > 0.0 {
                        let _ = win.set_size(LogicalSize::new(saved_w, saved_h));
                    }
                    if let Some(pos) = saved_pos {
                        let pos_off = win
                            .outer_position()
                            .map(|p| (p.x - pos.x).abs() > 2 || (p.y - pos.y).abs() > 2)
                            .unwrap_or(false);
                        if pos_off {
                            let _ = win.set_position(pos);
                        }
                    }
                }
            }
        }
        schedule_repaint(&app, true);
    });
    false
}

fn toggle_shell_fullscreen(app: &tauri::AppHandle) -> bool {
    if let Some(state) = app.try_state::<FullscreenState>() {
        if let Ok(mut guard) = state.0.lock() {
            let now = std::time::Instant::now();
            if let Some(last) = guard.last_toggle {
                if now.duration_since(last) < std::time::Duration::from_millis(300) {
                    return guard.active;
                }
            }
            guard.last_toggle = Some(now);
        }
    }
    if shell_fullscreen_active(app) {
        exit_shell_fullscreen(app)
    } else {
        enter_shell_fullscreen(app)
    }
}

#[tauri::command]
fn toggle_fullscreen(app: tauri::AppHandle) -> bool {
    toggle_shell_fullscreen(&app)
}

#[tauri::command]
fn exit_fullscreen(app: tauri::AppHandle) -> bool {
    exit_shell_fullscreen(&app)
}

#[tauri::command]
fn is_fullscreen(app: tauri::AppHandle) -> bool {
    shell_fullscreen_active(&app)
}

#[cfg(windows)]
fn register_fullscreen_keys(app: &tauri::AppHandle) {
    let Some(win) = app.get_webview_window("main") else {
        return;
    };
    let app = app.clone();
    let _ = win.with_webview(move |platform| unsafe {
        use webview2_com::Microsoft::Web::WebView2::Win32::*;
        extern "system" {
            fn GetAsyncKeyState(vk: i32) -> i16;
        }
        let handler = webview2_com::AcceleratorKeyPressedEventHandler::create(Box::new(
            move |_sender, args| {
                let Some(args) = args else {
                    return Ok(());
                };
                let mut kind = COREWEBVIEW2_KEY_EVENT_KIND::default();
                let mut vk: u32 = 0;
                let mut status = COREWEBVIEW2_PHYSICAL_KEY_STATUS::default();
                if args.KeyEventKind(&mut kind).is_err()
                    || args.VirtualKey(&mut vk).is_err()
                    || args.PhysicalKeyStatus(&mut status).is_err()
                {
                    return Ok(());
                }
                if kind != COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN || status.WasKeyDown.as_bool() {
                    return Ok(());
                }
                const VK_F11: u32 = 0x7A;
                const VK_ESCAPE: u32 = 0x1B;
                match vk {
                    VK_F11 => {
                        let ctrl = GetAsyncKeyState(0x11) as u16 & 0x8000 != 0;
                        let alt = GetAsyncKeyState(0x12) as u16 & 0x8000 != 0;
                        if ctrl || alt {
                            return Ok(());
                        }
                        let _ = args.SetHandled(true);
                        toggle_shell_fullscreen(&app);
                    }
                    VK_ESCAPE => {
                        if shell_fullscreen_active(&app) {
                            if let Some(win) = app.get_webview_window("main") {
                                let _ = win.eval(
                                    "if(!document.fullscreenElement){\
                                     window.__TAURI__.core.invoke('exit_fullscreen')\
                                     .catch(function(){})}",
                                );
                            }
                        }
                    }
                    _ => {}
                }
                Ok(())
            },
        ));
        let mut token: i64 = 0;
        let _ = platform
            .controller()
            .add_AcceleratorKeyPressed(&handler, &mut token);
    });
}

#[cfg(not(windows))]
fn register_fullscreen_keys(_app: &tauri::AppHandle) {}

#[tauri::command]
async fn set_island_mode(
    app: tauri::AppHandle,
    win: tauri::WebviewWindow,
    state: tauri::State<'_, IslandState>,
    active: bool,
    width: f64,
    height: f64,
    restore_width: Option<f64>,
    restore_height: Option<f64>,
) -> Result<(), String> {
    let width = if width.is_finite() { width.clamp(160.0, 2000.0) } else { 260.0 };
    let height = if height.is_finite() { height.clamp(28.0, 1200.0) } else { 38.0 };
    let restore_width = restore_width.filter(|v| v.is_finite()).map(|v| v.clamp(520.0, 4000.0));
    let restore_height = restore_height.filter(|v| v.is_finite()).map(|v| v.clamp(420.0, 3000.0));
    let mut guard = state.0.lock().map_err(|e| e.to_string())?;
    if active {
        guard.pos = win.outer_position().ok();
        if let Ok(sz) = win.inner_size() {
            let scale = win
                .current_monitor()
                .ok()
                .flatten()
                .map(|m| m.scale_factor())
                .unwrap_or(1.0);
            let w = sz.width as f64 / scale;
            let h = sz.height as f64 / scale;
            if w > 400.0 && h > 400.0 {
                guard.width = w;
                guard.height = h;
            }
        }
        let _ = win.set_min_size(Some(LogicalSize::new(160.0, 28.0)));
        let _ = win.set_always_on_top(true);
        center_top_on_monitor(&win, width, 8.0);
        let _ = win.set_size(LogicalSize::new(width, height));
        center_top_on_monitor(&win, width, 8.0);
        let _ = win.show();
        let _ = win.set_focus();
    } else {
        let target_w = restore_width.unwrap_or(guard.width).max(760.0);
        let target_h = restore_height.unwrap_or(guard.height).max(560.0);
        let _ = win.set_min_size(Some(LogicalSize::new(520.0, 420.0)));
        let _ = win.set_always_on_top(false);
        let _ = win.set_size(LogicalSize::new(target_w, target_h));
        if let Some(pos) = guard.pos.take() {
            let _ = win.set_position(pos);
        } else {
            let _ = win.center();
        }
    }
    drop(guard);
    apply_runtime(
        &app,
        Some(if active { Surface::Island } else { Surface::Visible }),
        None,
        None,
        Some(active),
    );
    schedule_repaint(&app, true);
    Ok(())
}

#[tauri::command]
fn resize_island(win: tauri::WebviewWindow, width: f64, height: f64) -> Result<(), String> {
    let width = if width.is_finite() { width.clamp(160.0, 2000.0) } else { 260.0 };
    let height = if height.is_finite() { height.clamp(28.0, 1200.0) } else { 38.0 };
    let scale = win
        .current_monitor()
        .ok()
        .flatten()
        .map(|m| m.scale_factor())
        .unwrap_or(1.0);
    let anchor = match (win.outer_position(), win.outer_size()) {
        (Ok(pos), Ok(sz)) => Some((pos.x + sz.width as i32 / 2, pos.y)),
        _ => None,
    };
    let _ = win.set_min_size(Some(LogicalSize::new(160.0, 28.0)));
    let _ = win.set_size(LogicalSize::new(width, height));
    if let Some((center_x, top_y)) = anchor {
        let phys_w = (width * scale).round() as i32;
        let _ = win.set_position(PhysicalPosition::new(center_x - phys_w / 2, top_y));
    }
    Ok(())
}

#[tauri::command]
fn quit_app(app: tauri::AppHandle) {
    if let Some(bg) = app.try_state::<BgState>() {
        if let Ok(mut guard) = bg.0.lock() {
            guard.keep_awake = false;
            apply_system_awake(&mut guard, false);
        }
    }
    app.exit(0);
}

#[tauri::command]
fn reopen_app(app: tauri::AppHandle) {
    #[cfg(target_os = "macos")]
    {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(bundle) = exe.ancestors().nth(3) {
                let _ = std::process::Command::new("open")
                    .args(["-n"])
                    .arg(bundle)
                    .spawn();
            }
        }
    }
    #[cfg(not(target_os = "macos"))]
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::process::Command::new(exe).spawn();
    }
    app.exit(0);
}

#[tauri::command]
fn get_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

fn parse_semver(v: &str) -> (u64, u64, u64) {
    let clean = v.trim().trim_start_matches('v');
    let mut parts = clean.split('.').map(|p| {
        p.chars()
            .take_while(|c| c.is_ascii_digit())
            .collect::<String>()
            .parse::<u64>()
            .unwrap_or(0)
    });
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}


#[tauri::command]
async fn check_update_available() -> Result<String, String> {
    let current = env!("CARGO_PKG_VERSION").to_string();
    tauri::async_runtime::spawn_blocking(move || -> Result<String, String> {
        let api = "https://api.github.com/repos/Kutuyyy/D-Music/releases/latest";
        let mut resp = ureq::get(api)
            .header("User-Agent", "D-Music-Updater")
            .header("Accept", "application/vnd.github+json")
            .call()
            .map_err(|e| e.to_string())?;
        let body: serde_json::Value = resp.body_mut().read_json().map_err(|e| e.to_string())?;
        let tag = body["tag_name"].as_str().unwrap_or("").to_string();
        if parse_semver(&tag) > parse_semver(&current) {
            Ok(tag.trim_start_matches('v').to_string())
        } else {
            Ok(String::new())
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn check_update(app: tauri::AppHandle) -> Result<String, String> {
    let current = env!("CARGO_PKG_VERSION").to_string();
    let result = tauri::async_runtime::spawn_blocking(move || -> Result<Option<String>, String> {
        let api = "https://api.github.com/repos/Kutuyyy/D-Music/releases/latest";
        let mut resp = ureq::get(api)
            .header("User-Agent", "YouTube-Ringan-Updater")
            .header("Accept", "application/vnd.github+json")
            .call()
            .map_err(|e| e.to_string())?;
        let body: serde_json::Value = resp.body_mut().read_json().map_err(|e| e.to_string())?;
        let tag = body["tag_name"].as_str().unwrap_or("").to_string();
        if parse_semver(&tag) <= parse_semver(&current) {
            return Ok(None);
        }
        let assets = body["assets"].as_array().cloned().unwrap_or_default();
        let version = tag.trim_start_matches('v');
        #[cfg(target_os = "macos")]
        let wanted = format!("D-Music_{version}_universal.dmg");
        #[cfg(target_os = "linux")]
        let wanted = format!("D-Music_{version}_amd64.AppImage");
        #[cfg(not(any(target_os = "macos", target_os = "linux")))]
        let wanted = format!("D-Music_{version}_x64-setup.exe");
        let asset = assets
            .iter()
            .find(|a| a["name"].as_str() == Some(wanted.as_str()))
            .ok_or_else(|| format!("asset {wanted} tidak ditemukan di rilis terbaru"))?;
        let url = asset["browser_download_url"]
            .as_str()
            .ok_or_else(|| "URL installer kosong".to_string())?;
        if !url.starts_with("https://github.com/Kutuyyy/D-Music/releases/download/") {
            return Err("URL installer di luar repo resmi".to_string());
        }
        let digest = asset["digest"]
            .as_str()
            .and_then(|d| d.strip_prefix("sha256:"))
            .ok_or_else(|| "digest installer tidak tersedia, update dibatalkan".to_string())?
            .to_lowercase();
        let mut dl = ureq::get(url)
            .header("User-Agent", "YouTube-Ringan-Updater")
            .call()
            .map_err(|e| e.to_string())?;
        let bytes = dl
            .body_mut()
            .with_config()
            .limit(200 * 1024 * 1024)
            .read_to_vec()
            .map_err(|e| e.to_string())?;
        {
            use sha2::{Digest, Sha256};
            let actual = format!("{:x}", Sha256::digest(&bytes));
            if actual != digest {
                return Err("digest installer tidak cocok, update dibatalkan".to_string());
            }
        }
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let update_dir = std::env::temp_dir().join(format!(
            "d-music-update-{}-{nonce}",
            std::process::id()
        ));
        std::fs::create_dir_all(&update_dir).map_err(|e| e.to_string())?;
        #[cfg(target_os = "macos")]
        {
            let path = update_dir.join("D-Music.dmg");
            std::fs::write(&path, &bytes).map_err(|e| e.to_string())?;
            std::process::Command::new("open")
                .arg(&path)
                .spawn()
                .map_err(|e| e.to_string())?;
        }
        #[cfg(target_os = "linux")]
        {
            use std::os::unix::fs::PermissionsExt;
            let path = update_dir.join(format!("D-Music_{version}_amd64.AppImage"));
            std::fs::write(&path, &bytes).map_err(|e| e.to_string())?;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))
                .map_err(|e| e.to_string())?;
            std::process::Command::new(&path)
                .spawn()
                .map_err(|e| e.to_string())?;
        }
        #[cfg(not(any(target_os = "macos", target_os = "linux")))]
        {
            let path = update_dir.join("D-Music-Setup.exe");
            std::fs::write(&path, &bytes).map_err(|e| e.to_string())?;
            std::process::Command::new(&path)
                .spawn()
                .map_err(|e| e.to_string())?;
        }
        Ok(Some(tag))
    })
    .await
    .map_err(|e| e.to_string())??;
    match result {
        Some(tag) => {
            app.exit(0);
            Ok(format!("Installer versi {} dibuka, ikuti langkahnya…", tag.trim_start_matches('v')))
        }
        None => Ok("Sudah versi terbaru".to_string()),
    }
}

#[tauri::command]
fn set_background_prefs(
    app: tauri::AppHandle,
    state: tauri::State<'_, BgState>,
    keep_in_background: bool,
    keep_awake: bool,
    allow_on_battery: bool,
) -> Result<(), String> {
    let mut guard = state.0.lock().map_err(|e| e.to_string())?;
    guard.keep_in_background = keep_in_background;
    guard.keep_awake = keep_awake;
    guard.allow_on_battery = allow_on_battery;
    let playing = current_playing(&app);
    apply_system_awake(&mut guard, playing);
    Ok(())
}

const BRIDGE_JS: &str = r#"
window.ytApp = {
  toggleMaximize: function () {
    var win = window.__TAURI__.window.getCurrentWindow();
    win.isMaximized().then(function (m) { if (m) win.unmaximize(); else win.maximize(); });
  },
  minimize: function () {
    window.__TAURI__.window.getCurrentWindow().minimize();
  },
  close: function () {
    window.__TAURI__.window.getCurrentWindow().close();
  },
  setAlwaysOnTop: function (value) {
    window.__TAURI__.window.getCurrentWindow().setAlwaysOnTop(!!value);
  },
  setSize: function (width, height) {
    var win = window.__TAURI__.window.getCurrentWindow();
    win.setSize(new window.__TAURI__.window.LogicalSize(width, height));
  },
  setIslandMode: function (active, width, height, restoreWidth, restoreHeight) {
    return window.__TAURI__.core.invoke('set_island_mode', {
      active: !!active,
      width: Number(width) || 260,
      height: Number(height) || 38,
      restoreWidth: restoreWidth || null,
      restoreHeight: restoreHeight || null
    });
  },
  resizeIsland: function (width, height) {
    return window.__TAURI__.core.invoke('resize_island', {
      width: Number(width) || 260,
      height: Number(height) || 38
    });
  },
  getVersion: function () {
    return window.__TAURI__.core.invoke('get_version');
  },
  checkUpdateAvailable: function () {
    return window.__TAURI__.core.invoke('check_update_available');
  },
  checkUpdate: function () {
    return window.__TAURI__.core.invoke('check_update');
  },
  quitApp: function () {
    return window.__TAURI__.core.invoke('quit_app');
  },
  reopenApp: function () {
    return window.__TAURI__.core.invoke('reopen_app');
  },
  dlEnqueue: function (items) {
    return window.__TAURI__.core.invoke('dl_enqueue', { items: items });
  },
  dlCancel: function (id) {
    return window.__TAURI__.core.invoke('dl_cancel', { id: id });
  },
  dlDefaultFolder: function () {
    return window.__TAURI__.core.invoke('dl_default_folder');
  },
  dlPickFolder: function () {
    return window.__TAURI__.core.invoke('dl_pick_folder');
  },
  dlOpenFolder: function (path) {
    return window.__TAURI__.core.invoke('dl_open_folder', { path: path });
  },
  dlToolsReady: function () {
    return window.__TAURI__.core.invoke('dl_tools_ready');
  },
  ytSearch: function (query, continuation) {
    return window.__TAURI__.core.invoke('yt_search', { query: query, continuation: arguments[1] || null });
  },
  openUrl: function (url) {
    return window.__TAURI__.core.invoke('open_url', { url: url });
  },
  setRuntimeState: function (surface, playing, perfMode) {
    return window.__TAURI__.core.invoke('set_runtime_state', {
      surface: surface,
      playing: !!playing,
      perfMode: perfMode
    });
  },
  setPerfMode: function (mode) {
    return window.__TAURI__.core.invoke('set_perf_mode', { mode: mode });
  },
  getSystemMemoryGb: function () {
    return window.__TAURI__.core.invoke('get_system_memory_gb');
  },
  registerLocalMedia: function (videoId, path, folder) {
    return window.__TAURI__.core.invoke('register_local_media', {
      videoId: videoId,
      path: path,
      folder: folder
    });
  },
  localMediaUrl: function (videoId) {
    return window.__TAURI__.core.invoke('local_media_url', { videoId: videoId });
  },
  findLocalMedia: function (videoId, folder, kind) {
    return window.__TAURI__.core.invoke('find_local_media', {
      videoId: videoId,
      folder: folder,
      kind: kind || null
    });
  },
  setBackgroundPrefs: function (keepInBackground, keepAwake, allowOnBattery) {
    return window.__TAURI__.core.invoke('set_background_prefs', {
      keepInBackground: !!keepInBackground,
      keepAwake: !!keepAwake,
      allowOnBattery: !!allowOnBattery
    });
  },
  toggleFullscreen: function () {
    return window.__TAURI__.core.invoke('toggle_fullscreen');
  },
  exitFullscreen: function () {
    return window.__TAURI__.core.invoke('exit_fullscreen');
  },
  isFullscreen: function () {
    return window.__TAURI__.core.invoke('is_fullscreen');
  }
};
(function () {
  try {
    if (window.top !== window) return;
    var h = location.hostname;
    if (h !== 'music.dimzhub.my.id' && h !== 'd-music.cv' && h !== 'www.d-music.cv') return;
    if (window.__dmFsKeys) return;
    window.__dmFsKeys = true;
    window.addEventListener('keydown', function (e) {
      if (e.repeat || e.ctrlKey || e.metaKey || e.altKey) return;
      if (document.fullscreenElement) return;
      if (e.key === 'F11') {
        e.preventDefault();
        window.__TAURI__.core.invoke('toggle_fullscreen').catch(function () {});
      } else if (e.key === 'Escape') {
        window.__TAURI__.core.invoke('exit_fullscreen').catch(function () {});
      }
    }, true);
  } catch (err) {}
})();
"#;



fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(v) = u8::from_str_radix(hex, 16) {
                    out.push(v);
                    i += 3;
                    continue;
                }
            }
        }
        out.push(if bytes[i] == b'+' { b' ' } else { bytes[i] });
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn percent_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn valid_playlist_code(code: &str) -> bool {
    !code.is_empty()
        && code.len() <= 20_000
        && code
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '+' | '/' | '='))
}

fn parse_playlist_code(raw: &str) -> Option<String> {
    let raw = raw.trim();
    let lower = raw.to_lowercase();
    if let Some(qpos) = raw.find('?') {
        for pair in raw[qpos + 1..].split('&') {
            if let Some(v) = pair.strip_prefix("playlist=") {
                let code = percent_decode(v);
                if valid_playlist_code(&code) {
                    return Some(code);
                }
            }
        }
    }
    if let Some(rest) = lower.strip_prefix("d-music://") {
        let rest = &raw[raw.len() - rest.len()..];
        let path = rest.split(['?', '#']).next().unwrap_or("");
        let mut parts = path.split('/').filter(|s| !s.is_empty());
        match (parts.next(), parts.next()) {
            (Some("playlist"), Some(code)) => {
                let code = percent_decode(code);
                if valid_playlist_code(&code) {
                    return Some(code);
                }
            }
            (Some("open"), Some(code)) => {
                let code = percent_decode(code);
                if valid_playlist_code(&code) {
                    return Some(code);
                }
            }
            _ => {}
        }
        return None;
    }
    for prefix in ["https://d-music.cv/p/", "https://music.dimzhub.my.id/p/"] {
        if lower.starts_with(prefix) {
            let code = raw[prefix.len()..]
            .split(['?', '#', '/'])
            .next()
            .unwrap_or("");
            let code = percent_decode(code);
            if valid_playlist_code(&code) {
                return Some(code);
            }
        }
    }
    None
}

fn deep_link_from_args(args: &[String]) -> Option<String> {
    args.iter().find_map(|a| parse_playlist_code(a))
}

fn deliver_playlist_code(app: &tauri::AppHandle, code: String) {
    show_main_window(app);
    let app = app.clone();
    std::thread::spawn(move || {
        for delay_ms in [0u64, 800, 2000, 4000, 7000] {
            if delay_ms > 0 {
                std::thread::sleep(std::time::Duration::from_millis(delay_ms));
            }
            let Some(win) = app.get_webview_window("main") else {
                return;
            };
            let code_json = serde_json::to_string(&code).unwrap_or_else(|_| "\"\"".into());
            let url_json = serde_json::to_string(&format!("d-music://playlist/{code}"))
                .unwrap_or_else(|_| "\"\"".into());
            let js = format!(
                "(function(){{var c={code_json};\
                 if(window.__dmDeepLinkHandledCode===c)return;\
                 try{{var q=new URLSearchParams(location.search).get('playlist');\
                 if(q===c&&location.pathname.indexOf('/app')===0){{window.__dmDeepLinkHandledCode=c;return;}}}}catch(e){{}}\
                 if(typeof window.__dmDeepLink==='function'){{\
                   try{{var r=window.__dmDeepLink({{type:'playlist',code:c,url:{url_json}}});\
                   if(r!==false){{window.__dmDeepLinkHandledCode=c;return;}}}}catch(e){{}}\
                 }}\
                 if(typeof window.__dmOpenPlaylist==='function'){{\
                   try{{var r2=window.__dmOpenPlaylist(c);\
                   if(r2!==false){{window.__dmDeepLinkHandledCode=c;return;}}}}catch(e){{}}\
                 }}\
                 if(document.readyState==='complete'){{\
                   window.__dmDeepLinkHandledCode=c;\
                   location.href='https://music.dimzhub.my.id/app?playlist='+encodeURIComponent(c);\
                 }}}})()"
            );
            let _ = win.eval(&js);
        }
    });
}

fn handle_deep_link_url(app: &tauri::AppHandle, raw: &str) {
    if let Some(code) = parse_playlist_code(raw) {
        deliver_playlist_code(app, code);
    }
}

fn show_main_window(app: &tauri::AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
        let _ = win.eval("window.__ytExitIsland && window.__ytExitIsland()");
    }
    apply_runtime(app, Some(Surface::Visible), None, None, Some(false));
}

fn main() {
    let startup_code = deep_link_from_args(&std::env::args().collect::<Vec<_>>());
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            match deep_link_from_args(&args) {
                Some(code) => deliver_playlist_code(app, code),
                None => show_main_window(app),
            }
        }))
        .plugin(tauri_plugin_deep_link::init())
        .manage(IslandState(Mutex::new(SavedBounds {
            pos: None,
            width: 1000.0,
            height: 760.0,
        })))
        .manage(FullscreenState(Mutex::new(FullscreenInner {
            active: false,
            saved_pos: None,
            saved_width: 1000.0,
            saved_height: 800.0,
            was_maximized: false,
            last_toggle: None,
        })))
        .manage(RepaintState(Mutex::new(RepaintInner {
            generation: 0,
            last_size: None,
        })))
        .manage(BgState(Mutex::new(BgPrefs {
            keep_in_background: true,
            keep_awake: false,
            allow_on_battery: false,
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            caffeinate_child: None,
        })))
        .manage(RuntimeState(Mutex::new(RuntimeInner {
            surface: Surface::Visible,
            playing: false,
            perf_mode: read_perf_mode(None),
            island_active: false,
            suspended: false,
            generation: 0,
        })))
        .manage(LocalMediaState(Mutex::new(std::collections::HashMap::new())))
        .manage(Arc::new(DlState {
            queue: Mutex::new(VecDeque::new()),
            running: AtomicBool::new(false),
            current_id: Mutex::new(None),
            current_pid: Mutex::new(None),
            cancelled: Mutex::new(std::collections::HashSet::new()),
        }))
        .invoke_handler(tauri::generate_handler![
            set_island_mode,
            resize_island,
            toggle_fullscreen,
            exit_fullscreen,
            is_fullscreen,
            set_background_prefs,
            get_version,
            check_update,
            check_update_available,
            quit_app,
            reopen_app,
            dl_enqueue,
            dl_cancel,
            dl_default_folder,
            dl_pick_folder,
            dl_open_folder,
            dl_tools_ready,
            yt_search,
            open_url,
            set_runtime_state,
            set_perf_mode,
            get_system_memory_gb,
            register_local_media,
            local_media_url,
            find_local_media
        ])
        .setup(move |app| {
            let perf_mode = read_perf_mode(Some(app.handle()));
            if let Some(rt) = app.try_state::<RuntimeState>() {
                if let Ok(mut guard) = rt.0.lock() {
                    guard.perf_mode = perf_mode.clone();
                }
            }
            {
                use tauri_plugin_deep_link::DeepLinkExt;
                let handle = app.handle().clone();
                app.deep_link().on_open_url(move |event| {
                    for url in event.urls() {
                        handle_deep_link_url(&handle, url.as_str());
                    }
                });
                if let Ok(Some(urls)) = app.deep_link().get_current() {
                    for url in urls {
                        handle_deep_link_url(app.handle(), url.as_str());
                    }
                }
                #[cfg(any(target_os = "windows", target_os = "linux"))]
                {
                    let _ = app.deep_link().register_all();
                }
            }
            let initial_url = match &startup_code {
                Some(code) => format!("{APP_URL}?playlist={}", percent_encode(code)),
                None => APP_URL.to_string(),
            };
            let url: tauri::Url = initial_url.parse().expect("APP_URL tidak valid");
            let mut builder = WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url))
                .title("D-Music")
                .inner_size(1000.0, 800.0)
                .min_inner_size(520.0, 420.0)
                .decorations(false)
                .transparent(true)
                .always_on_top(false)
                .resizable(true)
                .shadow(false)
                // wry forwards this handler to every frame, not only the
                // top level: on WKWebView (macOS) it also cancelled the
                // YouTube embed iframe navigation, which broke Mac
                // playback since v1.4.4. Allow about:blank and the embed
                // hosts; the app window itself still cannot leave the
                // D-Music origins.
                .on_navigation(|url| {
                    (url.scheme() == "about" && url.path() == "blank")
                        || (url.scheme() == "https"
                            && matches!(
                                url.host_str(),
                                Some(
                                    "music.dimzhub.my.id"
                                        | "d-music.cv"
                                        | "www.d-music.cv"
                                        | "www.youtube-nocookie.com"
                                        | "www.youtube.com"
                                )
                            ))
                })
                .initialization_script(BRIDGE_JS);
            #[cfg(target_os = "windows")]
            {
                let mut args = String::from(
                    "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection \
                     --autoplay-policy=no-user-gesture-required",
                );
                if perf_mode == "light" {
                    args.push_str(" --in-process-gpu --disable-gpu-compositing");
                }
                builder = builder.additional_browser_args(&args);
            }
            #[cfg(not(target_os = "windows"))]
            {
                let _ = &perf_mode;
            }
            builder.build()?;

            register_nc_suppression(app.handle());

            register_fullscreen_keys(app.handle());

            let open_item = MenuItem::with_id(app, "open", "Open D-Music", true, None::<&str>)?;
            let island_item = MenuItem::with_id(app, "island", "Dynamic Island", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let tray_menu = Menu::with_items(app, &[&open_item, &island_item, &quit_item])?;

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&tray_menu)
                .show_menu_on_left_click(cfg!(any(target_os = "macos", target_os = "linux")))
                .tooltip("D-Music")
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => show_main_window(app),
                    "island" => {
                        if let Some(win) = app.get_webview_window("main") {
                            let _ = win.show();
                            let _ = win.unminimize();
                            let _ = win.eval("window.__ytEnterIsland && window.__ytEnterIsland()");
                        }
                        apply_runtime(app, Some(Surface::Island), None, None, Some(true));
                    }
                    "quit" => {
                        if let Some(bg) = app.try_state::<BgState>() {
                            if let Ok(mut guard) = bg.0.lock() {
                                guard.keep_awake = false;
                                apply_system_awake(&mut guard, false);
                            }
                        }
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        show_main_window(tray.app_handle());
                    }
                });

            if let Some(icon) = app.default_window_icon().cloned() {
                tray_builder = tray_builder.icon(icon);
            }
            let _ = tray_builder.build(app)?;

            Ok(())
        })
        .on_window_event(|win, event| {
            if let WindowEvent::Resized(size) = event {
                let app = win.app_handle();
                let prev = app.try_state::<RepaintState>().and_then(|s| {
                    s.0.lock().ok().map(|mut g| {
                        let prev = g.last_size;
                        g.last_size = Some((size.width, size.height));
                        prev
                    })
                });
                if let Some(Some((pw, ph))) = prev {
                    if let Ok(Some(mon)) = win.current_monitor() {
                        let ms = mon.size();
                        let full = |w: u32, h: u32| {
                            w * 100 >= ms.width * 95 && h * 100 >= ms.height * 95
                        };
                        let prev_area = pw as u64 * ph as u64;
                        let area = size.width as u64 * size.height as u64;
                        let drastic = prev_area > 0
                            && (area * 100 < prev_area * 60 || area * 100 > prev_area * 165);
                        if full(pw, ph) != full(size.width, size.height) || drastic {
                            schedule_repaint(app, true);
                        }
                    }
                }
            }
            if let WindowEvent::Resized(_) | WindowEvent::Focused(true) = event {
                let app = win.app_handle();
                let minimized = win.is_minimized().unwrap_or(false);
                let current = app
                    .try_state::<RuntimeState>()
                    .and_then(|rt| rt.0.lock().ok().map(|g| (g.surface, g.island_active)));
                if let Some((surface, island_active)) = current {
                    if minimized && surface != Surface::Tray {
                        apply_runtime(app, Some(Surface::Tray), None, None, None);
                    } else if !minimized
                        && surface == Surface::Tray
                        && win.is_visible().unwrap_or(false)
                    {
                        let restore = if island_active {
                            Surface::Island
                        } else {
                            Surface::Visible
                        };
                        apply_runtime(app, Some(restore), None, None, None);
                    }
                }
            }
            if let WindowEvent::CloseRequested { api, .. } = event {
                let keep_bg = win
                    .app_handle()
                    .try_state::<BgState>()
                    .and_then(|s| s.0.lock().ok().map(|g| g.keep_in_background))
                    .unwrap_or(false);
                if keep_bg {
                    api.prevent_close();
                    let _ = win.hide();
                    apply_runtime(
                        win.app_handle(),
                        Some(Surface::Tray),
                        None,
                        None,
                        None,
                    );
                } else if let Some(bg) = win.app_handle().try_state::<BgState>() {
                    if let Ok(mut guard) = bg.0.lock() {
                        guard.keep_awake = false;
                        apply_system_awake(&mut guard, false);
                    }
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("gagal menjalankan D-Music")
        .run(|app, event| {
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen { .. } = event {
                show_main_window(app);
            }
            #[cfg(not(target_os = "macos"))]
            let _ = (app, event);
        });
}

use std::collections::VecDeque;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

fn default_dl_preset() -> String {
    "medium".to_string()
}

#[derive(serde::Deserialize, Clone)]
struct DlItem {
    id: String,
    video_id: String,
    title: String,
    kind: String,   // "audio" | "video"
    format: String, // mp3|m4a|opus|1080|720|480
    folder: String,
    subfolder: Option<String>,
    #[serde(default = "default_dl_preset")]
    preset: String,
}

fn dl_preset(item: &DlItem) -> &'static str {
    match item.preset.trim().to_lowercase().as_str() {
        "low" => "low",
        "high" => "high",
        _ => "medium",
    }
}

struct DlState {
    queue: Mutex<VecDeque<DlItem>>,
    running: AtomicBool,
    current_id: Mutex<Option<String>>,
    current_pid: Mutex<Option<u32>>,
    cancelled: Mutex<std::collections::HashSet<String>>,
}

fn dl_emit(app: &tauri::AppHandle, payload: serde_json::Value) {
    if let Some(win) = app.get_webview_window("main") {
        let js = format!(
            "window.__dlEvent && window.__dlEvent({})",
            payload.to_string()
        );
        let _ = win.eval(&js);
    }
}

#[cfg(target_os = "windows")]
const YT_DLP_NAME: &str = "yt-dlp.exe";
#[cfg(not(target_os = "windows"))]
const YT_DLP_NAME: &str = "yt-dlp";

fn tools_dir(app: &tauri::AppHandle) -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("tools"));
            candidates.push(dir.to_path_buf());
            candidates.push(dir.join("../Resources/tools"));
            candidates.push(dir.join("../Resources"));
            candidates.push(dir.join("../lib/D-Music/tools"));
            candidates.push(dir.join("../lib/D-Music"));
        }
    }
    if let Ok(res) = app.path().resource_dir() {
        candidates.push(res.join("tools"));
        candidates.push(res);
    }
    candidates
        .into_iter()
        .find(|p| p.join(YT_DLP_NAME).exists())
}

fn sanitize_folder(name: &str) -> String {
    let mut clean: String = name
        .chars()
        .map(|c| {
            if c.is_control() || "<>:\"/\\|?*".contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    clean = clean.trim().trim_end_matches(['.', ' ']).to_string();
    if clean.chars().count() > 80 {
        clean = clean.chars().take(80).collect();
        clean = clean.trim_end_matches(['.', ' ']).to_string();
    }
    let upper = clean.to_uppercase();
    if matches!(
        upper.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "COM1" | "COM2" | "COM3" | "COM4" | "COM5"
            | "COM6" | "COM7" | "COM8" | "COM9" | "LPT1" | "LPT2" | "LPT3" | "LPT4"
            | "LPT5" | "LPT6" | "LPT7" | "LPT8" | "LPT9"
    ) {
        clean.push('_');
    }
    if clean.is_empty() || clean == "." || clean == ".." {
        "Lagu".to_string()
    } else {
        clean
    }
}

fn run_download(
    app: &tauri::AppHandle,
    item: &DlItem,
) -> Result<(String, Option<String>), String> {
    let tools = tools_dir(app).ok_or_else(|| {
        "yt-dlp tidak ditemukan. Pasang ulang aplikasi versi terbaru.".to_string()
    })?;
    if !valid_video_id(&item.video_id) {
        return Err("videoId tidak valid".to_string());
    }
    let sub = item.subfolder.as_deref().unwrap_or("Lagu");
    let out_dir = PathBuf::from(&item.folder).join(sanitize_folder(sub));
    std::fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;
    let url = format!("https://www.youtube.com/watch?v={}", item.video_id);
    let mut cmd = Command::new(tools.join(YT_DLP_NAME));
    cmd.arg("--ignore-config")
        .arg("--no-overwrites")
        .arg("--no-playlist")
        .arg("--windows-filenames")
        .arg("--newline")
        .arg("--progress")
        .arg("--no-simulate")
        .arg("--no-quiet")
        .arg("--print")
        .arg("after_move:@@DMFILE@@%(filepath)s")
        .arg("--ffmpeg-location")
        .arg(&tools)
        .arg("-o")
        .arg(out_dir.join("%(title)s [%(id)s].%(ext)s"));
    let preset = dl_preset(item);
    if item.kind == "audio" {
        let (selector, mp3_quality): (&str, Option<&str>) = match (item.format.as_str(), preset) {
            ("m4a", "low") => (
                "ba[ext=m4a][abr<=70]/ba[ext=m4a][abr<=96]/ba[abr<=70]/ba[abr<=96]",
                None,
            ),
            ("m4a", "high") => ("ba[ext=m4a]/ba", None),
            ("m4a", _) => ("ba[ext=m4a][abr<=130]/ba[abr<=130]", None),
            ("opus", "low") => (
                "ba[ext=webm][abr<=70]/ba[ext=webm][abr<=96]/ba[abr<=70]/ba[abr<=96]",
                None,
            ),
            ("opus", "high") => ("ba[ext=webm]/ba", None),
            ("opus", _) => ("ba[ext=webm][abr<=130]/ba[abr<=130]", None),
            (_, "low") => ("ba[abr<=70]/ba[abr<=96]/ba", Some("80K")),
            (_, "high") => ("ba", Some("2")),
            _ => ("ba[abr<=130]/ba", Some("5")),
        };
        let audio_format = match item.format.as_str() {
            "m4a" => "m4a",
            "opus" => "opus",
            _ => "mp3",
        };
        cmd.arg("-f").arg(selector).arg("-x").arg("--audio-format").arg(audio_format);
        if let Some(quality) = mp3_quality {
            cmd.arg("--audio-quality").arg(quality);
        }
        cmd.arg("--embed-metadata").arg("--embed-thumbnail");
    } else {
        let preset_h: u32 = match preset {
            "low" => 480,
            "high" => 1080,
            _ => 720,
        };
        let sheet_h: u32 = item.format.parse().unwrap_or(preset_h);
        let h = sheet_h.min(preset_h);
        let selector = if preset == "high" {
            format!(
                "bv*[height<={h}][ext=mp4][vcodec^=avc1]+ba[ext=m4a]/\
                 bv*[height<={h}][ext=mp4]+ba[ext=m4a]/\
                 bv*[height<={h}]+ba/b[height<={h}]"
            )
        } else {
            format!(
                "bv*[height<={h}][fps<=30][ext=mp4][vcodec^=avc1]+ba[ext=m4a][abr<=128]/\
                 bv*[height<={h}][fps<=30][ext=mp4]+ba[ext=m4a][abr<=128]/\
                 bv*[height<={h}][fps<=30]+ba[abr<=128]/b[height<={h}][fps<=30]"
            )
        };
        cmd.arg("-f")
            .arg(selector)
            .arg("--merge-output-format")
            .arg("mp4")
            .arg("--embed-metadata");
    }
    cmd.arg(&url)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let mut child = cmd.spawn().map_err(|e| e.to_string())?;
    let stdout = child.stdout.take();
    if let Some(stderr) = child.stderr.take() {
        std::thread::spawn(move || {
            for _ in BufReader::new(stderr).lines() {}
        });
    }
    {
        let state = app.state::<Arc<DlState>>();
        if let Ok(mut slot) = state.current_pid.lock() {
            *slot = Some(child.id());
        };
    }
    let mut last_pct = -1.0f64;
    let mut phase = "download";
    let mut final_filepath: Option<String> = None;
    if let Some(out) = stdout {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            if let Some(pos) = line.find("@@DMFILE@@") {
                let path = line[pos + "@@DMFILE@@".len()..].trim().to_string();
                if !path.is_empty() {
                    final_filepath = Some(path);
                }
                continue;
            }
            if line.contains("[ExtractAudio]") || line.contains("[Merger]") {
                phase = "convert";
                dl_emit(
                    app,
                    serde_json::json!({"id": item.id, "status": "converting", "pct": 100}),
                );
            }
            if let Some(pos) = line.find('%') {
                let start = line[..pos]
                    .char_indices()
                    .rev()
                    .find(|(_, c)| !(c.is_ascii_digit() || *c == '.'))
                    .map(|(i, c)| i + c.len_utf8())
                    .unwrap_or(0);
                if let Ok(pct) = line[start..pos].trim().parse::<f64>() {
                    if (pct - last_pct).abs() >= 1.0 && phase == "download" {
                        last_pct = pct;
                        dl_emit(
                            app,
                            serde_json::json!({"id": item.id, "status": "downloading", "pct": pct}),
                        );
                    }
                }
            }
        }
    }
    let status = child.wait().map_err(|e| e.to_string())?;
    {
        let state = app.state::<Arc<DlState>>();
        if let Ok(mut slot) = state.current_pid.lock() {
            *slot = None;
        };
    }
    if status.success() {
        Ok((out_dir.to_string_lossy().to_string(), final_filepath))
    } else {
        Err(format!("yt-dlp berhenti dengan kode {:?}", status.code()))
    }
}

fn dl_worker(app: tauri::AppHandle) {
    let state = app.state::<Arc<DlState>>().inner().clone();
    loop {
        let item = {
            let mut q = match state.queue.lock() {
                Ok(q) => q,
                Err(poisoned) => poisoned.into_inner(),
            };
            q.pop_front()
        };
        let Some(item) = item else {
            state.running.store(false, Ordering::SeqCst);
            if !state
                .queue
                .lock()
                .map(|q| !q.is_empty())
                .unwrap_or(false)
                && state
                    .running
                    .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
                    .is_ok()
            {
                continue;
            }
            return;
        };
        if state
            .cancelled
            .lock()
            .map(|mut c| c.remove(&item.id))
            .unwrap_or(false)
        {
            dl_emit(
                &app,
                serde_json::json!({"id": item.id, "status": "cancelled", "pct": 0}),
            );
            continue;
        }
        dl_emit(
            &app,
            serde_json::json!({"id": item.id, "status": "downloading", "pct": 0}),
        );
        if let Ok(mut slot) = state.current_id.lock() {
            *slot = Some(item.id.clone());
        }
        let result = run_download(&app, &item);
        if let Ok(mut slot) = state.current_id.lock() {
            *slot = None;
        }
        match result {
            Ok((dir, filepath)) => {
                if let Some(path) = &filepath {
                    if let Ok(entry) = validate_local_media(&item.video_id, path, &dir) {
                        register_local_entry(&app, &item.video_id, entry);
                    }
                }
                dl_emit(
                    &app,
                    serde_json::json!({
                        "id": item.id,
                        "status": "done",
                        "pct": 100,
                        "folder": dir,
                        "filepath": filepath,
                        "videoId": item.video_id
                    }),
                );
            }
            Err(e) => {
                let cancelled = state
                    .cancelled
                    .lock()
                    .map(|mut c| c.remove(&item.id))
                    .unwrap_or(false);
                dl_emit(
                    &app,
                    serde_json::json!({
                        "id": item.id,
                        "status": if cancelled { "cancelled" } else { "failed" },
                        "pct": 0,
                        "error": e
                    }),
                );
            }
        }
    }
}

#[tauri::command]
fn dl_enqueue(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<DlState>>,
    items: Vec<DlItem>,
) -> Result<usize, String> {
    if items.len() > 100 {
        return Err("terlalu banyak item download sekaligus".to_string());
    }
    let mut clean_items: Vec<DlItem> = Vec::with_capacity(items.len());
    for mut it in items {
        if !valid_video_id(&it.video_id) {
            return Err("videoId tidak valid".to_string());
        }
        if it.id.is_empty() || it.id.len() > 64 || it.title.len() > 300 {
            return Err("item download tidak valid".to_string());
        }
        it.kind = it.kind.trim().to_lowercase();
        it.format = it.format.trim().to_lowercase();
        let format_ok = match it.kind.as_str() {
            "audio" => matches!(it.format.as_str(), "mp3" | "m4a" | "opus"),
            "video" => matches!(it.format.as_str(), "1080" | "720" | "480" | "360"),
            _ => false,
        };
        if !format_ok {
            return Err("format download tidak didukung".to_string());
        }
        if it.folder.trim().is_empty()
            || it.folder.len() > 1000
            || it.folder.chars().any(|c| c.is_control())
        {
            return Err("folder download tidak valid".to_string());
        }
        clean_items.push(it);
    }
    let n = clean_items.len();
    {
        let mut q = state.queue.lock().map_err(|e| e.to_string())?;
        if q.len() + n > 200 {
            return Err("antrean download penuh".to_string());
        }
        for it in clean_items {
            q.push_back(it);
        }
    }
    if state
        .running
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_ok()
    {
        let handle = app.clone();
        std::thread::spawn(move || dl_worker(handle));
    }
    Ok(n)
}

#[tauri::command]
fn dl_cancel(state: tauri::State<'_, Arc<DlState>>, id: String) -> Result<(), String> {
    {
        let mut cancelled = state.cancelled.lock().map_err(|e| e.to_string())?;
        if cancelled.len() > 1000 {
            cancelled.clear();
        }
        cancelled.insert(id.clone());
    }
    let is_current = state
        .current_id
        .lock()
        .map(|slot| slot.as_deref() == Some(id.as_str()))
        .unwrap_or(false);
    if is_current {
        let pid = state.current_pid.lock().ok().and_then(|slot| *slot);
        if let Some(pid) = pid {
            #[cfg(target_os = "windows")]
            {
                use std::os::windows::process::CommandExt;
                let _ = Command::new("taskkill")
                    .args(["/PID", &pid.to_string(), "/T", "/F"])
                    .creation_flags(0x0800_0000)
                    .output();
            }
            #[cfg(not(target_os = "windows"))]
            {
                let _ = Command::new("kill")
                    .args(["-TERM", &pid.to_string()])
                    .output();
            }
        }
    }
    Ok(())
}

#[tauri::command]
fn dl_default_folder() -> String {
    #[cfg(target_os = "linux")]
    {
        if let Ok(home) = std::env::var("HOME") {
            let cfg = PathBuf::from(&home).join(".config/user-dirs.dirs");
            if let Ok(text) = std::fs::read_to_string(&cfg) {
                for line in text.lines() {
                    if let Some(rest) = line.trim().strip_prefix("XDG_DOWNLOAD_DIR=") {
                        let raw = rest.trim().trim_matches('"');
                        let expanded = raw.replace("$HOME", &home);
                        if expanded.starts_with('/') {
                            return PathBuf::from(expanded)
                                .join("D-Music")
                                .to_string_lossy()
                                .to_string();
                        }
                    }
                }
            }
        }
    }
    #[cfg(target_os = "windows")]
    if let Ok(profile) = std::env::var("USERPROFILE") {
        return PathBuf::from(profile)
            .join("Downloads")
            .join("D-Music")
            .to_string_lossy()
            .to_string();
    }
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home)
            .join("Downloads")
            .join("D-Music")
            .to_string_lossy()
            .to_string();
    }
    "Downloads/D-Music".to_string()
}

#[cfg(target_os = "windows")]
fn pick_folder_windows(owner: Option<usize>) -> Option<String> {
    use windows::core::w;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_INPROC_SERVER,
        COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE,
    };
    use windows::Win32::UI::Shell::{
        FileOpenDialog, IFileOpenDialog, FOS_FORCEFILESYSTEM, FOS_PATHMUSTEXIST, FOS_PICKFOLDERS,
        SIGDN_FILESYSPATH,
    };

    unsafe {
        let hr = CoInitializeEx(
            None,
            COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE,
        );
        if hr.is_err() {
            return None;
        }
        let result = (|| -> Option<String> {
            let dialog: IFileOpenDialog =
                CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
            let options = dialog.GetOptions().ok()?;
            dialog
                .SetOptions(options | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST)
                .ok()?;
            let _ = dialog.SetTitle(w!("Pilih folder download D-Music"));
            let owner = owner.map(|h| HWND(h as *mut std::ffi::c_void));
            dialog.Show(owner).ok()?;
            let item = dialog.GetResult().ok()?;
            let name = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
            let path = name.to_string().ok();
            CoTaskMemFree(Some(name.as_ptr() as *const std::ffi::c_void));
            path.filter(|p| !p.is_empty())
        })();
        CoUninitialize();
        result
    }
}

#[tauri::command]
async fn dl_pick_folder(window: tauri::WebviewWindow) -> Option<String> {
    #[cfg(target_os = "windows")]
    let owner = window.hwnd().ok().map(|h| h.0 as usize);
    #[cfg(not(target_os = "windows"))]
    let _ = &window;
    tauri::async_runtime::spawn_blocking(move || {
        #[cfg(target_os = "windows")]
        {
            std::thread::spawn(move || pick_folder_windows(owner))
                .join()
                .ok()
                .flatten()
        }
        #[cfg(target_os = "macos")]
        {
            let script = "POSIX path of (choose folder with prompt \"Pilih folder download D-Music\")";
            let out = Command::new("osascript")
                .args(["-e", script])
                .output()
                .ok()?;
            let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if path.is_empty() {
                None
            } else {
                Some(path.trim_end_matches('/').to_string())
            }
        }
        #[cfg(target_os = "linux")]
        {
            for (prog, args) in [
                ("zenity", vec!["--file-selection", "--directory", "--title=Pilih folder download D-Music"]),
                ("kdialog", vec!["--getexistingdirectory", ".", "--title", "Pilih folder download D-Music"]),
            ] {
                if let Ok(out) = Command::new(prog).args(&args).output() {
                    if out.status.success() {
                        let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
                        if !path.is_empty() {
                            return Some(path);
                        }
                        return None;
                    }
                }
            }
            None
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
        {
            None
        }
    })
    .await
    .ok()
    .flatten()
}

#[tauri::command]
fn dl_open_folder(path: String) -> Result<(), String> {
    if path.len() > 1000 || path.chars().any(|c| c.is_control()) {
        return Err("path tidak valid".to_string());
    }
    let _ = std::fs::create_dir_all(&path);
    let canon = std::fs::canonicalize(&path).map_err(|_| "folder tidak ditemukan".to_string())?;
    if !canon.is_dir() {
        return Err("path bukan folder".to_string());
    }
    let path = canon.to_string_lossy().to_string();
    #[cfg(target_os = "windows")]
    {
        Command::new("explorer")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn dl_tools_ready(app: tauri::AppHandle) -> bool {
    tools_dir(&app).is_some()
}

#[tauri::command]
fn yt_search(query: String, continuation: Option<String>) -> Result<serde_json::Value, String> {
    let query: String = query.chars().take(200).collect();
    let continuation = continuation.map(|c| c.chars().take(2000).collect::<String>());
    let body = serde_json::json!({
        "context": {"client": {
            "clientName": "WEB",
            "clientVersion": "2.20241201.00.00",
            "hl": "id", "gl": "ID"
        }},
        "query": query
    });
    let mut body = body;
    if let Some(cont) = continuation.as_ref().filter(|c| !c.is_empty()) {
        body = serde_json::json!({
            "context": {"client": {
                "clientName": "WEB",
                "clientVersion": "2.20241201.00.00",
                "hl": "id", "gl": "ID"
            }},
            "continuation": cont
        });
    }
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(15)))
        .build()
        .into();
    let mut resp = agent
        .post("https://www.youtube.com/youtubei/v1/search?prettyPrint=false")
        .header("Content-Type", "application/json")
        .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64)")
        .send_json(&body)
        .map_err(|e| e.to_string())?;
    let data: serde_json::Value = resp.body_mut().read_json().map_err(|e| e.to_string())?;
    let mut out: Vec<serde_json::Value> = Vec::new();
    fn walk(v: &serde_json::Value, out: &mut Vec<serde_json::Value>) {
        if out.len() >= 20 {
            return;
        }
        match v {
            serde_json::Value::Object(map) => {
                if let Some(vr) = map.get("videoRenderer") {
                    let id = vr.get("videoId").and_then(|x| x.as_str()).unwrap_or("");
                    let title = vr
                        .pointer("/title/runs/0/text")
                        .and_then(|x| x.as_str())
                        .unwrap_or("");
                    if !id.is_empty() && !title.is_empty() {
                        let channel = vr
                            .pointer("/ownerText/runs/0/text")
                            .and_then(|x| x.as_str())
                            .unwrap_or("YouTube");
                        let dur = vr
                            .pointer("/lengthText/simpleText")
                            .and_then(|x| x.as_str())
                            .unwrap_or("");
                        out.push(serde_json::json!({
                            "id": id, "title": title, "artist": channel, "duration": dur
                        }));
                    }
                }
                for val in map.values() {
                    walk(val, out);
                }
            }
            serde_json::Value::Array(arr) => {
                for val in arr {
                    walk(val, out);
                }
            }
            _ => {}
        }
    }
    walk(&data, &mut out);
    fn find_cont(v: &serde_json::Value) -> Option<String> {
        match v {
            serde_json::Value::Object(map) => {
                if let Some(tok) = map.get("continuationEndpoint").and_then(|c| c.pointer("/continuationCommand/token")).and_then(|x| x.as_str()) {
                    return Some(tok.to_string());
                }
                for val in map.values() { if let Some(s) = find_cont(val) { return Some(s); } }
                None
            }
            serde_json::Value::Array(arr) => {
                for val in arr { if let Some(s) = find_cont(val) { return Some(s); } }
                None
            }
            _ => None,
        }
    }
    Ok(serde_json::json!({"items": out, "continuation": find_cont(&data)}))
}

#[tauri::command]
fn open_url(url: String) -> Result<(), String> {
    if !url.starts_with("https://")
        || url.len() > 2000
        || url
            .chars()
            .any(|c| c.is_control() || c.is_whitespace() || matches!(c, '"' | '\'' | '`' | '^' | '<' | '>'))
    {
        return Err("URL tidak valid".to_string());
    }
    let host = url["https://".len()..]
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("");
    if host.is_empty() || !host.contains('.') || host.contains('@') {
        return Err("URL tidak valid".to_string());
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        Command::new("cmd")
            .args(["/C", "start", "", &url])
            .creation_flags(0x0800_0000)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(&url)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open")
            .arg(&url)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}
