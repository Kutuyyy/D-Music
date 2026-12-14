fn main() {

    tauri_build::try_build(
        tauri_build::Attributes::new().app_manifest(
            tauri_build::AppManifest::new().commands(&[
                "set_island_mode",
                "resize_island",
                "toggle_fullscreen",
                "exit_fullscreen",
                "is_fullscreen",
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
                "set_runtime_state",
                "set_perf_mode",
                "get_system_memory_gb",
                "register_local_media",
                "local_media_url",
                "find_local_media",
            ]),
        ),
    )
    .expect("gagal menjalankan tauri-build");
}
