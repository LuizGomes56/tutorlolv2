//! Names in every language the game client uses resolve to their id, as the
//! aliases of the build script read them from Riot's data for each language. Case,
//! spaces and punctuation don't matter

use math::{ChampionId, ItemId, RuneId};

#[test]
fn champions_resolve_from_localized_names() {
    for name in ["Vex", "薇可丝", "Aurelion Sol", "AurelionSol"] {
        assert!(ChampionId::from_name(name).is_some(), "{name}");
    }
}

#[test]
fn items_resolve_from_localized_names() {
    for name in [
        "Nashor's Tooth",
        "NashorsTooth",
        "Dent de Nashor",
        "Nashors Zahn",
        "Зуб Нашора",
        "纳什之牙",
        "納什之牙",
        "ナッシャー トゥース",
        "내셔의 이빨",
        "سن ناشور",
    ] {
        assert_eq!(
            ItemId::from_name(name),
            Some(ItemId::NashorsTooth),
            "{name}"
        );
    }
}

#[test]
fn runes_resolve_from_localized_names() {
    for name in [
        "Electrocute",
        "Électrocution",
        "Elektrisieren",
        "Sốc Điện",
        "死亡电刑",
    ] {
        assert_eq!(RuneId::from_name(name), Some(RuneId::Electrocute), "{name}");
    }

    for name in ["Conqueror", "Conquérant", "Завоеватель", "정복자"] {
        assert_eq!(RuneId::from_name(name), Some(RuneId::Conqueror), "{name}");
    }
}

#[test]
fn common_spellings_of_a_name_resolve() {
    for name in [
        "Kai'Sa",
        "Kai\u{2019}Sa",
        "kaisa",
        "KAI SA",
        "kai_sa",
        "카이사",
    ] {
        assert_eq!(name.parse(), Ok(ChampionId::Kaisa), "{name}");
    }

    for name in ["nashors tooth", "NASHOR'S TOOTH", "nashor\u{2019}s-tooth"] {
        assert_eq!(name.parse(), Ok(ItemId::NashorsTooth), "{name}");
    }

    for name in ["bf sword", "B.F. Sword", "B. F. Sword"] {
        assert_eq!(name.parse(), Ok(ItemId::BFSword), "{name}");
    }

    for name in ["press the attack", "PRESS-THE-ATTACK", "PressTheAttack"] {
        assert_eq!(name.parse(), Ok(RuneId::PressTheAttack), "{name}");
    }
}

/// Riot writes these with markup: `<rarityLegendary>Tochter des Todes</rarityLegendary>…`
#[test]
fn names_that_riot_formats_resolve_as_the_game_shows_them() {
    for name in ["Tochter des Todes", "Córa Śmierci"] {
        assert_eq!(
            ItemId::from_name(name),
            Some(ItemId::DeathsDaughter),
            "{name}"
        );
    }

    for name in ["Ateş Serbest", "disparar à vontade"] {
        assert_eq!(ItemId::from_name(name), Some(ItemId::FireAtWill), "{name}");
    }
}

#[test]
fn text_without_letters_resolves_to_nothing() {
    for name in ["", " ", "?!", "'"] {
        assert_eq!(ChampionId::from_name(name), None, "{name:?}");
        assert_eq!(ItemId::from_name(name), None, "{name:?}");
        assert_eq!(RuneId::from_name(name), None, "{name:?}");
    }
}

#[test]
fn unknown_names_resolve_to_nothing() {
    assert_eq!(ItemId::from_name(&"Nashor's Tooth".repeat(100)), None);
    assert_eq!(ItemId::from_name("Nashor"), None);
    assert_eq!(RuneId::from_name("Electro"), None);
}
