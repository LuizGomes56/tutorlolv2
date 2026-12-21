use crate::{
    context::run_formatter,
    generators::parser::{
        MapValueExt, Parser, champions::ChampionParser, items::ItemParser, runes::RuneParser,
    },
    scripts::{
        batch::{EntityDocs, FormulaDoc, read_generator},
        finish::{eval_abilities, eval_items_or_runes},
    },
};
use codec::{Class, ClassOverride, FormulaDbBuilder, GeneratorDbBuilder};
use heck::ToSnakeCase;
use rayon::prelude::*;
use serde::{Serialize, de::DeserializeOwned};
use std::{collections::BTreeMap, fmt::Write, process::Command, str::FromStr};
use strum::VariantNames;
use types::{AbilityName, AttackType, CtxVar, MapMode, Tag};
use wiki::JsonRead;

pub use context::{BuildContext, project_root};
pub use wiki::{DynError, MayFail};

pub mod context;
pub mod generators;
pub mod scripts;

pub const ENGINE_CFG: &str = r#"#[cfg(feature = "engine")]"#;
/// Client metadata (merge data, exceptions), enabled by `yew` and `client-data`.
pub const CLIENT_CFG: &str = r#"#[cfg(feature = "client-data")]"#;
/// The `Ctx` fields each formula reads. `client-data` turns it on
pub const IDENTIFIERS_CFG: &str = r#"#[cfg(feature = "identifiers")]"#;
/// The upgrades of each item. `yew` and `formula-docs` turn it on
pub const ITEM_TREE_CFG: &str = r#"#[cfg(feature = "item-tree")]"#;
/// The preset combos of each champion. `yew` and `formula-docs` turn it on
pub const COMBOS_CFG: &str = r#"#[cfg(feature = "combos")]"#;
/// Data the engine reads, that the documentation shows as well
pub const ENGINE_OR_DOCS_CFG: &str =
    r#"#[cfg(any(feature = "engine", feature = "yew", feature = "formula-docs"))]"#;
pub const FORMULA_DOCS_ENV: &str = "CARGO_FEATURE_FORMULA_DOCS";

pub struct BuildOutput {
    pub eval: String,
    pub formulas: Vec<FormulaDoc>,
    /// The formulas read `ctx.stacks` as the entity's own stacks. Only runes set
    /// it, and they are listed in `RuneId::STACKED_IDS`
    pub reads_stacks: bool,
    /// Listed in the enum's `DAMAGING` bitset, which the engine reads to skip entities
    /// that deal no damage
    pub damaging: bool,
}

pub trait Build {
    fn build(&mut self, context: &BuildContext) -> MayFail<BuildOutput>;
}

pub fn run() -> MayFail {
    BuildContext::from_env()?.run()
}

impl BuildContext {
    fn build_code<T, U>(
        &self,
        parser: &impl Parser<T, U>,
        aliases: Option<BTreeMap<String, Vec<String>>>,
        bitset_words: usize,
        eval_fn: impl FnOnce(&str) -> String,
    ) -> MayFail<Vec<EntityDocs>>
    where
        T: Clone + DeserializeOwned + MapValueExt + Send + Sync + 'static,
        U: Build + Serialize + TryFrom<T, Error = DynError>,
    {
        let tag = parser.tag();
        let keys = parser.keys().collect::<Vec<_>>();

        // Indexed parallel collection preserves the enum/codec order.
        let builds = keys
            .par_iter()
            .map(|id| -> MayFail<_> {
                let mut entity = parser
                    .run_fn(id)
                    .map_err(|e| format!("Generating {} {id}: {e}", tag.as_ref()))?;

                let export = if self.export_json {
                    Some(parser.export(id, &entity, &self.root)?)
                } else {
                    None
                };

                let output = entity
                    .build(self)
                    .map_err(|e| format!("Building {} {id}: {e}", tag.as_ref()))?;

                Ok((output, export))
            })
            .collect::<MayFail<Vec<_>>>()?;

        let mut eval = String::new();
        let mut docs = Vec::new();
        let mut exports = BTreeMap::new();
        let mut stacked = Vec::new();
        let mut damaging = vec![0u64; bitset_words];

        for (index, (id, (output, export))) in keys.iter().zip(builds).enumerate() {
            eval.push_str(&output.eval);

            if output.reads_stacks {
                stacked.push(format!("Self::{id}"));
            }

            if output.damaging {
                damaging[index / 64] |= 1 << (index % 64);
            }

            if self.docs {
                docs.push(EntityDocs {
                    tag,
                    index: index.try_into()?,
                    variant: (*id).into(),
                    formulas: output.formulas,
                    generator: read_generator(&self.root, tag, id)?,
                });
            }

            if let Some(export) = export {
                exports.insert(*id, export);
            }
        }

        if self.export_json {
            use wiki::JsonWrite;

            exports.write_file(
                self.root
                    .join("cache/app")
                    .join(tag.as_ref())
                    .with_extension("json"),
            )?;
        }

        let damaging = format!(
            "impl {enum_name} {{
                /// Entities that deal damage, indexed by variant. Written by the build
                /// script: deriving it in a `const` scans every entity's data, which
                /// rust-analyzer's const evaluator takes seconds to do
                pub const DAMAGING: crate::bitset::BitSet =
                    crate::bitset::BitSet::from_inner_const([{words}]);
            }}",
            enum_name = tag.enum_name(),
            words = damaging
                .iter()
                .map(|word| format!("{word:#x}"))
                .collect::<Vec<_>>()
                .join(", "),
        );

        let consts = match tag {
            Tag::Runes => format!(
                "{damaging}
                impl {enum_name} {{
                    /// Runes whose formula reads their own stacks, such as Dark Harvest's souls
                    pub const STACKED_IDS: [Self; {len}] = [{ids}];
                }}",
                enum_name = tag.enum_name(),
                len = stacked.len(),
                ids = stacked.join(", "),
            ),
            Tag::Items => damaging,
            _ => String::new(),
        };

        wiki::write(
            self.out.join(format!("{}_code.rs", tag.as_ref())),
            [
                parser.id_enum(),
                parser.name_lookup(aliases),
                parser.data_variable(),
                consts,
                eval_fn(&eval),
            ]
            .concat(),
        )?;

        Ok(docs)
    }

    fn write_module<T, U>(
        &self,
        command: &mut Command,
        parser: &impl Parser<T, U>,
        modules: &mut String,
    ) -> MayFail
    where
        T: Clone + DeserializeOwned + MapValueExt + Send + Sync + 'static,
        U: TryFrom<T, Error = DynError> + Serialize,
    {
        let mut result = String::new();
        let dir = parser.tag().to_string();

        command.arg(self.out.join(format!("{dir}_code.rs")));

        for id in parser.keys() {
            let module = id.to_snake_case();
            let model_ty = parser.tag().enum_name().trim_end_matches("Id");

            command.arg(self.out.join(&dir).join(id).with_extension("rs"));

            writeln!(
                result,
                r#"pub mod {module} {{
                    {model_imports}
                    type X = {model_ty};
                    include!(concat!(env!("OUT_DIR"), "/{dir}/{id}.rs"));
                }}"#,
                model_imports = format_args!(
                    "use crate::libgen::globals::{{{model_ty}, {}}};",
                    if matches!(parser.tag(), Tag::Champions) {
                        "WikiStats, WikiModifiers, Stat, Modifier"
                    } else {
                        ""
                    }
                )
            )?;
        }

        let path = self.out.join(&dir).with_extension("rs");

        wiki::write(&path, result)?;
        command.arg(path);

        writeln!(modules, "pub mod {dir}_code;\npub mod {dir};")?;

        Ok(())
    }

    pub fn run(&self) -> MayFail {
        for input in self.inputs() {
            println!("cargo:rerun-if-changed={}", input.display());
        }

        println!("cargo:rerun-if-env-changed={FORMULA_DOCS_ENV}");

        let spells_path = self.root.join(wiki::spells::FULL_PATH);
        let spells = wiki::spells::SpellData::from_file(&spells_path).map_err(|e| {
            format!("Reading {spells_path:?}: {e}. Run `cargo run -- wiki spells` from wiki first.")
        })?;

        let spells_code = scripts::spells::spells_code(&spells)?;

        let gold_value_path = self.root.join(wiki::gold_value::FULL_PATH);
        let gold_values = wiki::gold_value::GoldValues::from_file(&gold_value_path).map_err(|e| {
            format!(
                "Reading {gold_value_path:?}: {e}. Run `cargo run -- wiki gold-value` from wiki first."
            )
        })?;

        let gold_value_code = scripts::gold_value::gold_value_code(&gold_values)?;

        let monsters_path = self.root.join(wiki::monsters::FULL_PATH);
        let monsters = wiki::monsters::Monsters::from_file(&monsters_path).map_err(|e| {
            format!(
                "Reading {monsters_path:?}: {e}. Run `cargo run -- wiki monsters` from wiki first."
            )
        })?;

        let monsters_code = scripts::monsters::monsters_code(&monsters)?;

        let rules_path = self.root.join(wiki::rules::FULL_PATH);
        let rules = wiki::rules::Rules::from_file(&rules_path).map_err(|e| {
            format!("Reading {rules_path:?}: {e}. Run `cargo run -- wiki rules` from wiki first.")
        })?;

        let rules_code = scripts::rules::rules_code(&rules)?;
        let (champions, (items, runes)) = rayon::join(
            || ChampionParser::from_root(&self.root),
            || {
                rayon::join(
                    || ItemParser::from_root(&self.root),
                    || RuneParser::from_root(&self.root),
                )
            },
        );

        let (champions, items, runes) = (champions?, items?, runes?);

        if self.export_json {
            champions.progress();
            items.progress();
            runes.progress();
        }

        let aliases = champions.language_aliases(&self.root)?;
        let item_aliases = items.language_aliases(&self.root)?;
        let rune_aliases = runes.language_aliases(&self.root)?;
        let recommendations = champions.recommendations(&self.root)?;
        // Words of math's `BitSet`, sized for the largest of the three enums
        let bitset_words = champions
            .len()
            .max(items.len())
            .max(runes.len())
            .div_ceil(64);

        let (c, (i, r)) = rayon::join(
            || {
                self.build_code(&champions, aliases, bitset_words, |arms| {
                    eval_abilities(arms, &recommendations)
                })
            },
            || {
                rayon::join(
                    || {
                        self.build_code(&items, item_aliases, bitset_words, |arms| {
                            eval_items_or_runes(arms, items.tag())
                        })
                    },
                    || {
                        self.build_code(&runes, rune_aliases, bitset_words, |arms| {
                            eval_items_or_runes(arms, runes.tag())
                        })
                    },
                )
            },
        );

        let mut docs = [c?, i?, r?].into_iter().flatten().collect::<Vec<_>>();

        if self.docs {
            let [champion_count, item_count, rune_count] =
                [champions.len(), items.len(), runes.len()].map(u16::try_from);

            self.build_docs(&mut docs, [champion_count?, item_count?, rune_count?])?;
        }

        let mut command = Command::new("rustfmt");

        command.args(["--edition", "2024", "--config", "max_width=80"]);

        let mut modules = String::new();
        let spells_path = self.out.join("spells.rs");

        wiki::write(&spells_path, spells_code)?;
        command.arg(spells_path);
        modules.push_str("include!(concat!(env!(\"OUT_DIR\"), \"/spells.rs\"));\n");

        let gold_value_path = self.out.join("gold_value.rs");

        wiki::write(&gold_value_path, gold_value_code)?;
        command.arg(gold_value_path);
        modules.push_str("include!(concat!(env!(\"OUT_DIR\"), \"/gold_value.rs\"));\n");

        let monsters_path = self.out.join("monsters.rs");

        wiki::write(&monsters_path, monsters_code)?;
        command.arg(monsters_path);
        modules.push_str("include!(concat!(env!(\"OUT_DIR\"), \"/monsters.rs\"));\n");

        let rules_path = self.out.join("rules.rs");

        wiki::write(&rules_path, rules_code)?;
        command.arg(rules_path);
        modules.push_str("include!(concat!(env!(\"OUT_DIR\"), \"/rules.rs\"));\n");

        self.write_module(&mut command, &champions, &mut modules)?;
        self.write_module(&mut command, &items, &mut modules)?;
        self.write_module(&mut command, &runes, &mut modules)?;

        run_formatter(&mut command)?;

        wiki::write(self.out.join("libgen.rs"), modules)
    }

    pub fn build_docs(&self, docs: &mut [EntityDocs], counts: [u16; 3]) -> MayFail {
        self.format_formulas(docs)?;

        let overrides = [AttackType::VARIANTS, AbilityName::VARIANTS]
            .into_iter()
            .flatten()
            .map(|&text| ClassOverride::new(text, Class::Constant))
            .collect::<Vec<_>>();

        let mut generators = GeneratorDbBuilder::new(counts[0], counts[1], counts[2], &overrides);
        let mut formulas = FormulaDbBuilder::new(
            counts[0],
            counts[1],
            counts[2],
            |s| CtxVar::from_str(s).ok().map(|v| v as u8),
            |s| MapMode::from_str(s).ok().map(|m| m as u8),
        );

        for doc in docs.iter() {
            doc.pack_formulas(&mut formulas)?;

            if let Some(source) = &doc.generator {
                generators
                    .push(doc.tag.entity_kind(), doc.index, source)
                    .map_err(|e| {
                        format!(
                            "Packing {} generator {}: {e}",
                            doc.tag.as_ref(),
                            doc.variant
                        )
                    })?;
            }
        }

        wiki::write(self.out.join("formulas.bin"), formulas.finish()?)?;
        wiki::write(
            self.out.join("generator.bin"),
            generators.finish_with_stats()?.bytes,
        )?;

        // A lossless, inspectable sidecar for tooling; never read back as a build input.
        wiki::write(
            self.out.join("documentation.json"),
            serde_json::to_vec_pretty(docs)?,
        )
    }
}
