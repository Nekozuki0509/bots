//! 各モジュールの `crates/<モジュール名>/api.rs` を、`common::<モジュール名>` として読み込む。

use std::{env, fmt::Write as _, fs, path::Path};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // `crates` 全体を監視すると、どこを直しても common から作り直しになるので、必要なものだけを見る
    println!("cargo::rerun-if-changed=build.rs");
    // クレートを足すと変わる
    println!("cargo::rerun-if-changed=../../Cargo.lock");

    let common = env::var("CARGO_MANIFEST_DIR")?;
    let common = Path::new(&common);
    let crates = common.parent().ok_or("crates が見つかりません")?;
    let mut names = Vec::new();
    for entry in fs::read_dir(crates)? {
        let entry = entry?;
        if entry.path() != common && entry.path().join("Cargo.toml").is_file() {
            names.push(entry.file_name().into_string().map_err(|n| format!("使えない名前: {n:?}"))?);
        }
    }
    names.sort();

    let mut code = String::new();
    for name in names {
        let api = crates.join(&name).join("api.rs");
        // まだないものも監視する。その間は毎回探し直すので、後から作っても見つかる
        println!("cargo::rerun-if-changed={}", api.display());
        if api.is_file() {
            writeln!(code, "#[path = {api:?}]\npub mod {name};")?;
        }
    }
    fs::write(Path::new(&env::var("OUT_DIR")?).join("modules.rs"), code)?;
    Ok(())
}
