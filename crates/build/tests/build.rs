use types::{EntityKind, Tag};

#[test]
fn batch_combos_preserve_order_and_stop_at_the_first_invalid_ability() {
    use build::generators::parser::champions::Champion;
    use types::{
        AbilityId::Q,
        AbilityName::Void,
        ComboElement::{Ability, Attack},
    };

    let champion = Champion::try_from(wiki::champions::WikiChampion {
        name: Default::default(),
        champion_id: Default::default(),
        adaptive_type: Default::default(),
        attack_type: Default::default(),
        positions: Default::default(),
        stats: Default::default(),
        modifiers: Default::default(),

        exceptions: Default::default(),
        map_stats: Default::default(),
    })
    .unwrap();

    let mut champion = build::generators::champions::ChampionGenerator::new(
        champion,
        wiki::wikitext::ChampionModel {
            champion_id: "ComboTest".into(),
            abilities: Default::default(),
            pets: Default::default(),
        },
    );

    champion.combos([&[Attack]]).unwrap();
    champion
        .combos([&[Attack, Attack], &[], &[Attack]])
        .unwrap();

    assert_eq!(
        champion.inner.combo,
        vec![vec![Attack], vec![Attack, Attack], vec![], vec![Attack]]
    );

    let error = champion
        .combos([
            &[Attack, Attack, Attack],
            &[Attack, Ability(Q(Void))],
            &[Attack],
        ])
        .err()
        .unwrap()
        .to_string();
    assert!(error.contains("never taken"), "{error}");
    assert_eq!(champion.inner.combo.len(), 5);
    assert_eq!(
        champion.inner.combo.last().unwrap(),
        &[Attack, Attack, Attack]
    );

    // A buff has no damage to take, but a combo may cast it
    champion.attack_damage_buff(Q(Void), wiki::wikitext::Formula::Const(10.0));
    champion.combos([&[Ability(Q(Void)), Attack]]).unwrap();
}

#[test]
fn shared_tags_work_through_legacy_build_and_wiki_paths() {
    for (tag, expected) in [
        (Tag::Champions, "cache/riot/champions/42.json"),
        (Tag::Items, "cache/riot/items/42.json"),
        (Tag::Runes, "cache/riot/runes/42.json"),
    ] {
        let build_tag: build::generators::utils::Tag = tag;
        let wiki_tag: wiki::client::Tag = build_tag;
        assert_eq!(
            wiki::client::SaveTo::RiotCache(wiki_tag, &42).path(),
            expected
        );
    }
}
use build::{
    generators::parser::{Parser, infer_damage_type, items::Item, runes::RuneParser},
    scripts::utils::{ItemOrRuneExt, cast_f32},
};

#[test]
fn ranged_dispatch_uses_the_ranged_formula() {
    let mut item = Item::try_from(wiki::items::item_parser::WikiItem {
        name: "Blade of the Ruined King".into(),
        item_id: "BladeOfTheRuinedKing".into(),
        ..Default::default()
    })
    .unwrap();
    item.melee.min_dmg = "100".into();
    item.ranged.min_dmg = "50".into();
    let output = item.eval();
    let ranged = output.split("AttackType :: Ranged =>").nth(1).unwrap();
    assert!(
        ranged.contains("::blade_of_the_ruined_king::ranged("),
        "{ranged}"
    );
    assert!(!ranged.contains("::blade_of_the_ruined_king::melee("));
}

#[test]
fn damage_inference_recognizes_magic() {
    let mut output = String::new();
    infer_damage_type(&mut output, "Deals magic damage.");
    assert_eq!(output, ".damage_type(Magic)");
}

#[test]
fn numeric_rewriting_preserves_ranges_and_match_patterns() {
    for source in [
        "match ctx.level { 1..=5 => 10, _ => 20 }",
        "match ctx.level { 1 => 10, _ => 20 }",
        "1.0..=18.0",
    ] {
        let output = cast_f32(source).unwrap();
        assert!(syn::parse_str::<syn::Expr>(&output).is_ok(), "{output}");
    }
}

#[test]
fn exporting_an_unknown_entity_returns_an_error() {
    let parser = RuneParser {
        data: Default::default(),
    };
    assert!(parser.run("UnknownRune").is_err());
}

struct TestDir(std::path::PathBuf);
impl TestDir {
    fn new() -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("tutorlolv2-build-test-{}-{id}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}
impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn invalid_numeric_expressions_return_errors() {
    assert!(cast_f32("ctx.ap +").is_err());
}

#[test]
fn numeric_rewriting_leaves_pattern_literals_integral() {
    let output = cast_f32("match ctx.level { 1..=5 => 10, _ => 20 }").unwrap();
    let syn::Expr::Match(expr) = syn::parse_str::<syn::Expr>(&output).unwrap() else {
        panic!()
    };
    let syn::Pat::Range(pattern) = &expr.arms[0].pat else {
        panic!()
    };
    for bound in [&pattern.start, &pattern.end] {
        let syn::Expr::Lit(bound) = bound.as_ref().unwrap().as_ref() else {
            panic!()
        };
        assert!(matches!(bound.lit, syn::Lit::Int(_)));
    }
    let syn::Expr::Lit(value) = expr.arms[0].body.as_ref() else {
        panic!()
    };
    let suffix = match &value.lit {
        syn::Lit::Float(value) => value.suffix(),
        syn::Lit::Int(value) => value.suffix(),
        _ => panic!(),
    };
    assert_eq!(suffix, "f32");
}

#[test]
fn formatter_failures_are_errors() {
    let dir = TestDir::new();
    let path = dir.0.join("invalid.rs");
    std::fs::write(&path, "fn broken( {").unwrap();
    let result = build::context::run_formatter(std::process::Command::new("rustfmt").arg(path));
    assert!(result.unwrap_err().to_string().contains("rustfmt failed"));
}

#[test]
fn documentation_uses_explicit_indices_and_ignores_stale_files() {
    use build::{
        BuildContext,
        scripts::batch::{EntityDocs, FormulaDoc},
    };
    use codec::{DamageSlot, FormulaDb};
    let dir = TestDir::new();
    let context = BuildContext::new(&dir.0, "out", true).unwrap();
    wiki::write(context.out.join("items/Stale.w48"), "not valid Rust").unwrap();
    let mut docs = vec![EntityDocs {
        tag: Tag::Items,
        index: 1,
        variant: "Active".into(),
        formulas: vec![FormulaDoc {
            local: 2,
            function: "active_f2".into(),
            source: "10 + 20".into(),
            name: "Name }".into(),
            comment: "words separated by spaces /* } */".into(),
        }],
    }];

    context.build_docs(&mut docs, [0, 2, 0]).unwrap();
    let bytes = std::fs::read(context.out.join("formulas.bin")).unwrap();
    let db = FormulaDb::new(&bytes).unwrap();
    assert!(
        db.item_or_rune_formula_id(EntityKind::Item, 0, DamageSlot::RangedMin)
            .is_none()
    );
    let id = db
        .item_or_rune_formula_id(EntityKind::Item, 1, DamageSlot::RangedMin)
        .unwrap();
    let rendered = db
        .render_formula_plain(
            id,
            |_| unreachable!(),
            |_| unreachable!(),
            |_| unreachable!(),
        )
        .unwrap();
    assert_eq!(rendered, "10 + 20");
    let recovered: Vec<EntityDocs> =
        serde_json::from_slice(&std::fs::read(context.out.join("documentation.json")).unwrap())
            .unwrap();
    assert_eq!(
        recovered[0].formulas[0].comment,
        "words separated by spaces /* } */"
    );
    assert_eq!(recovered[0].formulas[0].name, "Name }");
}

#[test]
fn formatting_recovers_the_complete_nested_match_expression() {
    use build::{
        BuildContext,
        scripts::batch::{EntityDocs, FormulaDoc},
    };
    let dir = TestDir::new();
    let context = BuildContext::new(&dir.0, "out", true).unwrap();
    let mut docs = vec![EntityDocs {
        tag: Tag::Champions,
        index: 0,
        variant: "Example".into(),
        formulas: vec![FormulaDoc {
            local: 0,
            function: "example_p".into(),
            source: "(match ctx.level { 1 => 10, _ => 20 }) * 2".into(),
            name: String::new(),
            comment: String::new(),
        }],
    }];
    context.format_formulas(&mut docs).unwrap();
    let syn::Expr::Binary(expr) = syn::parse_str::<syn::Expr>(&docs[0].formulas[0].source).unwrap()
    else {
        panic!()
    };
    assert!(matches!(expr.op, syn::BinOp::Mul(_)));
    let syn::Expr::Lit(value) = expr.right.as_ref() else {
        panic!()
    };
    let syn::Lit::Int(value) = &value.lit else {
        panic!()
    };
    assert_eq!(value.base10_digits(), "2");
}

fn recommendation_rows(source: &str) -> Vec<Vec<Vec<String>>> {
    let file = syn::parse_file(source).unwrap();
    let syn::Item::Static(table) = &file.items[0] else {
        panic!()
    };
    let syn::Expr::Array(rows) = table.expr.as_ref() else {
        panic!()
    };
    rows.elems
        .iter()
        .map(|row| {
            let syn::Expr::Array(roles) = row else {
                panic!()
            };
            roles
                .elems
                .iter()
                .map(|role| {
                    let syn::Expr::Reference(role) = role else {
                        panic!()
                    };
                    let syn::Expr::Array(ids) = role.expr.as_ref() else {
                        panic!()
                    };
                    ids.elems
                        .iter()
                        .map(|id| {
                            let syn::Expr::Path(id) = id else { panic!() };
                            id.path.segments.last().unwrap().ident.to_string()
                        })
                        .collect()
                })
                .collect()
        })
        .collect()
}

#[test]
fn recommendations_follow_champion_and_position_order_with_empty_defaults() {
    use build::scripts::finish::{Recommendations, recommendations_code};
    let data: Recommendations =
        serde_json::from_str(r#"{"Zed":{"Bottom":[["RangedItem"],[]],"Top":[["MeleeItem"],[]]}}"#)
            .unwrap();
    let code = recommendations_code(["Ahri", "Zed"].into_iter(), &data).unwrap();
    let rows = recommendation_rows(&code);
    assert_eq!(rows[0], vec![Vec::<String>::new(); 5]);
    assert_eq!(
        rows[1],
        vec![
            vec!["MeleeItem"],
            vec![],
            vec![],
            vec!["RangedItem"],
            vec![]
        ]
    );
}

#[test]
fn recommendations_reject_malformed_optional_files() {
    use build::generators::parser::champions::ChampionParser;
    let dir = TestDir::new();
    let parser = ChampionParser {
        data: Default::default(),
    };
    assert!(parser.recommendations(&dir.0).is_ok());
    wiki::write(dir.0.join("cache/app/recommendations.json"), "{").unwrap();
    assert!(parser.recommendations(&dir.0).is_err());
}

#[test]
fn exports_propagate_write_errors() {
    let dir = TestDir::new();
    std::fs::create_dir_all(dir.0.join("cache")).unwrap();
    std::fs::write(dir.0.join("cache/app"), "blocking file").unwrap();
    let parser = RuneParser {
        data: Default::default(),
    };
    assert!(parser.run_all_in(&dir.0).is_err());
}

#[test]
fn aggregate_exports_only_contain_current_entities() {
    use wiki::runes::{RuneKeystone, RuneSlot, WikiRune};
    let dir = TestDir::new();
    wiki::write(dir.0.join("cache/app/runes/Stale.json"), "{}").unwrap();
    let rune = WikiRune {
        raw_source: String::new(),
        name: "Example".into(),
        rune_id: "Example".into(),
        riot_id: 42,
        effects: Default::default(),
        descriptions: vec![],
        custom: true,
        path: RuneKeystone::Inspiration,
        slot: RuneSlot::Keystone,
    };
    let parser = RuneParser {
        data: [("Example".into(), rune)].into(),
    };
    parser.run_all_in(&dir.0).unwrap();
    let result: serde_json::Value =
        serde_json::from_slice(&std::fs::read(dir.0.join("cache/app/runes.json")).unwrap())
            .unwrap();
    assert_eq!(result.as_object().unwrap().len(), 1);
    assert_eq!(result["Example"]["riot_id"], 42);
}

#[test]
fn prepared_formulas_keep_functions_that_simplify_to_zero() {
    let mut item = Item::try_from(wiki::items::item_parser::WikiItem {
        item_id: "Cancelled".into(),
        ..Default::default()
    })
    .unwrap();
    item.melee.min_dmg = "1 - 1".into();
    let plan = item.prepare_formulas();
    let source = item.closures(&plan).unwrap();
    let file = syn::parse_file(&source).unwrap();
    assert!(file.items.iter().any(|item| matches!(item,
        syn::Item::Fn(function) if function.sig.ident == "melee")));
    assert_eq!(item.formula_docs(&plan).len(), 1);
}

#[test]
fn formatting_accepts_formulas_ending_in_line_comments() {
    use build::{
        BuildContext,
        scripts::batch::{EntityDocs, FormulaDoc},
    };
    let dir = TestDir::new();
    let context = BuildContext::new(&dir.0, "out", true).unwrap();
    let mut docs = vec![EntityDocs {
        tag: Tag::Items,
        index: 0,
        variant: "Example".into(),
        formulas: vec![FormulaDoc {
            local: 0,
            function: "example_f0".into(),
            source: "10 // trailing comment".into(),
            name: String::new(),
            comment: String::new(),
        }],
    }];
    context.format_formulas(&mut docs).unwrap();
    assert!(syn::parse_str::<syn::Expr>(&docs[0].formulas[0].source).is_ok());
}

#[test]
fn missing_recommendations_watch_the_existing_parent_then_the_file() {
    let dir = TestDir::new();
    std::fs::create_dir_all(dir.0.join("cache/app")).unwrap();
    let context = build::BuildContext::new(&dir.0, "out", false).unwrap();
    assert!(context.inputs().contains(&dir.0.join("cache/app")));
    wiki::write(dir.0.join("cache/app/recommendations.json"), "{}").unwrap();
    assert!(
        context
            .inputs()
            .contains(&dir.0.join("cache/app/recommendations.json"))
    );
}

fn wiki_item(
    id: u32,
    key: &str,
    name: &str,
    recipe: &[&str],
) -> wiki::items::item_parser::WikiItem {
    wiki::items::item_parser::WikiItem {
        id,
        item_id: key.into(),
        name: name.into(),
        recipe: recipe.iter().map(|s| (*s).into()).collect(),
        ..Default::default()
    }
}

fn riot_item(name: &str, from: &[&str], into: &[&str]) -> serde_json::Value {
    serde_json::json!({"name": name, "description": "", "gold": {"total": 1000, "purchasable": true},
        "maps": {"11": true}, "from": from, "into": into})
}

fn recipe_fixture(
    wiki: Vec<wiki::items::item_parser::WikiItem>,
    riot: serde_json::Value,
) -> (TestDir, build::generators::parser::items::ItemParser) {
    let dir = TestDir::new();
    let wiki = wiki
        .into_iter()
        .map(|item| (item.item_id.clone(), item))
        .collect::<std::collections::BTreeMap<_, _>>();

    // Recipe fixtures use the same raw module boundary as production.
    let records = wiki
        .values()
        .map(|item| {
            let recipe = item
                .recipe
                .iter()
                .map(|name| format!("{name:?}"))
                .collect::<Vec<_>>()
                .join(",");

            format!(
                "[{:?}] = {{ id = {} {} }}",
                item.name,
                item.id,
                if recipe.is_empty() {
                    String::new()
                } else {
                    format!(", recipe = {{ {recipe} }}")
                }
            )
        })
        .collect::<Vec<_>>()
        .join(",");

    wiki::write(
        dir.0.join("cache/wiki/items/data.lua"),
        format!("return {{ {records} }}"),
    )
    .unwrap();

    wiki::write(
        dir.0.join("cache/riot/items.json"),
        serde_json::to_vec(&serde_json::json!({"data": riot})).unwrap(),
    )
    .unwrap();
    let parser = build::generators::parser::items::ItemParser::from_root(&dir.0).unwrap();
    (dir, parser)
}

#[test]
fn riot_recipes_take_precedence_and_preserve_repeated_components() {
    let (_dir, parser) = recipe_fixture(
        vec![
            wiki_item(1, "Component", "Component", &[]),
            wiki_item(2, "Other", "Other", &[]),
            wiki_item(3, "Finished", "Finished", &["Other"]),
        ],
        serde_json::json!({
            "1": riot_item("Component", &[], &["3", "3"]),
            "2": riot_item("Other", &[], &[]),
            "3": riot_item("Finished", &["1", "1"], &[]),
        }),
    );
    assert_eq!(
        parser.run_fn("Finished").unwrap().builds_from,
        ["Component", "Component"]
    );
    assert_eq!(
        parser.run_fn("Component").unwrap().builds_into,
        ["Finished"]
    );
    assert!(parser.run_fn("Other").unwrap().builds_into.is_empty());
}

#[test]
fn wiki_only_recipes_resolve_display_names_and_add_reverse_links() {
    let (_dir, parser) = recipe_fixture(
        vec![
            wiki_item(1, "ComponentsBlade", "Component's Blade", &[]),
            wiki_item(
                3,
                "Finished",
                "Finished",
                &["Component's Blade", "Component's Blade"],
            ),
        ],
        serde_json::json!({"1": riot_item("Component's Blade", &[], &[])}),
    );
    assert_eq!(
        parser.run_fn("Finished").unwrap().builds_from,
        ["ComponentsBlade", "ComponentsBlade"]
    );
    assert_eq!(
        parser.run_fn("ComponentsBlade").unwrap().builds_into,
        ["Finished"]
    );
}

/// The wiki may list an item before Riot's data does
#[test]
fn wiki_only_items_resolve_by_their_id() {
    let (_dir, parser) = recipe_fixture(
        vec![
            wiki_item(1, "Component", "Component", &[]),
            wiki_item(3, "Finished", "Finished", &[]),
            wiki_item(9999, "Unknown", "Unknown", &[]),
            wiki_item(999_999, "Unnumbered", "Unnumbered", &[]),
        ],
        serde_json::json!({"1": riot_item("Component", &[], &[])}),
    );

    assert_eq!(parser.riot_ids(), [(1, "Component"), (3, "Finished")]);
}

#[test]
fn numeric_recipes_follow_collapsed_mode_ids() {
    let (_dir, parser) = recipe_fixture(
        vec![
            wiki_item(1, "Component", "Component", &[]),
            wiki_item(3, "Finished", "Finished", &[]),
        ],
        serde_json::json!({
            "1": riot_item("Component", &[], &["3"]),
            "101": riot_item("Component", &[], &["3"]),
            "3": riot_item("Finished", &["101"], &[]),
        }),
    );
    assert_eq!(
        parser.run_fn("Finished").unwrap().builds_from,
        ["Component"]
    );
    assert!(!parser.map().contains_key("Component101"));
}

#[test]
fn riot_items_sharing_a_name_are_one_variant() {
    let (_dir, parser) = recipe_fixture(
        vec![wiki_item(3, "Finished", "Finished", &[])],
        serde_json::json!({
            "10": riot_item("Token's Edge", &[], &["3"]),
            "20": riot_item("The Token's Edge", &[], &["3"]),
            "3": riot_item("Finished", &["20"], &[]),
        }),
    );
    assert_eq!(
        parser.run_fn("Finished").unwrap().builds_from,
        ["TokensEdge"]
    );
    assert_eq!(
        parser.run_fn("TokensEdge").unwrap().builds_into,
        ["Finished"]
    );
    assert_eq!(parser.map().len(), 2);
    assert_eq!(parser.map()["TokensEdge"].id, 10);
}

/// The wiki has an entry per mode for a few items, and ids of its own for the ones
/// whose id it doesn't know
#[test]
fn wiki_items_of_a_mode_take_the_id_of_riot() {
    let (_dir, parser) = recipe_fixture(
        vec![
            wiki_item(220000, "", "Stat Bonus (Arena)", &[]),
            wiki_item(220000, "", "Stat Bonus (ARAM: Mayhem)", &[]),
            wiki_item(9999, "", "Anvil Voucher", &[]),
        ]
        .into_iter()
        .map(|item| wiki::items::item_parser::WikiItem {
            item_id: item.name.clone(),
            ..item
        })
        .collect(),
        serde_json::json!({
            "6032": riot_item("Stat Bonus", &[], &[]),
            "220000": riot_item("Stat Bonus", &[], &[]),
            "220008": riot_item("Anvil Voucher", &[], &[]),
        }),
    );

    assert_eq!(
        parser.map().keys().collect::<Vec<_>>(),
        ["AnvilVoucher", "StatBonus"]
    );
    assert_eq!(parser.map()["AnvilVoucher"].id, 220008);
    assert_eq!(parser.map()["StatBonus"].id, 220000);
}

/// 22 is the prefix of the copies of Arena. One that is an item of its own has its entry
/// in the wiki
#[test]
fn arena_copies_belong_to_the_item_of_their_last_digits() {
    let (_dir, parser) = recipe_fixture(
        vec![
            wiki_item(6653, "LiandrysTorment", "Liandry's Torment", &[]),
            wiki_item(223172, "Zephyr", "Zephyr", &[]),
        ],
        serde_json::json!({
            "3172": riot_item("Gunmetal Greaves", &[], &[]),
            "6653": riot_item("Liandry's Torment", &[], &[]),
            "223172": riot_item("Zephyr", &[], &[]),
            "226653": riot_item("Liandry's Anguish", &[], &[]),
            "773172": riot_item("Classic Boots", &[], &[]),
        }),
    );

    assert_eq!(
        parser.map().keys().collect::<Vec<_>>(),
        [
            "ClassicBoots",
            "GunmetalGreaves",
            "LiandrysTorment",
            "Zephyr"
        ]
    );
}

/// An item of Riot sold on `maps`, with the lines of its description
fn riot_copy(name: &str, maps: &[&str], stats: &[(&str, &str)]) -> serde_json::Value {
    let stats = stats
        .iter()
        .map(|(value, stat)| format!("<attention>{value}</attention> {stat}<br>"))
        .collect::<String>();

    let mut item = riot_item(name, &[], &[]);
    item["description"] = format!("<mainText><stats>{stats}</stats></mainText>").into();
    item["maps"] = maps.iter().map(|&map| (map, true)).collect();
    item
}

/// The item keeps the stats of its own id, and the copies tell what each mode changes
#[test]
fn copies_give_the_stats_of_the_modes_they_are_sold_on() {
    use types::{MapMode, StatName};

    let (_dir, parser) = recipe_fixture(
        vec![],
        serde_json::json!({
            "1": riot_copy("Sword", &["11", "12"], &[("40", "Attack Damage"), ("4%", "Move Speed")]),
            // On no map, as the Arena copies of a few components
            "120001": riot_copy("Sword", &[], &[("90", "Attack Damage")]),
            "220001": riot_copy("Sword", &["30"], &[("55", "Attack Damage"), ("45", "Move Speed")]),
            // Same stats as its own
            "2": riot_copy("Shield", &["11"], &[("30", "Armor")]),
            "120002": riot_copy("Shield", &["12"], &[("30", "Armor")]),
        }),
    );

    let sword = parser.run_fn("Sword").unwrap();

    assert_eq!(sword.data.id, 1);
    assert_eq!(
        sword.mode_stats,
        [(
            MapMode::Arena,
            vec![(StatName::AttackDamage, 55), (StatName::MoveSpeed, 45)]
        )]
    );
    assert_eq!(
        sword.data.stats,
        [
            ((StatName::AttackDamage as u8).to_string(), 40.0),
            ((StatName::MoveSpeedPercent as u8).to_string(), 4.0),
        ]
        .into()
    );
    assert!(parser.run_fn("Shield").unwrap().mode_stats.is_empty());
}

/// 77 is the prefix of the classic mode, which is not supported
#[test]
fn classic_copies_do_not_change_an_item() {
    let mut own = riot_copy("Aegis", &[], &[("30", "Armor")]);
    own["gold"]["purchasable"] = false.into();

    let (_dir, parser) = recipe_fixture(
        vec![],
        serde_json::json!({
            "3105": own,
            "773105": riot_copy("Aegis", &["12"], &[("20", "Armor")]),
        }),
    );

    let aegis = parser.run_fn("Aegis").unwrap();

    assert_eq!(aegis.data.id, 3105);
    assert!(aegis.mode_stats.is_empty());
}

#[test]
fn unavailable_and_collapsed_self_references_are_not_emitted() {
    let (_dir, parser) = recipe_fixture(
        vec![
            wiki_item(1, "Component", "Component", &[]),
            wiki_item(2, "WikiOnly", "Wiki Only", &["Missing Item"]),
        ],
        serde_json::json!({"1": riot_item("Component", &["999"], &["1", "999"])}),
    );
    let item = parser.run_fn("Component").unwrap();
    assert!(item.builds_from.is_empty());
    assert!(item.builds_into.is_empty());
    assert!(parser.run_fn("WikiOnly").unwrap().builds_from.is_empty());
}

#[test]
fn empty_riot_recipes_do_not_fall_back_to_wiki_recipes() {
    let (_dir, parser) = recipe_fixture(
        vec![
            wiki_item(1, "Component", "Component", &[]),
            wiki_item(3, "Finished", "Finished", &["Component"]),
        ],
        serde_json::json!({
            "1": riot_item("Component", &[], &[]),
            "3": riot_item("Finished", &[], &[]),
        }),
    );
    assert!(parser.run_fn("Finished").unwrap().builds_from.is_empty());
    assert!(parser.run_fn("Component").unwrap().builds_into.is_empty());
}

#[test]
fn wiki_only_components_receive_reverse_links_from_riot_recipes() {
    let (_dir, parser) = recipe_fixture(
        vec![
            wiki_item(1, "Component", "Component", &[]),
            wiki_item(3, "Finished", "Finished", &[]),
        ],
        serde_json::json!({"3": riot_item("Finished", &["1"], &[])}),
    );
    assert_eq!(
        parser.run_fn("Component").unwrap().builds_into,
        ["Finished"]
    );
}

#[test]
fn recipes_use_the_riot_record_selected_by_name_when_wiki_ids_are_stale() {
    let (_dir, parser) = recipe_fixture(
        vec![
            wiki_item(1, "Component", "Component", &[]),
            wiki_item(2, "Other", "Other", &[]),
            wiki_item(300, "Finished", "Finished", &["Other"]),
        ],
        serde_json::json!({
            "1": riot_item("Component", &[], &["3"]),
            "2": riot_item("Other", &[], &[]),
            "3": riot_item("Finished", &["1"], &[]),
        }),
    );
    assert_eq!(
        parser.run_fn("Finished").unwrap().builds_from,
        ["Component"]
    );
    assert_eq!(
        parser.run_fn("Component").unwrap().builds_into,
        ["Finished"]
    );
}

#[test]
fn formatter_formats_large_generated_file_sets() {
    let dir = TestDir::new();
    let folder = dir.0.join("long_generated_path".repeat(7));
    std::fs::create_dir_all(&folder).unwrap();
    let mut command = std::process::Command::new("rustfmt");
    command.args(["--edition", "2024"]);
    let files = (0..180)
        .map(|i| {
            let path = folder.join(format!("generated_model_{i}.rs"));
            std::fs::write(&path, "pub fn value()->u32{42}").unwrap();
            command.arg(&path);
            path
        })
        .collect::<Vec<_>>();
    build::context::run_formatter(&mut command).unwrap();
    for file in files {
        assert!(
            std::fs::read_to_string(file)
                .unwrap()
                .contains("pub fn value() -> u32 {")
        );
    }
}

#[test]
fn doc_sources_include_cold_map_arms() {
    use build::scripts::utils::map_doc_source;
    use types::MapMode;

    let source = map_doc_source(
        "0.6 * ctx.ability_power",
        &[
            (MapMode::Aram, "0.65 * ctx.ability_power".into()),
            (MapMode::Arena, "0.7 * ctx.ability_power".into()),
        ],
    );
    assert_eq!(
        source,
        "match ctx.map { #[cold] Aram => 0.65 * ctx.ability_power, #[cold] Arena => 0.7 * ctx.ability_power, _ => 0.6 * ctx.ability_power }"
    );
    assert_eq!(map_doc_source("1.0", &[]), "1");
}

#[test]
fn documentation_removes_only_unnecessary_grouping_before_packing() {
    use build::{
        BuildContext,
        scripts::batch::{EntityDocs, FormulaDoc},
    };
    let dir = TestDir::new();
    let context = BuildContext::new(&dir.0, &dir.0, true).unwrap();
    let input = "((49) + (49 * (ctx.e_level - 1))) + (0.7 * ctx.attack_damage) + (0.77 * ctx.ability_power)";
    let mut docs = vec![EntityDocs {
        tag: Tag::Champions,
        index: 0,
        variant: "Test".into(),
        formulas: vec![FormulaDoc {
            local: 0,
            function: "test".into(),
            source: input.into(),
            name: "emin".into(),
            comment: String::new(),
        }],
    }];
    context.format_formulas(&mut docs).unwrap();
    let result = docs[0].formulas[0]
        .source
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert_eq!(
        result,
        "49 + 49 * (ctx.e_level - 1) + 0.7 * ctx.attack_damage + 0.77 * ctx.ability_power"
    );
}
