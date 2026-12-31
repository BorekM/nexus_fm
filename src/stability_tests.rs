use crate::{files::*, storage, tests::Fixture};
use std::{
    fs,
    io::{Read, Write},
    sync::atomic::Ordering,
    time::Instant,
};

#[test]
fn long_czech_paths_round_trip() {
    let f = Fixture::new();
    let mut dir = f.0.join("L");
    for i in 0..16 {
        dir.push(format!("Příliš žluťoučký kůň {i}"));
    }
    fs::create_dir_all(&dir).unwrap();
    let src = dir.join("čaj.txt");
    let dst = dir.join("kopie.txt");
    let moved = dir.join("přesun.txt");
    fs::write(&src, "Říční člun").unwrap();
    copy(&src, &dst, &Progress::default()).unwrap();
    move_to(&dst, &moved).unwrap();
    let bin = trash(&moved).unwrap();
    move_to(&bin, &dst).unwrap();
    assert_eq!(preview(&dst).unwrap(), ["Říční člun"]);
    assert!(list(&dir).unwrap().iter().any(|e| e.name == "čaj.txt"));
}

#[test]
fn preview_does_not_split_czech_character() {
    let f = Fixture::new();
    let path = f.0.join("text");
    let prefix = "a".repeat(65535);
    fs::write(&path, format!("{prefix}řeka")).unwrap();
    let lines = preview(&path).unwrap();
    assert_eq!(lines[0], prefix);
    assert_eq!(lines.len(), 2);
}

#[test]
fn favorites_use_active_profile_and_replace_only_the_directory_entry() {
    let f = Fixture::new();
    let mut a = f.app();
    let path = f.0.join("settings/favorites.txt");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let original = f.0.join("original");
    fs::write(&original, "safe").unwrap();
    fs::hard_link(&original, &path).unwrap();
    a.command("Ctrl+D", 10).unwrap();
    assert_eq!(fs::read_to_string(original).unwrap(), "safe");
    assert_eq!(f.app().bookmarks, [a.pane().path.clone()]);
    fs::File::create(path.clone())
        .unwrap()
        .set_len(8 * 1024 * 1024 + 1)
        .unwrap();
    assert!(storage::read(&path).is_err());
}

#[cfg(unix)]
#[test]
fn inaccessible_source_and_link_do_not_publish_a_copy() {
    use std::os::unix::fs::{symlink, PermissionsExt};
    let f = Fixture::new();
    let src = f.0.join("L/soukromé");
    let dst = f.0.join("R/cíl");
    fs::write(&src, "data").unwrap();
    let link = f.0.join("link");
    symlink(&src, &link).unwrap();
    assert!(open_regular(&link).is_err());
    assert!(storage::read(&link).is_err());
    fs::set_permissions(&src, fs::Permissions::from_mode(0o000)).unwrap();
    // Privileged users can still read mode 000.
    if fs::File::open(&src).is_err() {
        assert!(copy(&src, &dst, &Progress::default()).is_err());
        assert!(!dst.exists());
    }
    fs::set_permissions(&src, fs::Permissions::from_mode(0o6750)).unwrap();
    copy(&src, &dst, &Progress::default()).unwrap();
    assert_eq!(
        fs::metadata(dst).unwrap().permissions().mode() & 0o7777,
        0o750
    );
}

#[cfg(windows)]
#[test]
fn sharing_violation_does_not_publish_a_copy() {
    use std::os::windows::fs::OpenOptionsExt;
    let f = Fixture::new();
    let src = f.0.join("L/locked");
    let dst = f.0.join("R/copy");
    fs::write(&src, "data").unwrap();
    let lock = fs::File::options()
        .read(true)
        .share_mode(0)
        .open(&src)
        .unwrap();
    assert!(copy(&src, &dst, &Progress::default()).is_err());
    assert!(!dst.exists());
    drop(lock);
    assert_eq!(fs::read(&src).unwrap(), b"data");
}

#[test]
#[ignore = "writes 256 MiB and creates 10000 files"]
fn large_file_and_directory() {
    let f = Fixture::new();
    let src = f.0.join("L/data");
    let dst = f.0.join("R/data");
    let mut block = vec![0u8; 1024 * 1024];
    let mut out = fs::File::create(&src).unwrap();
    for i in 1..=128 {
        block.fill(i);
        out.write_all(&block).unwrap();
    }
    drop(out);
    let p = Progress::default();
    let start = Instant::now();
    copy(&src, &dst, &p).unwrap();
    eprintln!("128 MiB copy including sync: {:?}", start.elapsed());
    assert_eq!(p.bytes.load(Ordering::Relaxed), 128 * 1024 * 1024);
    let mut input = fs::File::open(&dst).unwrap();
    for i in 1..=128 {
        input.read_exact(&mut block).unwrap();
        assert!(block.iter().all(|&b| b == i));
    }
    assert_eq!(input.read(&mut block).unwrap(), 0);
    let dir = f.0.join("soubory");
    fs::create_dir(&dir).unwrap();
    for i in 0..10000 {
        fs::File::create(dir.join(format!("řádek-{i:04}"))).unwrap();
    }
    let start = Instant::now();
    let entries = list(&dir).unwrap();
    eprintln!("10000 entries including sort: {:?}", start.elapsed());
    assert_eq!(entries.len(), 10001);
    assert_eq!(entries[1].name, "řádek-0000");
    assert_eq!(entries.last().unwrap().name, "řádek-9999");
    #[cfg(target_os = "linux")]
    eprintln!(
        "{}",
        fs::read_to_string("/proc/self/status")
            .unwrap()
            .lines()
            .find(|line| line.starts_with("VmHWM"))
            .unwrap_or_default()
    );
}
