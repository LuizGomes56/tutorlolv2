mod builtin;
mod ext;

use crate::{AbilityId, AttackType, CastId, ChampionId, CtxVar, DamageIndex, MapMode};
use alloc::{
    borrow::ToOwned,
    boxed::Box,
    string::{String, ToString},
};
use codec::{DamageSlot, FormulaDb, Html, Language, Markup, render::FnBuilder};
use heck::ToSnakeCase;

pub type MayFail<T = ()> = Result<T, Box<dyn core::error::Error>>;

static PACKED_FORMULAS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/formulas.bin"));

pub static FORMULA_RENDERER: FormulaRenderer = FormulaRenderer::new();

#[derive(Clone, Copy)]
pub struct FormulaRenderer {
    db: FormulaDb<'static>,
}

impl FormulaRenderer {
    pub const fn new() -> Self {
        Self {
            db: match FormulaDb::new(PACKED_FORMULAS) {
                Ok(db) => db,
                Err(_) => panic!("invalid embedded formula database"),
            },
        }
    }

    pub fn champion_formula(&self, champion: ChampionId, ability_id: AbilityId) -> MayFail<String> {
        self.champion_formula_markup::<Html>(champion, ability_id)
            .map(Html::into_string)
    }

    pub fn champion_formula_markup<M: Markup>(
        &self,
        champion: ChampionId,
        ability_id: AbilityId,
    ) -> MayFail<M> {
        self.champion_formula_in(Language::Rust, champion, ability_id)
    }

    /// The formula of `ability_id` in `language`. In JavaScript, the other
    /// formulas it calls are named as the generated Rust functions are, such as
    /// `aatrox.q1max(ctx)`
    pub fn champion_formula_in<M: Markup>(
        &self,
        language: Language,
        champion: ChampionId,
        ability_id: AbilityId,
    ) -> MayFail<M> {
        let local = champion
            .index_of_ability(ability_id)
            .ok_or("Unable to locate ability_id")? as u8;

        let formula_id = self
            .db
            .champion_formula_id(champion as _, local)
            .ok_or("Unable to locate formula_id")?;

        Ok(self.db.render_formula_in(
            language,
            formula_id,
            Self::ctx_name,
            Self::map_name,
            |local| {
                let ability = &champion.abilities()[local as usize].kind;

                match language {
                    Language::Rust => FnBuilder {
                        fn_struct: champion.debug().to_string(),
                        fn_type: ability.as_char().to_string(),
                        fn_tag: <&str>::from(ability.ability_name()).to_string(),
                    },
                    Language::JavaScript => FnBuilder {
                        fn_struct: champion.debug().to_snake_case(),
                        fn_type: ability.to_string().to_lowercase(),
                        fn_tag: String::new(),
                    },
                }
            },
        )?)
    }

    pub fn cast_id_formula<T: CastId>(&self, id: T, slot: DamageSlot) -> MayFail<String> {
        self.cast_id_formula_markup::<Html, T>(id, slot)
            .map(Html::into_string)
    }

    pub fn cast_id_formula_markup<M: Markup, T: CastId>(
        &self,
        id: T,
        slot: DamageSlot,
    ) -> MayFail<M> {
        self.cast_id_formula_in(Language::Rust, id, slot)
    }

    /// The formula of an item or rune in `language`. In JavaScript, the other
    /// formulas it calls are named by their slot, such as `ludens_echo.ranged_max(ctx)`
    pub fn cast_id_formula_in<M: Markup, T: CastId>(
        &self,
        language: Language,
        id: T,
        slot: DamageSlot,
    ) -> MayFail<M> {
        let formula_id = self
            .db
            .item_or_rune_formula_id(T::KIND, id.index() as _, slot)
            .ok_or("Unable to locate formula_id")?;

        let fn_struct = id.debug();

        Ok(self.db.render_formula_in(
            language,
            formula_id,
            Self::ctx_name,
            Self::map_name,
            |local| {
                let (fn_type, fn_tag) = match DamageSlot::from_u8(local) {
                    Some(DamageSlot::MeleeMin) => ("Melee", "Min"),
                    Some(DamageSlot::MeleeMax) => ("Melee", "Max"),
                    Some(DamageSlot::RangedMin) => ("Ranged", "Min"),
                    Some(DamageSlot::RangedMax) => ("Ranged", "Max"),
                    None => ("Type", "Tag"),
                };

                match language {
                    Language::Rust => FnBuilder {
                        fn_struct: fn_struct.to_string(),
                        fn_type: fn_type.to_string(),
                        fn_tag: fn_tag.to_string(),
                    },
                    Language::JavaScript => FnBuilder {
                        fn_struct: fn_struct.to_snake_case(),
                        fn_type: alloc::format!("{fn_type}_{fn_tag}").to_lowercase(),
                        fn_tag: String::new(),
                    },
                }
            },
        )?)
    }

    /// Name of a mode of a map match, as `Aram`
    fn map_name(map: u8) -> String {
        MapMode::from_repr(map)
            .map_or("Unknown", Into::into)
            .to_owned()
    }

    fn ctx_name(ctx: u8) -> String {
        CtxVar::from_repr(ctx)
            .map_or("unknown", |value| value.to_snake_case())
            .to_owned()
    }

    pub const fn damage_slot(attack_type: AttackType, damage_index: DamageIndex) -> DamageSlot {
        DamageSlot::from_u8(2 * attack_type as u8 + damage_index as u8).unwrap()
    }
}

impl Default for FormulaRenderer {
    fn default() -> Self {
        Self::new()
    }
}
