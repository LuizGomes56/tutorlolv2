//! Every damage of a table is its formula at the row's context times the row's
//! modifiers, so it can be checked by hand

#![cfg(feature = "engine")]

use core::num::NonZeroU8;
use math::{
    ChampionId, ItemId, RuneId, TypeMetadata, calculator::calculator, model::*, riot::*, round,
};

/// Recomputes the ability, item and rune columns of row `r`. Returns how many
/// were not zero, to check that the test reaches the damages
fn assert_reproducible(
    table: &DamageTable,
    r: usize,
    champion: ChampionId,
    items: &[TypeMetadata<ItemId>],
    runes: &[TypeMetadata<RuneId>],
) -> usize {
    let row = table.row(r);
    let ctx = table.ctx(r);
    let modifiers = table.modifiers(r);
    let attack_type = champion.attack_type();
    let mut checked = 0;

    for (i, metadata) in champion.data().metadata.iter().enumerate() {
        let expected = round(
            modifiers.damages.modifier(metadata.damage_type)
                * modifiers.abilities.modifier(metadata.kind)
                * champion.eval(&ctx, metadata.kind),
        );

        assert_eq!(row.abilities[i], expected, "row {r}, {:?}", metadata.kind);
        checked += (expected != 0) as usize;
    }

    for (j, metadata) in items.iter().enumerate() {
        let modifier = modifiers.damages.modifier(metadata.damage_type);
        let [min, max] = metadata.kind.eval(&ctx, attack_type);

        for (k, formula) in [min, max].into_iter().enumerate() {
            let expected = round(modifier * formula);

            assert_eq!(
                row.items[2 * j + k],
                expected,
                "row {r}, {:?}",
                metadata.kind
            );
            checked += (expected != 0) as usize;
        }
    }

    for (j, metadata) in runes.iter().enumerate() {
        let modifier = modifiers.damages.modifier(metadata.damage_type);
        let [min, max] = metadata.kind.eval(&ctx, attack_type);

        for (k, formula) in [min, max].into_iter().enumerate() {
            let expected = round(modifier * formula);

            assert_eq!(
                row.runes[2 * j + k],
                expected,
                "row {r}, {:?}",
                metadata.kind
            );
            checked += (expected != 0) as usize;
        }
    }

    checked
}

#[test]
fn calculator_damages_are_their_formulas_times_the_modifiers() {
    // Shadowflame, Riftmaker and Axiom Arcanist raise the damages above what
    // the resists give, which the modifiers must carry
    let input = InputGame {
        active_player: InputActivePlayer {
            data: InputMinData {
                champion_id: ChampionId::Lux,
                items: &[
                    ItemId::Shadowflame,
                    ItemId::Riftmaker,
                    ItemId::LudensEcho,
                    ItemId::SpearOfShojin,
                ],
                item_exceptions: &[
                    ValueException::pack_item_id(ItemId::Riftmaker, 4),
                    ValueException::pack_item_id(ItemId::SpearOfShojin, 4),
                ],
                level: NonZeroU8::new(16).unwrap(),
                ..Default::default()
            },
            runes: &[RuneId::Electrocute, RuneId::AxiomArcanist],
            abilities: AbilityLevels {
                q: 5,
                w: 4,
                e: 5,
                r: 3,
            },
            ..Default::default()
        },
        enemy_players: Box::leak(Box::new([
            InputMinData {
                champion_id: ChampionId::Garen,
                level: NonZeroU8::new(16).unwrap(),
                ..Default::default()
            },
            InputMinData {
                champion_id: ChampionId::Kassadin,
                level: NonZeroU8::new(14).unwrap(),
                items: &[ItemId::MercurysTreads],
                ..Default::default()
            },
        ])),
        monsters: true,
        ..Default::default()
    };
    let out = calculator(input);
    let mut checked = 0;

    for r in 0..out.damages.rows() {
        checked += assert_reproducible(
            &out.damages,
            r,
            ChampionId::Lux,
            &out.items_meta,
            &out.runes_meta,
        );
    }

    assert!(checked > 50, "{checked} damages checked");

    // The modifiers carry the bonuses, not only the resists
    let modifiers = out.damages.modifiers(out.enemies.len() - 1);
    assert!(modifiers.damages.global_mod > 1.0);
    assert!(modifiers.abilities.r > modifiers.abilities.q);
}

#[test]
fn realtime_damages_are_their_formulas_times_the_modifiers() {
    let mut stats = RiotChampionStats::default();
    stats.attack_damage = 120.0;
    stats.ability_power = 400.0;
    stats.max_health = 2000.0;
    stats.current_health = 2000.0;
    stats.attack_speed = 0.8;
    stats.crit_damage = 175.0;
    stats.magic_penetration_flat = 18.0;

    let player = |name, id, team| RiotAllPlayers::new(name, id, team, NonZeroU8::new(16).unwrap());
    let mut me = player("Lux", "self", "ORDER");
    me.items = Box::new([
        RiotItems::new(ItemId::Shadowflame.riot_id()),
        RiotItems::new(ItemId::LudensEcho.riot_id()),
    ]);

    let mut active = RiotActivePlayer::new(
        "self",
        NonZeroU8::new(16).unwrap(),
        RiotAbilities::from_levels(AbilityLevels {
            q: 5,
            w: 4,
            e: 5,
            r: 3,
        }),
        stats,
    );
    active.full_runes.general_runes = Some(Box::new([
        RiotRune::new(RuneId::Electrocute.riot_id()),
        RiotRune::new(RuneId::AxiomArcanist.riot_id()),
    ]));

    let game = RiotRealtime::new(
        active,
        Box::new([
            me,
            player("Garen", "garen#TAG", "CHAOS"),
            player("Kassadin", "kassadin#TAG", "CHAOS"),
        ]),
        RiotRealtimeGameData::new(1800.0, 11),
    );
    let out = game.builder().with_purchases(true).eval().unwrap();
    let rows_per_enemy = out.rows_per_enemy();
    let mut checked = 0;

    for r in 0..out.damages.rows() {
        // A simulated purchase adds its item, and the components it consumes
        // deal nothing: only the abilities read the same
        let items: &[TypeMetadata<ItemId>] = match r % rows_per_enemy {
            0 => &out.items_meta,
            _ => &[],
        };

        checked += assert_reproducible(&out.damages, r, ChampionId::Lux, items, &out.runes_meta);
    }

    assert!(checked > 50, "{checked} damages checked");
    assert!(out.damages.modifiers(0).abilities.r > 1.0);
}
