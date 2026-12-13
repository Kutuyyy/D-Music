fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new().app_manifest(
            tauri_build::AppManifest::new().commands(&[
                "set_island_mode",
                "resize_island",
                "set_background_prefs",
                "get_version",
                "check_update",
            "check_update_available",
                "quit_app",
                "reopen_app",
                "dl_enqueue",
                "dl_cancel",
                "dl_default_folder",
                "dl_pick_folder",
                "dl_open_folder",
                "dl_tools_ready",
                "yt_search",
                "open_url",
            ]),
        ),
    )
    .expect("gagal menjalankan tauri-build");
}
