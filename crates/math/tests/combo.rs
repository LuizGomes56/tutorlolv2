#![cfg(feature = "engine")]

use core::num::NonZeroU8;
use math::{
    AbilityId, AbilityName, AttackRole, ChampionId, ItemId,
    combo::{ComboError, MAX_COMBO_STEPS},
    model::*,
    realtime::{RealtimeError, realtime, realtime_with_combo},
    riot::*,
};

fn game(champion: &'static str, items: &[ItemId]) -> RiotRealtime<'static> {
    let stats = PlayerStats {
        attack_damage: 200.0,
        ability_power: 100.0,
        max_health: 2000.0,
        current_health: 2000.0,
        attack_speed: 1.0,
        crit_damage: 175.0,
        armor_penetration_percent: 1.0,
        magic_penetration_percent: 1.0,
        ..PlayerStats::default()
    };

    let player = |name, id, team, items: Box<[RiotItems]>| RiotAllPlayers {
        champion_name: name,
        raw_champion_name: "",
        raw_skin_name: "",
        riot_id: id,
        team,
        position: "TOP",
        level: NonZeroU8::new(18).unwrap(),
        items,
        scores: RiotScoreboard {
            kills: 0,
            deaths: 0,
            assists: 0,
            creep_score: 0,
        },
    };

    let items = items
        .iter()
        .map(|item| RiotItems {
            item_id: item.riot_id(),
        })
        .collect();

    RiotRealtime {
        active_player: RiotActivePlayer {
            abilities: RiotAbilities {
                q: RiotAbility { ability_level: 5 },
                w: RiotAbility { ability_level: 5 },
                e: RiotAbility { ability_level: 5 },
                r: RiotAbility { ability_level: 3 },
            },
            champion_stats: stats,
            full_runes: RiotFullRunes {
                general_runes: None,
            },
            level: NonZeroU8::new(18).unwrap(),
            riot_id: "self",
        },
        all_players: vec![
            player(champion, "self", "ORDER", items),
            player("Aatrox", "enemy", "CHAOS", Box::new([])),
        ]
        .into_boxed_slice(),
        events: RiotRealtimeEvents {
            events: Box::new([]),
        },
        game_data: RiotRealtimeGameData {
            game_time: 1800.0,
            map_number: 11,
        },
    }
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
            row.total, expected as i32,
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
    let input = game("Gnar", &[]);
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
    let input = game("Gnar", &[ItemId::BladeOfTheRuinedKing]);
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
    let input = game("Gnar", &[ItemId::BlackCleaver]);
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
    let unknown = AbilityId::Q(AbilityName::_8);

    // Damaging items that are not simulated can only be listed when owned
    let not_candidate = <ItemId as strum::VariantArray>::VARIANTS
        .iter()
        .copied()
        .find(|item| {
            item.deals_damage()
                && !ItemId::SIML.contains(item)
                && !item.data().metadata.attributes.onhit_min()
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
    let nashor = ItemId::SIML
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

fn siml(item: ItemId) -> usize {
    ItemId::SIML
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

    assert_eq!(ranking.len(), ItemId::L_SIML);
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
    let input = game("Gnar", &[]);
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
    realtime_with_combo(input, combo, false)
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
    let (k, component) = ItemId::SIML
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
        let ctx = realtime_with_combo(&input, &[ComboStep::Attack], consume)
            .unwrap()
            .siml_damages(0, k)
            .ctx;

        ctx.ability_power + ctx.attack_damage + ctx.max_health + ctx.armor + ctx.magic_resist
    };

    assert!(stats(true) < stats(false), "{:?}", ItemId::SIML[k]);
}
