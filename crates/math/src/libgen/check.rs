use strum::{EnumCount, VariantArray};

/// Damage reductions of [`types::Ctx`] can't read the wiki from its
/// crate, so they're checked against the values extracted by the generators
const _: () = {
    use {crate::libgen::items::*, types::Ctx};

    const fn same(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-6
    }

    assert!(
        same(
            Ctx::STEEL_CAPS_PROTECTION,
            1.0 - plated_steelcaps::PLATING_REDUCTION
        ),
        "Ctx::STEEL_CAPS_PROTECTION differs from Plated Steelcaps in the wiki"
    );

    assert!(
        same(
            Ctx::STEEL_CAPS_PROTECTION,
            1.0 - armored_advance::PLATING_REDUCTION
        ),
        "Ctx::STEEL_CAPS_PROTECTION differs from Armored Advance in the wiki"
    );

    assert!(
        same(
            Ctx::steel_caps_protection(types::MapMode::Arena),
            1.0 - plated_steelcaps::plating_reduction(types::MapMode::Arena)
        ),
        "Ctx::STEEL_CAPS_PROTECTION_ARENA differs from Plated Steelcaps in the wiki"
    );

    assert!(
        same(
            Ctx::RANDUIN_CRIT_PROTECTION,
            1.0 - randuins_omen::RESILIENCE_REDUCTION
        ),
        "Ctx::RANDUIN_CRIT_PROTECTION differs from Randuin's Omen in the wiki"
    );

    assert!(
        same(
            Ctx::ROCKSOLID_PROTECTION,
            1.0 - wardens_mail::ROCK_SOLID_MAX_REDUCTION
        ),
        "Ctx::ROCKSOLID_PROTECTION differs from Warden's Mail in the wiki"
    );

    assert!(
        same(
            Ctx::ROCKSOLID_FLAT_REDUCTION,
            wardens_mail::ROCK_SOLID_FLAT_REDUCTION
        ),
        "Ctx::ROCKSOLID_FLAT_REDUCTION differs from Warden's Mail in the wiki"
    );
};

/// Stats that [`types::GameMap`] grants can't read the wiki from its crate either
const _: () = {
    use {crate::libgen::rules::aram_mayhem::*, types::GameMap};

    const fn same(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-6
    }

    const fn same_range(a: [f32; 2], b: [f32; 2]) -> bool {
        same(a[0], b[0]) && same(a[1], b[1])
    }

    assert!(
        same_range(GameMap::ARAM_MAYHEM_MELEE_BASE_HEALTH, MELEE_BASE_HEALTH),
        "GameMap::ARAM_MAYHEM_MELEE_BASE_HEALTH differs from ARAM: Mayhem in the wiki"
    );

    assert!(
        same_range(GameMap::ARAM_MAYHEM_RANGED_BASE_HEALTH, RANGED_BASE_HEALTH),
        "GameMap::ARAM_MAYHEM_RANGED_BASE_HEALTH differs from ARAM: Mayhem in the wiki"
    );

    assert!(
        same(
            GameMap::ARAM_MAYHEM_MELEE_BONUS_RESISTS,
            MELEE_BONUS_RESISTS
        ),
        "GameMap::ARAM_MAYHEM_MELEE_BONUS_RESISTS differs from ARAM: Mayhem in the wiki"
    );

    assert!(
        same_range(
            GameMap::ARAM_MAYHEM_RANGED_BONUS_RESISTS,
            RANGED_BONUS_RESISTS
        ),
        "GameMap::ARAM_MAYHEM_RANGED_BONUS_RESISTS differs from ARAM: Mayhem in the wiki"
    );
};

#[cfg(feature = "engine")]
const _: () = {
    let mut i = 0;

    while i < crate::ChampionId::COUNT {
        let champion = crate::ChampionId::DATA[i];
        assert!(champion.metadata.len() == champion.closures.len());
        assert!(champion.buffs.len() == champion.buff_closures.len());
        i += 1;
    }
};

#[cfg(feature = "yew")]
const _: () = {
    use {crate::ChampionId, types::ComboElement};

    let mut i = 0;

    while i < ChampionId::COUNT {
        let champion_id = ChampionId::VARIANTS[i];
        let merge_data = champion_id.merge_data();
        let combos = champion_id.combos();
        let len = champion_id.number_of_abilities();

        assert!(len == champion_id.number_of_abilities());
        assert!(len == champion_id.identifiers().len());

        let mut j = 0;

        while j < merge_data.len() {
            let m = &merge_data[j];

            assert!((m.min as usize) < len);
            assert!((m.max as usize) < len);
            assert!(m.min < m.max);

            if j + 1 < merge_data.len() {
                let a = &merge_data[j];
                let b = &merge_data[j + 1];
                assert!(a.max < b.max);
            }

            j += 1;
        }

        let mut k = 0;

        while k < combos.len() {
            let combo = combos[k];
            let mut l = 0;

            while l < combo.len() {
                let element = combo[l];

                if let ComboElement::Ability(ability_id) = element {
                    let buffs = champion_id.buffs();
                    let mut is_buff = false;
                    let mut b = 0;

                    while b < buffs.len() {
                        is_buff |= buffs[b].const_eq(ability_id);
                        b += 1;
                    }

                    assert!(is_buff || champion_id.index_of_ability(ability_id).is_some());
                }

                l += 1;
            }

            k += 1;
        }

        i += 1;
    }
};

const _: () = {
    use crate::{ItemId, RuneId};

    let mut i = 0;

    while i < ItemId::COUNT {
        let item = ItemId::VARIANTS[i];

        if item.deals_max_damage() {
            assert!(item.deals_damage());
        }

        i += 1;
    }

    let mut j = 0;

    while j < RuneId::COUNT {
        let rune = RuneId::VARIANTS[j];

        if rune.deals_max_damage() {
            assert!(rune.deals_damage());
        }

        j += 1;
    }
};
