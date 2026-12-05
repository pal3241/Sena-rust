//! Contract tests for layered configuration and secret handling.

use std::io::Write;

use sena_config::{load_config, validate_config, SecretString, SenaConfig};

fn write_config(name: &str, contents: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(name);
    let mut file = std::fs::File::create(&path).unwrap();
    file.write_all(contents.as_bytes()).unwrap();
    path
}

#[test]
fn defaults_are_safe_and_complete() {
    let config = load_config(None).unwrap();
    assert_eq!(config.minecraft.server_address, "localhost:25565");
    assert_eq!(config.minecraft.username, "SenaBot");
    assert!(config.safety.enabled);
    assert!(config.storage.database_url.contains("sqlite"));
    assert!(validate_config(&config).is_ok());
}

#[test]
fn toml_file_overrides_defaults() {
    let path = write_config(
        "sena-config-toml-test.toml",
        "[minecraft]\nserver_address = \"example.org:25565\"\nusername = \"Builder\"\n",
    );
    let config = load_config(Some(&path)).unwrap();
    assert_eq!(config.minecraft.server_address, "example.org:25565");
    assert_eq!(config.minecraft.username, "Builder");
    let _ = std::fs::remove_file(path);
}

#[test]
fn environment_overrides_the_file() {
    // A field no other test asserts on, so the process-global env cannot
    // make a parallel test flaky.
    std::env::set_var("SENA_OBSERVABILITY__LEVEL", "debug");
    let config = load_config(None).unwrap();
    std::env::remove_var("SENA_OBSERVABILITY__LEVEL");
    assert_eq!(config.observability.level, "debug");
}

#[test]
fn secrets_are_redacted_in_debug_and_display() {
    let secret = SecretString::new("super-secret-token");
    assert!(!format!("{secret:?}").contains("super-secret-token"));
    assert!(!format!("{secret}").contains("super-secret-token"));
    assert_eq!(secret.expose_secret(), "super-secret-token");
}

#[test]
fn safety_cannot_be_disabled() {
    let mut config = SenaConfig::default();
    config.safety.enabled = false;
    assert!(validate_config(&config).is_err());
}

#[test]
fn invalid_ranges_are_rejected() {
    let mut config = SenaConfig::default();
    config.minecraft.view_distance = 0;
    assert!(validate_config(&config).is_err());

    let mut config = SenaConfig::default();
    config.agent.max_agents = 0;
    assert!(validate_config(&config).is_err());
}
