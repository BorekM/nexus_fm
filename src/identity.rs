//! Public identity. Persisted storage identifiers remain backward compatible.
pub const NAME: &str = "N+1 FM";
pub const WORDMARK: &str = "N+1FM";
pub const FULL_NAME: &str = "N+1 File Manager";
pub const PRONUNCIATION: &str = "En plus jedna ef em";
pub const COMMAND: &str = "n1fm";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const LICENSE: &str = env!("CARGO_PKG_LICENSE");
pub const ABOUT_KEY: &str = "Alt+F1";

pub fn about() -> Vec<String> {
    [
        format!("{NAME} {VERSION}"),
        FULL_NAME.into(),
        crate::i18n::format!(
            "Výslovnost: {PRONUNCIATION}",
            "Pronunciation: {PRONUNCIATION}"
        ),
        crate::i18n::text("Správce souborů pro Windows a Linux").into(),
        crate::i18n::text("Grafické i terminálové rozhraní v jednom programu.").into(),
        String::new(),
        crate::i18n::format!(
            "Licence vlastního kódu: {LICENSE}",
            "License for original code: {LICENSE}"
        ),
        crate::i18n::text("Copyright (C) 2026–2027 přispěvatelé N+1 FM").into(),
        crate::i18n::text("Program můžeš šířit a upravovat podle GPL verze 3.").into(),
        crate::i18n::text("Program je poskytován bez záruky.").into(),
        crate::i18n::text("Úplné podmínky jsou v souboru LICENSE.").into(),
        String::new(),
        crate::i18n::text("Použité knihovny a fonty mají vlastní licence.").into(),
        crate::i18n::text("Jejich texty a přehled najdeš ve složce notices/.").into(),
        crate::i18n::text("Návod: README.cs.md · docs/UZIVATELSKA-PRIRUCKA.md").into(),
        crate::i18n::text("Aktualizace: F11 → Aktualizace · Historie: CHANGELOG.cs.md").into(),
        crate::i18n::text("Vytvořeno s pomocí AI.").into(),
    ]
    .into()
}
