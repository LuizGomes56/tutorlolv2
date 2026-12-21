//! Names in every language the game client uses resolve to their id, as the
//! aliases of the build script read them from Riot's data for each language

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
fn unknown_names_resolve_to_nothing() {
    assert_eq!(ItemId::from_name("Nashor"), None);
    assert_eq!(RuneId::from_name("Electro"), None);
}
