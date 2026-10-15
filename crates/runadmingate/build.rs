fn main() {
    println!("cargo:rerun-if-changed=res");
    // Resources only exist for Windows targets.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let rc = versioned_rc("launcher");
        embed_resource::compile(&rc, embed_resource::NONE)
            .manifest_required()
            .unwrap();
    }
}

/// Writes res/<name>.rc.in to OUT_DIR with the crate version filled in, so
/// every binary of a release reports the same version.
fn versioned_rc(name: &str) -> std::path::PathBuf {
    let version = std::env::var("CARGO_PKG_VERSION").unwrap();
    let mut parts: Vec<String> = version
        .split(['.', '-', '+'])
        .take(3)
        .map(|p| p.chars().filter(char::is_ascii_digit).collect())
        .collect();
    parts.resize(4, "0".into());
    let res = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap())
        .join("res")
        .to_string_lossy()
        .replace('\\', "/");
    let template = std::fs::read_to_string(format!("res/{name}.rc.in")).unwrap();
    let text = template
        .replace("@VERSION_COMMAS@", &parts.join(","))
        .replace("@VERSION@", &version)
        .replace("@RES@", &res);
    let out = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join(format!("{name}.rc"));
    std::fs::write(&out, text).unwrap();
    out
}
