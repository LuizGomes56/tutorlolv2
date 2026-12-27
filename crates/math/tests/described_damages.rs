//! Damages the wiki writes only in the description of an ability, without a label of
//! their own. The values here are written by hand from those descriptions, so they
//! don't come from the generators that read them

#![cfg(feature = "engine")]

use math::{AbilityId, AbilityName, ChampionId, Ctx, Trigger};
use types::{
    CtxFields, DamageType, MapMode,
    TargetGroup::{self, Minions, Monsters, NonChampions},
    TargetKind,
};

use AbilityId::*;
use AbilityName::*;
use DamageType::*;
use MapMode::{Aram, Arena};

const KINDS: [TargetKind; 4] = [
    TargetKind::Champion,
    TargetKind::Minion,
    TargetKind::Monster,
    TargetKind::EpicMonster,
];

const AD: f32 = 150.0;
const BONUS_AD: f32 = 60.0;
const AP: f32 = 120.0;

/// What a damage is written from: its context, and what the context hides
struct Case {
    champion_id: ChampionId,
    ctx: Ctx,
    kind: TargetKind,
    map: MapMode,
    rank: f32,
    max_health: f32,
    missing_health: f32,
}

impl Case {
    fn new(
        champion_id: ChampionId,
        (level, rank): (f32, u8),
        (max_health, left): (f32, f32),
        map: MapMode,
        kind: TargetKind,
    ) -> Self {
        let ctx = CtxFields {
            level,
            q_level: rank,
            w_level: rank,
            e_level: rank,
            r_level: rank.min(3),
            ability_power: AP,
            attack_damage: AD,
            base_ad: AD - BONUS_AD,
            armor: 200.0,
            base_armor: 100.0,
            magic_resist: 130.0,
            base_magic_resist: 50.0,
            max_health: 2500.0,
            current_health: 2500.0,
            base_health: 1800.0,
            enemy_max_health: max_health,
            enemy_current_health: max_health * left,
            target_kind: kind,
            map,
            ..Default::default()
        }
        .build();

        Self {
            champion_id,
            ctx,
            kind,
            map,
            rank: rank as f32,
            max_health,
            missing_health: max_health * (1.0 - left),
        }
    }

    /// `start` at level 1 and `end` at level 18, the same amount per level
    fn level(&self, start: f32, end: f32) -> f32 {
        start + (end - start) / 17.0 * (self.ctx.level - 1.0)
    }

    /// The last of `values` whose level is reached
    fn at_level(&self, values: &[(f32, f32)]) -> f32 {
        values
            .iter()
            .rev()
            .find(|(level, _)| self.ctx.level >= *level)
            .unwrap_or(&values[0])
            .1
    }

    /// `value` against `targets`, else `other`
    fn against(&self, targets: TargetGroup, value: f32, other: f32) -> f32 {
        match targets.contains(self.kind) {
            true => value,
            false => other,
        }
    }

    /// `value` on `map`, else `other`
    fn on(&self, map: MapMode, value: f32, other: f32) -> f32 {
        match self.map == map {
            true => value,
            false => other,
        }
    }

    /// `value` of the health of the target
    fn of_health(&self, ratio: f32) -> f32 {
        ratio * self.max_health
    }

    fn other(&self, ability: AbilityId) -> f32 {
        self.champion_id.eval(&self.ctx, ability)
    }

    /// A pellet of Graves
    fn pellet(&self) -> f32 {
        let level = self.ctx.level;
        AD * (0.6895 + 0.01765 * level * (0.595 + 0.0225 * (level - 1.0)))
    }

    /// A hit of Kayn's Reaping Slash as Rhaast
    fn darkin_slash(&self) -> f32 {
        let ratio = self.on(Arena, 0.03, 0.06) + self.on(Arena, 0.025, 0.035) * BONUS_AD / 100.0;
        let damage = 0.65 * AD + self.of_health(ratio);
        let cap = 200.0 + 50.0 * (self.rank - 1.0);

        self.against(Monsters, damage.min(cap), damage) + self.against(NonChampions, 40.0, 0.0)
    }
}

type Described = (ChampionId, AbilityId, DamageType, fn(&Case) -> f32);

const DESCRIBED: &[Described] = &[
    // The additional shot
    (ChampionId::Akshan, P(_1), Physical, |c| {
        AD * c.against(Minions, 1.0, 0.5)
    }),
    // The smite, then the attack launched from the sky
    (ChampionId::Aphelios, R(Void), Physical, |c| {
        c.at_level(&[(6.0, 125.0), (11.0, 175.0), (16.0, 225.0)]) + 0.2 * BONUS_AD + AP + AD
    }),
    (ChampionId::Cassiopeia, E(Void), Magic, |c| {
        c.level(50.0, 120.0) + 0.2 * AP
    }),
    // Under 30% of the maximum health
    (ChampionId::Ekko, W(Void), Magic, |c| {
        let ratio = c.on(Arena, 0.04, 0.03) + 0.03 * AP / 100.0;
        let damage = ratio * c.missing_health;

        match c.missing_health > 0.7 * c.max_health {
            true => c.against(NonChampions, damage.clamp(15.0, 150.0), damage),
            false => 0.0,
        }
    }),
    // The 4 ticks of the tornado
    (ChampionId::Galio, Q(_1), Magic, |c| {
        let tick = c.of_health(0.02 + 0.01 * AP / 100.0);
        4.0 * c.against(Monsters, tick.min(150.0), tick)
    }),
    // The on-hit damage of her spider form, by the rank of R
    (ChampionId::Elise, P(Void), Magic, |c| {
        let base = 14.0 + 10.0 * (c.rank.min(3.0) - 1.0);
        c.on(Arena, c.level(15.0, 45.0), base) + 0.15 * AP
    }),
    // The one pellet that hits from afar; his attacks hit with 4
    (ChampionId::Graves, P(Min), Physical, |c| c.pellet()),
    (ChampionId::Gwen, E(Void), Magic, |_| 15.0 + 0.2 * AP),
    (ChampionId::Hwei, P(Void), Magic, |c| {
        c.level(40.0, 285.0) + 0.35 * AP
    }),
    // The first attack as Mercury Hammer
    (ChampionId::Jayce, R(Void), Magic, |c| {
        let values = [(1.0, 25.0), (6.0, 60.0), (11.0, 95.0), (16.0, 130.0)];
        c.at_level(&values) + 0.3 * BONUS_AD
    }),
    // All Out, with 100 bonus armor and 80 bonus magic resistance
    (ChampionId::KSante, P(_1), Physical, |c| {
        c.of_health(0.01 + 0.01 + 0.008)
    }),
    (ChampionId::Kayn, Q(_1Min), Physical, Case::darkin_slash),
    (ChampionId::Kayn, Q(_1Max), Physical, |c| {
        2.0 * c.darkin_slash()
    }),
    (ChampionId::Kayn, R(_1), Physical, |c| {
        c.of_health(c.on(Arena, 0.07, 0.15) + c.on(Arena, 0.05, 0.1) * BONUS_AD / 100.0)
    }),
    // One projectile, the 3 of a cast and the most she holds
    (ChampionId::Mel, P(Min), Magic, |c| {
        c.level(4.0, 30.0) + 0.04 * AP
    }),
    (ChampionId::Mel, P(_1), Magic, |c| {
        3.0 * (c.level(4.0, 30.0) + 0.04 * AP)
    }),
    (ChampionId::Mel, P(Max), Magic, |c| {
        9.0 * (c.level(4.0, 30.0) + 0.04 * AP)
    }),
    // Each secondary target
    (ChampionId::Nocturne, P(_1), Physical, |c| {
        1.2 * AD * c.against(Minions, 0.5, 1.0)
    }),
    (ChampionId::Nunu, P(Void), Physical, |_| 0.3 * AD),
    // What Mortal Will adds
    (ChampionId::Pantheon, Q(Void), Physical, |c| {
        let ratio = c.against(Monsters, 0.8, c.against(Minions, 0.7, 1.0));
        ratio * (c.level(20.0, 240.0) + 1.15 * BONUS_AD)
    }),
    // The whole channel
    (ChampionId::Pantheon, E(_1), Physical, |c| {
        AD * c.against(Minions, 0.5, 1.0)
    }),
    // Each secondary target of an Overcharged attack
    (ChampionId::Zeri, R(_1), Physical, |_| 0.4 * AD),
    (ChampionId::Rell, P(Void), Magic, |_| {
        0.05 * 200.0 + 0.05 * 130.0
    }),
    // With 4 Ferocity
    (ChampionId::Rengar, Q(_1), Physical, |c| {
        let base = match c.ctx.level {
            level @ ..9.0 => 35.0 + 15.0 * (level - 1.0),
            level => 150.0 + 10.0 * (level - 9.0),
        };
        base + c.on(Arena, 0.55, c.on(Aram, 0.4, 0.2)) * AD
    }),
    (ChampionId::Rengar, W(_1), Magic, |c| {
        let monsters = c.against(Monsters, c.level(65.0, 130.0), 0.0);
        c.level(50.0, 220.0) + c.on(Arena, 1.05, 0.8) * AP + monsters
    }),
    (ChampionId::Rengar, E(_1), Physical, |c| {
        c.level(50.0, 305.0) + 0.8 * BONUS_AD
    }),
    (ChampionId::Rengar, R(Void), Physical, |_| AD),
    (ChampionId::Riven, P(Void), Physical, |c| {
        c.level(0.3, 0.45) * AD + c.against(Monsters, 50.0, 0.0)
    }),
    // From behind, and under 30% of the maximum health
    (ChampionId::Shaco, E(_1Min), Magic, |c| {
        c.level(15.0, 30.0) + 0.1 * BONUS_AD + 0.1 * AP
    }),
    (ChampionId::Shaco, E(_1Max), Magic, |c| {
        1.5 * (c.level(15.0, 30.0) + 0.1 * BONUS_AD + 0.1 * AP)
    }),
    (ChampionId::Shyvana, Q(_2), Magic, |c| {
        let damage = c.of_health(0.01 + 0.011 * BONUS_AD / 100.0);
        c.against(NonChampions, damage.clamp(10.0, 200.0), damage)
    }),
    // The whole time on the scorched ground
    (ChampionId::Shyvana, E(_1), Magic, |c| {
        c.at_level(&[(6.0, 30.0), (11.0, 40.0), (16.0, 50.0)]) + 0.1 * AP
    }),
    // The slam of the boulder, on top of what every empowered attack deals
    (ChampionId::Skarner, Q(_1), Physical, |c| {
        let slam = c.of_health(c.on(Arena, 0.12, 0.11));
        let cap = 150.0 + 50.0 * (c.rank - 1.0);
        c.other(Q(Min)) + c.against(Monsters, slam.min(cap), slam)
    }),
    // Power Chord after Hymn of Valor
    (ChampionId::Sona, P(_1), Magic, |c| {
        let base = match c.ctx.level {
            level @ ..8.0 => 20.0 + 10.0 * (level - 1.0),
            level => 90.0 + 15.0 * (level - 8.0),
        };
        1.5 * (base + 0.2 * AP)
    }),
    // What Awaken adds to each empowered attack, with 700 bonus health
    (ChampionId::Udyr, Q(_1), Physical, |c| {
        let bonus_ad = c.on(Arena, 0.03, 0.015) * BONUS_AD / 100.0;
        c.of_health(c.level(0.02, 0.04) + bonus_ad + 0.007)
    }),
    // The 6 strikes of an attack
    (ChampionId::Udyr, Q(_2), Magic, |c| {
        let base = c.on(Arena, c.level(0.01, 0.02), c.level(0.015, 0.03));
        let strike = c.of_health(base + c.on(Arena, 0.009, 0.006) * AP / 100.0);
        let strike = c.against(Minions, strike.max(c.level(40.0, 160.0)), strike);
        6.0 * c.against(Monsters, strike.min(15.0 + BONUS_AD + 0.5 * AP), strike)
    }),
    (ChampionId::Udyr, R(Void), Magic, |c| {
        c.level(10.0, 40.0) + 0.35 * AP
    }),
    // What Awaken adds to the 8 ticks of the storm
    (ChampionId::Udyr, R(_1), Magic, |c| {
        let ratio = c.level(0.08, 0.14) + c.on(Arena, 0.05, 0.035) * AP / 100.0;
        let tick = c.of_health(ratio) / 8.0;
        let monsters = tick.clamp(c.level(5.0, 35.0), c.level(10.0, 50.0));
        let minions = c.at_level(&[(1.0, 0.5), (6.0, 0.6), (11.0, 0.7), (16.0, 0.8)]);
        8.0 * c.against(Monsters, monsters, tick * c.against(Minions, minions, 1.0))
    }),
    // Each secondary target
    (ChampionId::Xayah, P(Void), Physical, |c| {
        AD * c.at_level(&[(1.0, 0.35), (7.0, 0.45), (13.0, 0.55)])
    }),
    // The additional feather
    (ChampionId::Xayah, W(Void), Physical, |_| 0.25 * AD),
    // Arc of Ruin
    (ChampionId::Yunara, R(Void), Magic, |c| {
        160.0 * c.rank.min(3.0) + 1.2 * BONUS_AD + 0.75 * AP
    }),
];

#[test]
fn damages_of_the_descriptions_have_their_values() {
    let mut failures = Vec::new();

    for &(champion_id, ability, damage_type, expected) in DESCRIBED {
        let name = format!("{champion_id:?} {ability:?}");
        let Some(metadata) = champion_id
            .metadata()
            .iter()
            .find(|metadata| metadata.kind == ability)
        else {
            failures.push(format!("{name} is missing"));
            continue;
        };

        if metadata.damage_type != damage_type {
            failures.push(format!("{name} is {:?}", metadata.damage_type));
        }

        let mut failure = None;

        for level in [(1.0, 1), (11.0, 3), (18.0, 5)] {
            for map in [MapMode::Default, Aram, Arena] {
                for max_health in [100.0, 1500.0, 20_000.0] {
                    for left in [1.0, 0.5, 0.2] {
                        for kind in KINDS {
                            let health = (max_health, left);
                            let case = Case::new(champion_id, level, health, map, kind);
                            let expected = expected(&case);
                            let result = champion_id.eval(&case.ctx, ability);

                            if (result - expected).abs() > 0.002 * expected.max(1.0) {
                                failure.get_or_insert_with(|| {
                                    format!(
                                        "{name} against a {kind:?} with {left} of {max_health} \
                                         health at level {level:?}, {map:?}: {result}, expected \
                                         {expected}"
                                    )
                                });
                            }
                        }
                    }
                }
            }
        }

        failures.extend(failure);
    }

    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Urchin Strike also deals 100% AD, as physical damage
#[test]
fn urchin_strike_deals_both_damage_types() {
    let damage = |attack_damage| {
        let ctx = CtxFields {
            level: 18.0,
            q_level: 5,
            attack_damage,
            enemy_max_health: 3000.0,
            enemy_current_health: 3000.0,
            enemy_armor: 100.0,
            enemy_magic_resist: 60.0,
            ..Default::default()
        }
        .build();

        (ChampionId::Fizz.eval(&ctx, Q(Void)), ctx)
    };

    let (magic, ctx) = damage(0.0);
    let (both, _) = damage(200.0);

    assert!(magic > 0.0);
    assert!(magic < 100.0, "its magic part is reduced: {magic}");
    assert!((both - magic - 200.0 * ctx.physical_multiplier()).abs() < 0.1);
    assert!(
        ChampionId::Fizz
            .metadata()
            .iter()
            .any(|metadata| metadata.kind == Q(Void) && metadata.damage_type == Mixed)
    );
}

/// Damages of basic attacks, which combos apply by themselves or once they're cast
#[test]
fn damages_of_the_descriptions_say_when_attacks_deal_them() {
    use Trigger::{EveryHit, NextAttacks, WhileActive};

    let triggers = [
        (ChampionId::Ekko, W(Void), EveryHit),
        (ChampionId::Janna, P(Void), EveryHit),
        (ChampionId::Rell, P(Void), EveryHit),
        (ChampionId::Senna, P(_1), EveryHit),
        (ChampionId::Shyvana, Q(_2), EveryHit),
        (ChampionId::TahmKench, P(Void), EveryHit),
        (ChampionId::Gwen, E(Void), WhileActive),
        (ChampionId::KSante, P(_1), WhileActive),
        (ChampionId::Xayah, W(Void), WhileActive),
        (ChampionId::Udyr, Q(_1), NextAttacks(2)),
        (ChampionId::Udyr, Q(_2), NextAttacks(2)),
        (ChampionId::Udyr, R(Void), NextAttacks(2)),
    ];

    for (champion_id, ability, trigger) in triggers {
        let found = champion_id
            .metadata()
            .iter()
            .find(|metadata| metadata.kind == ability)
            .map(|metadata| metadata.attributes.trigger());

        assert_eq!(found, Some(trigger), "{champion_id:?} {ability:?}");
    }
}

/// The combos of a champion use these damages where the fight always has them
#[test]
#[cfg(feature = "combos")]
fn combos_use_the_damages_of_the_descriptions() {
    use types::ComboElement;

    let used = [
        (ChampionId::Akshan, P(_1)),
        (ChampionId::Cassiopeia, E(Max)),
        (ChampionId::Gwen, E(Void)),
        (ChampionId::Hwei, P(Void)),
        (ChampionId::Jayce, R(Void)),
        (ChampionId::KSante, P(_1)),
        (ChampionId::Mel, P(_1)),
        (ChampionId::Rengar, R(Void)),
        (ChampionId::Xayah, W(Void)),
    ];

    for (champion_id, ability) in used {
        let listed = champion_id
            .combos()
            .iter()
            .any(|combo| combo.contains(&ComboElement::Ability(ability)));

        assert!(listed, "{champion_id:?} {ability:?}");
    }

    // The bonus of a poisoned target alone, without the damage it adds to
    let twin_fang = ComboElement::Ability(E(Min));
    let mut combos = ChampionId::Cassiopeia.combos().iter();
    assert!(!combos.any(|combo| combo.contains(&twin_fang)));
}
