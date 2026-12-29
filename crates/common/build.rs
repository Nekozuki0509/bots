//! 各モジュールの `crates/<モジュール名>/api.rs` を、`common::<モジュール名>` として読み込む。

use std::{env, fmt::Write as _, fs, path::Path};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 一覧にモジュールを足したら探し直す。
    // `crates` 全体を監視すると、どこを直しても common から作り直しになる
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=src/service.rs");

    let common = env::var("CARGO_MANIFEST_DIR")?;
    let crates = Path::new(&common).parent().ok_or("crates が見つかりません")?;
    let mut names = Vec::new();
    for entry in fs::read_dir(crates)? {
        let entry = entry?;
        if entry.path().join("api.rs").is_file() {
            names.push(entry.file_name().into_string().map_err(|n| format!("使えない名前: {n:?}"))?);
        }
    }
    names.sort();

    let mut code = String::new();
    for name in names {
        let api = crates.join(&name).join("api.rs");
        println!("cargo::rerun-if-changed={}", api.display());
        writeln!(code, "#[path = {api:?}]\npub mod {name};")?;
    }
    fs::write(Path::new(&env::var("OUT_DIR")?).join("modules.rs"), code)?;
    Ok(())
}
