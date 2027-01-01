use super::*;
use crate::tests::Fixture;

const OLD: &str = "NFM1 1 0 1 2 1 1 0 17 1 1 0\n1 0\n";
#[test]
fn legacy_configuration_is_backed_up_before_migration_and_only_once() {
    let f = Fixture::new();
    let dir = f.0.join("settings");
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("preferences.v1"), OLD).unwrap();
    fs::write(dir.join("keys.txt"), b"own shortcuts\n").unwrap();
    fs::create_dir(dir.join("associations")).unwrap();
    fs::write(dir.join("associations/txt"), b"program").unwrap();
    let backup = prepare(&dir).unwrap().unwrap();
    assert_eq!(
        fs::read_to_string(backup.join("files/preferences.v1")).unwrap(),
        OLD
    );
    assert_eq!(
        fs::read(dir.join("preferences.v1")).unwrap(),
        OLD.as_bytes()
    );
    let prefs = crate::preferences::Prefs::load(Some(&dir)).unwrap();
    assert_eq!(prefs.font, 17);
    assert!(!prefs.date && !prefs.update_notifications);
    assert!(dir.join("preferences.v2").exists());
    let manifest: serde_json::Value =
        serde_json::from_str(&storage::read(&backup.join("backup.json")).unwrap()).unwrap();
    assert_eq!(manifest["files"].as_array().unwrap().len(), 3);
    for file in manifest["files"].as_array().unwrap() {
        let path = backup.join("files").join(file["path"].as_str().unwrap());
        assert_eq!(
            crate::updates::hash_file(&path).unwrap().1,
            file["sha256"].as_str().unwrap()
        );
    }
    assert!(prepare(&dir).unwrap().is_none());
    assert_eq!(fs::read_dir(dir.join("backups")).unwrap().count(), 1);
    let second = super::backup(&dir).unwrap();
    assert_ne!(second, backup);
    assert!(!second.join("files/backups").exists());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            fs::metadata(&backup).unwrap().permissions().mode() & 0o777,
            0o700
        );
        assert_eq!(
            fs::metadata(backup.join("files/preferences.v1"))
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
    }
}
#[test]
fn invalid_or_future_configuration_is_never_replaced_by_defaults() {
    let f = Fixture::new();
    let dir = f.0.join("settings");
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("preferences.v1"), b"invalid original").unwrap();
    assert!(prepare(&dir).is_err());
    assert!(!dir.join("preferences.v2").exists());
    assert!(!dir.join(MARKER).exists());
    assert_eq!(
        fs::read(dir.join("preferences.v1")).unwrap(),
        b"invalid original"
    );
    fs::write(dir.join(MARKER), r#"{"schema":99,"version":"99.0.0"}"#).unwrap();
    assert!(prepare(&dir).is_err());
    assert_eq!(
        fs::read(dir.join("preferences.v1")).unwrap(),
        b"invalid original"
    );
}
#[test]
fn locked_configuration_and_oversized_backups_stop_without_modifying_data() {
    let f = Fixture::new();
    let dir = f.0.join("settings");
    let guard = lock(&dir).unwrap();
    assert!(prepare(&dir).is_err());
    drop(guard);
    let file = File::create(dir.join("too-large")).unwrap();
    file.set_len(MAX_BYTES + 1).unwrap();
    assert!(prepare(&dir).is_err());
    assert!(!dir.join(MARKER).exists());
    assert_eq!(fs::read_dir(dir.join("backups")).unwrap().count(), 0);
}
#[test]
#[cfg(unix)]
fn backups_refuse_symlinks_and_leave_the_destination_alone() {
    use std::os::unix::fs::symlink;
    let f = Fixture::new();
    let dir = f.0.join("settings");
    fs::create_dir(&dir).unwrap();
    fs::write(f.0.join("outside"), b"private").unwrap();
    symlink(f.0.join("outside"), dir.join("linked")).unwrap();
    assert!(prepare(&dir).is_err());
    assert!(!dir.join(MARKER).exists());
    assert_eq!(fs::read(f.0.join("outside")).unwrap(), b"private");
}
#[test]
fn update_notifications_are_opt_in_and_persist_across_startup() {
    let f = Fixture::new();
    let mut app = f.app();
    assert!(!app.prefs.update_notifications && !app.updates.pending());
    app.open_preferences();
    app.pref_section(7);
    app.preference_key("Enter", 10);
    assert!(app.prefs.update_notifications);
    let resumed = f.app();
    assert!(resumed.prefs.update_notifications);
    // Tests do not make real network requests when loading preferences.
    assert!(!resumed.updates.pending());
}
