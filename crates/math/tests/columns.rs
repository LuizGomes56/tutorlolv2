use math::model::{AbilityLevels, Column, ColumnFilter, ColumnSet};
use math::{AbilityId, AbilityName, ItemId};
use strum::IntoEnumIterator;

const LEVELS: AbilityLevels = AbilityLevels {
    q: 1,
    w: 0,
    e: 3,
    r: 0,
};

#[test]
fn attacks_follow_the_crit_chance() {
    let none = ColumnFilter::new(0.0, LEVELS);
    let some = ColumnFilter::new(40.0, LEVELS);
    let all = ColumnFilter::new(100.0, LEVELS);

    assert!(none.shows(Column::BasicAttack) && !none.shows(Column::CriticalStrike));
    assert!(some.shows(Column::BasicAttack) && some.shows(Column::CriticalStrike));
    assert!(!all.shows(Column::BasicAttack) && all.shows(Column::CriticalStrike));

    let certain = ColumnFilter::new(ColumnFilter::CERTAIN_CRIT_CHANCE, LEVELS);
    assert!(!certain.shows(Column::BasicAttack));
    // On-hits happen at every chance
    assert!(none.shows(Column::Onhit) && all.shows(Column::Onhit));
}

#[test]
fn abilities_at_level_zero_are_hidden_but_not_the_passive() {
    let filter = ColumnFilter::new(0.0, LEVELS);
    let shows = |ability| filter.shows(Column::Ability(ability));

    assert!(shows(AbilityId::P(AbilityName::Void)));
    assert!(shows(AbilityId::Q(AbilityName::_1)));
    assert!(!shows(AbilityId::W(AbilityName::_1)));
    assert!(shows(AbilityId::E(AbilityName::Max)));
    assert!(!shows(AbilityId::R(AbilityName::Mega)));
}

#[test]
fn unknown_levels_and_crit_show_everything_but_the_hidden() {
    let hidden = ColumnSet::from_iter([Column::Item(ItemId::NashorsTooth), Column::CriticalStrike]);
    let filter = ColumnFilter::default().with_hidden(hidden);

    assert!(filter.shows(Column::BasicAttack));
    assert!(filter.shows(Column::Ability(AbilityId::R(AbilityName::_1))));
    assert!(!filter.shows(Column::CriticalStrike));
    assert!(!filter.shows(Column::Item(ItemId::NashorsTooth)));
    assert!(filter.shows(Column::Item(ItemId::LichBane)));
}

#[test]
fn every_column_has_its_own_index() {
    use strum::VariantArray;

    let mut columns = vec![Column::BasicAttack, Column::CriticalStrike, Column::Onhit];

    for name in AbilityName::iter() {
        columns.extend(
            [
                AbilityId::P(name),
                AbilityId::Q(name),
                AbilityId::W(name),
                AbilityId::E(name),
                AbilityId::R(name),
            ]
            .map(Column::Ability),
        );
    }

    columns.extend(ItemId::VARIANTS.iter().map(|&item| Column::Item(item)));
    columns.extend(
        math::RuneId::VARIANTS
            .iter()
            .map(|&rune| Column::Rune(rune)),
    );

    assert_eq!(columns.len(), Column::COUNT);

    let mut set = ColumnSet::EMPTY;

    for &column in &columns {
        assert_eq!(Column::from_index(column.index()), Some(column));
        assert!(set.insert(column), "{column:?} shares an index");
    }

    assert_eq!(set.len(), Column::COUNT);
    assert_eq!(Column::from_index(Column::COUNT as u32), None);
}

// Encodes with bincode, which only the workspace turns on for `math`
#[cfg(feature = "bincode")]
#[test]
fn column_sets_save_like_btree_sets() {
    use std::collections::BTreeSet;

    let columns = [
        Column::Rune(math::RuneId::Electrocute),
        Column::Onhit,
        Column::Ability(AbilityId::Q(AbilityName::_2)),
        Column::Item(ItemId::NashorsTooth),
        Column::Ability(AbilityId::R(AbilityName::_1)),
    ];
    let config = bincode::config::standard();
    let set = ColumnSet::from_iter(columns);
    let bytes = bincode::encode_to_vec(set, config).unwrap();

    // Records saved before `ColumnSet` still load
    assert_eq!(
        bytes,
        bincode::encode_to_vec(BTreeSet::from(columns), config).unwrap()
    );

    let (decoded, _) = bincode::decode_from_slice::<ColumnSet, _>(&bytes, config).unwrap();

    assert_eq!(decoded, set);
    assert_eq!(
        decoded.iter().collect::<BTreeSet<_>>(),
        BTreeSet::from(columns)
    );
}
