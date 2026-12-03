/// Points this test process (and the CLI it spawns) at a private global config.
pub fn config_dir() -> &'static std::path::Path {
    static CONFIG: std::sync::OnceLock<assert_fs::TempDir> = std::sync::OnceLock::new();
    CONFIG.get_or_init(|| {
        let config = assert_fs::TempDir::new().unwrap();
        std::env::set_var("UNELOS_CONFIG_DIR", config.path());
        config
    })
}

#[allow(dead_code)]
pub fn runs_dir() -> std::path::PathBuf {
    config_dir().join("runs")
}
