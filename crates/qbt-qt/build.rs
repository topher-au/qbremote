use cxx_qt_build::{CxxQtBuilder, QmlModule};

/// cxx-qt does not link with GNU ld.bfd, so on Linux-gnu targets link with mold, lld or gold
/// when one is on PATH. In this repo .cargo/config.toml already passes -fuse-ld=mold, but a
/// `cargo install` build (from crates.io or a git checkout) happens outside the repo and never
/// sees that config, so select the linker here. No-op when RUSTFLAGS already picks a linker.
fn select_linker() {
    let target = std::env::var("TARGET").unwrap_or_default();
    if !target.ends_with("-linux-gnu") {
        return;
    }
    for var in ["RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS"] {
        if std::env::var(var).is_ok_and(|v| v.contains("fuse-ld")) {
            return;
        }
    }
    // (executable on PATH, -fuse-ld= value the GCC driver accepts for it)
    for (bin, flag) in [
        ("mold", "mold"),
        ("ld.lld", "lld"),
        ("lld", "lld"),
        ("ld.gold", "gold"),
        ("gold", "gold"),
    ] {
        if on_path(bin) {
            println!("cargo:rustc-link-arg=-fuse-ld={flag}");
            return;
        }
    }
    println!(
        "cargo:warning=qbremote needs a non-BFD linker on Linux: install mold (or lld/gold), \
         or set RUSTFLAGS='-C link-arg=-fuse-ld=mold'"
    );
}

fn on_path(bin: &str) -> bool {
    use std::os::unix::fs::PermissionsExt;
    let Some(path) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&path).any(|dir| {
        let p = dir.join(bin);
        p.metadata()
            .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    })
}

fn main() {
    select_linker();
    // Every file in qml/ belongs to the `org.qbremote` module, so adding a component needs no
    // build-script edit. Rebuild when the directory's contents change.
    println!("cargo:rerun-if-changed=qml");
    println!("cargo:rerun-if-changed=icons");
    println!("cargo:rerun-if-changed=cpp");
    let mut qml: Vec<String> = std::fs::read_dir("qml")
        .expect("qml directory")
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "qml"))
        .map(|p| format!("qml/{}", p.file_name().unwrap().to_string_lossy()))
        .collect();
    qml.sort();

    // `test-hooks` links Qt Test (fatal-mode model testers for the UI self-test). Release builds
    // leave it off so only the LGPL module set from the plan is linked.
    let test_hooks = std::env::var_os("CARGO_FEATURE_TEST_HOOKS").is_some();

    // Linking: cxx-qt does not link with GNU ld.bfd; the workspace .cargo/config.toml passes -fuse-ld=mold.
    let mut builder = CxxQtBuilder::new_qml_module(QmlModule::new("org.qbremote").qml_files(qml))
        .qt_module("Gui")
        .qt_module("Widgets")
        .qt_module("Quick")
        .qt_module("QuickControls2")
        .files(["src/model.rs", "src/app.rs"])
        .include_dir("cpp")
        .cpp_file("cpp/shim.cpp")
        .qrc("icons/icons.qrc");
    if test_hooks {
        builder = builder.qt_module("Test");
        // SAFETY: only adds a preprocessor define; no flags that change ABI or linking.
        builder = unsafe {
            builder.cc_builder(|cc| {
                cc.define("QBT_TEST_HOOKS", None);
            })
        };
    }
    builder.build();
}
