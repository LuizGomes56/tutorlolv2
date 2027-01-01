use math::{ItemId, RuneId, bitset::BitSet, libgen::globals::DamageFns, model::DamageKind};
use strum::{EnumCount, VariantArray};
use types::{AttackType, Ctx};

/// The build script writes `DAMAGING` and `MAX_DAMAGING` as bitset words. Only the
/// entities in the first have damage functions
#[test]
fn only_damaging_items_have_damage_functions() {
    for &item in ItemId::VARIANTS {
        assert_eq!(
            item.deals_damage(),
            item.data().damage.is_some(),
            "{item:?}"
        );
        assert!(item.deals_damage() || !item.deals_max_damage(), "{item:?}");
    }

    assert!(ItemId::KrakenSlayer.deals_damage() && ItemId::KrakenSlayer.deals_max_damage());
    assert!(ItemId::NashorsTooth.deals_damage() && !ItemId::NashorsTooth.deals_max_damage());
    assert!(!ItemId::Dagger.deals_damage() && !ItemId::Dagger.deals_max_damage());
}

#[test]
fn only_damaging_runes_have_damage_functions() {
    for &rune in RuneId::VARIANTS {
        assert_eq!(
            rune.deals_damage(),
            rune.data().damage.is_some(),
            "{rune:?}"
        );
        assert!(rune.deals_damage() || !rune.deals_max_damage(), "{rune:?}");
    }

    assert!(RuneId::Electrocute.deals_damage());
    assert!(!RuneId::Conqueror.deals_damage());
}

/// The bit sets agree with what the formulas return: an entity without a maximum has
/// `zero` as its function
#[test]
fn maximums_are_the_ones_with_a_formula() {
    let ctx = Ctx::default();
    let has_max = |fns: Option<&DamageFns>| {
        fns.is_some_and(|fns| {
            [AttackType::Melee, AttackType::Ranged]
                .iter()
                .any(|&attack_type| fns.of(attack_type)[1](&ctx) != 0.0)
        })
    };

    for &item in ItemId::VARIANTS {
        if has_max(item.data().damage) {
            assert!(item.deals_max_damage(), "{item:?}");
        }
    }

    for &rune in RuneId::VARIANTS {
        if has_max(rune.data().damage) {
            assert!(rune.deals_max_damage(), "{rune:?}");
        }
    }
}

/// Most items and runes deal no damage, so the functions are behind a pointer
#[test]
#[cfg(target_pointer_width = "64")]
fn damage_functions_take_one_pointer() {
    assert_eq!(size_of::<Option<&DamageFns>>(), size_of::<usize>());
    assert!(
        size_of::<math::Item>() <= 120,
        "{}",
        size_of::<math::Item>()
    );
    assert!(size_of::<math::Rune>() <= 48, "{}", size_of::<math::Rune>());
}

/// A bit set doesn't know whose positions it holds
#[test]
#[should_panic]
fn positions_of_no_variant_are_rejected() {
    let mut bitset = BitSet::EMPTY;
    bitset.insert_const(RuneId::COUNT as _);

    DamageKind::<RuneId>::kind(&bitset, AttackType::Melee);
}
