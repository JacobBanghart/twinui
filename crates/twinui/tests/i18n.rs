//! twinui::i18n's engine: plurals (CLDR, and `_zero`), select, default arguments, fallback,
//! and which language a build shows. One test changes the language: it's the process's.

use std::sync::atomic::{AtomicU32, Ordering};

use twinui::i18n::*;
use twinui::platform::{platform_changed, platform_started};

fn catalog() -> &'static Catalog {
    Catalog::build(
        "en",
        &["en"],
        &[
        (
            "ar",
            &[
                ("t:apples_few", "{{count}} apples (few)"),
                ("t:apples_many", "{{count}} apples (many)"),
                ("t:apples_one", "one apple"),
                ("t:apples_other", "{{count}} apples (other)"),
                ("t:apples_two", "two apples"),
                ("t:apples_zero", "no apples (ar)"),
            ],
        ),
        (
            "en",
            &[
                ("t:apples_one", "{{count}} apple"),
                ("t:apples_other", "{{count}} apples"),
                ("t:apples_zero", "No apples"),
                ("t:call", "Call {{emergencyNumber}}"),
                ("t:empty", "In English"),
                ("t:friend", "{{name}} is a friend"),
                ("t:friend_female", "{{name}} is her friend"),
                ("t:friend_male", "{{name}} is his friend"),
                ("t:hi", "Hi {{ name }}, {{name, uppercase}} {{missing}} {{"),
                    ("t:lines", "One.\nTwo."),
                ("t:only", "Only in English"),
                ("t:pears_one", "{{count}} pear"),
                ("t:pears_other", "{{count}} pears"),
            ],
        ),
        (
            "es",
            &[
                ("t:apples_one", "{{count}} manzana"),
                ("t:apples_other", "{{count}} manzanas"),
                ("t:call", "Llama al {{emergencyNumber}}"),
                ("t:empty", ""),
                ("t:friend", "{{name}} es un amigo"),
                ("t:friend_female", "{{name}} es su amiga"),
                ("t:pears_one", "{{count}} pera"),
                ("t:pears_other", "{{count}} peras"),
            ],
        ),
    ],
    )
}

fn count(key: &str, n: impl IntoArg) -> String {
    format(key, &[("count", arg(&n))])
}

#[test]
fn formats_in_the_language_in_effect() {
    platform_started("/tmp/twinui-i18n".into(), "en-US".into(), false, 0, false);
    assert_eq!(translate("t:only".into()), "t:only", "no catalog: the key");
    install(catalog());
    let start = revision();

    // English plurals (CLDR: one for 1 alone), and `_zero` for 0 in any language.
    assert_eq!(count("t:apples", 1), "1 apple");
    assert_eq!(count("t:apples", 2), "2 apples");
    assert_eq!(count("t:apples", 1.5), "1.5 apples");
    assert_eq!(count("t:apples", 0), "No apples");
    assert_eq!(count("t:pears", 0), "0 pears", "no _zero: CLDR's form");
    assert_eq!(count("t:apples", "1"), "1 apple", "a count in words is read as a number");
    assert_eq!(format("t:hi", &[("name", arg("Ada"))]), "Hi Ada, Ada {{missing}} {{");

    // Select by context, with the plain message where a context has no variant.
    let friend = |context: &str| format("t:friend", &[("name", arg("Sam")), ("context", arg(context))]);
    assert_eq!(friend("male"), "Sam is his friend");
    assert_eq!(friend("other"), "Sam is a friend");

    // A default argument, asked each time it's used.
    assert_eq!(format("t:call", &[]), "Call {{emergencyNumber}}");
    default_arg("emergencyNumber", || if language() == "es" { "112".into() } else { "911".into() });
    assert_eq!(format("t:call", &[]), "Call 911");
    assert_eq!(format("t:call", &[("emergencyNumber", arg("999"))]), "Call 999", "given wins");

    // A release build offers what's shipped: a Spanish phone stays in English.
    platform_changed("es-MX".into(), false, 0);
    assert_eq!(language(), "en");
    assert_eq!(languages(), ["en"]);
    assert_eq!(count("t:apples", 1), "1 apple");

    // A debug build offers every locale: the phone's Spanish.
    platform_started("/tmp/twinui-i18n".into(), "es-MX".into(), false, 0, true);
    assert_eq!(language(), "es");
    assert_eq!(locale(), "es-MX", "dates in the phone's own locale");
    assert_eq!(languages(), ["ar", "en", "es"]);
    assert!(revision() > start, "a new language is a new revision");
    assert_eq!(count("t:apples", 1), "1 manzana");
    assert_eq!(count("t:apples", 5), "5 manzanas");
    assert_eq!(count("t:apples", 0), "0 manzanas", "es has no _zero: CLDR's other");
    assert_eq!(count("t:apples", 1_000_000), "1000000 manzanas");
    assert_eq!(format("t:only", &[]), "Only in English", "English where Spanish has none");
    assert_eq!(format("t:empty", &[]), "In English", "or an empty string");
    assert_eq!(format("t:call", &[]), "Llama al 112");
    assert_eq!(format("t:friend", &[("name", arg("Ana")), ("context", arg("female"))]), "Ana es su amiga");
    assert_eq!(format("t:friend", &[("name", arg("Leo")), ("context", arg("male"))]), "Leo es un amigo", "es's plain message, before en's context");
    assert_eq!(format("t:nowhere", &[]), "t:nowhere");

    // CLDR's six forms (Arabic).
    platform_changed("ar-EG".into(), false, 0);
    let forms: Vec<String> = [0, 1, 2, 3, 11, 100].into_iter().map(|n| count("t:apples", n)).collect();
    assert_eq!(forms, ["no apples (ar)", "one apple", "two apples", "3 apples (few)", "11 apples (many)", "100 apples (other)"]);

    // The app's choice over the phone's (no platform to hold it: Rust does).
    let before = revision();
    set_language(Some("en"));
    assert_eq!(language(), "en");
    assert_eq!(locale(), "en");
    assert_eq!(revision(), before + 1);
    set_language(None);
    assert_eq!(language(), "ar");

    // Android's pseudo-locales, in debug builds.
    platform_changed("en-XA".into(), false, 0);
    assert_eq!(format("t:only", &[]), "[Öñlý îñ Éñglîšh]");
    platform_changed("ar-XB".into(), false, 0);
    assert_eq!(format("t:only", &[]), "\u{200F}\u{202E}Only in English\u{202C}\u{200F}");
    assert_eq!(format("t:lines", &[]), "\u{200F}\u{202E}One.\u{202C}\u{200F}\n\u{200F}\u{202E}Two.\u{202C}\u{200F}", "each line");

    // Listeners hear each change, and once when they start listening.
    static HEARD: AtomicU32 = AtomicU32::new(0);
    on_change(|| {
        HEARD.fetch_add(1, Ordering::Relaxed);
    });
    platform_changed("es".into(), false, 0);
    platform_changed("es".into(), false, 0);
    assert_eq!(HEARD.load(Ordering::Relaxed), 2);

    // An app's own translator still wins for static text.
    set_translator(|key| format!("<{key}>"));
    assert_eq!(translate("t:only".into()), "<t:only>");
}

#[test]
fn arguments_show_as_words() {
    assert_eq!(arg(&3_usize).to_string(), "3");
    assert_eq!(arg(&2.5_f64).to_string(), "2.5");
    assert_eq!(arg(&Some("x")).to_string(), "x");
    assert_eq!(arg(&None::<String>).to_string(), "");
    assert_eq!(plural_category("ru", 21.0), "one");
    assert_eq!(plural_category("ru", 5.0), "many");
    assert_eq!(plural_category("pl", 3.0), "few");
    assert_eq!(plural_category("zz", 1.0), "other", "a language CLDR doesn't know");
}
