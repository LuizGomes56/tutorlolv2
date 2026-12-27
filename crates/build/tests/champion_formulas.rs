use {
    build::formula as f,
    types::{CtxVar::*, MapMode},
    wiki::wikitext::{Formula, Sample},
};

#[test]
fn f_builds_formulas_with_precedence() {
    let s = Sample::new([(Level, 3.0), (BonusAd, 100.0), (Stacks, 2.0)]);

    let darius = f![13 + (Level - 1) + 0.3 * BonusAd];
    assert_eq!(darius.eval(&s), Some(45.0));

    let p = Formula::Const(10.0);
    assert_eq!(f![5 * p].eval(&s), Some(50.0));
    assert_eq!(f![p * 5].eval(&s), Some(50.0));
    assert_eq!(f![-p + 1].eval(&s), Some(-9.0));
    assert_eq!(
        f![p * Stacks * (1.03 + 0.03 * BonusAd / 100)].eval(&s),
        Some(10.0 * 2.0 * 1.06)
    );

    // The closure parameter of `edit` is a `Formula`, used by reference
    let q = Formula::Const(1.0).with_map(MapMode::Aram, Formula::Const(2.0));
    assert_eq!(f![q * 3].eval(&s.on(MapMode::Aram)), Some(6.0));
}

use {
    build::generators::champions::ChampionGenerator,
    build::generators::parser::champions::Champion,
    build::generators::parser::monster_caps::{CapPart, Limit},
    types::AbilityId::*,
    types::AbilityName::*,
    types::{Key, TargetKind},
    wiki::{
        champions::WikiChampion,
        wikitext::{ChampionModel, Lookup},
    },
};

/// Source of an ability data page of `skill` named `name`, with `fields`
fn data_named(skill: &str, name: &str, fields: &str) -> String {
    format!(
        "{{{{{{{{{{1<noinclude>|Ability data</noinclude>}}}}}}|{name}\n|skill = {skill}\n|damagetype = Magic\n{fields}\n}}}}"
    )
}

/// A `ChampionGenerator` of a champion named `id` with the ability pages `pages`, built in
/// its own folder
fn champion_v2(id: &str, pages: &[(&str, String)]) -> ChampionGenerator {
    let dir = std::env::temp_dir().join(format!("tutorlolv2_v2_{id}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    for (page, src) in pages {
        std::fs::write(dir.join(format!("{page}.lua")), src).unwrap();
    }

    let lookup = Lookup::new("return {}", "return {}").unwrap();
    let model = ChampionModel::from_dir(id, &dir, &lookup).0;

    let data = WikiChampion {
        name: id.into(),
        champion_id: id.into(),
        adaptive_type: Default::default(),
        attack_type: Default::default(),
        positions: Vec::new(),
        stats: Default::default(),
        modifiers: Default::default(),

        exceptions: Default::default(),
        map_stats: Vec::new(),
    };

    ChampionGenerator::new(Champion::try_from(data).unwrap(), model)
}

#[test]
fn takes_select_by_label_and_fail_with_the_candidates() {
    let mut c = champion_v2(
        "Takes",
        &[
            (
                "Q0",
                data_named(
                    "Q",
                    "Boomerang Throw",
                    "|leveling = {{st|Physical Damage|{{ap|5 to 165}}}}",
                ),
            ),
            (
                "Q1",
                data_named(
                    "Q",
                    "Boulder Toss",
                    "|leveling = {{st|Physical Damage|{{ap|45 to 225}}}}",
                ),
            ),
            (
                "R0",
                data_named(
                    "R",
                    "Shrapnel",
                    "|leveling = {{st|Magic Damage|{{ap|75 to 175}}}}{{st|Magic Damage|{{ap|150 to 350}}}}",
                ),
            ),
            // Hwei's E1 declares `skill = Q`, so its effects are Q's
            (
                "E1",
                data_named(
                    "Q",
                    "Severing Bolt",
                    "|leveling = {{st|Bolt Damage|{{ap|10 to 50}}}}",
                ),
            ),
        ],
    );

    let ambiguous = c.take("Physical Damage", Q(Max)).err().unwrap().to_string();
    assert!(
        ambiguous.contains("Boulder Toss") && ambiguous.contains("Boomerang Throw"),
        "{ambiguous}"
    );
    assert!(c.take("Missing", Q(Min)).is_err());

    c.take_in("Boulder Toss", "Physical Damage", Q(Mega))
        .unwrap()
        .take_nth("Magic Damage", 1, R(Max))
        .unwrap()
        .take_nth("Magic Damage", 0, R(Min))
        .unwrap()
        .take("Bolt Damage", Q(Void))
        .unwrap();
    assert!(
        c.take_nth("Magic Damage", 0, R(Min)).is_err(),
        "taken twice"
    );

    let s = Sample::new([(QLevel, 1.0), (RLevel, 1.0)]);
    assert_eq!(c.damage(Q(Mega)).unwrap().eval(&s), Some(45.0));
    assert_eq!(c.damage(R(Max)).unwrap().eval(&s), Some(150.0));
    assert_eq!(c.damage(Q(Void)).unwrap().eval(&s), Some(10.0));
}

#[test]
fn edits_apply_to_every_map_arm() {
    let mut c = champion_v2(
        "Edits",
        &[(
            "Q0",
            data_named(
                "Q",
                "Rampage",
                "|leveling = {{st|Physical Damage|{{ap|60 to 140}}}}",
            ),
        )],
    );
    c.take("Physical Damage", Q(Void)).unwrap();

    // A branch as map changes add it, then an edit
    let with_map = c
        .damage(Q(Void))
        .unwrap()
        .with_map(MapMode::Aram, Formula::Const(100.0));
    c.set(Q(Void), with_map).edit(Q(Void), |q| f![q * 2]);
    c.derive(Q(Max), Q(Void), |q| f![q + 1]).unwrap();

    let s = Sample::new([(QLevel, 1.0)]);
    assert_eq!(c.damage(Q(Void)).unwrap().eval(&s), Some(120.0));
    assert_eq!(
        c.damage(Q(Void))
            .unwrap()
            .eval(&s.clone().on(MapMode::Aram)),
        Some(200.0)
    );
    assert_eq!(
        c.damage(Q(Max)).unwrap().eval(&s.on(MapMode::Aram)),
        Some(201.0)
    );
}

#[test]
fn finish_writes_rust_and_doc_from_one_tree() {
    let mut c = champion_v2(
        "Finish",
        &[(
            "Q0",
            data_named(
                "Q",
                "Spell",
                "|leveling = {{st|Magic Damage|{{ap|50 to 90}} {{as|(+ 60% AP)}}}}",
            ),
        )],
    );
    c.take("Magic Damage", Q(Void)).unwrap();
    let branch = c
        .damage(Q(Void))
        .unwrap()
        .with_map(MapMode::Aram, Formula::Const(1.0));
    c.set(Q(Void), branch);

    let champion = c.finish().unwrap();
    let q = &champion.abilities[&Q(Void)];
    assert!(q.damage.contains("types::MapMode::Aram"), "{}", q.damage);
    assert!(
        champion.docs[&Q(Void)].contains("#[cold] Aram"),
        "{}",
        champion.docs[&Q(Void)]
    );
    assert_eq!(q.name, "Spell");
    assert_eq!(q.comment, "Magic Damage");
}

#[test]
fn zero_damages_are_removed_and_value_paths_survive_cast_f32() {
    let mut c = champion_v2(
        "Zero",
        &[(
            "Q0",
            data_named(
                "Q",
                "Spell",
                "|leveling = {{st|Magic Damage|{{ap|0}}}}{{st|Bonus Damage|{{ap|10}}}}",
            ),
        )],
    );
    c.take("Magic Damage", Q(Min))
        .unwrap()
        .take("Bonus Damage", Q(Max))
        .unwrap();
    let champion = c.finish().unwrap();
    assert!(!champion.abilities.contains_key(&Q(Min)));
    assert!(champion.abilities.contains_key(&Q(Max)));

    let rust = (Formula::Const(0.6).with_map(MapMode::Aram, Formula::Const(0.65))
        * Formula::Var(AbilityPower))
    .rust();
    let cast = build::scripts::utils::cast_f32(&rust).unwrap();
    let tokens = cast.replace(' ', "");
    assert!(tokens.contains("types::MapMode::Aram=>"), "{cast}");
    assert!(tokens.contains("0.65f32"), "{cast}");
}

#[test]
fn a_champion_whose_damages_were_never_written_fails() {
    let mut c = champion_v2(
        "NoEnd",
        &[(
            "Q0",
            data_named(
                "Q",
                "Spell",
                "|leveling = {{st|Magic Damage|{{ap|50 to 90}}}}",
            ),
        )],
    );
    c.take("Magic Damage", Q(Void)).unwrap();

    let error = c.into_champion().unwrap_err().to_string();
    assert!(error.contains("end()"), "{error}");
}

#[test]
fn zero_damages_in_any_shape_are_removed() {
    let mut c = champion_v2(
        "ZeroRanks",
        &[(
            "Q0",
            data_named(
                "Q",
                "Spell",
                "|leveling = {{st|Magic Damage|{{ap|0 to 0}}}}{{st|Bonus Damage|{{ap|10}}}}",
            ),
        )],
    );
    c.take("Magic Damage", Q(Min))
        .unwrap()
        .take("Bonus Damage", Q(Max))
        .unwrap();
    let champion = c.finish().unwrap();
    assert!(!champion.abilities.contains_key(&Q(Min)));
    assert!(!champion.docs.contains_key(&Q(Min)));
    assert!(champion.abilities.contains_key(&Q(Max)));
}

#[test]
fn load_models_names_the_path_and_the_command() {
    let path = std::env::temp_dir().join("tutorlolv2_no_such_model.json");
    let error = ChampionGenerator::load_models(&path)
        .unwrap_err()
        .to_string();
    assert!(error.contains("tutorlolv2_no_such_model.json"), "{error}");
    assert!(error.contains("wiki cpm"), "{error}");
}

#[test]
fn value_reads_a_description_value_without_taking_it() {
    use types::Key;
    // Caitlyn R: the increase by critical strike chance, in the description
    let mut c = champion_v2(
        "Value",
        &[(
            "R0",
            data_named(
                "R",
                "Ace in the Hole",
                "|description = {{sbc|Active:}} She fires a bullet, increased by {{critical damage|0 to 30|critScaling=true}}.\n|leveling = {{st|Physical damage|{{ap|300 to 650 3}}}}",
            ),
        )],
    );
    let increase = c.value("Active", Key::R).unwrap();
    let s = Sample::new([(CritChance, 25.0), (CritDamage, 230.0)]);
    assert!((increase.eval(&s).unwrap() - 0.0975).abs() < 1e-9);

    c.take("Physical damage", R(Void)).unwrap();
    assert!(c.value("Nothing", Key::R).is_err());
}

#[test]
fn insert_adds_a_damage_no_effect_has() {
    use build::generators::champions::Damage;
    use types::{Attrs, DamageType};
    // Annie R: Tibbers' attack, a pet the wiki only describes
    let mut c = champion_v2(
        "Insert",
        &[(
            "R0",
            data_named(
                "R",
                "Summon: Tibbers",
                "|leveling = {{st|Initial Magic Damage|{{ap|150 to 350}}}}",
            ),
        )],
    );
    let tibbers = Damage {
        formula: f![30 + 15 * (RLevel - 1) + 0.1 * AbilityPower],
        name: "Tibbers".into(),
        damage_type: DamageType::Magic,
        comment: "Pet: Tibbers basic attack".into(),
        attributes: Attrs::NONE,
    };
    c.insert(R(_1), tibbers.clone()).unwrap();
    assert!(c.insert(R(_1), tibbers).is_err());

    let champion = c.finish().unwrap();
    assert_eq!(champion.abilities[&R(_1)].name, "Tibbers");
}

/// Values of `id` against a champion and a monster of 10000 health, at rank 1
fn against(c: &ChampionGenerator, id: types::AbilityId) -> [f64; 2] {
    [TargetKind::Champion, TargetKind::Monster].map(|kind| {
        let sample = Sample::new([(QLevel, 1.0), (EnemyMaxHealth, 10_000.0)]).against(kind);
        c.damage(id).unwrap().eval(&sample).unwrap()
    })
}

#[test]
fn limits_apply_the_caps_of_the_wiki_to_the_damage_or_to_its_part_of_health() {
    let generator = |id| {
        let effects = "|leveling = {{st|Magic Damage|{{ap|10 to 50}} {{as|(+ 5% of target's '''maximum''' health)}}}}\
            {{st|Monster Percent Health Damage Cap|{{ap|150 to 350}}}}\
            {{st|Monster Damage Cap Per Tick|{{ap|60 to 100}}}}\
            {{st|Minimum Monster Damage Per Tick|{{ap|5 to 10}}}}";
        let mut c = champion_v2(id, &[("Q0", data_named("Q", "Breath", effects))]);
        c.take("Magic Damage", Q(Void)).unwrap();
        c
    };

    let mut c = generator("LimitsHealth");
    c.limit(Q(Void), Limit::health(CapPart::HealthRatio))
        .unwrap();
    assert_eq!(against(&c, Q(Void)), [510.0, 160.0]);

    // The cap of each tick, not its minimum, on a total of 4 ticks
    let mut c = generator("LimitsDamage");
    c.limit(Q(Void), Limit::damage(CapPart::PerTick).times(4.0))
        .unwrap();
    assert_eq!(against(&c, Q(Void)), [510.0, 240.0]);

    // A damage that adds the one of another ability has its cap
    let mut c = champion_v2(
        "LimitsOtherKey",
        &[
            (
                "Q0",
                data_named(
                    "Q",
                    "Breath",
                    "|leveling = {{st|Capped Monster Damage|{{ap|100 to 300}}}}",
                ),
            ),
            (
                "R0",
                data_named(
                    "R",
                    "Needles",
                    "|leveling = {{st|Magic Damage|{{ap|700 to 900}}}}",
                ),
            ),
        ],
    );
    c.take("Magic Damage", R(Void))
        .unwrap()
        .set(R(Void), wiki::wikitext::Formula::Const(700.0));
    assert!(c.limit(R(Void), Limit::damage(CapPart::Damage)).is_err());
    c.limit(R(Void), Limit::damage(CapPart::Damage).of(Key::Q))
        .unwrap();
    assert_eq!(against(&c, R(Void)), [700.0, 100.0]);

    // No such cap, and a damage that was never taken
    let mut c = generator("LimitsErrors");
    assert!(c.limit(Q(Void), Limit::damage(CapPart::Bonus)).is_err());
    assert!(c.limit(Q(Max), Limit::damage(CapPart::PerTick)).is_err());
}

#[test]
fn a_cap_written_twice_is_the_same_one_or_an_error() {
    let generator = |id, second| {
        let page = |name: &str, cap: &str| {
            let effects = format!(
                "|leveling = {{{{st|{name} Damage|{{{{ap|500 to 900}}}}}}}}{{{{st|Capped Monster Damage|{{{{ap|{cap}}}}}}}}}"
            );
            data_named("Q", name, &effects)
        };
        let mut c = champion_v2(
            id,
            &[
                ("Q0", page("First", "100 to 300")),
                ("Q1", page("Second", second)),
            ],
        );
        c.take("First Damage", Q(Void)).unwrap();
        c
    };

    let mut same = generator("LimitsSame", "100 to 300");
    same.limit(Q(Void), Limit::damage(CapPart::Damage)).unwrap();
    assert_eq!(against(&same, Q(Void)), [500.0, 100.0]);

    let mut different = generator("LimitsDifferent", "200 to 400");
    assert!(
        different
            .limit(Q(Void), Limit::damage(CapPart::Damage))
            .is_err()
    );
}

/// A generator with a damage of 100 on Q, whose description is `text`
fn described(id: &str, text: &str) -> ChampionGenerator {
    let fields = format!(
        "|leveling = {{{{st|Magic Damage|{{{{ap|100 to 500}}}}}}}}\n|description = {{{{sbc|Active:}}}} {text}"
    );
    let mut c = champion_v2(id, &[("Q0", data_named("Q", "Breath", &fields))]);
    c.take("Magic Damage", Q(Void)).unwrap();
    c
}

/// Against a champion, a minion, a monster and an epic monster
fn kinds(formula: &wiki::wikitext::Formula) -> [f64; 4] {
    [
        TargetKind::Champion,
        TargetKind::Minion,
        TargetKind::Monster,
        TargetKind::EpicMonster,
    ]
    .map(|kind| formula.eval(&Sample::default().against(kind)).unwrap())
}

#[test]
fn ratios_against_targets_are_read_from_the_descriptions() {
    for (i, (text, targets, expected)) in [
        (
            "Breath deals 160% damage against monsters.",
            "monsters",
            [1.0, 1.0, 1.6, 1.6],
        ),
        (
            "Breath deals 200% damage to monsters, and heals.",
            "monsters",
            [1.0, 1.0, 2.0, 2.0],
        ),
        (
            "Deals 270% damage per tick to monsters.",
            "monsters",
            [1.0, 1.0, 2.7, 2.7],
        ),
        (
            "Against monsters, his attacks deal 165% damage and slow.",
            "monsters",
            [1.0, 1.0, 1.65, 1.65],
        ),
        (
            "Damage is reduced to 60% against minions and increased to 135% against monsters.",
            "monsters",
            [1.0, 1.0, 1.35, 1.35],
        ),
        (
            "Damage is reduced to 60% against minions and increased to 135% against monsters.",
            "minions",
            [1.0, 0.6, 1.0, 1.0],
        ),
        (
            "Damage is reduced to 80% against monsters and to 70% against minions.",
            "minions",
            [1.0, 0.7, 1.0, 1.0],
        ),
        (
            "Voidlings deal magic damage, reduced by 20% against epic monsters.",
            "epic monsters",
            [1.0, 1.0, 1.0, 0.8],
        ),
        (
            "Non-epic monsters take 50% damage from Breath.",
            "non-epic monsters",
            [1.0, 1.0, 0.5, 1.0],
        ),
        (
            "Deals 110% damage against minions and monsters.",
            "minions and monsters",
            [1.0, 1.1, 1.1, 1.1],
        ),
        (
            "Damage reduced to 80% against non-champions.",
            "non-champions",
            [1.0, 0.8, 0.8, 0.8],
        ),
        (
            "Bolt deals 50% damage to minions and non-epic monsters.",
            "minions and non-epic monsters",
            [1.0, 0.5, 0.5, 1.0],
        ),
        (
            "Deals magic damage to nearby enemies, reduced by 30% against minion, and slows.",
            "minions",
            [1.0, 0.7, 1.0, 1.0],
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let c = described(&format!("Ratio{i}"), text);
        let ratio = c.ratio_against(Key::Q, targets).unwrap();
        for (value, expected) in kinds(&ratio).into_iter().zip(expected) {
            assert!((value - expected).abs() < 1e-9, "{text}: {ratio}");
        }
    }

    // Another target, a heal, two different values, or an unknown group
    for (i, (text, targets)) in [
        ("Deals 50% damage against epic monsters.", "monsters"),
        (
            "Heals for a portion of the damage dealt, reduced to 45% against monsters.",
            "monsters",
        ),
        (
            "Deals 50% damage against monsters. Deals 70% damage against monsters.",
            "monsters",
        ),
        ("Deals 50% damage against turrets.", "turrets"),
    ]
    .into_iter()
    .enumerate()
    {
        let c = described(&format!("RatioError{i}"), text);
        assert!(c.ratio_against(Key::Q, targets).is_err(), "{text}");
    }
}

#[test]
fn flat_bonuses_against_targets_are_read_from_the_descriptions() {
    for (i, (text, targets, expected)) in [
        (
            "Void Surge deals 70 bonus physical damage to monsters.",
            "monsters",
            [0.0, 0.0, 70.0, 70.0],
        ),
        (
            "Against monsters, Sweep deals 75 bonus physical damage and more.",
            "monsters",
            [0.0, 0.0, 75.0, 75.0],
        ),
        (
            "Both deal 40 bonus physical damage against minion and monster.",
            "minions and monsters",
            [0.0, 40.0, 40.0, 40.0],
        ),
        (
            "Against monsters, it also deals 50 additional bonus physical damage.",
            "monsters",
            [0.0, 0.0, 50.0, 50.0],
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let c = described(&format!("Flat{i}"), text);
        let bonus = c.bonus_against(Key::Q, targets).unwrap();
        assert_eq!(kinds(&bonus), expected, "{text}");
    }

    let c = described(
        "FlatError",
        "Deals 100 to 200 bonus magic damage to monsters.",
    );
    assert!(c.bonus_against(Key::Q, "monsters").is_err());
}

#[test]
fn a_cap_is_chosen_by_the_heading_of_its_description() {
    let mut c = described("CapHeading", "Deals damage, capped at 50 against monsters.");
    let cap = Limit::damage(CapPart::Damage);
    assert!(c.limit(Q(Void), cap.described_in("Passive")).is_err());
    c.limit(Q(Void), cap.described_in("Active")).unwrap();
    assert_eq!(
        kinds(
            &c.damage(Q(Void))
                .unwrap()
                .replace_var(QLevel, &wiki::wikitext::Formula::Const(1.0))
        )[2],
        50.0
    );
}

#[test]
fn a_minimum_is_applied_to_its_targets_and_keeps_the_cap() {
    let text = "Deals a minimum of 150 and is capped at 300 against monsters.";
    let damages = |rank: f64, limits: &[Limit]| {
        let mut c = described(&format!("Minimum{rank}{}", limits.len()), text);
        for &limit in limits {
            c.limit(Q(Void), limit).unwrap();
        }
        kinds(
            &c.damage(Q(Void))
                .unwrap()
                .replace_var(QLevel, &wiki::wikitext::Formula::Const(rank)),
        )
    };
    let cap = Limit::damage(CapPart::Damage);
    let both = [cap.minimum(), cap];

    assert_eq!(damages(1.0, &both), [100.0, 100.0, 150.0, 150.0]);
    assert_eq!(damages(2.0, &both), [200.0; 4]);
    assert_eq!(damages(5.0, &both), [500.0, 500.0, 300.0, 300.0]);
    assert_eq!(damages(5.0, &both[..1]), [500.0; 4]);

    // A cap isn't a minimum
    let mut c = described("MinimumNone", "Capped at 300 against monsters.");
    assert!(c.limit(Q(Void), cap.minimum()).is_err());
}
