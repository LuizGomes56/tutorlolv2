//! Rows of the damage table read by what deals each damage, see `DamageView`

#![cfg(feature = "engine")]

use core::num::NonZeroU8;
use math::{
    ChampionId, ItemId, L_TWRD, Monster, RuneId,
    calculator::calculator_with_combo,
    model::*,
    realtime::{RealtimeBuilder, realtime},
    riot::*,
};

const OWNED: ItemId = ItemId::BladeOfTheRuinedKing;
const RUNE: RuneId = RuneId::Electrocute;

fn game() -> RiotRealtime<'static> {
    let mut stats = RiotChampionStats::default();
    stats.attack_damage = 200.0;
    stats.ability_power = 100.0;
    stats.max_health = 2000.0;
    stats.current_health = 2000.0;
    stats.attack_speed = 1.0;
    stats.crit_damage = 175.0;
    stats.armor_penetration_percent = 1.0;
    stats.magic_penetration_percent = 1.0;

    let player = |name, id, team| RiotAllPlayers::new(name, id, team, NonZeroU8::new(18).unwrap());
    let mut me = player("Lux", "self", "ORDER");
    me.items = Box::new([RiotItems::new(OWNED.riot_id())]);

    let mut active = RiotActivePlayer::new(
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
    active.full_runes.general_runes = Some(Box::new([RiotRune::new(RUNE.riot_id())]));

    RiotRealtime::new(
        active,
        Box::new([
            me,
            player("Garen", "garen#TAG", "CHAOS"),
            player("Ahri", "ahri#TAG", "CHAOS"),
        ]),
        RiotRealtimeGameData::new(1800.0, 11),
    )
}

#[test]
fn enemies_are_found_by_riot_id_and_champion() {
    let input = game();
    let out = realtime(&input).unwrap();

    let ahri = out.enemy_index("ahri#TAG").unwrap();
    assert_eq!(out.enemies[ahri].champion_id, ChampionId::Ahri);
    assert_eq!(out.enemy_index_of(ChampionId::Ahri), Some(ahri));
    assert_eq!(out.enemy_index("nobody"), None);
    assert!(out.enemy_view(out.enemies.len()).is_none());
}

#[test]
fn abilities_are_labeled_in_the_champion_order() {
    let input = game();
    let out = realtime(&input).unwrap();
    let view = out.enemy_view(0).unwrap();
    let metadata = ChampionId::Lux.data().metadata;

    let abilities = view.abilities().collect::<Vec<_>>();
    assert_eq!(abilities.len(), metadata.len());

    for (i, ability) in abilities.iter().enumerate() {
        assert_eq!(ability.metadata, metadata[i]);
        assert_eq!(ability.damage, out.enemy_damages(0).abilities[i]);
    }

    // The first column of each ability
    for ability in &abilities {
        let first = abilities
            .iter()
            .find(|a| a.kind() == ability.kind())
            .unwrap();
        assert_eq!(view.ability(ability.kind()), Some(first.damage));
    }
}

#[test]
fn owned_items_and_runes_are_pairs() {
    let input = game();
    let out = input.builder().with_purchases(true).eval().unwrap();
    let view = out.enemy_view(0).unwrap();
    let damages = out.enemy_damages(0);

    let bork = view.item(OWNED).unwrap();
    let k = out.items_meta.iter().position(|m| m.kind == OWNED).unwrap();
    assert_eq!(bork.minimum_damage, damages.items[2 * k]);
    assert_eq!(bork.maximum_damage, damages.items[2 * k + 1]);
    assert!(bork.minimum_damage > 0);

    // The base row reserves the purchase pair, but has no purchase
    assert_eq!(view.items().count(), out.items_meta.len());

    let rune = view.rune(RUNE).unwrap();
    let k = out.runes_meta.iter().position(|m| m.kind == RUNE).unwrap();
    assert_eq!(rune.minimum_damage, damages.runes[2 * k]);
    assert_eq!(view.rune(RuneId::Conqueror), None);
}

#[test]
fn a_purchase_is_found_by_its_item() {
    let input = game();
    let out = input.builder().with_purchases(true).eval().unwrap();
    let candidate = *out
        .siml_items
        .iter()
        .find(|item| item.deals_damage() && **item != OWNED)
        .unwrap();

    let view = out.purchase_view(1, candidate).unwrap();
    let i = out.siml_index(candidate).unwrap();
    let raw = out.siml_damages(1, i);
    let last = raw.items.len() - 2;

    assert_eq!(view.purchase.map(|m| m.kind), Some(candidate));
    assert_eq!(view.items().last().unwrap().kind(), candidate);
    assert_eq!(
        view.item(candidate),
        Some(RangeDamage {
            minimum_damage: raw.items[last],
            maximum_damage: raw.items[last + 1],
        })
    );
    assert_eq!(view.sum(), raw.sum());

    let not_simulated = <ItemId as strum::VariantArray>::VARIANTS
        .iter()
        .find(|&&item| out.siml_index(item).is_none())
        .unwrap();
    assert!(out.purchase_view(1, *not_simulated).is_none());
}

#[test]
fn combo_steps_are_labeled() {
    use ComboStep::Attack;
    let input = game();
    let out = RealtimeBuilder::new(&input)
        .with_combo(&[Attack; 40])
        .with_purchases(true)
        .eval()
        .unwrap();
    let combo = out.enemy_combo(0).unwrap();

    let steps = combo.steps().collect::<Vec<_>>();
    assert_eq!(steps.len(), out.combo.len());
    assert!(steps.iter().all(|(step, _)| *step == Attack));
    // Each step is rounded on its own, the total once
    let sum = steps.iter().map(|(_, damage)| damage).sum::<i32>();
    assert!((sum - combo.total()).abs() <= steps.len() as i32);

    // 40 attacks kill Garen
    let (index, step) = combo.kill_step().unwrap();
    assert_eq!(step, out.combo[index]);
    assert!(combo.final_health() <= 0);

    let ranked = out.combo_ranking_items(0).collect::<Vec<_>>();
    let indexes = out.combo_ranking(0);
    assert_eq!(ranked.len(), indexes.len());
    for (item, &i) in ranked.iter().zip(indexes) {
        assert_eq!(*item, out.siml_items[i as usize]);
        assert!(out.purchase_combo(0, *item).is_some());
    }

    let rank = out.item_ranking(0);
    assert!(
        rank.iter()
            .all(|rank| rank.item_id == out.siml_items[rank.index])
    );
}

#[test]
fn no_combo_has_no_combo_view() {
    let input = game();
    let out = realtime(&input).unwrap();

    assert!(out.enemy_combo(0).is_none());
    assert_eq!(out.combo_ranking_items(0).count(), 0);
}

#[test]
fn calculator_rows_are_found_by_monster() {
    let input = InputGame {
        active_player: InputActivePlayer {
            data: InputMinData {
                champion_id: ChampionId::Lux,
                items: &[OWNED],
                level: NonZeroU8::new(18).unwrap(),
                ..Default::default()
            },
            abilities: AbilityLevels {
                q: 5,
                w: 5,
                e: 5,
                r: 3,
            },
            ..Default::default()
        },
        enemy_players: Box::leak(Box::new([InputMinData {
            champion_id: ChampionId::Garen,
            level: NonZeroU8::new(18).unwrap(),
            ..Default::default()
        }])),
        monsters: true,
        ..Default::default()
    };
    let out = calculator_with_combo(input, &[ComboStep::Attack; 3]).unwrap();

    for (m, &monster) in <Monster as strum::VariantArray>::VARIANTS
        .iter()
        .enumerate()
    {
        assert_eq!(
            out.monster_view(monster).unwrap().damages,
            out.monster_damages(m).unwrap()
        );
        assert_eq!(
            out.monster_combo(monster).unwrap().row,
            out.damages.combo(1 + m).unwrap()
        );
    }

    let garen = out.enemy_view(0).unwrap();
    assert_eq!(garen.damages, out.damages.row(0));
    assert!(garen.item(OWNED).unwrap().minimum_damage > 0);
    assert_eq!(out.enemy_combo(0).unwrap().steps().count(), out.combo.len());
    assert!(out.enemy_view(1).is_none());

    assert_eq!(out.tower_damage(0), Some(out.tower_damages[0]));
    assert_eq!(out.tower_damage(L_TWRD), None);
}

#[test]
fn builder_without_options_is_realtime() {
    let input = game();

    assert_eq!(RealtimeBuilder::new(&input).eval(), realtime(&input));
    assert_eq!(input.builder().eval(), input.eval());
    assert!(realtime(&input).unwrap().combo.is_empty());
}

#[test]
fn builder_options_reach_the_result() {
    use ComboStep::Attack;
    let input = game();
    let combo = [Attack, Attack];
    let out = input.builder().with_combo(&combo).eval().unwrap();

    assert_eq!(out.combo.len(), combo.len());
    assert!(out.enemy_combo(0).is_some());

    let request = math::riot::RealtimeRequest {
        frame: input.clone(),
        combo: combo.into(),
        consume_components: true,
        purchases: true,
        known: KnownGame::default(),
    };
    let consumed = input
        .builder()
        .with_combo(&combo)
        .with_consume_components(true)
        .with_purchases(true)
        .eval();
    assert_eq!(request.eval(), consumed);
}
