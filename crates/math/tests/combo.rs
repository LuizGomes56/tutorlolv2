#![cfg(feature = "engine")]

use core::num::NonZeroU8;
use math::{
    AbilityId, AbilityName, AttackRole, Attrs, ChampionId, ItemId, Trigger,
    combo::{ComboError, MAX_COMBO_STEPS},
    model::*,
    realtime::{RealtimeBuilder, RealtimeError, realtime},
    riot::*,
};

fn game(champion: &'static str, items: &[ItemId]) -> RiotRealtime<'static> {
    let mut stats = RiotChampionStats::default();
    stats.attack_damage = 200.0;
    stats.ability_power = 100.0;
    stats.armor = 120.0;
    stats.magic_resist = 80.0;
    stats.max_health = 2000.0;
    stats.current_health = 2000.0;
    stats.attack_speed = 1.0;
    stats.crit_damage = 175.0;
    stats.armor_penetration_percent = 1.0;
    stats.magic_penetration_percent = 1.0;

    let player = |name, id, team, items| {
        let mut player = RiotAllPlayers::new(name, id, team, NonZeroU8::new(18).unwrap());
        player.position = "TOP";
        player.items = items;
        player
    };
    let items = items
        .iter()
        .map(|item| RiotItems::new(item.riot_id()))
        .collect();
    let active = RiotActivePlayer::new(
        "self",
        NonZeroU8::new(18).unwrap(),
        RiotAbilities::from_levels(AbilityLevels {
            q: 5,
            w: 5,
            e: 5,
            r: 3,
        }),
        stats,
    );

    RiotRealtime::new(
        active,
        Box::new([
            player(champion, "self", "ORDER", items),
            player("Aatrox", "enemy", "CHAOS", Box::new([])),
        ]),
        RiotRealtimeGameData::new(1800.0, 11),
    )
}

fn combo_of<'a>(out: &'a Realtime) -> ComboRow<'a> {
    out.damages.combo(0).expect("the table has combo columns")
}

#[test]
fn test_bork_damage() {
    let bork = ItemId::BladeOfTheRuinedKing;
    let input = game("Lux", &[bork]);

    for i in 1..10 {
        let result = with_combo(&input, &vec![ComboStep::Attack; i]).unwrap();

        let row = result.damages.combo(0).unwrap();
        let ctx = result.enemy_damages(0).ctx;

        let m = ctx.physical_multiplier();
        let h = ctx.enemy_max_health;
        let ad = ctx.attack_damage;
        let s = 0.06;

        let modifier = (1.0 - s * m).powi(i as i32);
        let expected = (h + ad / s) * (1.0 - modifier);

        assert_eq!(
            row.total,
            math::helpers::round(expected),
            "Total doesn't match formula at i = {i}"
        );

        println!("total: {}", row.total);
    }
}

#[test]
fn no_combo_adds_no_columns() {
    let input = game("Gnar", &[]);
    let out = realtime(&input).unwrap();

    assert!(out.combo.is_empty());
    assert_eq!(out.damages.layout().combo, 0);
    assert!(out.damages.combo(0).is_none());
}

#[test]
fn listed_procs_imply_one_attack_per_group() {
    let input = game("Gnar", &[ItemId::LichBane]);
    let q = ChampionId::Gnar
        .metadata()
        .iter()
        .find(|metadata| metadata.attributes.role() == AttackRole::Standalone)
        .map(|metadata| ComboStep::Ability(metadata.kind))
        .unwrap();
    let lich = ComboStep::Item(ItemId::LichBane);
    let out = with_combo(
        &input,
        &[q, lich, ComboStep::OnhitMin, ComboStep::OnhitMin, q],
    )
    .unwrap();

    assert_eq!(
        &*out.combo,
        &[
            q,
            ComboStep::Attack,
            ComboStep::Attack,
            lich,
            ComboStep::OnhitMin,
            ComboStep::OnhitMin,
            q
        ]
    );
}

#[test]
fn attacks_subtract_health_and_report_the_kill() {
    let input = game("Lux", &[]);
    let combo = [ComboStep::Attack; 40];
    let out = with_combo(&input, &combo).unwrap();
    let row = combo_of(&out);
    let start = out.enemies[0].current_stats.current_health as i32;
    let attack = out.enemy_damages(0).attacks.basic_attack;

    assert_eq!(row.steps.len(), 40);
    assert!(row.steps.iter().all(|&damage| (damage - attack).abs() <= 1));
    assert!((row.total - row.steps.iter().sum::<i32>()).abs() <= 40);
    assert!((row.final_health - (start - row.total)).abs() <= 1);

    let kill = row.kill_step.expect("40 attacks kill the target");
    let before: i32 = row.steps[..kill].iter().sum();
    let through: i32 = row.steps[..=kill].iter().sum();

    assert!(before < start && through + 1 >= start);
}

#[test]
fn every_hit_items_apply_on_each_attack() {
    let plain = game("Gnar", &[]);
    let nashor = game("Gnar", &[ItemId::NashorsTooth]);
    let combo = [ComboStep::Attack];

    let plain = with_combo(&plain, &combo).unwrap();
    let nashor = with_combo(&nashor, &combo).unwrap();
    let item = nashor.enemy_damages(0).items[0];

    assert!(item > 0);
    assert!((combo_of(&nashor).steps[0] - combo_of(&plain).steps[0] - item).abs() <= 1);
}

#[test]
fn ruined_king_deals_less_as_the_target_loses_health() {
    let input = game("Lux", &[ItemId::BladeOfTheRuinedKing]);
    let out = with_combo(&input, &[ComboStep::Attack; 10]).unwrap();
    let row = combo_of(&out);

    assert!(row.steps.windows(2).all(|pair| pair[1] <= pair[0]));
    assert!(row.steps[9] < row.steps[0]);
}

#[test]
fn hecarim_rampage_stacks_grow_per_cast() {
    let input = game("Hecarim", &[]);
    let q = ComboStep::Ability(AbilityId::Q(AbilityName::Void));
    let out = with_combo(&input, &[q, q, q, q]).unwrap();
    let steps = combo_of(&out).steps;

    // The table evaluates Q with no stacks, as the first cast
    assert!((steps[0] - out.enemy_damages(0).abilities[0]).abs() <= 1);
    assert!(steps[1] > steps[0] && steps[2] > steps[1]);
    // Two stacks at most
    assert!((steps[3] - steps[2]).abs() <= 1);
}

#[test]
fn black_cleaver_raises_later_physical_damage() {
    let input = game("Lux", &[ItemId::BlackCleaver]);
    let out = with_combo(&input, &[ComboStep::Crit; 7]).unwrap();
    let steps = combo_of(&out).steps;

    // Five stacks of Carve, then no more
    assert!(steps[5] > steps[0]);
    assert!((steps[6] - steps[5]).abs() <= 1);
}

#[test]
fn invalid_combos_are_rejected() {
    let input = game("Gnar", &[ItemId::NashorsTooth]);
    let error = |combo: &[ComboStep]| match with_combo(&input, combo) {
        Err(RealtimeError::Combo(error)) => error,
        other => panic!("expected a combo error, got {other:?}"),
    };

    let lich = ComboStep::Item(ItemId::LichBane);
    let nashor = ComboStep::Item(ItemId::NashorsTooth);
    let unknown = AbilityId::Q(AbilityName::_6);

    // Damaging items that are not simulated can only be listed when owned
    let not_candidate = <ItemId as strum::VariantArray>::VARIANTS
        .iter()
        .copied()
        .find(|item| {
            item.deals_damage() && !item.is_siml() && !item.data().metadata.attributes.onhit_min()
        })
        .map(ComboStep::Item)
        .expect("a damaging item that is not a candidate");

    assert_eq!(error(&[not_candidate]), ComboError::NotOwned(not_candidate));
    assert!(with_combo(&input, &[lich]).is_ok());
    assert_eq!(error(&[nashor]), ComboError::EveryHitListed(nashor));
    assert_eq!(
        error(&[ComboStep::Ability(unknown)]),
        ComboError::UnknownAbility(unknown)
    );
    assert_eq!(
        error(&[ComboStep::Attack; MAX_COMBO_STEPS + 1]),
        ComboError::TooLong(MAX_COMBO_STEPS + 1)
    );
}

#[test]
fn candidate_rows_have_combo_columns() {
    let input = game("Gnar", &[]);
    let out = with_combo(&input, &[ComboStep::Attack]).unwrap();
    let nashor = candidates()
        .iter()
        .position(|&item| item == ItemId::NashorsTooth)
        .unwrap();

    let base = combo_of(&out).total;
    let with_nashor = out.damages.combo(1 + nashor).unwrap().total;

    assert!(with_nashor > base);
}

#[test]
fn zed_death_mark_pops_with_the_damage_dealt_before_it() {
    let input = game("Zed", &[]);
    let r = ComboStep::Ability(AbilityId::R(AbilityName::Void));
    let r_index = ChampionId::Zed
        .metadata()
        .iter()
        .position(|metadata| metadata.kind == AbilityId::R(AbilityName::Void))
        .unwrap();

    let alone = with_combo(&input, &[r]).unwrap();
    let table_r = alone.enemy_damages(0).abilities[r_index];

    assert!((combo_of(&alone).steps[0] - table_r).abs() <= 1);

    let out = with_combo(&input, &[ComboStep::Attack, ComboStep::Attack, r, r]).unwrap();
    let steps = combo_of(&out).steps;

    assert!(steps[2] > table_r);
    // Nothing after the first `R` is stored
    assert_eq!(steps[3], steps[2]);
}

#[test]
fn yone_soul_unbound_pops_with_the_damage_dealt_before_it() {
    let input = game("Yone", &[]);
    let e = ComboStep::Ability(AbilityId::E(AbilityName::Void));
    let alone = with_combo(&input, &[e]).unwrap();
    let out = with_combo(&input, &[ComboStep::Attack, ComboStep::Attack, e, e]).unwrap();
    let steps = combo_of(&out).steps;

    assert_eq!(combo_of(&alone).steps[0], 0);
    assert!(steps[2] > 0);
    assert_eq!(steps[3], steps[2]);
}

/// Every item that may be simulated, as candidates of fixed indexes. The items
/// a champion commonly builds come from match data the tests can't rely on
fn candidates() -> Vec<ItemId> {
    <ItemId as strum::VariantArray>::VARIANTS
        .iter()
        .copied()
        .filter(ItemId::is_siml)
        .collect()
}

fn siml(item: ItemId) -> usize {
    candidates()
        .iter()
        .position(|&candidate| candidate == item)
        .expect("a simulated candidate")
}

#[test]
fn candidates_are_ranked_by_combo_damage() {
    let input = game("Gnar", &[]);
    let out = with_combo(&input, &[ComboStep::Attack; 5]).unwrap();
    let ranking = out.combo_ranking(0);
    let total = |k: u16| out.siml_combo(0, k as usize).unwrap().total;

    assert_eq!(ranking.len(), candidates().len());
    assert!(
        ranking
            .windows(2)
            .all(|pair| total(pair[0]) >= total(pair[1]))
    );
    assert!(realtime(&input).unwrap().combo_ranking(0).is_empty());
}

#[test]
fn a_listed_candidate_deals_damage_on_its_own_row_only() {
    let input = game("Gnar", &[]);
    let lich = ComboStep::Item(ItemId::LichBane);
    let out = with_combo(&input, &[lich]).unwrap();

    // The proc implies an attack: `[Attack, Lich Bane]`
    assert_eq!(&*out.combo, &[ComboStep::Attack, lich]);
    assert_eq!(combo_of(&out).steps[1], 0);
    assert!(out.siml_combo(0, siml(ItemId::LichBane)).unwrap().steps[1] > 0);
    assert_eq!(
        out.siml_combo(0, siml(ItemId::NashorsTooth)).unwrap().steps[1],
        0
    );
}

#[test]
fn a_black_cleaver_candidate_carves_on_its_row() {
    let input = game("Lux", &[]);
    let out = with_combo(&input, &[ComboStep::Crit; 7]).unwrap();
    let steps = out.siml_combo(0, siml(ItemId::BlackCleaver)).unwrap().steps;
    let plain = combo_of(&out).steps;

    assert!(steps[5] > steps[0]);
    assert_eq!(plain[5], plain[0]);
}

fn with_combo<'a>(
    input: &'a RiotRealtime<'a>,
    combo: &[ComboStep],
) -> Result<Realtime<'a>, RealtimeError<'a>> {
    RealtimeBuilder::new(input)
        .with_combo(combo)
        .with_candidates(&candidates())
        .eval()
}

#[test]
fn a_purchase_consumes_owned_components_recursively() {
    // Owning the components of a component consumes them in its place
    let (item, component) = <ItemId as strum::VariantArray>::VARIANTS
        .iter()
        .find_map(|&item| {
            item.builds_from()
                .iter()
                .find(|component| !component.builds_from().is_empty())
                .map(|&component| (item, component))
        })
        .expect("an item with a two-level recipe");

    let mut owned = component.builds_from().to_vec();
    owned.push(ItemId::LichBane);

    let consumed = item.consume_components(&mut owned);

    assert_eq!(owned, [ItemId::LichBane]);
    assert_eq!(consumed, component.builds_from());

    // A component owned as itself is consumed whole
    let mut owned = vec![ItemId::NeedlesslyLargeRod, ItemId::NeedlesslyLargeRod];
    let consumed = ItemId::RabadonsDeathcap.consume_components(&mut owned);

    assert!(owned.is_empty());
    assert_eq!(consumed, [ItemId::NeedlesslyLargeRod; 2]);
}

#[test]
fn consuming_components_removes_their_stats_from_the_purchase() {
    // A candidate built from a component that has stats of its own
    let (k, component) = candidates()
        .iter()
        .enumerate()
        .find_map(|(k, item)| {
            item.builds_from()
                .iter()
                .find(|component| !component.stats().is_empty())
                .map(|&component| (k, component))
        })
        .expect("a candidate with a component");

    let input = game("Gnar", &[component]);
    let stats = |consume| {
        let ctx = RealtimeBuilder::new(&input)
            .with_combo(&[ComboStep::Attack])
            .with_consume_components(consume)
            .with_candidates(&candidates())
            .eval()
            .unwrap()
            .siml_damages(0, k)
            .ctx;

        ctx.ability_power + ctx.attack_damage + ctx.max_health + ctx.armor + ctx.magic_resist
    };

    assert!(stats(true) < stats(false), "{:?}", candidates()[k]);
}

/// Table entries are independently truncated to integers, whereas a combat
/// event is summed as f32 and truncated once. Allow one point per component.
fn close_damage(actual: i32, expected: i32, tolerance: i32) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "damage {actual}, expected {expected} (+/- {tolerance})"
    );
}

fn ability_damage(out: &Realtime<'_>, champion: ChampionId, id: AbilityId) -> i32 {
    let index = champion.index_of_ability(id).expect("generated ability");
    out.enemy_damages(0).abilities[index]
}

#[test]
fn attrs_round_trip_every_bit_pattern() {
    assert_eq!(core::mem::size_of::<Attrs>(), 1);
    assert_eq!(core::mem::size_of::<math::TypeMetadata<AbilityId>>(), 4);

    // The five-bit trigger and two-bit attack role exhaust their ranges.
    for bits in 0..=u8::MAX {
        let attrs = Attrs::from_bits(bits);
        assert_eq!(attrs.bits(), bits);
        assert_eq!(attrs.is_area(), bits & 0b0010_0000 != 0);
        assert_eq!(attrs.trigger().bits(), bits & 31);
        let expected_role = match bits >> 6 {
            0 => AttackRole::Standalone,
            1 => AttackRole::AppliesOnhit,
            2 => AttackRole::IsAttack,
            _ => AttackRole::EmpowersAttack,
        };
        assert_eq!(attrs.role(), expected_role);
        assert_eq!(
            Attrs::new(attrs.trigger(), attrs.is_area(), attrs.role()),
            attrs
        );

        let json = serde_json::to_string(&attrs).unwrap();
        assert_eq!(serde_json::from_str::<Attrs>(&json).unwrap(), attrs);
        // bincode is only on in the workspace, which turns it on for `math`
        #[cfg(feature = "bincode")]
        {
            let config = bincode::config::standard();
            let encoded = bincode::encode_to_vec(attrs, config).unwrap();
            let (decoded, used): (Attrs, usize) =
                bincode::decode_from_slice(&encoded, config).unwrap();
            assert_eq!(decoded, attrs);
            assert_eq!(used, encoded.len());
        }
    }

    // Periodic intervals end at 8, leaving codes to the triggers after them
    for n in 2..=4 {
        let trigger = Trigger::NextAttacks(n);
        assert_eq!(trigger.bits(), n + 24);
        assert_eq!(Trigger::from_bits(n + 24), trigger);
        assert_eq!(trigger.empowered_attacks(), n);
        assert!(!trigger.is_periodic() && !trigger.is_toggle());
    }
    assert_eq!(Trigger::FirstHit.bits(), 29);
    assert_eq!(Trigger::from_bits(29), Trigger::FirstHit);
    assert!(!Trigger::FirstHit.is_periodic());
    assert_eq!(Trigger::EveryCrit.bits(), 30);
    assert_eq!(Trigger::from_bits(30), Trigger::EveryCrit);
    let crit = Attrs::new(Trigger::EveryCrit, false, AttackRole::Standalone);
    assert!(!crit.onhit_min() && !crit.onhit_max() && !Trigger::EveryCrit.is_periodic());
    assert_eq!(Trigger::WhileActive.bits(), 31);
    assert_eq!(Trigger::from_bits(31), Trigger::WhileActive);
    assert!(Trigger::WhileActive.is_toggle() && !Trigger::WhileActive.is_periodic());

    for n in 2..=8 {
        let triggers = [
            (Trigger::NthHit(n), n + 3),
            (Trigger::NthOnhit(n), n + 10),
            (Trigger::NthAttack(n), n + 17),
        ];

        for (trigger, bits) in triggers.into_iter() {
            assert_eq!(trigger.bits(), bits);
            assert_eq!(Trigger::from_bits(bits), trigger);
            assert!(trigger.is_periodic());
            let attrs = Attrs::new(trigger, true, AttackRole::EmpowersAttack);
            assert!(attrs.onhit_max());
            assert!(!attrs.onhit_min());
            assert!(!attrs.implies_attack());
            assert_eq!(attrs.with_area(false).trigger(), trigger);
            assert_eq!(attrs.with_role(AttackRole::IsAttack).trigger(), trigger);
        }
    }
}

#[test]
fn empowered_attacks_normalize_without_overwriting_crit() {
    use ComboStep::{Ability, Attack, Crit};
    let q = Ability(AbilityId::Q(AbilityName::Void));
    let e = Ability(AbilityId::E(AbilityName::Min));
    let input = game("Vayne", &[]);
    for (combo, expected) in [
        (&[q][..], &[q, Attack][..]),
        (&[q, Attack][..], &[q, Attack][..]),
        (&[q, Crit][..], &[q, Crit][..]),
        (&[Attack, q][..], &[Attack, q, Attack][..]),
        (&[q, q, q][..], &[q, Attack, q, Attack, q, Attack][..]),
        (&[q, e][..], &[q, Attack, e][..]),
        (&[q, Crit, q, Attack][..], &[q, Crit, q, Attack][..]),
        (
            &[q, Crit, ComboStep::OnhitMin][..],
            &[q, Crit, ComboStep::OnhitMin][..],
        ),
        (
            &[q, Crit, ComboStep::OnhitMin, ComboStep::OnhitMin][..],
            &[Attack, q, Crit, ComboStep::OnhitMin, ComboStep::OnhitMin][..],
        ),
    ] {
        let out = with_combo(&input, combo).unwrap();
        assert_eq!(&*out.combo, expected, "input {combo:?}");
    }
}

#[test]
fn empowered_crit_multiplies_only_the_basic_attack() {
    use ComboStep::{Ability, Attack, Crit};
    let id = AbilityId::Q(AbilityName::Void);
    let q = Ability(id);
    let input = game("Vayne", &[]);
    let normal = with_combo(&input, &[q, Attack]).unwrap();
    let critical = with_combo(&input, &[q, Crit]).unwrap();
    let basic = normal.enemy_damages(0).attacks;
    let bonus = ability_damage(&normal, ChampionId::Vayne, id);
    assert!(bonus > 0);
    let normal = combo_of(&normal);
    let critical = combo_of(&critical);

    close_damage(normal.steps[0], bonus, 1);
    assert_eq!(critical.steps[0], normal.steps[0]);
    close_damage(normal.steps[1], basic.basic_attack, 1);
    close_damage(critical.steps[1], basic.critical_strike, 1);
    close_damage(normal.total, bonus + basic.basic_attack, 2);
    close_damage(critical.total, bonus + basic.critical_strike, 2);
    assert!(critical.total > normal.total);
}

#[test]
fn empowered_attack_applies_bork_once_at_pre_hit_health() {
    use ComboStep::{Ability, Crit};
    let id = AbilityId::Q(AbilityName::Void);
    let input = game("Vayne", &[ItemId::BladeOfTheRuinedKing]);
    let out = with_combo(&input, &[Ability(id), Crit]).unwrap();
    let ctx = out.enemy_damages(0).ctx;
    let bonus = ability_damage(&out, ChampionId::Vayne, id);
    let attack = ctx.attack_damage * ctx.physical_multiplier() * ctx.crit_damage() / 100.0;
    let bork = 0.06 * ctx.enemy_current_health * ctx.physical_multiplier();
    let row = combo_of(&out);

    assert!(bonus > 0 && bork > 0.0);
    close_damage(row.steps[0], bonus, 1);
    close_damage(row.steps[1], (attack + bork) as i32, 1);
    close_damage(row.total, bonus + (attack + bork) as i32, 2);
}

#[test]
fn empowered_attack_carves_once() {
    use ComboStep::{Ability, Attack, Crit};
    let q = Ability(AbilityId::Q(AbilityName::Void));
    // Disable Silver Bolts to isolate armor reduction.
    let mut input = game("Vayne", &[ItemId::BlackCleaver]);
    input.active_player.abilities.w.ability_level = 0;
    let plain = with_combo(&input, &[Crit, Attack, Attack]).unwrap();
    let empowered = with_combo(&input, &[q, Crit, Attack, Attack]).unwrap();
    let a = combo_of(&plain).steps;
    let b = combo_of(&empowered).steps;

    assert!(b[0] > 0);
    assert_eq!(&b[1..], a);
    assert!(a[2] > a[1]);
}

#[test]
fn vayne_three_empowered_attacks_proc_silver_bolts_once() {
    use ComboStep::{Ability, Attack, Crit};
    let q = Ability(AbilityId::Q(AbilityName::Void));
    let w = AbilityId::W(AbilityName::Void);
    let input = game("Vayne", &[]);
    let out = with_combo(&input, &[q, q, Crit, q]).unwrap();
    assert_eq!(&*out.combo, &[q, Attack, q, Crit, q, Attack]);
    let table = out.enemy_damages(0);
    let proc = ability_damage(&out, ChampionId::Vayne, w);
    assert!(proc > 0);
    let steps = combo_of(&out).steps;

    assert_eq!(steps[0], steps[2]);
    assert_eq!(steps[2], steps[4]);
    close_damage(steps[1], table.attacks.basic_attack, 1);
    close_damage(steps[3], table.attacks.critical_strike, 1);
    close_damage(steps[5], table.attacks.basic_attack + proc, 2);
}

#[test]
fn vayne_condemn_advances_silver_bolts_without_applying_onhits() {
    use ComboStep::{Ability, Attack};
    let e_id = AbilityId::E(AbilityName::Min);
    let w_id = AbilityId::W(AbilityName::Void);
    let input = game("Vayne", &[ItemId::NashorsTooth]);
    let out = with_combo(&input, &[Attack, Ability(e_id), Attack]).unwrap();
    let e = ability_damage(&out, ChampionId::Vayne, e_id);
    let w = ability_damage(&out, ChampionId::Vayne, w_id);
    let steps = combo_of(&out).steps;

    assert!(e > 0 && w > 0);
    close_damage(steps[1], e, 1);
    close_damage(steps[2], steps[0] + w, 2);
}

#[test]
fn gnar_q_advances_hyper_but_does_not_apply_bork() {
    use ComboStep::{Ability, Attack};
    let q_id = AbilityId::Q(AbilityName::Max);
    let w_id = AbilityId::W(AbilityName::Void);
    let input = game("Gnar", &[ItemId::BladeOfTheRuinedKing]);
    let out = with_combo(&input, &[Attack, Ability(q_id), Attack]).unwrap();
    let q = ability_damage(&out, ChampionId::Gnar, q_id);
    let w = ability_damage(&out, ChampionId::Gnar, w_id);
    let ctx = out.enemy_damages(0).ctx;
    let m = ctx.physical_multiplier();
    let first = (ctx.attack_damage + 0.06 * ctx.enemy_current_health) * m;
    let remaining = ctx.enemy_current_health - first - q as f32;
    let last = (ctx.attack_damage + 0.06 * remaining) * m;
    let steps = combo_of(&out).steps;

    assert!(q > 0 && w > 0);
    close_damage(steps[0], first as i32, 1);
    close_damage(steps[1], q, 1);
    close_damage(steps[2], last as i32 + w, 2);
}

#[test]
fn hyper_is_disabled_when_unlearned_or_in_mega_form() {
    use ComboStep::Attack;
    for mega in [false, true] {
        let mut input = game("Gnar", &[]);
        if mega {
            input.all_players[0].raw_champion_name = "game_character_displayname_GnarBig";
        } else {
            input.active_player.abilities.w.ability_level = 0;
        }
        let out = with_combo(&input, &[Attack; 6]).unwrap();
        let basic = out.enemy_damages(0).attacks.basic_attack;

        for &damage in combo_of(&out).steps {
            close_damage(damage, basic, 1);
        }
    }
}

#[test]
fn akshan_double_q_hit_crosses_passive_threshold() {
    use ComboStep::{Ability, Attack};
    let input = game("Akshan", &[]);
    let passive = AbilityId::P(AbilityName::Void);
    let q_min = AbilityId::Q(AbilityName::Min);
    let q_max = AbilityId::Q(AbilityName::Max);

    // Attack is modeled as a single shot. A two-hit Q should proc on the
    // ability step, not wait for another attack or proc again on that attack.
    let out = with_combo(&input, &[Attack, Ability(q_max), Attack]).unwrap();
    let table = out.enemy_damages(0);
    let proc = ability_damage(&out, ChampionId::Akshan, passive);
    let q = ability_damage(&out, ChampionId::Akshan, q_max);
    let steps = combo_of(&out).steps;
    assert!(proc > 0 && q > 0);
    close_damage(steps[1], q + proc, 2);
    close_damage(steps[2], table.attacks.basic_attack, 1);

    let out = with_combo(&input, &[Attack, Ability(q_min), Attack]).unwrap();
    let q = ability_damage(&out, ChampionId::Akshan, q_min);
    let steps = combo_of(&out).steps;
    close_damage(steps[1], q, 1);
    close_damage(steps[2], table.attacks.basic_attack + proc, 2);
}

#[test]
fn attack_only_periodic_abilities_proc_at_their_own_intervals() {
    use ComboStep::{Attack, Crit};
    for (champion, name, ability, interval) in [
        (ChampionId::Gnar, "Gnar", AbilityId::W(AbilityName::Void), 3),
        (
            ChampionId::Vayne,
            "Vayne",
            AbilityId::W(AbilityName::Void),
            3,
        ),
        (
            ChampionId::TwistedFate,
            "Twisted Fate",
            AbilityId::E(AbilityName::Void),
            4,
        ),
        (
            ChampionId::Kennen,
            "Kennen",
            AbilityId::W(AbilityName::_1),
            5,
        ),
    ] {
        let input = game(name, &[]);
        let combo = (0..interval * 2)
            .map(|i| if i % 2 == 0 { Attack } else { Crit })
            .collect::<Vec<_>>();
        let out = with_combo(&input, &combo).unwrap();
        let proc = ability_damage(&out, champion, ability);
        let table = out.enemy_damages(0);
        assert!(proc > 0, "{champion:?}");
        for (i, (&step, &damage)) in combo.iter().zip(combo_of(&out).steps).enumerate() {
            let basic = if step == Attack {
                table.attacks.basic_attack
            } else {
                table.attacks.critical_strike
            };
            let expected = basic + if (i + 1) % interval == 0 { proc } else { 0 };
            close_damage(damage, expected, 2);
        }
    }
}

#[test]
fn guinsoo_advances_onhit_passives_but_not_attack_passives() {
    use ComboStep::Attack;
    for (champion, name, ability, proc_attacks) in [
        (
            ChampionId::Gnar,
            "Gnar",
            AbilityId::W(AbilityName::Void),
            &[3, 5, 7, 9][..],
        ),
        (
            ChampionId::TwistedFate,
            "Twisted Fate",
            AbilityId::E(AbilityName::Void),
            &[3, 6, 9][..],
        ),
        (
            ChampionId::Kennen,
            "Kennen",
            AbilityId::W(AbilityName::_1),
            &[5][..],
        ),
    ] {
        let input = game(name, &[ItemId::GuinsoosRageblade]);
        let out = with_combo(&input, &[Attack; 9]).unwrap();
        let table = out.enemy_damages(0);
        let proc = ability_damage(&out, champion, ability);
        // Guinsoo's Wrath is a constant every-hit magic damage in this model.
        let wrath = table.items[0];
        assert!(proc > 0 && wrath > 0, "{champion:?}");
        for (i, &damage) in combo_of(&out).steps.iter().enumerate() {
            let n = i + 1;
            let expected = table.attacks.basic_attack
                + wrath * if n % 3 == 0 { 2 } else { 1 }
                + if proc_attacks.contains(&n) { proc } else { 0 };
            close_damage(damage, expected, 3);
        }
    }
}

#[test]
fn automatic_procs_cannot_be_manually_duplicated() {
    use ComboStep::{Attack, Item, OnhitMax};
    let input = game("Vayne", &[ItemId::KrakenSlayer]);
    let kraken = Item(ItemId::KrakenSlayer);
    let base = with_combo(&input, &[Attack; 3]).unwrap();
    let explicit = with_combo(&input, &[Attack, Attack, Attack, kraken, OnhitMax]).unwrap();
    assert_eq!(
        &*explicit.combo,
        &[Attack, Attack, Attack, kraken, OnhitMax]
    );

    let a = combo_of(&base);
    let b = combo_of(&explicit);
    assert_eq!(&b.steps[..3], a.steps);
    assert_eq!(&b.steps[3..], &[0, 0]);
    assert_eq!(a.total, b.total);
    assert_eq!(a.final_health, b.final_health);
}

#[test]
fn a_listed_periodic_ability_is_an_attack_it_procs_on() {
    use AbilityName::Void;
    use ComboStep::{Ability, Attack};
    let w = AbilityId::W(Void);

    // Shapesplitter charged at the start: the listed W is an attack that procs it,
    // and the next proc comes a whole interval later
    let input = game("Neeko", &[]);
    let out = with_combo(&input, &[Ability(w), Attack, Attack, Attack]).unwrap();
    let proc = ability_damage(&out, ChampionId::Neeko, w);
    let basic = out.enemy_damages(0).attacks.basic_attack;
    let steps = combo_of(&out).steps;
    assert!(proc > 0);
    close_damage(steps[0], basic + proc, 2);
    close_damage(steps[1], basic, 1);
    close_damage(steps[2], basic, 1);
    close_damage(steps[3], basic + proc, 2);

    // Right after a proc, listing it procs it again, not twice
    let input = game("Vayne", &[]);
    let out = with_combo(
        &input,
        &[Attack, Attack, Attack, Ability(w), Attack, Attack],
    )
    .unwrap();
    let proc = ability_damage(&out, ChampionId::Vayne, w);
    let basic = out.enemy_damages(0).attacks.basic_attack;
    let steps = combo_of(&out).steps;
    assert!(proc > 0);
    close_damage(steps[2], basic + proc, 2);
    close_damage(steps[3], basic + proc, 2);
    close_damage(steps[4], basic, 1);
    close_damage(steps[5], basic, 1);
}

#[test]
fn abilities_empower_their_next_attacks() {
    use AbilityName::Min;
    use ComboStep::{Ability, Attack};
    for (champion, name) in [
        (ChampionId::Shen, "Shen"),
        (ChampionId::XinZhao, "Xin Zhao"),
    ] {
        let q = AbilityId::Q(Min);
        let input = game(name, &[]);
        let out = with_combo(&input, &[Ability(q), Attack, Attack, Attack, Attack]).unwrap();
        let bonus = ability_damage(&out, champion, q);
        let plain = with_combo(&input, &[Attack, Attack, Attack, Attack]).unwrap();
        let steps = combo_of(&out).steps;
        let plain = combo_of(&plain).steps;

        assert!(bonus > 0, "{champion:?}");
        assert_eq!(steps[0], 0, "{champion:?}: the cast deals nothing");
        for n in 1..=3 {
            close_damage(steps[n], plain[n - 1] + bonus, 2);
        }
        close_damage(steps[4], plain[3], 1);
    }
}

#[test]
fn damage_over_time_on_hit_counts_once() {
    use AbilityName::{Max, Void};
    use ComboStep::{Ability, Attack};
    let input = game("Teemo", &[]);
    let poison = AbilityId::E(Max);
    let out = with_combo(&input, &[Attack, Attack, Ability(poison)]).unwrap();
    let on_hit = ability_damage(&out, ChampionId::Teemo, AbilityId::E(Void));
    let total = ability_damage(&out, ChampionId::Teemo, poison);
    let basic = out.enemy_damages(0).attacks.basic_attack;
    let steps = combo_of(&out).steps;

    assert!(on_hit > 0 && total > 0);
    close_damage(steps[0], basic + on_hit + total, 2);
    close_damage(steps[1], basic + on_hit, 2);
    // Listing it overrides that, as one more application
    close_damage(steps[2], total, 1);
}

#[test]
fn varus_abilities_detonate_the_blight_attacks_applied() {
    use AbilityName::{_1Min, Max, Void};
    use ComboStep::{Ability, Attack};
    let input = game("Varus", &[]);
    let e = AbilityId::E(Void);
    let per_stack =
        |out: &Realtime<'_>| ability_damage(out, ChampionId::Varus, AbilityId::W(_1Min));
    let alone = with_combo(&input, &[Ability(e)]).unwrap();
    let e_damage = combo_of(&alone).steps[0];
    assert!(per_stack(&alone) > 0);

    // Two attacks, two stacks; five attacks, capped at three. The stacks read
    // the target's health as it is, so allow for its change
    for (attacks, stacks) in [(2, 2), (5, 3)] {
        let mut combo = vec![Attack; attacks];
        combo.push(Ability(e));
        let out = with_combo(&input, &combo).unwrap();
        let expected = e_damage + stacks * per_stack(&alone);
        let detonated = combo_of(&out).steps[attacks];
        assert!(
            (detonated - expected).abs() <= 3,
            "{detonated} after {attacks} attacks, expected {expected}"
        );
    }

    // A detonation consumes them
    let q = Ability(AbilityId::Q(Max));
    let out = with_combo(&input, &[Attack, Ability(e), q]).unwrap();
    let q_alone = with_combo(&input, &[q]).unwrap();
    assert!(combo_of(&out).steps[2] <= combo_of(&q_alone).steps[0] + 1);
}

#[test]
fn simulated_kraken_procs_only_on_its_own_attack_thresholds() {
    use ComboStep::Attack;
    let input = game("Lux", &[]);
    let out = with_combo(&input, &[Attack; 6]).unwrap();
    let index = siml(ItemId::KrakenSlayer);
    let candidate = out.siml_combo(0, index).unwrap();
    let basic = out.siml_damages(0, index).attacks.basic_attack;
    let plain = combo_of(&out);

    assert!(plain.steps.iter().all(|&d| d == plain.steps[0]));
    for (i, &damage) in candidate.steps.iter().enumerate() {
        if (i + 1) % 3 == 0 {
            assert!(damage > basic, "attack {}", i + 1);
        } else {
            close_damage(damage, basic, 1);
        }
    }
}

#[test]
fn empowering_abilities_insert_and_add_to_one_attack() {
    use AbilityName::{Min, Void};
    use ComboStep::Ability;
    for (champion, name, id) in [
        (ChampionId::Nasus, "Nasus", AbilityId::Q(Void)),
        (ChampionId::Yorick, "Yorick", AbilityId::Q(Void)),
        (ChampionId::Trundle, "Trundle", AbilityId::Q(Void)),
        (ChampionId::Garen, "Garen", AbilityId::Q(Void)),
        (ChampionId::Darius, "Darius", AbilityId::W(Void)),
        (ChampionId::Leona, "Leona", AbilityId::Q(Void)),
        (ChampionId::Jax, "Jax", AbilityId::W(Void)),
        (ChampionId::Volibear, "Volibear", AbilityId::Q(Void)),
        (ChampionId::Blitzcrank, "Blitzcrank", AbilityId::E(Void)),
        (ChampionId::Camille, "Camille", AbilityId::Q(Min)),
    ] {
        let input = game(name, &[]);
        let out = with_combo(&input, &[Ability(id)]).unwrap();
        let bonus = ability_damage(&out, champion, id);
        let basic = out.enemy_damages(0).attacks.basic_attack;
        let combo = combo_of(&out);

        assert!(bonus > 0, "{champion:?}");
        assert_eq!(combo.steps.len(), 2, "{champion:?}: an attack is inserted");
        close_damage(combo.total, bonus + basic, 2);
    }
}

#[test]
fn abilities_that_are_attacks_insert_no_attack() {
    use AbilityName::{Max, Min, Void};
    use ComboStep::Ability;
    for (name, id) in [
        ("Vi", AbilityId::E(Void)),
        ("Zeri", AbilityId::Q(Min)),
        ("Camille", AbilityId::Q(Max)),
    ] {
        let input = game(name, &[]);
        let out = with_combo(&input, &[Ability(id)]).unwrap();
        assert_eq!(combo_of(&out).steps.len(), 1, "{name}");
    }
}

#[test]
fn third_hit_passives_count_their_own_abilities() {
    use AbilityName::{Max, Void};
    use ComboStep::{Ability, Attack};
    // Vault Breaker adds a Denting Blows stack, so the second attack procs W
    let input = game("Vi", &[]);
    let q = AbilityId::Q(Max);
    let out = with_combo(&input, &[Ability(q), Attack, Attack]).unwrap();
    let w = ability_damage(&out, ChampionId::Vi, AbilityId::W(Void));
    let basic = out.enemy_damages(0).attacks.basic_attack;
    let steps = combo_of(&out).steps;
    assert!(w > 0);
    close_damage(steps[1], basic, 1);
    close_damage(steps[2], basic + w, 2);

    // Wind Becomes Lightning's slash and thrust are two Determination stacks
    let input = game("Xin Zhao", &[]);
    let out = with_combo(&input, &[Ability(AbilityId::W(Max)), Attack]).unwrap();
    let p = ability_damage(&out, ChampionId::XinZhao, AbilityId::P(Void));
    let basic = out.enemy_damages(0).attacks.basic_attack;
    assert!(p > 0);
    close_damage(combo_of(&out).steps[1], basic + p, 2);
}

#[test]
fn onhit_passives_ignore_abilities() {
    use AbilityName::Void;
    use ComboStep::{Ability, Attack};
    for (champion, name, passive, interval) in [
        (ChampionId::Neeko, "Neeko", AbilityId::W(Void), 3),
        (ChampionId::Diana, "Diana", AbilityId::P(Void), 3),
        (ChampionId::MasterYi, "Master Yi", AbilityId::P(Void), 4),
    ] {
        let input = game(name, &[]);
        let out = with_combo(&input, &vec![Attack; interval]).unwrap();
        let proc = ability_damage(&out, champion, passive);
        let basic = out.enemy_damages(0).attacks.basic_attack;
        let steps = combo_of(&out).steps;
        assert!(proc > 0, "{champion:?}");
        close_damage(steps[interval - 2], basic, 1);
        close_damage(steps[interval - 1], basic + proc, 2);
    }

    // Neeko's Q is not an attack: two attacks after it don't proc Shapesplitter
    let input = game("Neeko", &[]);
    let q = Ability(AbilityId::Q(AbilityName::Min));
    let out = with_combo(&input, &[q, Attack, Attack]).unwrap();
    let basic = out.enemy_damages(0).attacks.basic_attack;
    close_damage(combo_of(&out).steps[2], basic, 1);
}

#[test]
fn toggled_abilities_apply_on_hit_until_listed_again() {
    use ComboStep::{Ability, Attack};
    let e = AbilityId::E(AbilityName::Void);
    let input = game("Master Yi", &[]);
    let out = with_combo(&input, &[Ability(e), Attack, Attack, Ability(e), Attack]).unwrap();
    let wuju = ability_damage(&out, ChampionId::MasterYi, e);
    let basic = out.enemy_damages(0).attacks.basic_attack;
    let steps = combo_of(&out).steps;

    assert!(wuju > 0);
    assert_eq!(steps[0], 0);
    close_damage(steps[1], basic + wuju, 2);
    close_damage(steps[2], basic + wuju, 2);
    assert_eq!(steps[3], 0);
    close_damage(steps[4], basic, 1);
}

#[test]
fn viego_heartbreaker_applies_his_onhit_passive_to_the_struck_champion() {
    use AbilityName::{Max, Min};
    use ComboStep::{Ability, Attack};
    let input = game("Viego", &[]);
    let struck = AbilityId::R(Max);
    let others = AbilityId::R(Min);
    let out = with_combo(&input, &[Ability(struck), Ability(others)]).unwrap();
    let passive = ability_damage(&out, ChampionId::Viego, AbilityId::Q(Min));
    let r_struck = ability_damage(&out, ChampionId::Viego, struck);
    let r_others = ability_damage(&out, ChampionId::Viego, others);
    let basic = out.enemy_damages(0).attacks.basic_attack;
    let steps = combo_of(&out).steps;
    assert!(passive > 0);
    // At full health, the struck champion takes the area damage and no more
    assert_eq!(r_struck, r_others);
    close_damage(steps[0], r_struck + passive, 2);
    close_damage(steps[1], r_others, 1);

    // Attacks apply it too: on its own, since it reads the target's current health
    let out = with_combo(&input, &[Attack]).unwrap();
    close_damage(combo_of(&out).steps[0], basic + passive, 2);
}

/// The on-hit damage of one full application of Wit's End: an attack's damage
/// past the basic attack
fn wits_end_onhit(out: &Realtime<'_>, attack_step: usize) -> i32 {
    combo_of(out).steps[attack_step] - out.enemy_damages(0).attacks.basic_attack
}

#[test]
fn abilities_apply_onhit_effects_at_reduced_effectiveness() {
    use AbilityName::{Min, Void};
    use ComboStep::{Ability, Attack};

    for (champion, name, id, effectiveness) in [
        (
            ChampionId::Akshan,
            "Akshan",
            AbilityId::E(Void),
            math::libgen::champions::akshan::E_ONHIT_EFFECTIVENESS,
        ),
        (
            ChampionId::MasterYi,
            "MasterYi",
            AbilityId::Q(Min),
            math::libgen::champions::master_yi::Q_ONHIT_EFFECTIVENESS,
        ),
    ] {
        let input = game(name, &[ItemId::WitsEnd]);
        let out = with_combo(&input, &[Attack, Ability(id)]).unwrap();
        let onhit = wits_end_onhit(&out, 0);
        let expected = ability_damage(&out, champion, id) + (onhit as f32 * effectiveness) as i32;

        assert!(onhit > 0 && effectiveness < 1.0);
        close_damage(combo_of(&out).steps[1], expected, 2);
    }
}

#[test]
fn abilities_apply_onhit_effects_once_per_strike() {
    use AbilityName::{Max, Void};
    use ComboStep::{Ability, Attack};

    for (champion, name, id, strikes) in [
        (
            ChampionId::Renekton,
            "Renekton",
            AbilityId::W(Void),
            math::libgen::champions::renekton::W_STRIKES,
        ),
        (
            ChampionId::Renekton,
            "Renekton",
            AbilityId::W(Max),
            math::libgen::champions::renekton::W_EMPOWERED_STRIKES,
        ),
        (
            ChampionId::Zaahen,
            "Zaahen",
            AbilityId::Q(Max),
            math::libgen::champions::zaahen::Q_STRIKES,
        ),
    ] {
        let input = game(name, &[ItemId::WitsEnd]);
        let out = with_combo(&input, &[Attack, Ability(id)]).unwrap();
        let onhit = wits_end_onhit(&out, 0);
        let steps = combo_of(&out).steps;

        // The strikes are the attack: none is inserted
        assert_eq!(steps.len(), 2, "{name} {id:?}");
        assert!(strikes > 1.0);
        close_damage(
            steps[1],
            ability_damage(&out, champion, id) + onhit * strikes as i32,
            2,
        );
    }
}

#[test]
fn infinity_edge_raises_garen_critical_spins() {
    use AbilityName::{_1, Min};

    // The critical spin over the plain one, without and with Infinity Edge
    let ratio = |items: &[ItemId]| {
        let input = game("Garen", items);
        let out = with_combo(&input, &[]).unwrap();
        let crit = ability_damage(&out, ChampionId::Garen, AbilityId::E(_1)) as f32;
        crit / ability_damage(&out, ChampionId::Garen, AbilityId::E(Min)) as f32
    };

    let without = ratio(&[]);
    let with = ratio(&[ItemId::InfinityEdge]);

    assert!((without - 1.3).abs() < 0.02, "{without}");
    assert!((with - 1.39).abs() < 0.02, "{with}");
}

#[test]
fn infinity_edge_raises_zeri_critical_strikes() {
    use AbilityName::{_1, Max, Void};

    // The critical strike over the plain one, without and with Infinity Edge
    let ratios = |items: &[ItemId]| {
        let input = game("Zeri", items);
        let out = with_combo(&input, &[]).unwrap();
        let damage = |id| ability_damage(&out, ChampionId::Zeri, id) as f32;

        (
            damage(AbilityId::Q(_1)) / damage(AbilityId::Q(Max)),
            damage(AbilityId::W(_1)) / damage(AbilityId::W(Void)),
        )
    };

    let (q, w) = ratios(&[]);
    let (q_ie, w_ie) = ratios(&[ItemId::InfinityEdge]);

    assert!((q - 2.0).abs() < 0.03 && (w - 1.5).abs() < 0.03, "{q} {w}");
    assert!(
        (q_ie - 2.3).abs() < 0.03 && (w_ie - 1.65).abs() < 0.03,
        "{q_ie} {w_ie}"
    );
}

/// Parallel Convergence's passive needs a target under 30% of its maximum health, which
/// the combo itself takes it to
#[test]
fn ekko_attacks_deal_more_once_the_target_is_low() {
    use AbilityName::Void;
    use ComboStep::Attack;
    let input = game("Ekko", &[]);
    let out = with_combo(&input, &[Attack; 40]).unwrap();
    let combo = combo_of(&out);
    let basic = out.enemy_damages(0).attacks.basic_attack;
    let resonance = ability_damage(&out, ChampionId::Ekko, AbilityId::P(Void));
    let multiplier = 100.0 / (100.0 + out.enemies[0].real_magic_resist as f32);
    let max_health = combo.total + combo.final_health;
    let mut health = max_health;
    let mut low = 0;

    // Nothing at full health
    assert_eq!(
        ability_damage(&out, ChampionId::Ekko, AbilityId::W(Void)),
        0
    );

    for (n, &step) in combo.steps.iter().enumerate() {
        if health <= 0 {
            break;
        }

        // Every third attack also deals Resonance
        let basic = basic + if n % 3 == 2 { resonance } else { 0 };
        let threshold = 3 * max_health / 10;
        // 3% (+ 3% per 100 AP) of the missing health
        let bonus = 0.06 * (max_health - health) as f32 * multiplier;

        // Each step is truncated, so the health here is some points away from its own
        if health < threshold - combo.steps.len() as i32 {
            close_damage(step, basic + bonus as i32, 4);
            low += 1;
        } else if health > threshold + combo.steps.len() as i32 {
            close_damage(step, basic, 2);
        }

        health -= step;
    }

    assert!(low > 1, "{low} attacks under 30%");
}

#[test]
fn passives_of_the_descriptions_apply_on_every_attack() {
    use AbilityName::{_2, Void};
    use ComboStep::Attack;
    for (champion, name, passive) in [
        (ChampionId::Shyvana, "Shyvana", AbilityId::Q(_2)),
        (ChampionId::Rell, "Rell", AbilityId::P(Void)),
    ] {
        let input = game(name, &[]);
        let out = with_combo(&input, &[Attack, Attack]).unwrap();
        let passive = ability_damage(&out, champion, passive);
        let basic = out.enemy_damages(0).attacks.basic_attack;

        assert!(passive > 0, "{champion:?}");
        for &step in combo_of(&out).steps {
            close_damage(step, basic + passive, 2);
        }
    }
}

#[test]
#[cfg(feature = "combos")]
fn the_combos_of_every_champion_are_evaluated() {
    use strum::VariantArray;

    for champion_id in <ChampionId as VariantArray>::VARIANTS {
        let input = game(champion_id.name(), &[]);

        for combo in champion_id.combos() {
            let steps = combo
                .iter()
                .map(|&step| ComboStep::from(step))
                .collect::<Vec<_>>();
            let out = match with_combo(&input, &steps) {
                Ok(out) => out,
                Err(error) => panic!("{champion_id:?} {combo:?}: {error:?}"),
            };

            assert!(combo_of(&out).total > 0, "{champion_id:?} {combo:?}");
        }
    }
}

/// How each ability relates to basic attacks, written by hand from its description
const ATTACK_ABILITIES: &[(&str, AbilityId, Trigger, AttackRole)] = {
    use AbilityId::*;
    use AbilityName::*;
    use AttackRole::*;
    use Trigger::*;

    &[
        // Bonus damage of the next basic attack
        ("Aatrox", P(Void), Direct, EmpowersAttack),
        ("Akali", P(Void), Direct, EmpowersAttack),
        ("Alistar", E(_1), Direct, EmpowersAttack),
        ("Ambessa", P(Void), Direct, EmpowersAttack),
        ("Bard", P(Void), Direct, EmpowersAttack),
        ("Briar", W(Void), Direct, EmpowersAttack),
        ("Dr. Mundo", E(Min), Direct, EmpowersAttack),
        ("Dr. Mundo", E(Max), Direct, EmpowersAttack),
        ("Draven", Q(Void), Direct, EmpowersAttack),
        ("Ekko", E(Void), Direct, EmpowersAttack),
        ("Fizz", W(Void), Direct, EmpowersAttack),
        ("Gangplank", P(Void), Direct, EmpowersAttack),
        ("Gragas", W(Void), Direct, EmpowersAttack),
        ("Hecarim", E(Min), Direct, EmpowersAttack),
        ("Hecarim", E(Max), Direct, EmpowersAttack),
        ("Illaoi", W(Max), Direct, EmpowersAttack),
        ("K'Sante", P(Void), Direct, EmpowersAttack),
        ("Kassadin", W(Void), Direct, EmpowersAttack),
        ("Kayle", E(Void), Direct, EmpowersAttack),
        ("Kindred", E(Void), Direct, EmpowersAttack),
        ("Wukong", Q(Void), Direct, EmpowersAttack),
        ("Quinn", P(Void), Direct, EmpowersAttack),
        ("Rell", W(_1), Direct, EmpowersAttack),
        ("Rell", E(Void), Direct, EmpowersAttack),
        ("Rengar", Q(Void), Direct, EmpowersAttack),
        ("Rengar", Q(_1), Direct, EmpowersAttack),
        ("Riven", P(Void), Direct, EmpowersAttack),
        ("Shaco", P(Void), Direct, EmpowersAttack),
        ("Shaco", Q(Void), Direct, EmpowersAttack),
        ("Skarner", Q(Min), Direct, EmpowersAttack),
        ("Skarner", Q(_1), Direct, EmpowersAttack),
        ("Sona", P(Void), Direct, EmpowersAttack),
        ("Sona", P(_1), Direct, EmpowersAttack),
        ("Sona", Q(Void), Direct, EmpowersAttack),
        ("Talon", P(Void), Direct, EmpowersAttack),
        ("Zed", P(Void), Direct, EmpowersAttack),
        ("Zoe", P(Void), Direct, EmpowersAttack),
        // Attacks whose damage is replaced
        ("Galio", P(Void), Direct, IsAttack),
        ("Jayce", W(_1Min), Direct, IsAttack),
        ("Jinx", Q(Void), Direct, IsAttack),
        ("Nidalee", Q(_1Min), Direct, IsAttack),
        ("Nidalee", Q(_1Max), Direct, IsAttack),
        ("Nidalee", Q(_2Min), Direct, IsAttack),
        ("Nidalee", Q(_2Max), Direct, IsAttack),
        ("Nocturne", P(Void), Direct, IsAttack),
        ("Shyvana", Q(Void), Direct, IsAttack),
        ("Shyvana", Q(_1), Direct, IsAttack),
        ("Sylas", P(Max), Direct, IsAttack),
        ("Twisted Fate", W(Void), Direct, IsAttack),
        ("Viktor", Q(Void), Direct, IsAttack),
        // A second shot, which applies on-hit effects
        ("Lucian", P(Void), Direct, AppliesOnhit),
        // Once, on the first attack against the target
        ("Briar", P(Void), FirstHit, Standalone),
        ("Jarvan IV", P(Void), FirstHit, Standalone),
        ("Kha'Zix", P(Void), FirstHit, Standalone),
        ("Miss Fortune", P(Void), FirstHit, Standalone),
        ("Nautilus", P(Void), FirstHit, Standalone),
        ("Poppy", P(Void), FirstHit, Standalone),
        ("Renata Glasc", P(Void), FirstHit, Standalone),
        ("Urgot", P(Void), FirstHit, Standalone),
        ("Ziggs", P(Void), FirstHit, Standalone),
        // Every attack
        ("Kayle", E(_1), EveryHit, Standalone),
        ("Orianna", P(Min), EveryHit, Standalone),
        ("Thresh", E(_1Min), EveryHit, Standalone),
        // The next attacks
        ("Cho'Gath", E(Min), NextAttacks(3), Standalone),
        ("Evelynn", Q(_1), NextAttacks(3), Standalone),
        ("Hwei", E(_2), NextAttacks(3), Standalone),
        ("Nami", E(Min), NextAttacks(3), Standalone),
        ("Rek'Sai", Q(Min), NextAttacks(3), Standalone),
        ("Sett", Q(Min), NextAttacks(2), Standalone),
        ("Taric", P(Void), NextAttacks(2), Standalone),
        // Every few hits
        ("Braum", P(Void), NthHit(4), Standalone),
        ("Caitlyn", P(Void), NthAttack(6), Standalone),
        ("Ekko", P(Void), NthHit(3), Standalone),
        ("Jhin", P(Void), NthAttack(4), Standalone),
        ("Kai'Sa", P(_1), NthHit(5), Standalone),
        ("Kled", W(Void), NthAttack(4), Standalone),
        ("Sett", P(Void), NthAttack(2), Standalone),
        // While active
        ("Camille", R(Void), WhileActive, Standalone),
        ("Elise", P(Void), WhileActive, Standalone),
        ("Ivern", W(_1), WhileActive, Standalone),
        ("Kayle", P(Void), WhileActive, Standalone),
        ("Nautilus", W(Max), WhileActive, Standalone),
        ("Samira", P(Min), WhileActive, Standalone),
        ("Volibear", P(Void), WhileActive, Standalone),
    ]
};

/// The champion's metadata of `id`
fn attrs_of(champion: ChampionId, id: AbilityId) -> Option<Attrs> {
    let index = champion.index_of_ability(id)?;

    Some(champion.data().metadata[index].attributes)
}

#[test]
fn abilities_relate_to_attacks_as_described() {
    let mut wrong = Vec::new();

    for &(name, id, trigger, role) in ATTACK_ABILITIES {
        let input = game(name, &[]);
        let champion = realtime(&input).unwrap().current_player.champion_id;
        let found = attrs_of(champion, id).map(|attrs| (attrs.trigger(), attrs.role()));

        if found != Some((trigger, role)) {
            wrong.push(format!(
                "{name} {id:?}: {found:?}, not {trigger:?} {role:?}"
            ));
        }
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn listed_abilities_add_their_damage_to_attacks() {
    use ComboStep::{Ability, Attack};

    for &(name, id, trigger, role) in ATTACK_ABILITIES {
        let input = game(name, &[]);
        let eval = |combo: &[ComboStep]| {
            let out = with_combo(&input, combo).unwrap();
            let total = combo_of(&out).total;
            let column = ability_damage(&out, out.current_player.champion_id, id);
            (total, column, out.combo.len())
        };

        // Without the champion's own periodic or first hit damages
        let (plain, column, _) = eval(&[Attack]);

        match (trigger, role) {
            // The attack is hit at the same health as the bonus
            (Trigger::Direct, AttackRole::EmpowersAttack) => {
                let (total, _, steps) = eval(&[Ability(id)]);
                assert_eq!(steps, 2, "{name} {id:?}: an attack follows");
                close_damage(total, plain + column, 2);
            }
            (Trigger::Direct, AttackRole::IsAttack) => {
                let (_, _, steps) = eval(&[Ability(id)]);
                assert_eq!(steps, 1, "{name} {id:?} is the attack");
            }
            (Trigger::WhileActive, _) => {
                let (total, _, _) = eval(&[Ability(id), Attack]);
                close_damage(total, plain + column, 2);
            }
            _ => {}
        }
    }
}

#[test]
fn first_attack_passives_apply_once() {
    use ComboStep::Attack;

    for &(name, id, trigger, _) in ATTACK_ABILITIES {
        if trigger != Trigger::FirstHit {
            continue;
        }

        let input = game(name, &[]);
        let out = with_combo(&input, &[Attack, Attack, Attack]).unwrap();
        let column = ability_damage(&out, out.current_player.champion_id, id);
        let steps = combo_of(&out).steps;

        assert!(column > 0, "{name}");
        close_damage(steps[0], steps[1] + column, 2);
        close_damage(steps[1], steps[2], 1);
    }
}

#[test]
fn different_empowerments_share_one_attack() {
    use AbilityName::Void;
    use ComboStep::{Ability, Attack, Crit};
    let p = Ability(AbilityId::P(Void));
    let q = Ability(AbilityId::Q(Void));
    let input = game("Shaco", &[]);

    // Deceive's attack from behind is also a Backstab
    for (combo, expected) in [
        (&[q, p, Attack][..], &[q, p, Attack][..]),
        (&[q, p][..], &[q, p, Attack][..]),
        (&[q, p, Crit][..], &[q, p, Crit][..]),
        // The same one twice needs two attacks
        (&[q, p, q, Attack][..], &[q, p, Attack, q, Attack][..]),
    ] {
        let out = with_combo(&input, combo).unwrap();
        assert_eq!(&*out.combo, expected, "input {combo:?}");
    }

    let out = with_combo(&input, &[q, p, Attack]).unwrap();
    let damage = |id| ability_damage(&out, ChampionId::Shaco, id);
    let (deceive, backstab) = (damage(AbilityId::Q(Void)), damage(AbilityId::P(Void)));
    let row = combo_of(&out);

    assert!(deceive > 0 && backstab > 0);
    close_damage(row.steps[0], deceive, 1);
    close_damage(row.steps[1], backstab, 1);
    close_damage(row.steps[2], out.enemy_damages(0).attacks.basic_attack, 1);
    close_damage(row.total, row.steps[0] + row.steps[1] + row.steps[2], 2);
}

#[test]
fn abilities_use_the_empowered_hits_of_some_champions() {
    use AbilityName::{_1, _2, Max, Min, Void};
    use ComboStep::{Ability, Attack};

    // The next three attacks or abilities deal it
    for (name, empower, ability) in [
        ("Nami", AbilityId::E(Min), AbilityId::W(Max)),
        ("Evelynn", AbilityId::Q(_1), AbilityId::Q(Min)),
        ("Hwei", AbilityId::E(_2), AbilityId::Q(_2)),
    ] {
        let input = game(name, &[]);
        let ability = Ability(ability);
        let hits = [Attack, ability, Attack, ability, Attack];
        let empowered = [&[Ability(empower)][..], &hits].concat();
        let out = with_combo(&input, &empowered).unwrap();
        let bonus = ability_damage(&out, out.current_player.champion_id, empower);
        let plain = with_combo(&input, &hits).unwrap();

        assert!(bonus > 0, "{name}");
        close_damage(combo_of(&out).total, combo_of(&plain).total + 3 * bonus, 4);
        close_damage(
            combo_of(&out).steps[2],
            combo_of(&plain).steps[1] + bonus,
            1,
        );
        close_damage(combo_of(&out).steps[4], combo_of(&plain).steps[3], 1);
    }

    // Only the attacks of others do
    let input = game("Sett", &[]);
    let q = Ability(AbilityId::Q(Min));
    let e = Ability(AbilityId::E(Void));
    let out = with_combo(&input, &[q, e, Attack, Attack]).unwrap();
    let plain = with_combo(&input, &[e, Attack, Attack]).unwrap();
    let bonus = ability_damage(&out, ChampionId::Sett, AbilityId::Q(Min));

    assert_eq!(combo_of(&out).steps[1], combo_of(&plain).steps[0]);
    close_damage(combo_of(&out).total, combo_of(&plain).total + 2 * bonus, 3);
}

#[test]
fn ekko_third_hit_counts_his_abilities() {
    use AbilityName::Void;
    use ComboStep::{Ability, Attack};
    let input = game("Ekko", &[]);
    let q = Ability(AbilityId::Q(Void));

    // Both passes of Timewinder hit, so the attack after it is the third
    let out = with_combo(&input, &[q, Attack, Attack]).unwrap();
    let resonance = ability_damage(&out, ChampionId::Ekko, AbilityId::P(Void));
    let basic = out.enemy_damages(0).attacks.basic_attack;
    let steps = combo_of(&out).steps;

    assert!(resonance > 0);
    close_damage(steps[1], basic + resonance, 2);
    close_damage(steps[2], basic, 1);
}

#[test]
fn kaisa_fifth_plasma_stack_ruptures() {
    use AbilityName::{_1, Void};
    use ComboStep::{Ability, Attack};
    let input = game("Kai'Sa", &[]);
    let out = with_combo(&input, &[Attack; 6]).unwrap();
    let steps = combo_of(&out).steps;
    let ctx = out.enemy_damages(0).ctx;

    // Caustic Wounds grows with the stacks before the attack, and starts again
    // once the fifth consumes them
    let growth = steps[1] - steps[0];
    assert!(growth > 0);
    close_damage(steps[3], steps[0] + 3 * growth, 3);
    close_damage(steps[5], steps[0], 1);

    // 15% + 6% per 100 AP of the missing health, before the attack
    let missing = steps[..4].iter().sum::<i32>() as f32;
    let missing = missing + ctx.enemy_max_health - ctx.enemy_current_health;
    let ratio = 0.15 + 0.06 * ctx.ability_power / 100.0;
    let rupture = (missing * ratio * ctx.magic_multiplier()) as i32;
    assert!(rupture > 0);
    close_damage(steps[4], steps[0] + 4 * growth + rupture, 4);

    // Void Seeker applies two stacks
    let w = Ability(AbilityId::W(Void));
    let out = with_combo(&input, &[w, Attack]).unwrap();
    close_damage(combo_of(&out).steps[1], steps[0] + 2 * growth, 3);

    // Its rupture can be listed too, on an attack of its own
    let out = with_combo(&input, &[Ability(AbilityId::P(_1)), Attack]).unwrap();
    assert_eq!(out.combo.len(), 2);
    close_damage(combo_of(&out).steps[1], steps[0], 1);
}

#[test]
fn sett_punches_with_his_right_every_second_attack() {
    use AbilityName::Void;
    use ComboStep::Attack;
    let input = game("Sett", &[]);
    let out = with_combo(&input, &[Attack; 4]).unwrap();
    let right = ability_damage(&out, ChampionId::Sett, AbilityId::P(Void));
    let basic = out.enemy_damages(0).attacks.basic_attack;
    let steps = combo_of(&out).steps;

    assert!(right > 0);
    for (n, &step) in steps[..4].iter().enumerate() {
        close_damage(step, basic + (n as i32 % 2) * right, 2);
    }
}

#[test]
fn attacks_of_graves_hit_with_every_pellet() {
    use ComboStep::{Attack, Crit};
    let input = game("Graves", &[]);
    let out = with_combo(&input, &[Attack, Crit]).unwrap();
    let table = out.enemy_damages(0);

    // 100% AD each at level 18, and a third of it for each pellet after the first
    let ctx = table.ctx;
    let attack = 1.9992 * ctx.attack_damage * ctx.physical_multiplier();
    let steps = combo_of(&out).steps;

    close_damage(table.attacks.basic_attack, attack as i32, 1);
    close_damage(steps[0], attack as i32, 1);
    close_damage(steps[1], (attack * ctx.crit_damage() / 100.0) as i32, 2);
}

#[test]
fn attacks_of_ashe_grow_with_critical_strike_chance() {
    use ComboStep::Attack;
    let attack = |crit_chance| {
        let mut input = game("Ashe", &[]);
        input.active_player.champion_stats.crit_chance = crit_chance;
        input.active_player.champion_stats.crit_damage = 100.0;
        let out = with_combo(&input, &[Attack]).unwrap();
        close_damage(
            combo_of(&out).steps[0],
            out.enemy_damages(0).attacks.basic_attack,
            1,
        );
        combo_of(&out).steps[0]
    };

    let plain = attack(0.0);
    assert!(plain > 0);
    close_damage(attack(0.5), plain * 3 / 2, 1);
    close_damage(attack(1.0), plain * 2, 1);
}

#[test]
fn nether_blade_replaces_its_passive() {
    use AbilityName::{_1, Void};
    use ComboStep::{Ability, Attack};
    let input = game("Kassadin", &[]);
    let w = AbilityId::W(Void);
    let out = with_combo(&input, &[Ability(w), Attack]).unwrap();
    let ctx = out.enemy_damages(0).ctx;
    let basic = out.enemy_damages(0).attacks.basic_attack;

    // "deal increased bonus magic damage": 150 + 80% AP instead of 25 + 10% AP
    let increased = (150.0 + 0.8 * ctx.ability_power) * ctx.magic_multiplier();
    close_damage(combo_of(&out).total, basic + increased as i32, 2);
    assert!(ability_damage(&out, ChampionId::Kassadin, AbilityId::W(_1)) > 0);
}

#[test]
#[cfg(feature = "combos")]
fn combos_empower_attacks_without_casting_e() {
    use types::ComboElement::{self, Ability, Attack};

    const fn q() -> ComboElement {
        Ability(AbilityId::Q(AbilityName::Void))
    }

    // Tumble empowers the next attack; Condemn is cast on its own
    let combos = ChampionId::Vayne.combos();
    assert!(!combos.is_empty());
    for combo in combos {
        for pair in combo.windows(2) {
            assert!(pair[0] != q() || pair[1] == Attack, "{combo:?}");
        }
    }

    // A combo casts each of these once
    for (champion, id) in [
        (ChampionId::Volibear, AbilityId::E(AbilityName::Void)),
        (ChampionId::Ekko, AbilityId::E(AbilityName::Void)),
        (ChampionId::Kayle, AbilityId::E(AbilityName::Void)),
        (ChampionId::Hecarim, AbilityId::E(AbilityName::Min)),
        (ChampionId::Blitzcrank, AbilityId::E(AbilityName::Void)),
    ] {
        for combo in champion.combos() {
            let casts = combo.iter().filter(|&&step| step == Ability(id)).count();
            assert!(casts <= 1, "{champion:?} {combo:?}");
        }
    }
}

/// Every ability that grants attack damage for a while without dealing damage, with
/// what it grants in [`game`]: 200 attack damage, 100 ability power and every rank
const BUFFS: [(ChampionId, AbilityId, f32); 7] = {
    use AbilityId::*;
    use AbilityName::Void;

    [
        (ChampionId::Aatrox, R(Void), 80.0),
        (ChampionId::Janna, E(Void), 40.0),
        (ChampionId::Naafiri, W(Void), 44.0),
        (ChampionId::Olaf, R(Void), 80.0),
        (ChampionId::Riven, R(Void), 40.0),
        (ChampionId::Twitch, R(Void), 60.0),
        (ChampionId::Vayne, R(Void), 65.0),
    ]
};

#[test]
fn buffs_raise_the_attack_damage_of_the_next_steps() {
    use ComboStep::{Ability, Attack};

    for (champion, id, granted) in BUFFS {
        let input = game(champion.name(), &[]);
        let out = with_combo(&input, &[Attack, Ability(id), Attack]).unwrap();
        let [before, buff, after] = *combo_of(&out).steps else {
            panic!("{champion:?}: {:?}", out.combo)
        };
        let raised = granted * out.enemy_damages(0).ctx.physical_multiplier();

        assert_eq!(buff, 0, "{champion:?}");
        close_damage(after - before, math::helpers::round(raised), 2);
    }
}

#[test]
fn buffs_raise_the_damage_of_abilities() {
    use ComboStep::Ability;

    let ki_burst = AbilityId::W(AbilityName::Void);
    let input = game("Riven", &[]);
    let blade = Ability(AbilityId::R(AbilityName::Void));
    let out = with_combo(&input, &[blade, Ability(ki_burst)]).unwrap();

    let mut ctx = out.enemy_damages(0).ctx;
    ctx.attack_damage *= 1.2;
    let expected = ChampionId::Riven.eval(&ctx, ki_burst) * ctx.physical_multiplier();

    close_damage(combo_of(&out).steps[1], math::helpers::round(expected), 1);
}

#[test]
fn a_buff_cast_twice_does_not_stack() {
    use ComboStep::{Ability, Attack};

    for (champion, id, _) in BUFFS {
        let input = game(champion.name(), &[]);
        let once = with_combo(&input, &[Ability(id), Attack]).unwrap();
        let twice = with_combo(&input, &[Ability(id), Ability(id), Attack]).unwrap();

        assert_eq!(
            combo_of(&once).total,
            combo_of(&twice).total,
            "{champion:?}"
        );
    }
}

/// The game already shows the current attack damage, so listing a buff changes the
/// combo alone. A column would also count in the total of the row, which the
/// recommendations compare
#[test]
fn buffs_change_no_row() {
    use ComboStep::{Ability, Attack};

    for (champion, id, _) in BUFFS {
        assert!(champion.buffs().contains(&id), "{champion:?}");
        assert!(champion.index_of_ability(id).is_none(), "{champion:?}");

        let input = game(champion.name(), &[ItemId::TrinityForce]);
        let plain = with_combo(&input, &[]).unwrap();
        let out = with_combo(&input, &[Ability(id), Attack]).unwrap();

        assert_eq!(plain.damages.rows(), out.damages.rows());
        for r in 0..plain.damages.rows() {
            assert_eq!(plain.damages.row(r), out.damages.row(r), "{champion:?} {r}");
        }
    }
}

#[test]
fn every_buff_is_tested() {
    use strum::VariantArray;

    let buffs = <ChampionId as VariantArray>::VARIANTS
        .iter()
        .flat_map(|champion| champion.buffs().iter().map(move |&id| (*champion, id)))
        .collect::<Vec<_>>();

    assert_eq!(buffs, BUFFS.map(|(champion, id, _)| (champion, id)));
}

/// Wind Slash is the second cast of Blade of the Exile, which grants the attack damage
#[test]
#[cfg(feature = "combos")]
fn riven_casts_blade_of_the_exile_before_wind_slash() {
    use types::ComboElement::Ability;

    let blade = Ability(AbilityId::R(AbilityName::Void));

    for combo in ChampionId::Riven.combos() {
        let slash = combo.iter().position(
            |step| matches!(step, Ability(AbilityId::R(name)) if *name != AbilityName::Void),
        );

        if let Some(slash) = slash {
            assert!(combo[..slash].contains(&blade), "{combo:?}");
        }
    }
}
