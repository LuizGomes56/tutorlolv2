//! Riot gives an item one id per game mode, as 3078 and 223078 for Trinity Force. All of
//! them resolve to its only variant, since what changes on a mode is in its formulas

use math::{GameMap, ItemId, StatName};
use std::collections::{BTreeMap, HashSet};
use strum::VariantArray;

#[track_caller]
fn same(item: ItemId, ids: &[u32]) {
    for &id in ids {
        assert_eq!(ItemId::from_riot_id(id), Some(item), "{id}");
    }
}

#[test]
fn every_item_has_one_variant_and_its_own_id() {
    let mut names = HashSet::new();

    for &item in ItemId::VARIANTS {
        assert_eq!(ItemId::from_riot_id(item.riot_id()), Some(item), "{item:?}");
        assert!(names.insert(item.name()), "{item:?} is listed twice");
    }
}

#[test]
fn copies_of_other_modes_are_the_same_item() {
    same(ItemId::TrinityForce, &[3078, 223078, 773078]);
    // The one ARAM games send
    same(ItemId::Hubris, &[6697, 126697]);
    same(ItemId::Trailblazer, &[3002, 223002, 323002]);
    same(ItemId::AegisOfTheLegion, &[3105, 223105, 773105]);
}

#[test]
fn renamed_copies_are_the_same_item() {
    // `Liandry's Anguish`, `Navori Flickerblades` and `The Black Cleaver`
    same(ItemId::LiandrysTorment, &[6653, 226653]);
    same(ItemId::NavoriFlickerblade, &[6675, 226675]);
    same(ItemId::BlackCleaver, &[3071, 223071, 773071]);
}

#[test]
fn the_same_name_with_other_digits_is_the_same_item() {
    same(ItemId::DemonicEmbrace, &[4637, 224637, 444637]);
    same(ItemId::OverlordsBloodmail, &[2501, 447111]);
    // Several of the quests and turret items share a name
    same(ItemId::JungleQuestReward, &[1205, 1209, 1210, 1211]);
    same(ItemId::BlackSpear, &[3599, 3600]);
}

#[test]
fn different_items_with_the_same_digits_stay_apart() {
    same(ItemId::KnightsVow, &[3109, 223109]);
    same(ItemId::MadredsBloodrazor, &[773109]);
    same(ItemId::GunmetalGreaves, &[3172]);
    same(ItemId::Zephyr, &[223172, 663172, 773172]);
}

#[test]
fn unknown_ids_resolve_to_nothing() {
    // The wiki gives 9999 and 999999 to the items whose id it doesn't know
    for id in [0, 2008, 9999, 999_999, 220_999, u32::MAX] {
        assert_eq!(ItemId::from_riot_id(id), None, "{id}");
    }

    same(ItemId::AnvilVoucher, &[220_008]);
    same(ItemId::VeigarsTalismanOfAscension, &[663_064]);
}

/// One variant holds the stats of every mode, see [`ItemId::stats_on`]
#[test]
fn stats_depend_on_the_map() {
    let stat = |item: ItemId, map, stat| {
        let stats = item.stats_on(map).iter();
        stats.clone().find(|(name, _)| *name == stat).map(|s| s.1)
    };

    // Only Riot's data has these: 3430 and 123430, 3083 and 443083
    let rite = |map| stat(ItemId::RiteOfRuin, map, StatName::AbilityPower);
    assert_eq!(rite(GameMap::Arena), Some(50));
    assert_eq!(rite(GameMap::Aram), Some(55));
    assert_eq!(rite(GameMap::AramMayhem), Some(55));

    let warmog = |map| stat(ItemId::WarmogsArmor, map, StatName::Health);
    assert_eq!(warmog(GameMap::SummonersRift), Some(1000));
    assert_eq!(warmog(GameMap::Aram), Some(1000));
    assert_eq!(warmog(GameMap::Arena), Some(1100));

    // 6701 is no longer on sale, and 226701 is
    let opportunity = |map| stat(ItemId::Opportunity, map, StatName::AttackDamage);
    assert_eq!(ItemId::Opportunity.riot_id(), 6701);
    assert_eq!(opportunity(GameMap::SummonersRift), Some(55));
    assert_eq!(opportunity(GameMap::Arena), Some(50));

    // The classic copy, 773105, has 20
    let aegis = ItemId::AegisOfTheLegion;
    assert_eq!(aegis.riot_id(), 3105);
    assert_eq!(stat(aegis, GameMap::Aram, StatName::Armor), Some(25));

    // 4% isn't 4
    let speed = |name| stat(ItemId::Trailblazer, GameMap::SummonersRift, name);
    assert_eq!(speed(StatName::MoveSpeedPercent), Some(4));
    assert_eq!(speed(StatName::MoveSpeed), None);
}

/// Live games send these ids: an unknown one would drop the item of an enemy
#[test]
fn every_item_of_riot_is_known() {
    #[derive(serde::Deserialize)]
    struct Item {
        name: String,
    }

    #[derive(serde::Deserialize)]
    struct Items {
        data: BTreeMap<u32, Item>,
    }

    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../cache/riot/items.json");
    let Items { data } = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let unknown = data
        .iter()
        .filter(|(id, item)| !item.name.is_empty() && ItemId::from_riot_id(**id).is_none())
        .map(|(id, item)| (id, &item.name))
        .collect::<Vec<_>>();

    assert!(data.len() > 800);
    assert!(unknown.is_empty(), "{unknown:?}");

    // Its name leads to the same item as its id. Riot has three `Reinforced Armor`, of
    // which the wiki names the one of the base turrets apart
    let renamed = data
        .iter()
        .filter(|(id, item)| {
            let named = ItemId::from_name(&item.name);
            named.is_some() && named != ItemId::from_riot_id(**id)
        })
        .map(|(id, _)| *id)
        .collect::<Vec<_>>();

    assert_eq!(renamed, [1506]);
}
