//! Texts in the player's language (`docs/DESIGN.md`, "Text";
//! `TRANSLATING.md`).
//!
//! The catalogs are Project Fluent files, `data/locale/<set>/<language>/sre.ftl`,
//! embedded in the program by `i18n-embed`. Code gets a text with the
//! [`t!`](crate::t) macro, which checks at compile time that the message
//! exists and takes the arguments given. The language follows the user's
//! locale; English, the text set's fallback, fills any message a
//! translation lacks.

use std::sync::LazyLock;

use i18n_embed::fluent::{FluentLanguageLoader, fluent_language_loader};
use i18n_embed::{DesktopLanguageRequester, LanguageLoader};
use rust_embed::RustEmbed;

use crate::format::{color, group_thousands};

/// The catalogs of the text set chosen at build time: Amit Patel's wording,
/// or ours with the `rewritten-text` feature.
#[derive(RustEmbed)]
#[cfg_attr(not(feature = "rewritten-text"), folder = "../../data/locale/original")]
#[cfg_attr(feature = "rewritten-text", folder = "../../data/locale/rewritten")]
struct Localizations;

/// The text set built in.
pub const TEXT_SET: &str = if cfg!(feature = "rewritten-text") {
    "rewritten"
} else {
    "original"
};

static LOADER: LazyLock<FluentLanguageLoader> = LazyLock::new(|| {
    let loader: FluentLanguageLoader = fluent_language_loader!();
    loader
        .load_fallback_language(&Localizations)
        .expect("the English catalog is embedded");
    configure(&loader);
    loader
});

/// The loader the [`t!`](crate::t) macro reads from: English until
/// [`init`] picks the user's languages.
pub fn loader() -> &'static FluentLanguageLoader {
    &LOADER
}

/// Selects the user's languages (`LANGUAGE`, `LC_ALL`, `LC_MESSAGES`,
/// `LANG`), best first; English fills the gaps.
pub fn init() {
    select(&DesktopLanguageRequester::requested_languages());
}

/// Selects the given languages, best first (tests, a language option).
pub fn select(languages: &[unic_langid::LanguageIdentifier]) {
    // A language without a catalog is skipped; English is always loaded.
    let _ = i18n_embed::select(loader(), &Localizations, languages);
    configure(loader());
}

/// The languages with a catalog in the built-in text set.
pub fn available() -> Vec<unic_langid::LanguageIdentifier> {
    loader()
        .available_languages(&Localizations)
        .unwrap_or_default()
}

fn configure(loader: &FluentLanguageLoader) {
    // Unicode isolation marks around arguments would show up in a terminal.
    loader.set_use_isolating(false);
    loader.with_bundles_mut(|bundle| bundle.set_formatter(Some(format_value)));
}

/// Numbers in texts are highlighted, with thousands separators from 10,000
/// up, as on the original's screens. Strings are left as given: callers
/// highlight names with [`name`].
fn format_value(
    value: &fluent_bundle::FluentValue,
    _: &intl_memoizer::concurrent::IntlLangMemoizer,
) -> Option<String> {
    match value {
        fluent_bundle::FluentValue::Number(number) => Some(format!(
            "{}{}{}",
            color::NUMBER,
            group_thousands(number.value as i64),
            color::NORMAL
        )),
        _ => None,
    }
}

/// A name (empire, galaxy, player) highlighted for a text argument.
pub fn name(text: &str) -> String {
    format!("{}{text}{}", color::NAME, color::NORMAL)
}

/// A text by message id, checked at compile time against the English
/// catalog: `t!("ui-yes")`, `t!("production-taxes", credits = 2760)`.
///
/// A crate using it needs an `i18n.toml` like `crates/sre-ui/i18n.toml`.
#[macro_export]
macro_rules! t {
    ($($args:tt)*) => {
        $crate::i18n::__fl!($crate::i18n::loader(), $($args)*)
    };
}

#[doc(hidden)]
pub use i18n_embed_fl::fl as __fl;

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeMap, BTreeSet};
    use std::path::{Path, PathBuf};

    use fluent_syntax::ast;

    #[test]
    fn english_texts_with_arguments() {
        assert_eq!(crate::t!("ui-yes"), "Yes");
        assert_eq!(
            strip(&crate::t!("ui-range", min = 0, max = 25_000, default = 20)),
            "  [0 to 25,000, Enter=20]"
        );
        assert_eq!(
            crate::t!(
                "lock-busy",
                player = name("alice"),
                galaxy = name("Andromeda"),
                since = "21:40"
            ),
            format!(
                "{}alice{n} is playing {}Andromeda{n} since 21:40.",
                color::NAME,
                color::NAME,
                n = color::NORMAL
            )
        );
    }

    #[test]
    fn numbers_are_highlighted_and_grouped_from_10000() {
        let small = crate::t!("production-taxes", credits = 2760);
        assert!(small.contains(&format!("{}2760{}", color::NUMBER, color::NORMAL)));
        assert!(strip(&crate::t!("production-taxes", credits = 10_488)).contains(" 10,488 "));
    }

    #[test]
    fn plurals_follow_the_count() {
        assert_eq!(crate::t!("unit-soldier", count = 1), "soldier");
        assert_eq!(crate::t!("unit-soldier", count = 0), "soldiers");
        assert_eq!(
            strip(&crate::t!("status-protection-left", turns = 1)),
            "You have 1 turn of protection left."
        );
        assert_eq!(
            strip(&crate::t!("status-protection-left", turns = 12)),
            "You have 12 turns of protection left."
        );
    }

    #[test]
    fn spaces_at_the_ends_are_kept() {
        assert_eq!(crate::t!("list-pair"), " and ");
        assert_eq!(crate::t!("list-separator"), ", ");
    }

    #[test]
    fn english_is_available() {
        assert!(available().iter().any(|l| l.language.as_str() == "en"));
    }

    fn strip(text: &str) -> String {
        crate::terminal::ScriptedTerm::strip_colors(text)
    }

    /// Each message of a catalog and the variables it uses.
    fn messages(path: &Path) -> BTreeMap<String, BTreeSet<String>> {
        let source = std::fs::read_to_string(path).unwrap();
        let resource = fluent_syntax::parser::parse(source.as_str())
            .unwrap_or_else(|(_, errors)| panic!("{}: {errors:?}", path.display()));
        let mut out = BTreeMap::new();
        for entry in resource.body {
            if let ast::Entry::Message(message) = entry {
                let mut vars = BTreeSet::new();
                if let Some(pattern) = &message.value {
                    pattern_vars(pattern, &mut vars);
                }
                out.insert(message.id.name.to_string(), vars);
            }
        }
        out
    }

    fn pattern_vars(pattern: &ast::Pattern<&str>, vars: &mut BTreeSet<String>) {
        for element in &pattern.elements {
            if let ast::PatternElement::Placeable { expression } = element {
                expression_vars(expression, vars);
            }
        }
    }

    fn expression_vars(expression: &ast::Expression<&str>, vars: &mut BTreeSet<String>) {
        match expression {
            ast::Expression::Select { selector, variants } => {
                inline_vars(selector, vars);
                for variant in variants {
                    pattern_vars(&variant.value, vars);
                }
            }
            ast::Expression::Inline(inline) => inline_vars(inline, vars),
        }
    }

    fn inline_vars(inline: &ast::InlineExpression<&str>, vars: &mut BTreeSet<String>) {
        match inline {
            ast::InlineExpression::VariableReference { id } => {
                vars.insert(id.name.to_string());
            }
            ast::InlineExpression::Placeable { expression } => expression_vars(expression, vars),
            _ => {}
        }
    }

    fn catalogs() -> Vec<PathBuf> {
        let locale = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/locale");
        let mut paths = Vec::new();
        for set in ["original", "rewritten"] {
            for language in std::fs::read_dir(locale.join(set)).unwrap() {
                let path = language.unwrap().path().join("sre.ftl");
                if path.exists() {
                    paths.push(path);
                }
            }
        }
        paths.sort();
        paths
    }

    /// Both text sets have the same messages; every other catalog (a
    /// translation, or the rewritten set) has no message and no variable
    /// that the original English catalog lacks. A translation may leave
    /// messages out (English fills them) or not use a variable.
    #[test]
    fn catalogs_agree_with_the_english_original() {
        let locale = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/locale");
        let english = messages(&locale.join("original/en/sre.ftl"));
        let rewritten = messages(&locale.join("rewritten/en/sre.ftl"));
        assert_eq!(
            rewritten.keys().collect::<Vec<_>>(),
            english.keys().collect::<Vec<_>>(),
            "the two English catalogs have different messages"
        );
        for path in catalogs() {
            for (id, vars) in messages(&path) {
                let known = english
                    .get(&id)
                    .unwrap_or_else(|| panic!("{}: unknown message {id}", path.display()));
                let unknown: Vec<_> = vars.difference(known).collect();
                assert!(
                    unknown.is_empty(),
                    "{}: {id} uses unknown variables {unknown:?}",
                    path.display()
                );
            }
        }
    }
}
