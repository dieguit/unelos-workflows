#[allow(dead_code)]
pub fn isolated_config() -> bool {
    const CHILD: &str = "UNELOS_ISOLATED_TEST_CHILD";
    if std::env::var_os(CHILD).is_some() {
        return true;
    }
    let config = assert_fs::TempDir::new().unwrap();
    let thread = std::thread::current();
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", thread.name().unwrap(), "--nocapture"])
        .env(CHILD, "1")
        .env("UNELOS_CONFIG_DIR", config.path())
        .status()
        .unwrap();
    assert!(status.success());
    false
}

/// Gives this test process a private global config whose run store is empty on every call,
/// as a fresh project's store used to be. Returns the global runs directory.
#[allow(dead_code)]
pub fn isolate_config() -> camino::Utf8PathBuf {
    static CONFIG: std::sync::OnceLock<assert_fs::TempDir> = std::sync::OnceLock::new();
    if std::env::var_os("UNELOS_ISOLATED_TEST_CHILD").is_none() {
        let config = CONFIG.get_or_init(|| {
            let config = assert_fs::TempDir::new().unwrap();
            std::env::set_var("UNELOS_CONFIG_DIR", config.path());
            config
        });
        let _ = std::fs::remove_dir_all(config.path().join("runs"));
        let _ = std::fs::remove_file(config.path().join("run-sequence"));
    }
    unelos_core::runs_dir().unwrap()
}
