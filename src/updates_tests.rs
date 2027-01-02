use super::*;
use crate::tests::Fixture;
use std::fs;

fn release(version: &str) -> Release {
    parse_release(
        &serde_json::json!({"tag_name": format!("v{version}"),
        "draft": false, "prerelease": false, "assets": []})
        .to_string(),
    )
    .unwrap()
}

fn next_release() -> Release {
    let current = Version::parse(identity::VERSION).unwrap();
    release(&Version::new(current.major, current.minor + 1, 0).to_string())
}

#[test]
fn stable_versions_are_compared_numerically() {
    let newer = next_release();
    assert!(newer.newer());
    assert!(!release(identity::VERSION).newer());
    assert!(!release("0.9.4").newer());
    assert_eq!(newer.url(), format!("{RELEASES}/tag/v{}", newer.version));
    for tag in ["v0.9.6-rc.1", "v0.9.6+build", "v9", "../latest", "0.9.6"] {
        let text =
            serde_json::json!({"tag_name": tag, "draft": false, "prerelease": false, "assets": []})
                .to_string();
        assert!(parse_release(&text).is_err(), "{tag}");
    }
    for field in ["draft", "prerelease"] {
        let mut data = serde_json::json!({"tag_name": "v0.9.6", "draft": false, "prerelease": false, "assets": []});
        data[field] = true.into();
        assert!(parse_release(&data.to_string()).is_err());
    }
    assert!(parse_release("{broken").is_err());
}
#[test]
fn distribution_names_cannot_choose_arbitrary_endpoints() {
    for name in [
        "n1fm-0.9.6-windows-x64-setup.exe",
        "n1fm-0.9.6-x86_64.AppImage",
        "n1fm-0.9.6-linux-x86_64.tar.gz",
        "n1fm_0.9.6_amd64.deb",
        "n1fm-0.9.6-1.x86_64.rpm",
    ] {
        assert_eq!(asset_version(name).unwrap(), Version::new(0, 9, 6));
    }
    for name in [
        "../fake.exe",
        "n1fm-../latest-x86_64.AppImage",
        "n1fm-0.9.6-rc.1-source.zip",
    ] {
        assert!(asset_version(name).is_err());
    }
}
#[test]
fn digest_and_size_are_both_required_and_tampering_is_rejected() {
    let f = Fixture::new();
    let path = f.0.join("n1fm-0.9.6-x86_64.AppImage");
    fs::write(&path, b"abc").unwrap();
    let mut r = release("0.9.6");
    r.assets.push(Asset {
        name: path.file_name().unwrap().to_str().unwrap().into(),
        size: 3,
        digest: Some(
            "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".into(),
        ),
    });
    verify_asset(&path, &r).unwrap();
    fs::write(&path, b"abd").unwrap();
    assert!(verify_asset(&path, &r).is_err());
    fs::write(&path, b"abc").unwrap();
    r.assets[0].size = 4;
    assert!(verify_asset(&path, &r).is_err());
    r.assets[0].size = 3;
    r.assets[0].digest = None;
    assert!(verify_asset(&path, &r).is_err());
    r.assets[0].digest = Some("sha1:123".into());
    assert!(verify_asset(&path, &r).is_err());
    assert!(verify_asset(&path, &release("0.9.5")).is_err());
}
#[test]
fn background_checks_report_results_without_changing_user_preferences() {
    let mut state = State::default();
    let newer = next_release();
    let expected_version = newer.version.to_string();
    state.start_with(true, move || Ok(newer));
    for _ in 0..100 {
        if state.poll() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(!state.pending());
    assert!(state.take_notice().unwrap().contains(&expected_version));
    assert!(state.take_notice().is_none());
    state.start_with(true, || Err("offline".into()));
    for _ in 0..100 {
        if state.poll() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(state.message, "offline");
    assert!(state.latest.is_none() && state.take_notice().is_none());
}
