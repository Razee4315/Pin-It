// Temporary: renders every language and sheet with Windows' own fonts.
fn main() {
    let ui = concat!(env!("CARGO_MANIFEST_DIR"), "/../../rust");
    let config = slint_build::CompilerConfiguration::new()
        .with_bundled_translations(format!("{ui}/lang"))
        .with_default_translation_context(slint_build::DefaultTranslationContext::None);
    slint_build::compile_with_config(format!("{ui}/ui/app.slint"), config).unwrap();
}
