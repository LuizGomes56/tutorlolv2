use types::NameKey;

fn name_key(name: &str) -> String {
    NameKey::<64>::new(name).unwrap().as_str().into()
}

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
        "GROẞES SCHWERT",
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

/// No stored name is longer than the buffer, so a longer key can't be one of them
#[test]
fn a_key_that_does_not_fit_is_none() {
    let key = |name| NameKey::<5>::new(name).map(|key| key.as_str().to_owned());

    assert_eq!(key("Kai'Sa!?").as_deref(), Some("kaisa"));
    assert_eq!(key("Kaisa1"), None);
    // 3 bytes each, the second one doesn't fit
    assert_eq!(key("薇"), Some("薇".into()));
    assert_eq!(key("薇可"), None);
}

#[test]
fn every_character_has_one_key() {
    for c in (0..=u32::from(char::MAX)).filter_map(char::from_u32) {
        let name = c.to_string();
        let key = name_key(&name);

        assert!(key.chars().all(char::is_alphanumeric), "{c:?}");
        assert_eq!(
            key.is_empty(),
            !name.to_uppercase().contains(char::is_alphanumeric),
            "{c:?}"
        );
        assert_eq!(name_key(&name.to_uppercase()), key, "{c:?}");
        assert_eq!(name_key(&name.to_lowercase()), key, "{c:?}");
        // `from_name` looks a name up as it is before converting it
        assert_eq!(name_key(&key), key, "{c:?}");
    }
}
