use wiki::rules::{
    AramMayhem, AspectOfTheDragon, ByLevel, Drakes, HandOfBaron, InfernalSoul, MoveSpeedCaps,
    Shards, Souls, TouchOfTheVoid, Turret,
};

#[test]
fn drake_buffs_read_the_ratio_of_one_stack() {
    let src = "|description  = Gain {{pp|key=%|type=stacks granted by [[File: Infernal DrakeSquare.png|20px|link=]] '''Infernal Drake'''|3 to 3*4 for 4}} {{sti|{{as|attack damage}}}} and {{sti|{{as|ability power}}}}.";

    assert_eq!(Drakes::per_stack(src).unwrap(), 0.03);
}

#[test]
fn drake_buffs_that_do_not_stack_linearly_fail() {
    let src = "Gain {{pp|key=%|type=stacks|3 to 5*4 for 4}} {{sti|{{as|armor}}}}.";

    assert!(Drakes::per_stack(src).is_err());
}

#[test]
fn shards_are_read_from_their_section_only() {
    let src = "\
=== Shards ===
| [[File:Rune shard Adaptive Force.png|30px|link=]]<br />{{adaptive|9}}
| [[File:Rune shard Attack Speed.png|30px|link=]]<br />{{as|10% '''bonus''' attack speed}}
| [[File:Rune shard Health Scaling.png|30px|link=]]<br />{{pp|10 * x for 20|color=health}} {{as|'''bonus''' health}}
| [[File:Rune shard Health.png|30px|link=]]<br />{{as|65 '''bonus''' health}}
| [[File:Rune shard Movement Speed.png|30px|link=]]<br />{{as|{{fd|2.5}}% '''bonus''' movement speed}}
== Patch history ==
* [[File:Rune shard Health.png|20px|link=]]<br />{{as|15 '''bonus''' health}}
";

    assert_eq!(
        Shards::from_page(src).unwrap(),
        Shards {
            adaptive_force: 9.0,
            attack_speed: 10.0,
            health: 65.0,
            health_scaling_per_level: 10.0,
            move_speed: 2.5,
        }
    );
}

#[test]
fn movement_speed_soft_caps_are_read_from_their_sentences() {
    let src = "\
When the raw movement speed is greater than 415, there are two soft caps applied:
* The raw speed between 415 and 490 gets multiplied by 80%.
* The raw speed over 490 gets multiplied by 50%.
When the raw movement speed is less than 220 another two soft caps are used:
* If the raw speed is below 220, final speed is increased to {{tt|110|220*(1-0.5)}}{{plus}}(Raw MS){{times}}{{fd|0.5}}.
";

    assert_eq!(
        MoveSpeedCaps::from_page(src).unwrap(),
        MoveSpeedCaps {
            first_cap: 415.0,
            first_ratio: 0.8,
            second_cap: 490.0,
            second_ratio: 0.5,
            lower_cap: 220.0,
            lower_floor: 110.0,
            lower_ratio: 0.5,
        }
    );
}

#[test]
fn aram_mayhem_reads_its_global_stat_changes() {
    let src = "\
=== Global stat changes ===
* Every {{as|1% critical strike chance}} in excess of {{as|100%|critical strike chance}} grants {{adaptive|0.75}}.
** {{rd|pp=true|20 to 600|20 to 400|levels=1 to 18|label=Health|color=hp|formula1=20 + ((600 - 20) / 17) * (level - 1)}} {{sti|health|{{as|'''base''' health}}}}
** {{rd|15|{{pp|2 to 25|1 to 18|label=Resistances}}}} {{sti|{{as|'''bonus''' armor}}}}

=== Combo Breaker ===
";

    assert_eq!(
        AramMayhem::from_page(src).unwrap(),
        AramMayhem {
            excess_crit_adaptive_force: 0.75,
            melee_base_health: ByLevel {
                min: 20.0,
                max: 600.0
            },
            ranged_base_health: ByLevel {
                min: 20.0,
                max: 400.0
            },
            melee_bonus_resists: 15.0,
            ranged_bonus_resists: ByLevel {
                min: 2.0,
                max: 25.0
            },
        }
    );
}

#[test]
fn turret_reads_the_outer_turret_and_bulwark_with_one_enemy_nearby() {
    let src = "\
{{Infobox turret|
|name         = Outer turret
|armor        = 60
|magicresist  = 60
}}
{{Infobox turret|
|name         = Inner turret
|armor        = 70
|magicresist  = 70
}}
* {{sbc|Unique Passive - Bulwark:}} Each stack grants the turret {{pp|30;30 to 50|0 to 5 by 1|type=number of nearby enemy champions}} {{sti|{{as|'''bonus''' armor}}}}, up to a maximum of {{pp|30*4;30*4 to 50*4|0 to 5 by 1|type=number of nearby enemy champions}} '''bonus''' resistances at 4 stacks.
== Damaging turrets ==
Unmodified basic attacks' damage against turrets is equal to {{as|100% '''base''' AD}} {{as|(+ 100% '''bonus''' AD)}} {{as|(+ 60% AP)}}.
";

    assert_eq!(
        Turret::from_page(src).unwrap(),
        Turret {
            resists: 60.0,
            ap_ratio: 0.6,
            bulwark_resists_per_stack: 30.0,
            bulwark_max_stacks: 4,
        }
    );
}

const INFERNAL_SOUL: &str = "|description  = Damaging basic attacks and abilities trigger an explosion around the target, dealing 100 {{as|(+ {{fd|22.5}}% '''bonus''' AD)}} {{as|(+ {{fd|13.5}}% AP)}} {{as|(+ {{fd|2.75}}% '''bonus''' health)}} {{tip|adaptive damage}} to the target and nearby enemies (3 second cooldown).";
const HEXTECH_SOUL: &str = "|description  = Dealing damage to an enemy with a {{tip|basic attack}} causes them to be struck with electricity, dealing {{as|{{pplevel|25 to 50}} '''bonus''' true damage}} and {{tip|slow|slowing}} them by {{rd|45%|35%}} (8 second cooldown).";
const ASPECT: &str = "\
|description  = Damaging enemies inflicts them with a burn that deals {{as|{{pp|type=minutes|75 to 225|25 to 45 by 2}}|true damage}} {{as|true damage}} over {{fd|2.25}} seconds. Each tick of the burn deals {{as|{{pp|type=minutes|75/3 to 225/3|25 to 45 by 2}}|true damage}}.<br><br>{{sbc|Elder Immolation:}} Damaging an enemy champion while they are {{as|'''below''' 20% of their '''maximum''' health}} blasts them.
|duration     = 150 seconds
";

#[test]
fn souls_read_the_damage_of_the_infernal_and_hextech_ones() {
    assert_eq!(
        Souls::from_pages(INFERNAL_SOUL, HEXTECH_SOUL).unwrap(),
        Souls {
            infernal: InfernalSoul {
                damage: 100.0,
                bonus_attack_damage: 0.225,
                ability_power: 0.135,
                bonus_health: 0.0275,
            },
            hextech: ByLevel {
                min: 25.0,
                max: 50.0
            },
        }
    );
}

#[test]
fn the_aspect_of_the_dragon_reads_its_burn_and_its_execute() {
    assert_eq!(
        AspectOfTheDragon::from_page(ASPECT).unwrap(),
        AspectOfTheDragon {
            min_damage: 75.0,
            max_damage: 225.0,
            first_minute: 25.0,
            last_minute: 45.0,
            minute_step: 2.0,
            execute: 0.2,
            duration: 150.0,
        }
    );
}

#[test]
fn the_hand_of_baron_reads_its_stats_by_minute() {
    let src = "|description2 = Grants {{pp|type=minutes|12;14;16|20;22;24|color=AD|formula=The growth accelerates.}} {{as|'''bonus''' attack damage}} and {{pp|type=minutes|20;23;27|20;22;24|color=AP|formula=The growth accelerates.}} {{as|ability power}} determined by the time {{ui|Baron Nashor}} is slain.";

    assert_eq!(
        HandOfBaron::from_page(src).unwrap(),
        HandOfBaron {
            minutes: vec![20.0, 22.0, 24.0],
            attack_damage: vec![12.0, 14.0, 16.0],
            ability_power: vec![20.0, 23.0, 27.0],
        }
    );
}

#[test]
fn the_touch_of_the_void_reads_its_whole_burn() {
    let src = "\
|description  = <!--
-->{{#vardefine:mDPS|8}}<!-- base damage per second (at 1 stack)
-->{{#vardefine:rDPS|{{#expr:{{#var:mDPS}}/2}}}}<!-- damage for ranged is always half of melee
-->Gain a stack. Dealing damage applies a burn for 4 seconds that deals {{as|{{rd|{{pp|({{#var:mDPS}}/2)*1;({{#var:mDPS}}/2)*3;({{#var:mDPS}}/2)*4|1;2;3|formula=3 at 1 stack}}|{{pp|1;2;3}}}}|td}} {{as|true damage}} every {{fd|0.5}} seconds, for a total of 1.";

    assert_eq!(
        TouchOfTheVoid::from_page(src).unwrap(),
        TouchOfTheVoid {
            melee: [32.0, 96.0, 128.0],
            ranged: [16.0, 48.0, 64.0],
        }
    );
}
