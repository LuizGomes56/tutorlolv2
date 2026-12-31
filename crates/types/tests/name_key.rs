use types::name_key;

#[track_caller]
fn same(key: &str, spellings: &[&str]) {
    for spelling in spellings {
        assert_eq!(name_key(spelling), key, "{spelling}");
    }
}

#[test]
fn case_spaces_and_punctuation_do_not_matter() {
    same(
        "kaisa",
        &[
            "Kai'Sa", "Kai’Sa", "KaiSa", "kaisa", "KAI_SA", "kai-sa", " Kai Sa ",
        ],
    );
    same("bfsword", &["B. F. Sword", "BF Sword", "b.f.sword"]);
    same("nunuwillump", &["Nunu & Willump", "nunu willump"]);
}

/// Some letters change more than their case: `İ`, `ı`, `ß` and the final `ς`
#[test]
fn uppercase_spellings_match_in_every_alphabet() {
    for name in [
        "Kılıç",
        "İnfaz",
        "Großes Schwert",
        "Ξίφος",
        "Зуб Нашора",
        "Électrocution",
        "Sốc Điện",
    ] {
        assert_eq!(name_key(&name.to_uppercase()), name_key(name), "{name}");
        assert_eq!(name_key(&name.to_lowercase()), name_key(name), "{name}");
    }
}

#[test]
fn letters_of_every_language_are_kept() {
    same("薇可丝", &["薇可丝"]);
    same(
        "ナッシャートゥース",
        &["ナッシャー トゥース", "ナッシャー・トゥース"],
    );
    same("내셔의이빨", &["내셔의 이빨"]);
    same("سنناشور", &["سن ناشور"]);
    // Accents tell names apart, so they stay
    assert_ne!(name_key("Électrocution"), name_key("Electrocution"));
}

#[test]
fn digits_are_kept_and_punctuation_alone_is_empty() {
    same("poro2", &["Poro #2"]);
    same("", &["", "  ", "?!", "・"]);
}
