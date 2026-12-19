use math::{ItemId, RuneId};
use strum::VariantArray;

/// The build script writes `DAMAGING` as bitset words. Each entity must be in it
/// exactly when its data says it deals damage
#[test]
fn item_damaging_matches_item_data() {
    for &item in ItemId::VARIANTS {
        assert_eq!(
            ItemId::DAMAGING.contains_const(item as u32),
            item.deals_damage(),
            "{item:?}",
        );
    }
}

#[test]
fn rune_damaging_matches_rune_data() {
    for &rune in RuneId::VARIANTS {
        assert_eq!(
            RuneId::DAMAGING.contains_const(rune as u32),
            rune.data().deals_damage.contains(&true),
            "{rune:?}",
        );
    }
}
