use crate::{
    ENGINE_CFG, MayFail,
    generators::parser::{DamageRange, ZERO, items::Item, runes::Rune},
    scripts::{
        batch::FormulaDoc,
        simplify::{
            Precision, approx_constant, format_formula, format_formula_exact, format_number,
        },
    },
};
use databake::CrateEnv;
use heck::{ToPascalCase, ToSnakeCase};
use lazy_regex::regex;
use rand::{RngExt, SeedableRng, rngs::SmallRng};
use serde::Serialize;
use std::{
    collections::{BTreeSet, HashSet},
    fmt::{Debug, Write},
    ops::{Index, Range},
};
use types::{AttackType, Attrs, CtxVar, DamageIndex, DamageType, MapMode, Tag};

pub const ZERO_FN: &str = "crate::libgen::zero";

pub trait BakeExt {
    /// Emit a Rust expression without relying on imports in the generated module.
    fn bake(&self) -> String;
}

impl<T: databake::Bake + ?Sized> BakeExt for T {
    fn bake(&self) -> String {
        databake::Bake::bake(self, &CrateEnv::default()).to_string()
    }
}

pub trait ItemOrRune {
    const TAG: Tag;

    fn id(&self) -> &str;
    fn damage_type(&self) -> DamageType;
    fn attributes(&self) -> Attrs;
    /// Formulas on each mode that changes them, for melee minimum and maximum,
    /// then ranged
    fn map_damages(&self) -> &[Vec<(MapMode, String)>; 4];
}

impl ItemOrRune for Item {
    const TAG: Tag = Tag::Items;

    fn id(&self) -> &str {
        &self.data.item_id
    }

    fn damage_type(&self) -> DamageType {
        self.damage_type
    }

    fn attributes(&self) -> Attrs {
        self.attributes
    }

    fn map_damages(&self) -> &[Vec<(MapMode, String)>; 4] {
        &self.map_damages
    }
}

impl ItemOrRune for Rune {
    const TAG: Tag = Tag::Runes;

    fn id(&self) -> &str {
        &self.data.rune_id
    }

    fn damage_type(&self) -> DamageType {
        self.damage_type
    }

    fn attributes(&self) -> Attrs {
        Attrs::NONE
    }

    fn map_damages(&self) -> &[Vec<(MapMode, String)>; 4] {
        &self.map_damages
    }
}

impl ItemOrRuneExt for Item {}
impl ItemOrRuneExt for Rune {}

pub struct ItemFormulaPlan {
    functions: [String; 4],
    aliases: [Option<(usize, String)>; 4],
    formulas: [String; 4],
    active: [bool; 4],
}

pub trait ItemOrRuneExt:
    Index<AttackType, Output = DamageRange> + ItemOrRune + Debug + Serialize
{
    fn identifiers(&self) -> Vec<CtxVar> {
        let mut set = BTreeSet::new();

        let mut add_set = |attack_type: AttackType, damage_index| {
            for element in get_identifiers(&self[attack_type][damage_index], self.damage_type()) {
                set.insert(element);
            }
        };

        add_set(AttackType::Melee, DamageIndex::Min);
        add_set(AttackType::Melee, DamageIndex::Max);
        add_set(AttackType::Ranged, DamageIndex::Min);
        add_set(AttackType::Ranged, DamageIndex::Max);

        set.into_iter().collect()
    }

    /// Whether it deals a minimum and a maximum damage, with any attack type
    fn damaging(&self) -> [bool; 2] {
        let [melee_min, melee_max] = self[AttackType::Melee].deals_damage();
        let [ranged_min, ranged_max] = self[AttackType::Ranged].deals_damage();

        [melee_min || ranged_min, melee_max || ranged_max]
    }

    fn deals_damage(&self) -> Vec<bool> {
        [
            self[AttackType::Melee].deals_damage(),
            self[AttackType::Ranged].deals_damage(),
        ]
        .concat()
    }

    fn repr_metadata(&self) -> String {
        format!(
            "types::TypeMetadata {{
                kind: crate::libgen::{enum_name}::{id},
                damage_type: {damage_type},
                attributes: {attributes},
            }}",
            enum_name = Self::TAG.enum_name(),
            id = self.id(),
            damage_type = self.damage_type().bake(),
            attributes = self.attributes().bake(),
        )
    }

    fn function_names(&self) -> String {
        if self.damaging() == [false; 2] {
            return format!("{ENGINE_CFG} damage: None,");
        }

        let functions = self.functions();
        let melee_fns = functions[0..2].join(",");
        let ranged_fns = functions[2..4].join(",");

        format!(
            "{ENGINE_CFG} damage: Some(&crate::libgen::globals::DamageFns {{
                melee: [{melee_fns}],
                ranged: [{ranged_fns}],
            }}),"
        )
    }

    fn eval(&self) -> String {
        let id = self.id();
        let module = id.to_snake_case();

        let deals_damage = [
            self[AttackType::Melee].deals_damage(),
            self[AttackType::Ranged].deals_damage(),
        ]
        .concat();

        // Entities that deal no damage fall into the `_` arm of `*_const_eval`
        if !deals_damage.contains(&true) {
            return String::new();
        }

        let functions = self.functions();

        let get_arms = |range: Range<_>| {
            deals_damage[range.clone()]
                .iter()
                .zip(&functions[range])
                .map(|(v, function)| {
                    let f = match *v {
                        true => &format!(
                            "crate::libgen::{}::{module}::{}",
                            Self::TAG.as_ref(),
                            function
                        ),
                        false => ZERO_FN,
                    };

                    format!("{f}(ctx)")
                })
                .collect::<Vec<_>>()
                .join(",")
        };

        format!(
            "{enum_name}::{id} => {{
                match attack_type {{
                    {melee} => [{melee_arms}],
                    {ranged} => [{ranged_arms}]
                }}
            }},",
            melee = AttackType::Melee.bake(),
            ranged = AttackType::Ranged.bake(),
            enum_name = Self::TAG.enum_name(),
            melee_arms = get_arms(0..2),
            ranged_arms = get_arms(2..4),
        )
    }

    fn prepare_formulas(&self) -> ItemFormulaPlan {
        let melee = &self[AttackType::Melee];
        let ranged = &self[AttackType::Ranged];
        let raw = [
            &melee.min_dmg,
            &melee.max_dmg,
            &ranged.min_dmg,
            &ranged.max_dmg,
        ];

        let formulas = core::array::from_fn(|i| format_formula(raw[i]));

        ItemFormulaPlan {
            functions: self.functions(),
            aliases: self.build_aliases(&formulas),
            formulas,
            active: core::array::from_fn(|i| raw[i] != ZERO),
        }
    }

    fn build_aliases(&self, raw: &[String; 4]) -> [Option<(usize, String)>; 4] {
        let all_vars = self.identifiers();
        let mut aliases = [None, None, None, None];

        // The ratio between two formulas is only known on Summoner's Rift. Other
        // modes keep their own formula, see `map_arms`
        for i in 0..4 {
            if raw[i] == ZERO {
                continue;
            }

            for j in 0..i {
                if raw[j] == ZERO {
                    continue;
                }

                // Sampled numerically: formulas are not simplified, so their ratio is
                // only known when it is the same at every sample
                let Some(ratio) = probe_ratio(&raw[j], &raw[i], &all_vars) else {
                    continue;
                };

                aliases[i] = Some((j, ratio));
                break;
            }
        }

        aliases
    }

    /// Formulas of slot `i` on each mode that changes it. An alias multiplies its
    /// base by a ratio only known on Summoner's Rift, so it keeps its own formula
    /// on every mode that changes either of them
    fn map_arms(&self, plan: &ItemFormulaPlan, i: usize) -> Vec<(MapMode, String)> {
        let map = self.map_damages();

        let Some((j, _)) = plan.aliases[i] else {
            return map[i].clone();
        };

        map[i]
            .iter()
            .chain(&map[j])
            .map(|(mode, _)| *mode)
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .map(|mode| {
                let formula = map[i]
                    .iter()
                    .find(|(m, _)| *m == mode)
                    .map_or_else(|| plan.formulas[i].clone(), |(_, f)| f.clone());

                (mode, formula)
            })
            .collect()
    }

    fn closures(&self, plan: &ItemFormulaPlan) -> MayFail<String> {
        let functions = &plan.functions;
        let aliases = &plan.aliases;

        let mut seen = HashSet::new();
        let mut rust = String::new();

        for i in 0..4 {
            let body = &plan.formulas[i as usize];
            let f = &functions[i as usize];
            let default = !plan.active[i as usize];

            let mut formula_f32 = if default {
                continue;
            } else if let Some((base_idx, ref ratio)) = aliases[i as usize] {
                let base_fn = &functions[base_idx];

                cast_f32(&format!("{ratio} * {base_fn}(ctx)"))?
            } else {
                cast_f32(body)?
            };

            // Formulas that game modes change branch on the map. Nearly every game
            // is on Summoner's Rift, so the other arms are cold
            let map_damage = self.map_arms(plan, i as usize);

            if !map_damage.is_empty() {
                let mut arms = String::new();

                for (mode, formula) in &map_damage {
                    write!(
                        arms,
                        "types::MapMode::{mode:?} => {{ core::hint::cold_path(); {} }}",
                        cast_f32(&format_formula(formula))?
                    )?;
                }

                formula_f32 = format!("match ctx.map {{ {arms} _ => {{ {formula_f32} }} }}");
            }

            if !seen.contains(f) {
                seen.insert(f);

                let param = ctx_param(&formula_f32);

                write!(
                    rust,
                    "{ENGINE_CFG} pub const fn {f}({param}: &types::Ctx) -> f32 {{{formula_f32}}}"
                )?;
            }
        }

        Ok(rust)
    }

    fn formula_docs(&self, plan: &ItemFormulaPlan) -> Vec<FormulaDoc> {
        plan.formulas
            .iter()
            .enumerate()
            .filter_map(|(i, formula)| {
                if !plan.active[i] {
                    return None;
                }

                let source = if let Some((j, ratio)) = &plan.aliases[i] {
                    let function = format!("f{j}(ctx)");

                    if ratio == "1" {
                        function
                    } else {
                        format!("{ratio} * {function}")
                    }
                } else {
                    formula.clone()
                };

                // The formula the app runs, with the arms of the modes that change it
                let source = map_doc_source(&source, &self.map_arms(plan, i));

                Some(FormulaDoc {
                    local: i as u8,
                    function: format!("f{i}"),
                    source,
                    name: self.id().into(),
                    comment: String::new(),
                })
            })
            .collect()
    }

    fn functions(&self) -> [String; 4] {
        let melee = &self[AttackType::Melee];
        let ranged = &self[AttackType::Ranged];
        let min = DamageIndex::Min;
        let max = DamageIndex::Max;
        let has_max = melee[max] != ZERO || ranged[max] != ZERO;

        // Melee and ranged share a function when every map gives them one formula
        let map = self.map_damages();
        let min_shared = melee[min] != ZERO && melee[min] == ranged[min] && map[0] == map[2];
        let max_shared = melee[max] != ZERO && melee[max] == ranged[max] && map[1] == map[3];
        let min_suffix = if has_max { "_min" } else { "" };

        // The module is the entity, so its functions are named after the damage
        // they compute, and never `min` or `max`, which formulas call as methods

        [
            if melee[min] == ZERO {
                ZERO_FN.into()
            } else if min_shared {
                format!("damage{min_suffix}")
            } else {
                format!("melee{min_suffix}")
            },
            if melee[max] == ZERO {
                ZERO_FN.into()
            } else if max_shared {
                "damage_max".into()
            } else {
                "melee_max".into()
            },
            if ranged[min] == ZERO {
                ZERO_FN.into()
            } else if min_shared {
                format!("damage{min_suffix}")
            } else {
                format!("ranged{min_suffix}")
            },
            if ranged[max] == ZERO {
                ZERO_FN.into()
            } else if max_shared {
                "damage_max".into()
            } else {
                "ranged_max".into()
            },
        ]
    }
}

pub fn get_identifiers(damage: &str, damage_type: DamageType) -> impl Iterator<Item = CtxVar> + '_ {
    regex!(r"ctx\.([a-z_][a-z0-9_]*)")
        .captures_iter(damage)
        .filter_map(|cap| cap[1].to_pascal_case().parse().ok())
        .chain(match damage_type {
            DamageType::Physical => Some(CtxVar::PhysicalMultiplier),
            DamageType::Magic => Some(CtxVar::MagicMultiplier),
            DamageType::True => Some(CtxVar::TrueMultiplier),
            _ => None,
        })
}

pub fn cast_f32(s: &str) -> MayFail<String> {
    use quote::ToTokens;
    use syn::{Expr, Lit, Member, visit_mut::VisitMut};

    struct FloatExpressions;

    impl VisitMut for FloatExpressions {
        // Patterns, including range bounds, must keep their integer literals.
        fn visit_pat_mut(&mut self, _: &mut syn::Pat) {}

        fn visit_expr_mut(&mut self, expr: &mut Expr) {
            syn::visit_mut::visit_expr_mut(self, expr);

            // Formulas read derived variables as fields, `Ctx` computes them
            if let Expr::Field(field) = expr
                && let Expr::Path(base) = field.base.as_ref()
                && base.path.is_ident("ctx")
                && let Member::Named(member) = &field.member
                && member
                    .to_string()
                    .parse::<CtxVar>()
                    .is_ok_and(|var| var.is_method())
            {
                let member = member.clone();
                return *expr = syn::parse_quote!(ctx.#member());
            }

            // Literals such as `3.14` are denied by `clippy::approx_constant`.
            if let Expr::Lit(syn::ExprLit {
                lit: Lit::Float(n), ..
            }) = expr
                && let Some(name) = approx_constant(n.base10_digits())
            {
                let name = quote::format_ident!("{name}");
                *expr = syn::parse_quote!(core::f32::consts::#name);
            }
        }

        fn visit_expr_lit_mut(&mut self, expr: &mut syn::ExprLit) {
            let digits = match &expr.lit {
                Lit::Int(n) if n.suffix().is_empty() => n.base10_digits(),
                Lit::Float(n) if n.suffix().is_empty() => n.base10_digits(),
                _ => return,
            };

            let Ok(value) = digits.parse::<f64>() else {
                return;
            };

            let literal = format_number(value, Precision::F32);

            expr.lit = Lit::Float(syn::LitFloat::new(
                &format!("{literal}f32"),
                expr.lit.span(),
            ));
        }

        fn visit_expr_match_mut(&mut self, expr: &mut syn::ExprMatch) {
            if let Expr::Field(field) = expr.expr.as_ref()
                && let Expr::Path(base) = field.base.as_ref()
                && base.path.is_ident("ctx")
                && let Member::Named(member) = &field.member
            {
                // Ability levels are stored as integers, so their arms match them directly
                let ability = match member.to_string().as_str() {
                    "q_level" => Some(quote::format_ident!("q")),
                    "w_level" => Some(quote::format_ident!("w")),
                    "e_level" => Some(quote::format_ident!("e")),
                    "r_level" => Some(quote::format_ident!("r")),
                    _ => None,
                };

                if let Some(ability) = ability {
                    expr.expr = syn::parse_quote!(ctx.ability_levels.#ability);
                } else if member == "level" || member == "stacks" {
                    // Stacks, as Aphelios's Chakrams, count up to far less than 255, and
                    // casting saturates beyond it
                    let discriminant = &expr.expr;
                    expr.expr = syn::parse_quote!(#discriminant as u8);
                }
            }
            syn::visit_mut::visit_expr_match_mut(self, expr);
        }
    }

    let mut expr = syn::parse_str::<Expr>(s).map_err(|e| format!("Invalid formula {s:?}: {e}"))?;

    FloatExpressions.visit_expr_mut(&mut expr);

    Ok(expr.into_token_stream().to_string())
}

pub fn ctx_param(s: &str) -> &'static str {
    if s.contains("ctx") { "ctx" } else { "_" }
}

/// Formula source the codec renders: `default` with the `arms` of the game modes that
/// change it, as `match ctx.map { #[cold] Aram => …, _ => … }`. Every arm but the
/// default is cold, as in the generated code. Without arms, `default` alone
pub fn map_doc_source(default: &str, arms: &[(MapMode, String)]) -> String {
    let default = format_formula(default);

    if arms.is_empty() {
        return default;
    }

    let arms = arms
        .iter()
        .map(|(mode, formula)| format!("#[cold] {mode:?} => {}", format_formula(formula)))
        .collect::<Vec<_>>()
        .join(", ");

    format!("match ctx.map {{ {arms}, _ => {default} }}")
}

pub fn probe_ratio(min_expr: &str, max_expr: &str, all_vars: &[CtxVar]) -> Option<String> {
    const N_PROBES: usize = 20;
    const MIN_VALID: usize = 8;
    const TOL: f64 = 1e-9;

    let mut rng = SmallRng::seed_from_u64(0x4c4f_4c42_5544_494c);
    let mut k_candidate: Option<f64> = None;
    let mut valid = 0usize;

    for _ in 0..N_PROBES {
        let mut min_s = min_expr.to_owned();
        let mut max_s = max_expr.to_owned();

        for var in all_vars {
            let v = rng.random_range(2..=998).to_string();
            min_s = min_s.replace(var.as_var(), &v);
            max_s = max_s.replace(var.as_var(), &v);
        }

        let Ok(min_v) = format_formula_exact(&min_s).trim().parse::<f64>() else {
            continue;
        };

        let Ok(max_v) = format_formula_exact(&max_s).trim().parse::<f64>() else {
            continue;
        };

        if min_v.abs() < 1e-10 {
            continue;
        }

        let ratio = max_v / min_v;
        valid += 1;

        match k_candidate {
            None => k_candidate = Some(ratio),
            Some(k) => {
                if (ratio - k).abs() / (1.0 + k.abs()) > TOL {
                    return None;
                }
            }
        }
    }

    if valid >= MIN_VALID {
        Some(k_candidate)
    } else {
        None
    }
    .flatten()
    .map(|k| format_number(k, Precision::F32))
}
