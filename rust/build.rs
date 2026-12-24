use std::path::{Path, PathBuf};

fn main() {
    // The translations in lang/<language>/LC_MESSAGES/pinit.po are built into
    // the exe. Strings carry no context except where one English word needs
    // two translations (e.g. @tr("badge" => "Pinned")).
    let config = slint_build::CompilerConfiguration::new()
        .with_bundled_translations("lang")
        .with_default_translation_context(slint_build::DefaultTranslationContext::None);
    slint_build::compile_with_config("ui/app.slint", config).expect("Slint UI failed to compile");

    // app.rc carries @PLACEHOLDERS@ for the version, so Cargo.toml stays the
    // only place it is written down. The filled-in copy lives in OUT_DIR,
    // which is why the icon and manifest paths become absolute.
    let dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let rc_path = |p: &Path| p.display().to_string().replace('\\', "\\\\");
    let numeric = ["MAJOR", "MINOR", "PATCH"]
        .map(|part| std::env::var(format!("CARGO_PKG_VERSION_{part}")).unwrap())
        .join(",");
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let manifest = std::fs::read_to_string(dir.join("pinit.manifest"))
        .expect("pinit.manifest is missing")
        .replace("@VERSION_NUMERIC@", &format!("{},0", numeric).replace(',', "."));
    std::fs::write(out.join("pinit.manifest"), manifest).unwrap();
    let rc = std::fs::read_to_string(dir.join("app.rc"))
        .expect("app.rc is missing")
        .replace("@VERSION@", env!("CARGO_PKG_VERSION"))
        .replace("@VERSION_NUMERIC@", &format!("{numeric},0"))
        .replace("@ICON@", &rc_path(&dir.join("../resources/icon.ico")))
        .replace("@MANIFEST@", &rc_path(&out.join("pinit.manifest")));
    let out = out.join("app.rc");
    std::fs::write(&out, rc).unwrap();

    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=pinit.manifest");
    println!("cargo:rerun-if-changed=../resources/icon.ico");
    embed_resource::compile(&out, embed_resource::NONE).manifest_optional().unwrap();
}
