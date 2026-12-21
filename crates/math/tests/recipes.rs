#![cfg(feature = "yew")]

use math::ItemId;

#[test]
fn item_statics_expose_const_recipe_slices() {
    const COMPONENTS: &[ItemId] = ItemId::BladeOfTheRuinedKing.data().builds_from;
    assert_eq!(
        COMPONENTS,
        &[ItemId::VampiricScepter, ItemId::RecurveBow, ItemId::Pickaxe]
    );

    const REPEATED: &[ItemId] = ItemId::PhantomDancer.data().builds_from;
    assert_eq!(REPEATED, &[ItemId::Dagger, ItemId::Zeal, ItemId::Dagger]);

    assert!(
        ItemId::Dagger
            .builds_into()
            .any(|item| item == ItemId::PhantomDancer)
    );
    // Each upgrade once, though Phantom Dancer builds from two Daggers
    let upgrades = ItemId::Dagger.builds_into().collect::<Vec<_>>();
    assert_eq!(
        upgrades
            .iter()
            .filter(|&&item| item == ItemId::PhantomDancer)
            .count(),
        1
    );

    // The exact reverse of `builds_from`, for every item
    for &item in <ItemId as strum::VariantArray>::VARIANTS {
        for &component in item.builds_from() {
            assert!(component.builds_into().any(|upgrade| upgrade == item));
        }
        for upgrade in item.builds_into() {
            assert!(upgrade.builds_from().contains(&item));
        }
    }
}
