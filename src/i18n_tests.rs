use super::*;
use crate::{
    app::{Action, Choice},
    tests::Fixture,
};

#[test]
fn languages_cover_commands_help_and_error_messages() {
    let fixture = Fixture::new();
    let mut app = fixture.app();
    for (language, command, confirmation, heading, invalid) in [
        (
            Language::English,
            "Copy",
            "YES",
            "QUICK ACCESS",
            "Enter one valid name without a path.",
        ),
        (
            Language::Czech,
            "Kopírovat",
            "ANO",
            "RYCHLÝ PŘÍSTUP",
            "Zadej jeden platný název bez cesty.",
        ),
    ] {
        set(language);
        assert_eq!(text("Kopírovat"), command);
        assert!(Action::Trash.label().contains(confirmation));
        assert!(help().starts_with(heading));
        assert_eq!(
            crate::files::valid_name("../bad").unwrap_err().to_string(),
            invalid
        );
        app.ask(Action::Palette).unwrap();
        app.paste(&std::format!(">{command}"));
        assert!(app.choices().iter().any(
            |(label, action)| label.starts_with(command) && matches!(action, Choice::Run("F5"))
        ));
        app.prompt = None;
        app.open_settings();
        app.editor.as_mut().unwrap().query = command.into();
        assert!(app
            .editor
            .as_ref()
            .unwrap()
            .entries(&app.shortcuts)
            .iter()
            .any(|(name, key)| *name == command && *key == "F5"));
        app.editor = None;
        assert!(crate::identity::about()
            .iter()
            .any(|line| line.contains("GPL")));
    }
}

#[test]
fn preference_switch_is_immediate_persistent_and_separate_from_profiles() {
    let fixture = Fixture::new();
    let mut app = fixture.app();
    set(Language::English);
    app.open_preferences();
    let index = app
        .pref_rows()
        .iter()
        .position(|row| row.name == "Language / Jazyk")
        .unwrap();
    app.options.as_mut().unwrap().index = index;
    app.preference_key("Enter", 10);
    assert_eq!(current(), Language::Czech);
    assert_eq!(load(app.settings_dir.as_deref()).unwrap(), Language::Czech);
    assert_eq!(app.options.as_ref().unwrap().message, "Uloženo");
    assert!(app
        .pref_rows()
        .iter()
        .any(|row| row.name == "Jazyk / Language" && row.value == "Čeština"));
    app.preference_key("Enter", 10);
    assert_eq!(current(), Language::English);
    assert_eq!(
        load(app.settings_dir.as_deref()).unwrap(),
        Language::English
    );
    assert_eq!(app.options.as_ref().unwrap().message, "Saved");
    // Existing preference and profile formats continue to load unchanged.
    assert_eq!(
        crate::preferences::Prefs::load(app.settings_dir.as_deref()).unwrap(),
        app.prefs
    );
}

#[test]
fn language_arguments_override_without_saving_and_respect_paths() {
    let fixture = Fixture::new();
    let dir = fixture.0.join("language-config");
    std::fs::create_dir(&dir).unwrap();
    assert_eq!(load(Some(&dir)).unwrap(), Language::English);
    save(&dir, Language::Czech).unwrap();
    let args = arguments(
        ["--help", "--lang=en", "--", "--lang", "cs"]
            .map(OsString::from)
            .to_vec(),
    )
    .unwrap();
    assert_eq!(current(), Language::English);
    assert_eq!(args, ["--help", "--", "--lang", "cs"].map(OsString::from));
    assert_eq!(load(Some(&dir)).unwrap(), Language::Czech);
    for args in [
        vec!["--lang"],
        vec!["--lang", "de"],
        vec!["--lang=cs", "--lang", "en"],
    ] {
        assert!(arguments(args.into_iter().map(OsString::from).collect()).is_err());
    }
    std::fs::write(dir.join(FILE), "invalid").unwrap();
    assert!(load(Some(&dir)).is_err());
}

#[test]
fn trash_confirmation_matches_the_visible_language() {
    for (language, rejected, accepted) in [
        (Language::English, "ANO", "yes"),
        (Language::Czech, "YES", "ano"),
    ] {
        let fixture = Fixture::new();
        let path = fixture.0.join("L/český soubor.txt");
        std::fs::write(&path, "unchanged file content").unwrap();
        let mut app = fixture.app();
        app.panes[0].select(&path);
        set(language);
        app.ask(Action::Trash).unwrap();
        app.paste(rejected);
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
        assert!(app
            .key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE), 10)
            .is_err());
        assert!(path.exists());
        app.ask(Action::Trash).unwrap();
        app.paste(accepted);
        app.key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE), 10)
            .unwrap();
        assert!(!path.exists());
    }
}

#[test]
fn cached_terminal_preview_uses_the_requested_language() {
    use crate::peek::{Cache, Content, Request};
    use std::time::{Duration, Instant};
    let fixture = Fixture::new();
    let mut cache = Cache::default();
    let path = fixture.0.join("L");
    for (language, expected) in [
        (Language::English, "Items  0"),
        (Language::Czech, "Položky  0"),
    ] {
        // The worker has its own test-local language. The request must determine
        // labels, including when a previous language has already been cached.
        let request = Request {
            path: path.clone(),
            modified: None,
            w: 30,
            h: 10,
            hidden: false,
            language,
        };
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            if let Some(Content::Lines(lines)) = cache.get(request.clone()) {
                assert_eq!(lines[0], expected);
                break;
            }
            assert!(Instant::now() < deadline, "Preview worker timed out");
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    let empty = path.join("prázdný.txt");
    std::fs::write(&empty, "").unwrap();
    assert_eq!(
        crate::files::preview_in(&empty, Language::English).unwrap(),
        ["(empty file)"]
    );
    assert_eq!(
        crate::files::preview_in(&empty, Language::Czech).unwrap(),
        ["(prázdný soubor)"]
    );
}
