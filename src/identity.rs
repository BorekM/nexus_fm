//! Public identity. Keep storage names and the executable `NFM` stable.
pub const NAME: &str = "Nexus FM";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const LICENSE: &str = env!("CARGO_PKG_LICENSE");
pub const ABOUT_KEY: &str = "Alt+F1";

pub fn about() -> Vec<String> {
    [
        format!("{NAME} {VERSION}"),
        "Správce souborů pro Windows a Linux".into(),
        "Grafické i terminálové rozhraní v jednom programu.".into(),
        String::new(),
        format!("Licence vlastního kódu: {LICENSE}"),
        "Copyright (C) 2026–2027 přispěvatelé Nexus FM".into(),
        "Program můžeš šířit a upravovat podle GPL verze 3.".into(),
        "Program je poskytován bez záruky.".into(),
        "Úplné podmínky jsou v souboru LICENSE.".into(),
        String::new(),
        "Použité knihovny a fonty mají vlastní licence.".into(),
        "Jejich texty a přehled najdeš ve složce notices/.".into(),
        "Návod: README.md · docs/UZIVATELSKA-PRIRUCKA.md".into(),
        "Aktualizace: F11 → Aktualizace · Historie: CHANGELOG.md".into(),
        "Vytvořeno s pomocí AI.".into(),
    ]
    .into()
}
