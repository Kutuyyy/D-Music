#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::Mutex;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{LogicalSize, Manager, PhysicalPosition, WebviewUrl, WebviewWindowBuilder, WindowEvent};

const APP_URL: &str = "https://demo-yt-music.febry-game99.workers.dev/?app=1";

struct SavedBounds {
    pos: Option<PhysicalPosition<i32>>,
    width: f64,
    height: f64,
}

struct IslandState(Mutex<SavedBounds>);

#[derive(Default)]
struct BgPrefs {
    keep_in_background: bool,
    keep_awake: bool,
    allow_on_battery: bool,
    #[cfg(target_os = "macos")]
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

    extern "system" {
        fn SetThreadExecutionState(es_flags: u32) -> u32;
        fn GetSystemPowerStatus(lp_system_power_status: *mut SystemPowerStatus) -> i32;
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

fn apply_system_awake(prefs: &mut BgPrefs) {
    #[cfg(target_os = "windows")]
    {
        win_power::apply_keep_awake(prefs.keep_awake, prefs.allow_on_battery);
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(mut child) = prefs.caffeinate_child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        if prefs.keep_awake {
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
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let _ = prefs;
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

#[tauri::command]
fn set_island_mode(
    win: tauri::WebviewWindow,
    state: tauri::State<'_, IslandState>,
    active: bool,
    width: f64,
    height: f64,
    restore_width: Option<f64>,
    restore_height: Option<f64>,
) -> Result<(), String> {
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
        let _ = win.set_size(LogicalSize::new(target_w, target_h));
        if let Some(pos) = guard.pos.take() {
            let _ = win.set_position(pos);
        } else {
            let _ = win.center();
        }
    }
    Ok(())
}

#[tauri::command]
fn resize_island(win: tauri::WebviewWindow, width: f64, height: f64) -> Result<(), String> {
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
            apply_system_awake(&mut guard);
        }
    }
    app.exit(0);
}

#[tauri::command]
fn reopen_app(app: tauri::AppHandle) {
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
        let asset = assets
            .iter()
            .find(|a| {
                a["name"]
                    .as_str()
                    .map(|n| n.to_lowercase().contains("setup") && n.ends_with(".exe"))
                    .unwrap_or(false)
            })
            .or_else(|| {
                assets.iter().find(|a| {
                    a["name"]
                        .as_str()
                        .map(|n| n.ends_with(".exe"))
                        .unwrap_or(false)
                })
            })
            .ok_or_else(|| "installer tidak ditemukan di rilis terbaru".to_string())?;
        let url = asset["browser_download_url"]
            .as_str()
            .ok_or_else(|| "URL installer kosong".to_string())?;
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
        let path = std::env::temp_dir().join("D-Music-Setup.exe");
        std::fs::write(&path, &bytes).map_err(|e| e.to_string())?;
        std::process::Command::new(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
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
    state: tauri::State<'_, BgState>,
    keep_in_background: bool,
    keep_awake: bool,
    allow_on_battery: bool,
) -> Result<(), String> {
    let mut guard = state.0.lock().map_err(|e| e.to_string())?;
    guard.keep_in_background = keep_in_background;
    guard.keep_awake = keep_awake;
    guard.allow_on_battery = allow_on_battery;
    apply_system_awake(&mut guard);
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
  setBackgroundPrefs: function (keepInBackground, keepAwake, allowOnBattery) {
    return window.__TAURI__.core.invoke('set_background_prefs', {
      keepInBackground: !!keepInBackground,
      keepAwake: !!keepAwake,
      allowOnBattery: !!allowOnBattery
    });
  }
};
"#;

fn show_main_window(app: &tauri::AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
        let _ = win.eval("window.__ytExitIsland && window.__ytExitIsland()");
    }
}

fn main() {
    tauri::Builder::default()
        .manage(IslandState(Mutex::new(SavedBounds {
            pos: None,
            width: 1000.0,
            height: 760.0,
        })))
        .manage(BgState(Mutex::new(BgPrefs {
            keep_in_background: true,
            keep_awake: false,
            allow_on_battery: false,
            #[cfg(target_os = "macos")]
            caffeinate_child: None,
        })))
        .manage(Arc::new(DlState {
            queue: Mutex::new(VecDeque::new()),
            running: AtomicBool::new(false),
            current_child: Mutex::new(None),
            cancelled: Mutex::new(std::collections::HashSet::new()),
        }))
        .invoke_handler(tauri::generate_handler![
            set_island_mode,
            resize_island,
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
            open_url
        ])
        .setup(|app| {
            let url: tauri::Url = APP_URL.parse().expect("APP_URL tidak valid");
            let mut builder = WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url))
                .title("D-Music")
                .inner_size(1000.0, 800.0)
                .min_inner_size(520.0, 420.0)
                .decorations(false)
                .transparent(true)
                .always_on_top(true)
                .resizable(true)
                .shadow(false)
                .initialization_script(BRIDGE_JS);
            #[cfg(target_os = "windows")]
            {
                builder = builder
                    .additional_browser_args("--autoplay-policy=no-user-gesture-required");
            }
            builder.build()?;

            let open_item = MenuItem::with_id(app, "open", "Open D-Music", true, None::<&str>)?;
            let island_item = MenuItem::with_id(app, "island", "Dynamic Island", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let tray_menu = Menu::with_items(app, &[&open_item, &island_item, &quit_item])?;

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&tray_menu)
                .tooltip("D-Music")
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => show_main_window(app),
                    "island" => {
                        if let Some(win) = app.get_webview_window("main") {
                            let _ = win.show();
                            let _ = win.eval("window.__ytEnterIsland && window.__ytEnterIsland()");
                        }
                    }
                    "quit" => {
                        if let Some(bg) = app.try_state::<BgState>() {
                            if let Ok(mut guard) = bg.0.lock() {
                                guard.keep_awake = false;
                                apply_system_awake(&mut guard);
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
            if let WindowEvent::CloseRequested { api, .. } = event {
                let keep_bg = win
                    .app_handle()
                    .try_state::<BgState>()
                    .and_then(|s| s.0.lock().ok().map(|g| g.keep_in_background))
                    .unwrap_or(false);
                if keep_bg {
                    api.prevent_close();
                    let _ = win.hide();
                } else if let Some(bg) = win.app_handle().try_state::<BgState>() {
                    if let Ok(mut guard) = bg.0.lock() {
                        guard.keep_awake = false;
                        apply_system_awake(&mut guard);
                    }
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("gagal menjalankan YouTube Ringan");
}

use std::collections::VecDeque;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[derive(serde::Deserialize, Clone)]
struct DlItem {
    id: String,
    video_id: String,
    title: String,
    kind: String,   // "audio" | "video"
    format: String, // mp3|m4a|opus|1080|720|480
    folder: String,
    subfolder: Option<String>,
}

struct DlState {
    queue: Mutex<VecDeque<DlItem>>,
    running: AtomicBool,
    current_child: Mutex<Option<Child>>,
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

fn tools_dir(app: &tauri::AppHandle) -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("tools"));
            candidates.push(dir.to_path_buf());
        }
    }
    if let Ok(res) = app.path().resource_dir() {
        candidates.push(res.join("tools"));
        candidates.push(res);
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        candidates.push(PathBuf::from(local).join("D-Music").join("tools"));
    }
    candidates
        .into_iter()
        .find(|p| p.join("yt-dlp.exe").exists())
}

fn sanitize_folder(name: &str) -> String {
    name.chars()
        .map(|c| if "<>:\"/\\|?*".contains(c) { '_' } else { c })
        .collect::<String>()
        .trim()
        .to_string()
}

fn run_download(app: &tauri::AppHandle, item: &DlItem) -> Result<String, String> {
    let tools = tools_dir(app).ok_or_else(|| {
        "yt-dlp tidak ditemukan. Pasang ulang aplikasi versi terbaru.".to_string()
    })?;
    let mut out_dir = PathBuf::from(&item.folder);
    if let Some(sub) = &item.subfolder {
        let clean = sanitize_folder(sub);
        if !clean.is_empty() {
            out_dir = out_dir.join(clean);
        }
    }
    std::fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;
    let url = format!("https://www.youtube.com/watch?v={}", item.video_id);
    let mut cmd = Command::new(tools.join("yt-dlp.exe"));
    cmd.arg("--no-playlist")
        .arg("--newline")
        .arg("--progress")
        .arg("--ffmpeg-location")
        .arg(&tools)
        .arg("-o")
        .arg(out_dir.join("%(title)s.%(ext)s"));
    if item.kind == "audio" {
        cmd.arg("-x")
            .arg("--audio-format")
            .arg(&item.format)
            .arg("--audio-quality")
            .arg("0")
            .arg("--embed-metadata")
            .arg("--embed-thumbnail");
    } else {
        let h = if ["1080", "720", "480"].contains(&item.format.as_str()) {
            item.format.as_str()
        } else {
            "1080"
        };
        cmd.arg("-f")
            .arg(format!(
                "bv*[height<={h}][ext=mp4]+ba[ext=m4a]/bv*[height<={h}]+ba/b[height<={h}]"
            ))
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
    let state = app.state::<Arc<DlState>>();
    if let Ok(mut slot) = state.current_child.lock() {
        let _ = &mut *slot;
    }
    drop(state);
    let mut last_pct = -1.0f64;
    let mut phase = "download";
    if let Some(out) = stdout {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            if line.contains("[ExtractAudio]") || line.contains("[Merger]") {
                phase = "convert";
                dl_emit(
                    app,
                    serde_json::json!({"id": item.id, "status": "converting", "pct": 100}),
                );
            }
            if let Some(pos) = line.find('%') {
                let start = line[..pos]
                    .rfind(|c: char| !(c.is_ascii_digit() || c == '.'))
                    .map(|i| i + 1)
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
    if status.success() {
        Ok(out_dir.to_string_lossy().to_string())
    } else {
        Err(format!("yt-dlp berhenti dengan kode {:?}", status.code()))
    }
}

fn dl_worker(app: tauri::AppHandle) {
    let state = app.state::<Arc<DlState>>().inner().clone();
    loop {
        let item = {
            let mut q = state.queue.lock().unwrap();
            q.pop_front()
        };
        let Some(item) = item else {
            state.running.store(false, Ordering::SeqCst);
            if !state.queue.lock().unwrap().is_empty()
                && state
                    .running
                    .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
                    .is_ok()
            {
                continue;
            }
            return;
        };
        if state.cancelled.lock().unwrap().remove(&item.id) {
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
        match run_download(&app, &item) {
            Ok(dir) => dl_emit(
                &app,
                serde_json::json!({"id": item.id, "status": "done", "pct": 100, "folder": dir}),
            ),
            Err(e) => {
                let cancelled = state.cancelled.lock().unwrap().remove(&item.id);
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
    let n = items.len();
    {
        let mut q = state.queue.lock().map_err(|e| e.to_string())?;
        for it in items {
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
    state
        .cancelled
        .lock()
        .map_err(|e| e.to_string())?
        .insert(id);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let _ = Command::new("taskkill")
            .args(["/IM", "yt-dlp.exe", "/F"])
            .creation_flags(0x0800_0000)
            .output();
    }
    Ok(())
}

#[tauri::command]
fn dl_default_folder() -> String {
    if let Ok(profile) = std::env::var("USERPROFILE") {
        return PathBuf::from(profile)
            .join("Downloads")
            .join("D-Music")
            .to_string_lossy()
            .to_string();
    }
    "Downloads\\D-Music".to_string()
}

#[tauri::command]
fn dl_pick_folder() -> Option<String> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let script = "Add-Type -AssemblyName System.Windows.Forms; \
            $d = New-Object System.Windows.Forms.FolderBrowserDialog; \
            $d.Description = 'Pilih folder download D-Music'; \
            if ($d.ShowDialog() -eq 'OK') { Write-Output $d.SelectedPath }";
        let out = Command::new("powershell")
            .args(["-NoProfile", "-STA", "-Command", script])
            .creation_flags(0x0800_0000)
            .output()
            .ok()?;
        let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if path.is_empty() {
            None
        } else {
            Some(path)
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        None
    }
}

#[tauri::command]
fn dl_open_folder(path: String) -> Result<(), String> {
    let _ = std::fs::create_dir_all(&path);
    #[cfg(target_os = "windows")]
    {
        Command::new("explorer")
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
    let mut resp = ureq::post("https://www.youtube.com/youtubei/v1/search?prettyPrint=false")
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
    if !url.starts_with("https://") {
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
    Ok(())
}
