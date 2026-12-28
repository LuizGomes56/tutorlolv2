//! Executes end a combo: the target dies on the step that leaves it below a threshold
#![cfg(feature = "engine")]

use core::num::NonZeroU8;
use math::{
    AbilityId, AbilityName, ChampionId, ItemId, L_MSTR, calculator::calculator_with_combo, model::*,
};

const MAX_HEALTH: f32 = 10_000.0;
const ATTACK: ComboStep = ComboStep::Attack;
const R: ComboStep = ComboStep::Ability(AbilityId::R(AbilityName::Void));

/// A player whose attack deals 100 damage, against a target without resistances
struct Fight {
    champion_id: ChampionId,
    items: &'static [ItemId],
    stacks: u32,
    dragons: Dragons,
    r: u8,
}

impl Fight {
    fn new(champion_id: ChampionId) -> Self {
        Self {
            champion_id,
            items: &[],
            stacks: 0,
            dragons: Dragons::default(),
            r: 3,
        }
    }

    fn out(&self, combo: &[ComboStep], health: f32) -> OutputGame {
        let base =
            self.champion_id
                .map_base_stats(NonZeroU8::new(18).unwrap(), false, Default::default());
        let stats = PlayerStats {
            attack_damage: base.attack_damage,
            max_health: 2000.0,
            current_health: 2000.0,
            attack_speed: 1.0,
            ..PlayerStats::default()
        };
        let enemies = [InputMinData {
            champion_id: ChampionId::Garen,
            level: NonZeroU8::new(18).unwrap(),
            stats: Some(EnemyStats {
                armor: 0.0,
                magic_resist: 0.0,
                max_health: MAX_HEALTH,
                current_health: health,
            }),
            ..Default::default()
        }];
        let input = InputGame {
            active_player: InputActivePlayer {
                data: InputMinData {
                    champion_id: self.champion_id,
                    items: self.items,
                    stacks: self.stacks,
                    level: NonZeroU8::new(18).unwrap(),
                    stats: Some(stats),
                    ..Default::default()
                },
                abilities: AbilityLevels {
                    q: 5,
                    w: 5,
                    e: 5,
                    r: self.r,
                },
                ..Default::default()
            },
            enemy_players: &enemies,
            dragons: self.dragons,
            monsters: true,
            ..Default::default()
        };

        calculator_with_combo(input, combo).unwrap()
    }

    fn kill_step(&self, combo: &[ComboStep], health: f32) -> Option<usize> {
        self.out(combo, health).damages.combo(0).unwrap().kill_step
    }

    fn total(&self, combo: &[ComboStep], health: f32) -> f32 {
        self.out(combo, health).damages.combo(0).unwrap().total as f32
    }

    /// The last step of `combo` kills if it leaves the target just below `threshold`,
    /// and doesn't just above it
    fn assert_executes(&self, combo: &[ComboStep], threshold: f32) {
        // Damages may read the health of the target, so they are found at each one
        let after = |left: f32| {
            let mut health = left;

            for _ in 0..8 {
                health = left + self.total(combo, health);
            }

            health
        };
        let last = Some(combo.len() - 1);

        assert_eq!(self.kill_step(combo, after(threshold - 3.0)), last);
        assert_eq!(self.kill_step(combo, after(threshold + 3.0)), None);
    }
}

#[test]
fn the_collector_executes_below_five_percent() {
    let mut fight = Fight::new(ChampionId::Garen);
    let health = 500.0 + fight.total(&[ATTACK], 1000.0) - 5.0;

    assert_eq!(fight.kill_step(&[ATTACK], health), None);

    fight.items = &[ItemId::TheCollector];
    fight.assert_executes(&[ATTACK], 500.0);
    // The health that an execute takes isn't damage
    assert!(fight.total(&[ATTACK], health) < health);
}

#[test]
fn the_aspect_of_the_dragon_executes_below_twenty_percent() {
    let mut fight = Fight::new(ChampionId::Garen);
    fight.dragons.aspect = Some(0);

    fight.assert_executes(&[ATTACK], 2000.0);
    fight.assert_executes(&[ATTACK, ATTACK], 2000.0);
}

#[test]
fn monsters_are_not_executed() {
    let mut fight = Fight::new(ChampionId::Garen);
    fight.dragons.aspect = Some(0);
    fight.items = &[ItemId::TheCollector];

    for attacks in 1..64 {
        let out = fight.out(&vec![ATTACK; attacks], MAX_HEALTH);

        for r in 1..1 + L_MSTR {
            let row = out.damages.combo(r).unwrap();
            assert_eq!(row.kill_step.is_some(), row.final_health <= 0, "row {r}");
        }
    }
}

#[test]
fn syndra_needs_a_hundred_splinters() {
    let mut fight = Fight::new(ChampionId::Syndra);
    fight.stacks = 100;
    fight.assert_executes(&[R], 1500.0);

    fight.stacks = 99;
    assert_eq!(
        fight.kill_step(&[R], 1400.0 + fight.total(&[R], 5000.0)),
        None
    );
}

#[test]
fn urgot_executes_until_the_end_of_the_combo() {
    let fight = Fight::new(ChampionId::Urgot);

    fight.assert_executes(&[R], 2500.0);
    fight.assert_executes(&[R, ATTACK], 2500.0);
    // His passive also deals damage on the first attack, R comes after it
    fight.assert_executes(&[ATTACK, ATTACK, R], 2500.0);
}

#[test]
fn an_ability_that_is_not_learned_does_not_execute() {
    let mut fight = Fight::new(ChampionId::Urgot);
    fight.r = 0;

    assert_eq!(fight.kill_step(&[R, ATTACK], 2400.0), None);
}

#[test]
fn smolder_executes_burning_targets_at_225_stacks() {
    let q = ComboStep::Ability(AbilityId::Q(AbilityName::Min));
    let mut fight = Fight::new(ChampionId::Smolder);

    fight.stacks = 225;
    fight.assert_executes(&[q], 650.0);
    fight.assert_executes(&[q, ATTACK], 650.0);

    fight.stacks = 224;
    assert_eq!(
        fight.kill_step(&[q], 640.0 + fight.total(&[q], 2000.0)),
        None
    );
}

#[test]
fn aurelion_sol_executes_by_his_stardust() {
    let e = ComboStep::Ability(AbilityId::E(AbilityName::Max));
    let mut fight = Fight::new(ChampionId::AurelionSol);

    fight.assert_executes(&[e], 500.0);

    // 5% + 2.6% per 100 stardust
    fight.stacks = 250;
    fight.assert_executes(&[e], 1150.0);
}

#[test]
fn draven_executes_below_his_adoration_stacks() {
    let mut fight = Fight::new(ChampionId::Draven);
    let r = ComboStep::Ability(AbilityId::R(AbilityName::Max));

    fight.stacks = 300;
    fight.assert_executes(&[r], 300.0);
    // Only R does
    assert_eq!(
        fight.kill_step(&[ATTACK], 290.0 + fight.total(&[ATTACK], 1000.0)),
        None
    );
}

#[test]
fn locke_executes_by_the_rank_of_his_ultimate_and_his_stacks() {
    let mut fight = Fight::new(ChampionId::Locke);

    fight.assert_executes(&[R], 1200.0);

    fight.stacks = 4;
    fight.assert_executes(&[R], 1400.0);

    fight.r = 1;
    fight.assert_executes(&[R], 1200.0);
}

/// Targets above the threshold take half of it as damage, whatever it leaves them with
#[test]
fn pyke_executes_who_is_already_below_the_threshold() {
    let fight = Fight::new(ChampionId::Pyke);

    // 550 at level 18, without bonus attack damage nor lethality
    assert_eq!(fight.kill_step(&[R], 548.0), Some(0));
    assert_eq!(fight.kill_step(&[R], 552.0), None);
}

#[test]
fn zeri_executes_with_an_uncharged_attack() {
    let fight = Fight::new(ChampionId::Zeri);
    let attack = ComboStep::Ability(AbilityId::P(AbilityName::Min));

    // 160 at level 18, without ability power
    assert_eq!(fight.kill_step(&[attack], 158.0), Some(0));
    assert_eq!(fight.kill_step(&[attack], 162.0), None);
}
