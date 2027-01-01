use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=assets/nexus-fm.ico");
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-env-changed=RC");
    println!("cargo:rerun-if-env-changed=WINDRES");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let icon = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap())
        .join("assets/nexus-fm.ico")
        .display()
        .to_string()
        .replace('\\', "/");
    let version = env::var("CARGO_PKG_VERSION").unwrap();
    let numbers = version.split('.').collect::<Vec<_>>().join(",");
    let rc = out.join("nexus-fm.rc");
    fs::write(
        &rc,
        format!(
            r#"#pragma code_page(65001)
1 ICON "{icon}"
1 VERSIONINFO
FILEVERSION {numbers},0
PRODUCTVERSION {numbers},0
FILEFLAGSMASK 0x3fL
FILEFLAGS 0
FILEOS 0x40004L
FILETYPE 1
FILESUBTYPE 0
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904b0"
    BEGIN
      VALUE "FileDescription", "Nexus FM\0"
      VALUE "FileVersion", "{version}\0"
      VALUE "InternalName", "NFM\0"
      VALUE "OriginalFilename", "NFM.exe\0"
      VALUE "ProductName", "Nexus FM\0"
      VALUE "ProductVersion", "{version}\0"
      VALUE "LegalCopyright", "Copyright (C) 2026-2027 Nexus FM contributors\0"
      VALUE "Comments", "GPL-3.0-only\0"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x0409, 1200
  END
END
"#
        ),
    )
    .expect("Nelze vytvořit prostředky Windows");

    let msvc = env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    let resource = out.join(if msvc { "nexus-fm.res" } else { "nexus-fm.o" });
    let mut compiler = if msvc {
        Command::new(env::var_os("RC").map(PathBuf::from).unwrap_or_else(find_rc))
    } else {
        let target = env::var("TARGET").unwrap();
        let default = if env::var("HOST").unwrap() == target {
            "windres".to_owned()
        } else {
            let prefix = match env::var("CARGO_CFG_TARGET_ARCH").unwrap().as_str() {
                "x86_64" => "x86_64",
                "x86" => "i686",
                other => panic!("Pro {other} nastav WINDRES na cestu ke kompilátoru prostředků"),
            };
            format!("{prefix}-w64-mingw32-windres")
        };
        Command::new(env::var("WINDRES").unwrap_or(default))
    };
    if msvc {
        compiler.arg("/nologo").arg("/fo").arg(&resource).arg(&rc);
    } else {
        compiler
            .arg("-i")
            .arg(&rc)
            .arg("-o")
            .arg(&resource)
            .arg("-O")
            .arg("coff");
    }
    let status = compiler
        .status()
        .expect("Chybí kompilátor prostředků Windows (rc.exe / windres)");
    assert!(
        status.success(),
        "Kompilace ikony a metadat Windows selhala"
    );
    println!("cargo:rustc-link-arg-bin=NFM={}", resource.display());
}

fn find_rc() -> PathBuf {
    // A regular Windows SDK installation need not put rc.exe on PATH.
    if let Some(root) = env::var_os("ProgramFiles(x86)") {
        let bin = PathBuf::from(root).join("Windows Kits/10/bin");
        if let Ok(entries) = fs::read_dir(bin) {
            let arch = match env::consts::ARCH {
                "aarch64" => "arm64",
                "x86" => "x86",
                _ => "x64",
            };
            let mut candidates: Vec<_> = entries
                .filter_map(Result::ok)
                .map(|e| e.path().join(arch).join("rc.exe"))
                .filter(|p| p.is_file())
                .collect();
            candidates.sort();
            if let Some(path) = candidates.pop() {
                return path;
            }
        }
    }
    "rc.exe".into()
}
