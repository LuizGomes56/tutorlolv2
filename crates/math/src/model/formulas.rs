use crate::libgen::{champions, items, rules, runes};
use core::num::NonZeroU8;
use types::{AdaptiveType, AttackType, Ctx, GameMap};

/// Movement speed above this value is reduced by [`MS_FIRST_CAP_RATIO`]
pub const MS_FIRST_CAP: f32 = rules::move_speed::FIRST_CAP;
/// Movement speed above this value is reduced by [`MS_SECOND_CAP_RATIO`]
pub const MS_SECOND_CAP: f32 = rules::move_speed::SECOND_CAP;
pub const MS_FIRST_CAP_RATIO: f32 = rules::move_speed::FIRST_RATIO;
pub const MS_SECOND_CAP_RATIO: f32 = rules::move_speed::SECOND_RATIO;
/// Movement speed below this value is raised towards [`MS_LOWER_CAP_FLOOR`]
pub const MS_LOWER_CAP: f32 = rules::move_speed::LOWER_CAP;
pub const MS_LOWER_CAP_FLOOR: f32 = rules::move_speed::LOWER_FLOOR;
pub const MS_LOWER_CAP_RATIO: f32 = rules::move_speed::LOWER_RATIO;

/// Movement speed shown by the game for a `raw` value, after the soft caps
pub const fn capped_move_speed(raw: f32) -> f32 {
    let first = MS_FIRST_CAP;
    let second = MS_SECOND_CAP;

    if raw > second {
        first + (second - first) * MS_FIRST_CAP_RATIO + (raw - second) * MS_SECOND_CAP_RATIO
    } else if raw > first {
        first + (raw - first) * MS_FIRST_CAP_RATIO
    } else if raw < MS_LOWER_CAP {
        MS_LOWER_CAP_FLOOR + raw * MS_LOWER_CAP_RATIO
    } else {
        raw
    }
}

/// Inverse of [`capped_move_speed`]: the raw movement speed behind a
/// value the game shows. Values at or below the lower cap's floor have no
/// positive raw value and return `0.0`
pub const fn raw_move_speed(capped: f32) -> f32 {
    let first = MS_FIRST_CAP;
    let second = MS_SECOND_CAP;
    let second_capped = first + (second - first) * MS_FIRST_CAP_RATIO;

    if capped > second_capped {
        second + (capped - second_capped) / MS_SECOND_CAP_RATIO
    } else if capped > first {
        first + (capped - first) / MS_FIRST_CAP_RATIO
    } else if capped < MS_LOWER_CAP {
        ((capped - MS_LOWER_CAP_FLOOR) / MS_LOWER_CAP_RATIO).max(0.0)
    } else {
        capped
    }
}

/// Rune [`RuneId::AxiomArcanist`] bonus damage to `R` if it deals single
/// target damage. The reduced bonus for area-damaging ultimates is not
/// yet supported
pub const AXIOM_ARCANIST_BONUS_DAMAGE: f32 = 1.0 + runes::axiom_arcanist::ULTIMATE_BONUS_DAMAGE;

/// Mountainous Vigor, resists granted by each Mountain Drake
pub const EARTH_DRAGON_MULTIPLIER: f32 = rules::drakes::MOUNTAINOUS_VIGOR;

/// Infernal Might, attack damage and ability power granted by each Infernal Drake
pub const FIRE_DRAGON_MULTIPLIER: f32 = rules::drakes::INFERNAL_MIGHT;

/// Attack damage granted by each point of adaptive force, which grants one
/// ability power. Every source of adaptive force agrees on it
pub const ADAPTIVE_FORCE_AD_RATIO: f32 = 0.6;

/// Item [`ItemId::PlatedSteelcaps`] damage reduction for basic attacks
pub const STEEL_CAPS_PROTECTION: f32 = Ctx::STEEL_CAPS_PROTECTION;

/// Item [`ItemId::RanduinsOmen`] damage reduction against critical hits
pub const RANDUIN_CRIT_PROTECTION: f32 = Ctx::RANDUIN_CRIT_PROTECTION;

/// Items with the Rock Solid passive reduce basic damage by a flat amount,
/// up to this maximum percentage, which is the only part that is modeled
pub const ROCKSOLID_PROTECTION: f32 = Ctx::ROCKSOLID_PROTECTION;

/// Item [`ItemId::SpearOfShojin`] multiplier of the damage of abilities at `stacks`,
/// where each ability cast is one, up to a maximum
pub const fn get_focused_will(stacks: u32) -> f32 {
    use items::spear_of_shojin::{FOCUSED_WILL_DAMAGE_PER_STACK, FOCUSED_WILL_MAX_DAMAGE};

    1.0 + (FOCUSED_WILL_DAMAGE_PER_STACK * stacks as f32).min(FOCUSED_WILL_MAX_DAMAGE)
}

/// Total ability power of [`ChampionId::Vladimir`], and the health it gives him, from the
/// ability power and bonus health of every other source. Neither part of his passive
/// counts for the other. `amplifier` multiplies the ability power, `ap_per_health` is
/// what [`ItemId::Riftmaker`] gives, which counts the health gained here too, and `fire`
/// multiplies the ability power that the health comes from, but not the returned one
pub const fn crimson_pact(
    ability_power: f32,
    bonus_health: f32,
    amplifier: f32,
    ap_per_health: f32,
    fire: f32,
) -> (f32, f32) {
    use champions::vladimir::{CRIMSON_PACT_AP_RATIO, CRIMSON_PACT_BONUS_HEALTH_RATIO};

    let pact = CRIMSON_PACT_BONUS_HEALTH_RATIO * bonus_health;
    // Ability power that comes back from each one, through health
    let repeated = CRIMSON_PACT_AP_RATIO * ap_per_health;
    let total =
        amplifier * (ability_power + pact * (1.0 - repeated)) / (1.0 - amplifier * fire * repeated);

    (total, CRIMSON_PACT_AP_RATIO * (total * fire - pact))
}

/// The ability power and bonus health of every other source, from the totals: what
/// [`crimson_pact`] received
pub const fn undo_crimson_pact(
    total: f32,
    bonus_health: f32,
    amplifier: f32,
    ap_per_health: f32,
    fire: f32,
) -> (f32, f32) {
    use champions::vladimir::{CRIMSON_PACT_AP_RATIO, CRIMSON_PACT_BONUS_HEALTH_RATIO};

    let bonus_health = (bonus_health - CRIMSON_PACT_AP_RATIO * total * fire)
        / (1.0 - CRIMSON_PACT_AP_RATIO * CRIMSON_PACT_BONUS_HEALTH_RATIO);

    let pact = CRIMSON_PACT_BONUS_HEALTH_RATIO * bonus_health;
    let repeated = CRIMSON_PACT_AP_RATIO * ap_per_health;

    (
        total * (1.0 - amplifier * fire * repeated) / amplifier - pact * (1.0 - repeated),
        bonus_health,
    )
}

/// Total ability power of [`ChampionId::Ryze`], and the mana it gives him, from the ability
/// power and maximum mana of every other source. `ap_per_mana` is what Awe gives, which
/// counts the mana gained here too. See [`crimson_pact`] for `amplifier` and `fire`
pub const fn arcane_mastery(
    ability_power: f32,
    max_mana: f32,
    amplifier: f32,
    ap_per_mana: f32,
    fire: f32,
) -> (f32, f32) {
    // Awe turns the mana gained here into ability power, which gives mana again. This is
    // where that ends
    let mana = champions::ryze::ARCANE_MASTERY_MANA_RATIO_PER_AP * max_mana;
    let total = ability_power * (amplifier / (1.0 - amplifier * fire * ap_per_mana * mana));

    (total, mana * fire * total)
}

/// The ability power and maximum mana of every other source, from the totals: what
/// [`arcane_mastery`] received
pub const fn undo_arcane_mastery(
    total: f32,
    max_mana: f32,
    amplifier: f32,
    ap_per_mana: f32,
    fire: f32,
) -> (f32, f32) {
    const RATIO: f32 = champions::ryze::ARCANE_MASTERY_MANA_RATIO_PER_AP;

    let max_mana = max_mana / (1.0 + RATIO * fire * total);
    let repeated = amplifier * fire * ap_per_mana * RATIO * max_mana;

    (total * (1.0 - repeated) / amplifier, max_mana)
}

/// Share of his attack damage that [`ChampionId::Jhin`] gains. `crit_chance` and
/// `bonus_attack_speed` are percents. It adds up with the one of Fire dragons
pub const fn every_moment_matters(level: u8, crit_chance: f32, bonus_attack_speed: f32) -> f32 {
    use champions::jhin::*;

    by_rank(&EVERY_MOMENT_MATTERS_AD_RATIO, level)
        + EVERY_MOMENT_MATTERS_CRIT_RATIO * crit_chance
        + EVERY_MOMENT_MATTERS_ATTACK_SPEED_RATIO * bonus_attack_speed
}

/// Item [`ItemId::Shadowflame`] critical strike damage of magic and true damage
pub const SHADOWFLAME_BONUS_DAMAGE: f32 = items::shadowflame::CINDERBLOOM_CRIT_DAMAGE;

/// Item [`ItemId::Riftmaker`] multiplier of every damage after `seconds` in combat, up
/// to a maximum
pub const fn get_void_corruption(seconds: u32) -> f32 {
    use items::riftmaker::{VOID_CORRUPTION_DAMAGE_PER_SECOND, VOID_CORRUPTION_MAX_DAMAGE};

    1.0 + (VOID_CORRUPTION_DAMAGE_PER_SECOND * seconds as f32).min(VOID_CORRUPTION_MAX_DAMAGE)
}

/// Rune [`RuneId::CoupDeGrace`] bonus damage against low health champions
pub const COUP_DE_GRACE_BONUS_DAMAGE: f32 = 1.0 + runes::coup_de_grace::BONUS_DAMAGE;

/// Rune [`RuneId::CutDown`] bonus damage against high health champions
pub const CUT_DOWN_BONUS_DAMAGE: f32 = 1.0 + runes::cut_down::BONUS_DAMAGE;

/// Ratio of the maximum health that is missing, from `0.0` at full health
/// to `1.0` at zero health. The maximum health is at least `1.0` to avoid
/// division by zero
pub const fn missing_health_ratio(current_health: f32, max_health: f32) -> f32 {
    (1.0 - (current_health / max_health.max(1.0))).clamp(0.0, 1.0)
}

/// Ratio of attack damage from other sources that [`ItemId::OverlordsBloodmail`]
/// grants with its passive Retribution: 1% per step of missing health, up to
/// its maximum, such as 10% at 70% missing health. `missing_health` is a ratio,
/// see [`missing_health_ratio`]
pub const fn get_bloodmail_retribution(missing_health: f32, game_map: GameMap) -> f32 {
    use items::overlords_bloodmail::{
        retribution_max_bonus, retribution_max_missing_health, retribution_steps,
    };

    let mode = game_map.mode();
    let max_bonus = retribution_max_bonus(mode);
    let max_steps = (retribution_steps(mode) + 0.5) as u32;
    let step = retribution_max_missing_health(mode) / max_steps as f32;

    // Small offset so that exact steps such as 14% are not lost to rounding
    let steps = (missing_health.clamp(0.0, 1.0) / step + 1e-4) as u32;
    let steps = if steps > max_steps { max_steps } else { steps };

    max_bonus * steps as f32 / max_steps as f32
}

/// Ability power that [`ItemId::DemonicEmbrace`] grants with its passive
/// Sinister Pact, growing with each step of flat missing health up to its
/// maximum, such as 0 to 45 every 125 missing health up to 3000
pub const fn get_sinister_pact(missing_health: f32) -> f32 {
    use items::demonic_embrace::{
        SINISTER_PACT_HEALTH_STEP, SINISTER_PACT_MAX_AP, SINISTER_PACT_MAX_MISSING_HEALTH,
    };

    const MAX_STEPS: u32 =
        (SINISTER_PACT_MAX_MISSING_HEALTH / SINISTER_PACT_HEALTH_STEP + 0.5) as u32;

    let steps = (missing_health / SINISTER_PACT_HEALTH_STEP + 1e-4) as u32;

    SINISTER_PACT_MAX_AP * (if steps > MAX_STEPS { MAX_STEPS } else { steps }) as f32
        / MAX_STEPS as f32
}

/// Formula to get the bonus damage of the rune [`RuneId::LastStand`], where
/// missing health is a ratio of the current health and the maximum health.
/// ```rs
/// let missing_health = 1.0 - (
///     current_player_stats.current_health /
///         current_player_stats.health.max(1.0)
/// );
/// ```
/// Note that it uses [`f32::max`] to avoid division by zero.
///
/// - Current Health = 800
/// - Maximum Health = 1000
///
/// Then you're missing 200 health, which represents 20% of the total HP,
/// which should translate to 0.2.
/// Check the formula
/// `1.0 - (800.0 / 1000.0) = 0.2`
///
/// The rune does nothing above 60% health, deals 5% increased damage at
/// 60% health, and grows linearly up to the maximum of `11%` at 30% health
pub const fn get_last_stand(missing_health: f32) -> f32 {
    use runes::last_stand::{
        MAX_BONUS_DAMAGE, MAX_HEALTH_THRESHOLD, MIN_BONUS_DAMAGE, MIN_HEALTH_THRESHOLD,
    };

    let min_missing_health = 1.0 - MIN_HEALTH_THRESHOLD;

    if missing_health < min_missing_health {
        return 1.0;
    }

    let slope =
        (MAX_BONUS_DAMAGE - MIN_BONUS_DAMAGE) / (MIN_HEALTH_THRESHOLD - MAX_HEALTH_THRESHOLD);

    1.0 + (MIN_BONUS_DAMAGE + slope * (missing_health - min_missing_health)).min(MAX_BONUS_DAMAGE)
}

/// Receives the number of Mountain dragons and returns a multiplier that will
/// be applied to increase some target's armor and magic resistences
pub const fn earth_dragon_mult(x: u16) -> f32 {
    1.0 + x as f32 * EARTH_DRAGON_MULTIPLIER
}

/// Receives the number of fire dragons and returns a number that can be multiplied
/// by the current ability power and attack damage to obtain the expected current
/// player's numeric value for those fields
pub const fn fire_dragon_mult(x: u16) -> f32 {
    1.0 + x as f32 * FIRE_DRAGON_MULTIPLIER
}

/// Takes in a slice of numbers between `0.0` and `100.0` and treats them as percentage
/// armor or magic penetration, returning a number that represents the final penetration
/// value of the current player. This happens because two `30%` penetrations do not sum
/// up to `60%` directly, instead they return `51%` penetration.
pub const fn percent_value(values: &[f32]) -> f32 {
    let mut i = 0;
    let mut result = 1.0;

    while i < values.len() {
        let value = values[i].clamp(0.0, 100.0);
        result *= 1.0 - (value * 0.01);
        i += 1;
    }

    (1.0 - result) * 100.0
}

/// Value of an ability at `rank`, from its values per rank. Rank `0` means the
/// ability is not learned and returns `0.0`, ranks above the last are clamped
pub const fn by_rank(values: &[f32], rank: u8) -> f32 {
    match rank as usize {
        0 => 0.0,
        rank if rank > values.len() => values[values.len() - 1],
        rank => values[rank - 1],
    }
}

/// Value that grows linearly from `min` at level 1 to `max` at level 18,
/// written by the wiki as `min + (max - min) / 17 * (x - 1)`
pub const fn by_level(min: f32, max: f32, level: NonZeroU8) -> f32 {
    let level = if level.get() > 18 { 18 } else { level.get() };

    min + (max - min) / 17.0 * (level - 1) as f32
}

/// Value at `x` of the line that joins the points of `xs` and `ys`, which `xs` sorts.
/// It is the first value before them, and the last one after
pub const fn interpolate<const N: usize>(xs: &[f32; N], ys: &[f32; N], x: f32) -> f32 {
    let mut i = 1;

    while i < N {
        if x < xs[i] {
            let share = ((x - xs[i - 1]) / (xs[i] - xs[i - 1])).max(0.0);

            return ys[i - 1] + (ys[i] - ys[i - 1]) * share;
        }

        i += 1;
    }

    ys[N - 1]
}

/// Attack damage and ability power of the Hand of Baron, by the second of the game at
/// which Baron Nashor was killed
pub const fn hand_of_baron(killed_at: u16) -> (f32, f32) {
    use crate::rules::hand_of_baron::*;

    let minute = killed_at as f32 / 60.0;

    (
        interpolate(&MINUTES, &ATTACK_DAMAGE, minute),
        interpolate(&MINUTES, &ABILITY_POWER, minute),
    )
}

/// True damage of the whole burn of the Touch of the Void on turrets, by the Void Grubs
/// the team killed. Those above the last stack count as it
pub const fn touch_of_the_void(void_grubs: u8, attack_type: AttackType) -> f32 {
    use crate::rules::touch_of_the_void::*;

    let damages = match attack_type {
        AttackType::Melee => &MELEE_DAMAGE,
        AttackType::Ranged => &RANGED_DAMAGE,
    };

    by_rank(damages, void_grubs)
}

/// Adaptive force of the runes that collect up to `max_stacks` stacks of
/// `per_stack`, granting `completion` more once the collection is complete,
/// as [`RuneId::EyeballCollection`]
pub const fn stacking_adaptive_force(
    stacks: u32,
    per_stack: f32,
    max_stacks: f32,
    completion: f32,
) -> f32 {
    let max_stacks = max_stacks as u32;

    match stacks >= max_stacks {
        true => per_stack * max_stacks as f32 + completion,
        false => per_stack * stacks as f32,
    }
}

pub const fn compose_percentage(a: f32, b: f32) -> f32 {
    let a = a.clamp(0.0, 100.0);
    let b = b.clamp(0.0, 100.0);
    a + b - (a * b * 0.01)
}

/// Inverse of [`compose_percentage`]: the percentage that combined with
/// `part` gives `total`
pub const fn decompose_percentage(total: f32, part: f32) -> f32 {
    let part = part.clamp(0.0, 100.0);

    match part >= 100.0 {
        true => 0.0,
        false => ((total - part) / (1.0 - part * 0.01)).clamp(0.0, 100.0),
    }
}

/// Damage type of basic attacks against turrets: physical when the bonus attack
/// damage is above the AP ratio of [`tower_damage`] times the ability power,
/// and magic when it is below. When they are equal, `tie` is used
pub const fn tower_damage_type(
    bonus_attack_damage: f32,
    ability_power: f32,
    tie: AdaptiveType,
) -> AdaptiveType {
    let ap = rules::turret::AP_RATIO * ability_power;

    if bonus_attack_damage > ap {
        AdaptiveType::Physical
    } else if bonus_attack_damage < ap {
        AdaptiveType::Magic
    } else {
        tie
    }
}

/// Returns an [`i32`] that represents the damage of a basic attack against the
/// Outer turret with `bulwark_stacks` stacks of Bulwark, gained as its health
/// drops. Only the attacker is assumed to be near the turret
pub const fn tower_damage(
    bulwark_stacks: u32,
    base_attack_damage: f32,
    bonus_attack_damage: f32,
    ability_power: f32,
    pen_percent: f32,
    pen_flat: f32,
) -> i32 {
    use rules::turret::{AP_RATIO, BULWARK_RESISTS_PER_STACK, RESISTS};

    let base = base_attack_damage + bonus_attack_damage + ability_power * AP_RATIO;
    let raw_resist = RESISTS + BULWARK_RESISTS_PER_STACK * bulwark_stacks as f32;
    // Penetration lowers a turret's resists down to zero at most
    let mult = types::ResistValue::new(pen_percent, pen_flat, raw_resist, false).modifier;

    (base * mult) as _
}
