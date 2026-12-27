//! Formulas rendered in JavaScript, where a `match` becomes a `switch`
use codec::{FormulaDb, FormulaDbBuilder, FormulaSource, Language, render::FnBuilder};
use std::collections::HashMap;

const CTX: [&str; 4] = ["ability_power", "level", "q_level", "bonus_ad"];
const MAPS: [&str; 3] = ["Default", "Aram", "Arena"];

/// Parses, encodes and renders `source` as the second formula of a champion,
/// which may refer to the first, `0.5 * ctx.ability_power`
fn render(source: &str) -> String {
    let ctx = |name: &str| CTX.iter().position(|n| *n == name).map(|i| i as u8);
    let map = |name: &str| MAPS.iter().position(|n| *n == name).map(|i| i as u8);
    let mut builder = FormulaDbBuilder::new(1, 0, 0, ctx, map);
    let sources = [
        FormulaSource {
            local: 0,
            source: "0.5 * ctx.ability_power",
        },
        FormulaSource { local: 1, source },
    ];

    builder
        .push_champion(0, &sources, &HashMap::from([("first".to_string(), 0)]))
        .unwrap();

    let bytes = builder.finish().unwrap();
    let db = FormulaDb::new(&bytes).unwrap();
    let formula = db.champion_formula_id(0, 1).unwrap();

    db.render_formula_in::<String, _, _, _>(
        Language::JavaScript,
        formula,
        |c| CTX[c as usize].into(),
        |m| MAPS[m as usize].into(),
        |_| FnBuilder {
            fn_struct: "aatrox".into(),
            fn_type: "q".into(),
            fn_tag: String::new(),
        },
    )
    .unwrap()
}

#[test]
fn arithmetic_reads_the_same_with_variables_from_ctx() {
    assert_eq!(
        render("10 + 5 * (ctx.q_level - 1) + -0.6 * ctx.bonus_ad"),
        "10 + 5 * (ctx.q_level - 1) + -0.6 * ctx.bonus_ad"
    );
}

#[test]
fn max_is_math_max() {
    assert_eq!(
        render("(ctx.level - 1).max(0.0)"),
        "Math.max(ctx.level - 1, 0)"
    );
    assert_eq!(
        render("(0.04 * ctx.level).max(20)"),
        "Math.max(0.04 * ctx.level, 20)"
    );
}

#[test]
fn caps_are_infinite_against_other_targets() {
    assert_eq!(
        render("(0.9 * ctx.bonus_ad).min(ctx.non_champion_cap(100))"),
        "Math.min(0.9 * ctx.bonus_ad, ctx.target_kind !== \"Champion\" ? 100 : Infinity)"
    );
    assert_eq!(
        render("5 + (0.9 * ctx.bonus_ad).min(ctx.monster_cap(20 * ctx.level))"),
        "5 + Math.min(0.9 * ctx.bonus_ad, ctx.target_kind === \"Monster\" \
         || ctx.target_kind === \"EpicMonster\" ? 20 * ctx.level : Infinity)"
    );
}

#[test]
fn ranges_switch_on_true() {
    assert_eq!(
        render("match ctx.level { ..8 => 35, 8..14 => 62, 14.. => 122 }"),
        "(() => { switch (true) { case ctx.level < 8: return 35; \
         case ctx.level >= 8 && ctx.level < 14: return 62; \
         case ctx.level >= 14: default: return 122; } })()"
    );
}

#[test]
fn single_values_switch_on_the_variable() {
    assert_eq!(
        render("match ctx.q_level as u8 { 1 => 10, 2 => 20, 3 => 30 }"),
        "(() => { switch (Math.trunc(ctx.q_level)) { case 1: return 10; case 2: return 20; \
         case 3: default: return 30; } })()"
    );
}

#[test]
fn expression_arms_return_their_expression() {
    assert_eq!(
        render("match ctx.level { ..6 => 1 + ctx.ability_power, 6.. => 2 * ctx.bonus_ad }"),
        "(() => { switch (true) { case ctx.level < 6: return 1 + ctx.ability_power; \
         case ctx.level >= 6: default: return 2 * ctx.bonus_ad; } })()"
    );
}

#[test]
fn map_matches_switch_on_the_mode() {
    assert_eq!(
        render("(match ctx.map { #[cold] Aram => 0.65, _ => 0.55 }) * ctx.ability_power"),
        "(() => { switch (ctx.map) { case \"Aram\": return 0.65; default: return 0.55; } })() \
         * ctx.ability_power"
    );
}

#[test]
fn block_matches_put_each_case_on_its_line() {
    let block = "match ctx.map {\n    #[cold]\n    Aram => 0.65,\n    #[cold]\n    Arena => 0.7,\n    _ => 0.6,\n}";

    assert_eq!(
        render(block),
        "(() => {\n  switch (ctx.map) {\n    case \"Aram\": return 0.65;\n    \
         case \"Arena\": return 0.7;\n    default: return 0.6;\n  }\n})()"
    );
}

#[test]
fn numeric_tables_return_from_a_closure() {
    let table = "{ let axis: f32 = ctx.level; if axis < 6.5 { 20 } else if axis < 12.25 { 35 } else { 50 } }";

    assert_eq!(
        render(table),
        "(() => { const axis = ctx.level; if (axis < 6.5) return 20; \
         if (axis < 12.25) return 35; return 50; })()"
    );
}

#[test]
fn other_formulas_are_called_with_ctx() {
    assert_eq!(render("2 * first(ctx)"), "2 * aatrox.q(ctx)");
}

#[test]
fn rust_is_unchanged() {
    // The default language, as the apps render it
    assert_eq!(Language::default(), Language::Rust);
}

#[test]
fn values_against_some_targets_are_conditions() {
    assert_eq!(
        render("5 * ctx.against_minions(0.6, 1)"),
        "5 * (ctx.target_kind === \"Minion\" ? 0.6 : 1)"
    );
    assert_eq!(
        render("ctx.against_monsters(3 * ctx.level, 0)"),
        "(ctx.target_kind === \"Monster\" || ctx.target_kind === \"EpicMonster\" \
         ? 3 * ctx.level : 0)"
    );
}
