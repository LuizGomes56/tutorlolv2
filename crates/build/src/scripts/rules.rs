//! Generates the constants of the drakes and the buffs of dragons, the stat shards, ARAM: Mayhem and turrets.

use crate::MayFail;
use wiki::rules::Rules;

pub fn rules_code(rules: &Rules) -> MayFail<String> {
    let Rules {
        drakes,
        souls,
        aspect_of_the_dragon: aspect,
        hand_of_baron: baron,
        touch_of_the_void: void,
        shards,
        aram_mayhem,
        turret,
        move_speed,
    } = rules;

    let float = |value: f64| format!("{:?}f32", value as f32);
    let list = |values: &[f64]| {
        let values = values.iter().map(|&value| float(value)).collect::<Vec<_>>();
        format!("[{}]", values.join(","))
    };

    Ok(format!(
        "pub mod rules {{
            /// Elemental drakes, ratios granted by each stack
            pub mod drakes {{
                /// Attack damage and ability power of Infernal Might
                pub const INFERNAL_MIGHT: f32 = {};
                /// Armor and magic resistance of Mountainous Vigor
                pub const MOUNTAINOUS_VIGOR: f32 = {};
            }}

            /// Dragon Souls that deal damage
            pub mod souls {{
                pub const INFERNAL_DAMAGE: f32 = {};
                pub const INFERNAL_BONUS_AD_RATIO: f32 = {};
                pub const INFERNAL_AP_RATIO: f32 = {};
                pub const INFERNAL_BONUS_HEALTH_RATIO: f32 = {};
                /// True damage from level 1 to level 18
                pub const HEXTECH_DAMAGE: [f32; 2] = [{}, {}];
            }}

            /// Buff of the Elder Dragon
            pub mod aspect_of_the_dragon {{
                /// True damage of the whole burn, from the first of `MINUTES` to the last
                pub const DAMAGE: [f32; 2] = [{}, {}];
                pub const MINUTES: [f32; 2] = [{}, {}];
                /// Minutes between each value of the damage
                pub const MINUTE_STEP: f32 = {};
                /// Share of the maximum health below which champions are executed
                pub const EXECUTE_MAX_HEALTH_RATIO: f32 = {};
                /// Seconds
                pub const DURATION: f32 = {};
            }}

            /// Buff of Baron Nashor, by the minute it was killed
            pub mod hand_of_baron {{
                pub const MINUTES: [f32; {}] = {};
                pub const ATTACK_DAMAGE: [f32; {}] = {};
                pub const ABILITY_POWER: [f32; {}] = {};
            }}

            /// Buff of the Void Grubs
            pub mod touch_of_the_void {{
                /// True damage of the whole burn on structures, by the number of stacks
                pub const MELEE_DAMAGE: [f32; {}] = {};
                pub const RANGED_DAMAGE: [f32; {}] = {};
            }}

            /// Stat shards of the rune page
            pub mod shards {{
                pub const ADAPTIVE_FORCE: f32 = {};
                /// Percent of bonus attack speed
                pub const ATTACK_SPEED: f32 = {};
                pub const HEALTH: f32 = {};
                /// Bonus health per level
                pub const HEALTH_SCALING_PER_LEVEL: f32 = {};
                /// Percent of bonus movement speed
                pub const MOVE_SPEED: f32 = {};
            }}

            /// Global stat changes of ARAM: Mayhem
            pub mod aram_mayhem {{
                /// Adaptive force for every 1% critical strike chance above 100%
                pub const EXCESS_CRIT_ADAPTIVE_FORCE: f32 = {};
                /// Base health from level 1 to level 18
                pub const MELEE_BASE_HEALTH: [f32; 2] = [{}, {}];
                pub const RANGED_BASE_HEALTH: [f32; 2] = [{}, {}];
                /// Bonus armor and magic resistance
                pub const MELEE_BONUS_RESISTS: f32 = {};
                /// Bonus armor and magic resistance from level 1 to level 18
                pub const RANGED_BONUS_RESISTS: [f32; 2] = [{}, {}];
            }}

            /// Outer turret of Summoner's Rift, with only the attacker nearby
            pub mod turret {{
                /// Armor and magic resistance
                pub const RESISTS: f32 = {};
                /// Ability power ratio of basic attacks against turrets
                pub const AP_RATIO: f32 = {};
                /// Bonus armor and magic resistance of each Bulwark stack
                pub const BULWARK_RESISTS_PER_STACK: f32 = {};
                pub const BULWARK_MAX_STACKS: usize = {};
            }}

            /// Soft caps of movement speed
            pub mod move_speed {{
                /// Raw speed above it is multiplied by `FIRST_RATIO`
                pub const FIRST_CAP: f32 = {};
                pub const FIRST_RATIO: f32 = {};
                /// Raw speed above it is multiplied by `SECOND_RATIO`
                pub const SECOND_CAP: f32 = {};
                pub const SECOND_RATIO: f32 = {};
                /// Raw speed below it becomes `LOWER_FLOOR + raw * LOWER_RATIO`
                pub const LOWER_CAP: f32 = {};
                pub const LOWER_FLOOR: f32 = {};
                pub const LOWER_RATIO: f32 = {};
            }}
        }}",
        float(drakes.infernal),
        float(drakes.mountain),
        float(souls.infernal.damage),
        float(souls.infernal.bonus_attack_damage),
        float(souls.infernal.ability_power),
        float(souls.infernal.bonus_health),
        float(souls.hextech.min),
        float(souls.hextech.max),
        float(aspect.min_damage),
        float(aspect.max_damage),
        float(aspect.first_minute),
        float(aspect.last_minute),
        float(aspect.minute_step),
        float(aspect.execute),
        float(aspect.duration),
        baron.minutes.len(),
        list(&baron.minutes),
        baron.attack_damage.len(),
        list(&baron.attack_damage),
        baron.ability_power.len(),
        list(&baron.ability_power),
        void.melee.len(),
        list(&void.melee),
        void.ranged.len(),
        list(&void.ranged),
        float(shards.adaptive_force),
        float(shards.attack_speed),
        float(shards.health),
        float(shards.health_scaling_per_level),
        float(shards.move_speed),
        float(aram_mayhem.excess_crit_adaptive_force),
        float(aram_mayhem.melee_base_health.min),
        float(aram_mayhem.melee_base_health.max),
        float(aram_mayhem.ranged_base_health.min),
        float(aram_mayhem.ranged_base_health.max),
        float(aram_mayhem.melee_bonus_resists),
        float(aram_mayhem.ranged_bonus_resists.min),
        float(aram_mayhem.ranged_bonus_resists.max),
        float(turret.resists),
        float(turret.ap_ratio),
        float(turret.bulwark_resists_per_stack),
        turret.bulwark_max_stacks,
        float(move_speed.first_cap),
        float(move_speed.first_ratio),
        float(move_speed.second_cap),
        float(move_speed.second_ratio),
        float(move_speed.lower_cap),
        float(move_speed.lower_floor),
        float(move_speed.lower_ratio),
    ))
}
