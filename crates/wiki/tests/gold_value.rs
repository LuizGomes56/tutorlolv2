use types::StatName;
use wiki::gold_value::GoldValues;

const MODULE: &str = r#"
return {
	["ad"]      = {["val"] = 35, ["item"] = "Long Sword"},
	["hp5flat"] = {["val"] = 36},
	["hp5"]     = {["val"] = 3, ["item"] = "Rejuvenation Bead"},
	["ap"]      = {["val"] = 20, ["item"] = "Amplifying Tome"},
	["hp"]      = {["val"] = 2.666667, ["item"] = "Ruby Crystal"},
	["cdr"]     = {["val"] = 26.666667},
}
"#;

#[test]
fn gold_values_are_read_by_stat() {
    let values = GoldValues::from_lua(MODULE).unwrap().0;

    assert_eq!(values[&StatName::AttackDamage], 35.0);
    assert_eq!(values[&StatName::Health], 2.666667);
    // Cooldown reduction is historical: no stat stands for it
    assert_eq!(values.len(), 4);
}

#[test]
fn current_values_win_over_historical_ones() {
    // Lua doesn't keep the order of pairs, so both orders must agree
    let reversed = MODULE.replace("[\"hp5flat\"] = {[\"val\"] = 36},", "") + "";
    let reversed = reversed.replace("return {", "return {\n\t[\"hp5flat\"] = {[\"val\"] = 36},");

    for module in [MODULE, reversed.as_str()] {
        let values = GoldValues::from_lua(module).unwrap().0;
        assert_eq!(values[&StatName::BaseHealthRegen], 3.0);
    }
}

#[test]
fn a_module_without_the_main_stats_is_rejected() {
    assert!(GoldValues::from_lua(r#"return { ["ad"] = {["val"] = 35} }"#).is_err());
}
