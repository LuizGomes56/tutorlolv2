//! Formula-ready model of the abilities of a champion, built from the source of
//! their ability data pages. Each effect has a [`Formula`] tree that generators
//! combine structurally, and that displays as the `ctx.*` expressions of today

use {
    crate::formula::SequencePattern,
    serde::{Deserialize, Serialize},
    std::{
        collections::{BTreeMap, BTreeSet},
        fmt,
        ops::{Add, Div, Mul, Neg, Sub},
    },
    types::{Attrs, CtxVar, DamageType, Key, MapMode, TargetGroup, TargetKind},
};

/// Abilities of a champion, by key. The `Vec` is ordered by the page files
/// (`Q0`, `Q1`, …), preserving source order for repeated label selections.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct ChampionModel {
    pub champion_id: String,
    pub abilities: BTreeMap<Key, Vec<AbilityModel>>,
    /// Pets of the champion by name, read from the `{{Infobox/Pet}}` of the
    /// champion's page, such as Ivern's `Daisy`
    #[serde(default)]
    pub pets: BTreeMap<String, PetModel>,
}

/// Basic attack of a pet, from the `damage` field of its `{{Infobox/Pet}}`
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct PetModel {
    pub damage_type: DamageType,
    /// The damage read as a value of each ability, which decides the rank its
    /// `{{ap}}` values follow, as `R` for the rank of Daisy's ultimate
    pub damage: BTreeMap<Key, EffectModel>,
    /// Abilities of the pet by name, from the `;Name` sections of its `abilities`
    /// field, as Tibbers' `Flame Aura`
    #[serde(default)]
    pub abilities: BTreeMap<String, PetAbility>,
}

/// An ability of a pet, as the aura of Tibbers
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct PetAbility {
    /// The text of the ability as displayed
    pub text: String,
    /// The first damage the text deals, read as a value of each ability like
    /// [`PetModel::damage`], as the `{{as|{{ap|2 to 4 3}}|magic damage}}` of Tibbers'
    /// aura. Empty when the ability deals no damage
    pub damage: BTreeMap<Key, EffectModel>,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct AbilityModel {
    /// Page file the ability comes from, such as `Q1` for `abilities/Q1.lua`
    pub page: String,
    pub name: String,
    pub damage_type: DamageType,
    /// Area damage from `spelleffects`, and applying on-hit effects from
    /// `onhiteffects`. Triggers and the basic attack role are not in the wiki
    #[serde(default)]
    pub attributes: Attrs,
    /// Visible description text by heading, including continuation fields.
    #[serde(default)]
    pub descriptions: BTreeMap<String, String>,
    /// One per `{{st}}` label and value of the `leveling*` fields, in order
    pub effects: Vec<EffectModel>,
    /// Tables written with `{{pp}}` in the `description*` fields, such as the
    /// Flux bonus of Ryze's Overload, which depends on the rank of his R
    pub extras: Vec<EffectModel>,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct EffectModel {
    /// `{{st}}` label, such as `Magic Damage`. For extras, the field name
    pub label: String,
    /// Index of the field the effect comes from, `leveling` is 0, `leveling2` is 1
    pub section: u8,
    /// Text right after the base values, such as `%` or `seconds`
    pub unit: String,
    pub formula: Formula,
    /// Pieces of the value that could not be understood, as written. An effect
    /// with issues still has a formula, built from the parts that were understood
    pub issues: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub enum Formula {
    Const(f64),
    /// `ctx.ability_power`, `ctx.enemy_max_health`, …
    Var(CtxVar),
    /// Values by the rank `rank` (`ctx.q_level` … `ctx.r_level`), from `{{ap}}`.
    /// Clear arithmetic progressions continue beyond their listed ranks.
    ByRank {
        rank: CtxVar,
        values: Vec<f64>,
    },
    /// Values by `var` from `{{pp}}`: `keys[i]` is the value of `var` where
    /// `values[i]` starts. `var` is `ctx.level` unless the template names another
    /// axis, such as the rank of another ability. Consecutive arithmetic level
    /// tables become growth expressions; threshold tables keep their matches.
    Table {
        var: CtxVar,
        keys: Vec<u8>,
        values: Vec<f64>,
    },
    /// Bounded numeric axis. Keys retain their original units and precision.
    /// Only direct, integral, consecutive level axes are eligible for inferred
    /// growth; stat axes such as crit chance retain their explicit caps.
    NumericTable {
        axis: Box<Formula>,
        keys: Vec<f64>,
        values: Vec<f64>,
        interpolated: bool,
    },
    Sum(Vec<Formula>),
    Product(Vec<Formula>),
    Div(Box<Formula>, Box<Formula>),
    /// `a - b`, as written in `f![…]`
    Sub(Box<Formula>, Box<Formula>),
    /// `-a`, as written in `f![…]`
    Neg(Box<Formula>),
    Pow(Box<Formula>, u8),
    /// The greater of both, as a damage with a minimum: `(a).max(b)`
    Max(Box<Formula>, Box<Formula>),
    /// `value`, at most `cap` against `targets`, as "capped at 100 against
    /// monsters": `(value).min(ctx.monster_cap(cap))`
    Capped {
        value: Box<Formula>,
        targets: TargetGroup,
        cap: Box<Formula>,
    },
    /// `value` against `targets`, and `other` against the rest:
    /// `ctx.against_monsters(value, other)`. A multiplier when `other` is 1, as "deals
    /// 160% damage against monsters", and a flat bonus when it is 0
    Against {
        targets: TargetGroup,
        value: Box<Formula>,
        other: Box<Formula>,
    },
    /// Expression kept as written, from a `f![...]` override
    Raw(String),
    /// A value that game modes change: `default` everywhere else, and each arm's
    /// formula on its mode, at most one arm per mode
    ByMap {
        default: Box<Formula>,
        maps: Vec<(MapMode, Formula)>,
    },
}

/// Values of the variables a [`Formula`] is evaluated with, the map and the target
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sample {
    pub vars: BTreeMap<CtxVar, f64>,
    pub map: MapMode,
    pub target_kind: TargetKind,
}

/// An exclusive slice of level samples sharing one constant or growth rule.
struct LevelRun {
    start: usize,
    end: usize,
    step: Option<f64>,
}

impl Sample {
    /// Sample with `vars`, on the default map and against a champion
    pub fn new(vars: impl IntoIterator<Item = (CtxVar, f64)>) -> Self {
        Self {
            vars: vars.into_iter().collect(),
            map: MapMode::Default,
            target_kind: TargetKind::Champion,
        }
    }

    /// The same sample on `map`
    pub fn on(self, map: MapMode) -> Self {
        Self { map, ..self }
    }

    /// The same sample against `target_kind`
    pub fn against(self, target_kind: TargetKind) -> Self {
        Self {
            target_kind,
            ..self
        }
    }

    /// Value of `var`, or 0 if the sample does not have it
    pub fn get(&self, var: CtxVar) -> f64 {
        self.vars.get(&var).copied().unwrap_or(0.0)
    }
}

impl Formula {
    /// Per-point relative error allowed when recognizing wiki-rounded growth.
    /// `0.001` is 0.1%; this never permits plateaus or gaps in a stepped level table.
    pub const LINEAR_RELATIVE_TOLERANCE: f64 = 0.001;

    /// Multiplies the formula by `factor`, written before it
    pub fn scale(self, factor: f64) -> Formula {
        Formula::Const(factor) * self
    }

    /// `self`, with `value` on `mode`. A [`Formula::ByMap`] gets an arm for `mode`, or
    /// its arm replaced, so both modes changing a value share one branch
    pub fn with_map(self, mode: MapMode, value: Formula) -> Formula {
        let (default, mut maps) = match self {
            Formula::ByMap { default, maps } => (default, maps),
            other => (Box::new(other), Vec::new()),
        };

        maps.retain(|(arm, _)| *arm != mode);
        maps.push((mode, value));
        maps.sort_by_key(|(arm, _)| *arm);

        Formula::ByMap { default, maps }
    }

    /// Values of a constant, of values by rank or of a table. For a value that game
    /// modes change, the values everywhere else
    pub fn default_values(&self) -> Option<Vec<f64>> {
        match self {
            Formula::Const(value) => Some(vec![*value]),
            Formula::ByRank { values, .. }
            | Formula::Table { values, .. }
            | Formula::NumericTable { values, .. } => Some(values.clone()),
            Formula::ByMap { default, .. } => default.default_values(),
            _ => None,
        }
    }

    /// `f` of the formula. When all of it is a [`Formula::ByMap`], `f` applies to its
    /// value everywhere and to each mode's, so it changes every branch alike
    pub fn edit_arms(self, f: impl Fn(Formula) -> Formula) -> Formula {
        match self {
            Formula::ByMap { default, maps } => Formula::ByMap {
                default: Box::new(f(*default)),
                maps: maps
                    .into_iter()
                    .map(|(mode, value)| (mode, f(value)))
                    .collect(),
            },
            other => f(other),
        }
    }

    /// The formula with its tables by level kept at their last value on the levels after
    /// it, as Senna's "1% * level, capped at level 10". Without it they keep growing
    pub fn stop_at_last_level(self) -> Formula {
        let stop = |terms: Vec<Formula>| terms.into_iter().map(Self::stop_at_last_level).collect();

        match self {
            Formula::Table {
                var: CtxVar::Level,
                mut keys,
                mut values,
            } => {
                // One more level with the same value ends the growth
                if let (Some(&key), Some(&value)) = (keys.last(), values.last()) {
                    keys.push(key + 1);
                    values.push(value);
                }

                Formula::Table {
                    var: CtxVar::Level,
                    keys,
                    values,
                }
            }
            Formula::Sum(terms) => Formula::Sum(stop(terms)),
            Formula::Product(factors) => Formula::Product(stop(factors)),
            other => other,
        }
    }

    /// Ratio of a value written in percent, as the 6-8% of Yorick's E. Values are
    /// divided where they are written, so `6%` displays as `0.06`
    pub fn percent(self) -> Formula {
        self.times(0.01)
    }

    /// The formula multiplied by `factor`, applied to the values themselves when it
    /// has them, so `0.2` times 3 displays as `0.6` rather than `3.0 * 0.2`
    pub fn times(self, factor: f64) -> Formula {
        let scale = |values: Vec<f64>| values.into_iter().map(|value| value * factor).collect();

        match self {
            Formula::Const(value) => Formula::Const(value * factor),
            Formula::ByRank { rank, values } => Formula::ByRank {
                rank,
                values: scale(values),
            },
            Formula::Table { var, keys, values } => Formula::Table {
                var,
                keys,
                values: scale(values),
            },
            Formula::NumericTable {
                axis,
                keys,
                values,
                interpolated,
            } => Formula::NumericTable {
                axis,
                keys,
                values: scale(values),
                interpolated,
            },
            Formula::ByMap { default, maps } => Formula::ByMap {
                default: Box::new(default.times(factor)),
                maps: maps
                    .into_iter()
                    .map(|(mode, value)| (mode, value.times(factor)))
                    .collect(),
            },
            other => other.scale(factor),
        }
    }

    /// Top-level terms: the operands of a sum, or the formula itself
    fn terms_mut(&mut self) -> Vec<&mut Formula> {
        match self {
            Formula::Sum(terms) => terms.iter_mut().collect(),
            other => vec![other],
        }
    }

    /// Ratio of each top-level term `ratio × stat`, or `ratio × stat / constant`, as
    /// `(+ 5% per 100 AP)`. Terms with another factor, as a ratio of a stat that
    /// grows with a second stat, have none
    pub fn stat_ratio_mut(&mut self, stat: CtxVar) -> Vec<&mut Formula> {
        self.terms_mut()
            .into_iter()
            .filter_map(|term| {
                // `ratio × stat / constant`, as `per 100`
                let term = match term {
                    Formula::Div(lhs, rhs) => match **rhs {
                        Formula::Const(_) => lhs.as_mut(),
                        _ => return None,
                    },
                    term => term,
                };

                match term {
                    Formula::Product(factors)
                        if factors.len() == 2 && factors[1] == Formula::Var(stat) =>
                    {
                        factors.first_mut()
                    }
                    _ => None,
                }
            })
            .collect()
    }

    /// Top-level term that is the base: the first values by rank, or else the first
    /// constant or table, or one of them that game modes change. Values by rank come
    /// first, as Azir's W rank base after its level table
    pub fn base_mut(&mut self) -> Option<&mut Formula> {
        let base = |term: &Formula| match term {
            Formula::ByMap { default, .. } => default.as_ref().clone(),
            term => term.clone(),
        };

        let terms = self.terms_mut();
        let index = terms
            .iter()
            .position(|term| matches!(base(term), Formula::ByRank { .. }))
            .or_else(|| {
                terms.iter().position(|term| {
                    matches!(
                        base(term),
                        Formula::Const(_) | Formula::Table { .. } | Formula::NumericTable { .. }
                    )
                })
            })?;

        terms.into_iter().nth(index)
    }

    /// Value of the formula at `sample`. `None` for [`Formula::Raw`], which is not
    /// evaluated here
    pub fn eval(&self, sample: &Sample) -> Option<f64> {
        Some(match self {
            Formula::Const(value) => *value,
            Formula::Var(var) => sample.get(*var),
            Formula::ByRank { rank, values } => match Self::linear_step(*rank, values) {
                // As displayed, so the printed formula has the same values
                Some(step) => {
                    let offset = sample.get(*rank) - 1.0;
                    let offset = if Self::rank_had_lower_bound(*rank, values) {
                        offset.max(0.0)
                    } else {
                        offset
                    };

                    values[0] + step * offset
                }
                None => {
                    let index = (sample.get(*rank) - 1.0).max(0.0) as usize;
                    let index = index.min(values.len().checked_sub(1)?);

                    if let Some((keys, runs)) = Self::rank_runs(*rank, values) {
                        return Self::eval_runs(&keys, values, &runs, index, sample.get(*rank));
                    }

                    *values.get(index)?
                }
            },
            Formula::Table { var, keys, values } => {
                let value = sample.get(*var);

                if let Some(step) = Self::level_table_step(*var, keys, values) {
                    return Some(values[0] + step * (value - f64::from(keys[0])).max(0.0));
                }

                let index = keys
                    .iter()
                    .rposition(|key| f64::from(*key) <= value)
                    .unwrap_or(0);

                if let Some(runs) = Self::level_runs(*var, keys, values) {
                    return Self::eval_runs(keys, values, &runs, index, value);
                }

                *values.get(index)?
            }
            Formula::NumericTable {
                axis,
                keys,
                values,
                interpolated,
            } => {
                let x = axis.eval(sample)?;

                if let Some(step) = Self::numeric_level_step(axis, keys, values) {
                    return Some(values[0] + step * (x - keys[0]).max(0.0));
                }

                let i = keys.iter().rposition(|key| *key <= x).unwrap_or(0);
                let a = *values.get(i)?;

                if *interpolated && x > keys[i] && i + 1 < keys.len() {
                    a + (values[i + 1] - a) * (x - keys[i]) / (keys[i + 1] - keys[i])
                } else {
                    a
                }
            }
            Formula::Sum(terms) => terms
                .iter()
                .map(|term| term.eval(sample))
                .sum::<Option<f64>>()?,
            Formula::Product(factors) => factors
                .iter()
                .map(|factor| factor.eval(sample))
                .product::<Option<f64>>()?,
            Formula::Div(lhs, rhs) => lhs.eval(sample)? / rhs.eval(sample)?,
            Formula::Sub(lhs, rhs) => lhs.eval(sample)? - rhs.eval(sample)?,
            Formula::Neg(value) => -value.eval(sample)?,
            Formula::Pow(base, power) => base.eval(sample)?.powi(i32::from(*power)),
            Formula::Max(lhs, rhs) => lhs.eval(sample)?.max(rhs.eval(sample)?),
            Formula::Capped {
                value,
                targets,
                cap,
            } => match targets.contains(sample.target_kind) {
                true => value.eval(sample)?.min(cap.eval(sample)?),
                false => value.eval(sample)?,
            },
            Formula::Against {
                targets,
                value,
                other,
            } => match targets.contains(sample.target_kind) {
                true => value.eval(sample)?,
                false => other.eval(sample)?,
            },
            Formula::Raw(_) => return None,
            Formula::ByMap { default, maps } => maps
                .iter()
                .find(|(mode, _)| *mode == sample.map)
                .map_or(default.as_ref(), |(_, value)| value)
                .eval(sample)?,
        })
    }

    /// Infer only a near-arithmetic progression, never a general polynomial.
    /// Endpoint slope avoids accumulating the error of a rounded first difference.
    fn linear_step(rank: CtxVar, values: &[f64]) -> Option<f64> {
        if Self::is_level_axis(rank) {
            if values.len() < 3 {
                return None;
            }

            let inferred = Self::arithmetic_step(values)?;
            // Already-linear full-rank formulas keep their original coefficient
            // and floating-point evaluation order; only lookups need inference.
            Some(if Self::rank_had_lower_bound(rank, values) {
                inferred
            } else {
                values[1] - values[0]
            })
        } else {
            // Existing non-level rank expressions keep their exact detection;
            // no new extrapolation policy for capped stats is inferred here.
            let step = values.get(1)? - values.first()?;

            values
                .windows(2)
                .all(|pair| (pair[1] - pair[0] - step).abs() < 1e-9)
                .then_some(step)
        }
    }

    /// Keep lower clamping for ranks which previously needed a lookup. Existing
    /// exact full-rank affine expressions retain their established behavior.
    fn rank_had_lower_bound(rank: CtxVar, values: &[f64]) -> bool {
        let ranks = match rank {
            CtxVar::Level => 18,
            CtxVar::QLevel | CtxVar::WLevel | CtxVar::ELevel => 5,
            CtxVar::RLevel => 3,
            _ => values.len(),
        };

        values.len() < ranks
            || values
                .windows(2)
                .any(|pair| (pair[1] - pair[0] - (values[1] - values[0])).abs() >= 1e-9)
    }

    fn is_level_axis(var: CtxVar) -> bool {
        matches!(
            var,
            CtxVar::Level | CtxVar::QLevel | CtxVar::WLevel | CtxVar::ELevel | CtxVar::RLevel
        )
    }

    fn arithmetic_step(values: &[f64]) -> Option<f64> {
        if values.len() < 2 || values.iter().any(|value| !value.is_finite()) {
            return None;
        }

        let step = (values.last()? - values[0]) / (values.len() - 1) as f64;

        if !step.is_finite() {
            return None;
        }

        if step == 0.0 {
            return values
                .iter()
                .all(|value| *value == values[0])
                .then_some(0.0);
        }

        // Classify the variation independently of the base and units. Otherwise
        // a large base or tiny percentage could hide genuine curvature.
        let span = (values.last()? - values[0]).abs();
        let scale = 10f64.powf(span.log10().floor()).max(f64::MIN_POSITIVE);
        let variation = values
            .iter()
            .map(|value| (value - values[0]) / scale)
            .collect::<Vec<_>>();

        if SequencePattern::new(&variation) != SequencePattern::Linear
            || values.windows(2).any(|pair| {
                let difference = pair[1] - pair[0];
                !difference.is_finite() || difference == 0.0 || difference.signum() != step.signum()
            })
        {
            return None;
        }

        values
            .iter()
            .enumerate()
            .all(|(index, value)| {
                let predicted = values[0] + step * index as f64;
                let scale = value.abs().max(predicted.abs()).max(step.abs());
                (value - predicted).abs()
                    <= scale * (Self::LINEAR_RELATIVE_TOLERANCE + 16.0 * f64::EPSILON)
            })
            .then_some(step)
    }

    fn level_table_step(var: CtxVar, keys: &[u8], values: &[f64]) -> Option<f64> {
        if !Self::is_level_axis(var)
            || keys.len() != values.len()
            || keys.len() < 3
            || !keys
                .windows(2)
                .all(|pair| u16::from(pair[1]) == u16::from(pair[0]) + 1)
        {
            return None;
        }

        Self::arithmetic_step(values)
    }

    fn numeric_level_step(axis: &Formula, keys: &[f64], values: &[f64]) -> Option<f64> {
        let Formula::Var(var) = axis else { return None };

        if !Self::is_level_axis(*var)
            || keys.len() != values.len()
            || keys.len() < 3
            || keys
                .iter()
                .any(|key| !key.is_finite() || key.fract() != 0.0)
            || !keys.windows(2).all(|pair| pair[1] - pair[0] == 1.0)
        {
            return None;
        }

        Self::arithmetic_step(values)
    }

    fn rank_runs(rank: CtxVar, values: &[f64]) -> Option<(Vec<u8>, Vec<LevelRun>)> {
        if !Self::is_level_axis(rank) || values.len() > u8::MAX as usize {
            return None;
        }

        let keys = (1..=values.len()).map(|key| key as u8).collect::<Vec<_>>();
        let runs = Self::level_runs(rank, &keys, values)?;

        Some((keys, runs))
    }

    fn level_runs(var: CtxVar, keys: &[u8], values: &[f64]) -> Option<Vec<LevelRun>> {
        if !Self::is_level_axis(var)
            || keys.len() != values.len()
            || values.len() < 2
            || values.iter().any(|value| !value.is_finite())
            || !keys
                .windows(2)
                .all(|pair| u16::from(pair[1]) == u16::from(pair[0]) + 1)
        {
            return None;
        }

        let mut runs = Vec::new();
        let mut start = 0;

        while start < values.len() {
            let mut end = start + 1;
            let mut step = None;

            if values.get(end) == Some(&values[start]) {
                while values.get(end) == Some(&values[start]) {
                    end += 1;
                }
            } else if start + 4 <= values.len()
                && let Some(growth) = Self::arithmetic_step(&values[start..start + 4])
            {
                // Four samples ensure useful compression and avoid fitting a
                // short accidental straight stretch of an otherwise curved row.
                end = start + 4;
                step = Some(growth);

                while end < values.len() {
                    let Some(growth) = Self::arithmetic_step(&values[start..end + 1]) else {
                        break;
                    };

                    step = Some(growth);
                    end += 1;
                }
            }

            runs.push(LevelRun { start, end, step });
            start = end;
        }

        (runs.len() < values.len()).then_some(runs)
    }

    fn eval_runs(
        keys: &[u8],
        values: &[f64],
        runs: &[LevelRun],
        index: usize,
        axis: f64,
    ) -> Option<f64> {
        let run = runs
            .iter()
            .find(|run| index >= run.start && index < run.end)?;

        let base = *values.get(run.start)?;

        Some(match run.step {
            Some(step) => {
                let offset = axis - f64::from(keys[run.start]);

                base + step
                    * if run.start == 0 {
                        offset.max(0.0)
                    } else {
                        offset
                    }
            }
            None => base,
        })
    }

    fn write_runs(
        var: CtxVar,
        keys: &[u8],
        values: &[f64],
        runs: &[LevelRun],
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        if runs.len() == 1 && runs[0].step.is_none() {
            return write!(f, "{}", Number(values[0]));
        }

        write!(f, "match {var} {{ ")?;

        for (index, run) in runs.iter().enumerate() {
            if index > 0 {
                f.write_str(", ")?;
            }

            if index == 0 {
                write!(f, "..{} => ", keys[runs[index + 1].start])?;
            } else if index + 1 == runs.len() {
                write!(f, "{}.. => ", keys[run.start])?;
            } else {
                write!(
                    f,
                    "{}..{} => ",
                    keys[run.start],
                    keys[runs[index + 1].start]
                )?;
            }

            match run.step {
                Some(step) if run.start == 0 => write!(
                    f,
                    "({}) + ({} * (({var} - {}).max(0.0)))",
                    Number(values[run.start]),
                    Number(step),
                    Number(f64::from(keys[run.start]))
                )?,
                Some(step) => write!(
                    f,
                    "({}) + ({} * ({var} - {}))",
                    Number(values[run.start]),
                    Number(step),
                    Number(f64::from(keys[run.start]))
                )?,
                None => write!(f, "{}", Number(values[run.start]))?,
            }
        }

        f.write_str(" }")
    }

    /// The greater of `self` and `other`, see [`Formula::Max`]
    pub fn max(self, other: Formula) -> Formula {
        Formula::Max(Box::new(self), Box::new(other))
    }

    /// `self`, at most `cap` against `targets`, see [`Formula::Capped`]
    pub fn capped(self, targets: TargetGroup, cap: Formula) -> Formula {
        Formula::Capped {
            value: Box::new(self),
            targets,
            cap: Box::new(cap),
        }
    }

    /// `self` against `targets`, else `other`, see [`Formula::Against`]
    pub fn against(self, targets: TargetGroup, other: Formula) -> Formula {
        Formula::Against {
            targets,
            value: Box::new(self),
            other: Box::new(other),
        }
    }

    /// `self` against a target below `percent` of its maximum health, else nothing, as
    /// the attacks of Ekko "against enemies below 30% of their maximum health"
    pub fn below_health(self, percent: f64) -> Formula {
        let missing = Formula::Var(CtxVar::EnemyMissingHealthFlat);
        let maximum = Formula::Var(CtxVar::EnemyMaxHealth);

        let is_below = Formula::NumericTable {
            axis: Box::new(Formula::Const(100.0) * (missing / maximum)),
            keys: vec![0.0, 100.0 - percent],
            values: vec![0.0, 1.0],
            interpolated: false,
        };

        is_below * self
    }

    /// [`Self::capped`], limiting only the damage that scales with the target's health,
    /// see [`Self::edit_health`]
    pub fn capped_health(self, targets: TargetGroup, cap: Formula) -> Option<Formula> {
        self.edit_health(&|health| health.capped(targets, cap.clone()))
    }

    /// Changes only the damage that scales with the target's health, as the 7% in
    /// `20 + 7% of their maximum health`. The factors of the whole damage, as in
    /// `1.5 * (20 + 7% …)`, multiply it before `f`. `None` unless exactly one term
    /// scales with it
    pub fn edit_health(self, f: &impl Fn(Formula) -> Formula) -> Option<Formula> {
        if self.is_health() {
            return Some(f(self));
        }

        match self {
            Formula::ByMap { default, maps } => Some(Formula::ByMap {
                default: Box::new(default.edit_health(f)?),
                maps: maps
                    .into_iter()
                    .map(|(mode, value)| Some((mode, value.edit_health(f)?)))
                    .collect::<Option<_>>()?,
            }),
            Formula::Sum(mut terms) => {
                let mut scaling = terms.iter_mut().filter(|term| term.reads_enemy_health());
                let (Some(term), None) = (scaling.next(), scaling.next()) else {
                    return None;
                };

                *term = term.clone().edit_health(f)?;
                Some(Formula::Sum(terms))
            }
            // The damage with its health, multiplied by the other factors
            Formula::Product(mut factors) => {
                let mut scaling = (0..factors.len()).filter(|&i| factors[i].reads_enemy_health());
                let (Some(i), None) = (scaling.next(), scaling.next()) else {
                    return None;
                };
                let Formula::Sum(terms) = factors.remove(i) else {
                    return None;
                };
                let (health, rest) = terms
                    .into_iter()
                    .partition::<Vec<_>, _>(Formula::reads_enemy_health);
                let [health] = <[_; 1]>::try_from(health).ok()?;
                let factors = Formula::Product(factors);
                let health = (health * factors.clone()).edit_health(f)?;

                Some(match rest.is_empty() {
                    true => health,
                    false => Formula::Sum(rest) * factors + health,
                })
            }
            _ => None,
        }
    }

    /// Whether the value is only the health of the target, with its ratios and limits
    fn is_health(&self) -> bool {
        match self {
            Formula::Var(_) => self.reads_enemy_health(),
            Formula::Product(factors) => {
                let mut scaling = factors.iter().filter(|factor| factor.reads_enemy_health());
                matches!((scaling.next(), scaling.next()), (Some(health), None) if health.is_health())
            }
            Formula::Max(value, _) | Formula::Capped { value, .. } => value.is_health(),
            _ => false,
        }
    }

    /// Whether the value depends on the health of the target. `Raw` is never read
    fn reads_enemy_health(&self) -> bool {
        [
            CtxVar::EnemyBonusHealth,
            CtxVar::EnemyCurrentHealth,
            CtxVar::EnemyMaxHealth,
            CtxVar::EnemyMissingHealthFlat,
        ]
        .into_iter()
        .any(|var| self.replace_var(var, &Formula::Const(0.0)) != *self)
    }

    /// Whether the formula displays without parentheses around it
    fn is_atom(&self) -> bool {
        matches!(
            self,
            Formula::Const(_) | Formula::Var(_) | Formula::Against { .. }
        )
    }

    /// The formula written as the generated code evaluates it: as [`fmt::Display`],
    /// with game mode branches written in Rust, `types::MapMode::Aram =>
    /// { core::hint::cold_path(); … }`
    pub fn rust(&self) -> String {
        Written {
            formula: self,
            syntax: Syntax::Rust,
        }
        .to_string()
    }

    /// The formula on `mode`: each value that game modes change is its value on
    /// `mode`, or the one everywhere else
    pub fn on(&self, mode: MapMode) -> Formula {
        let on = |formula: &Formula| Box::new(formula.on(mode));
        let all = |formulas: &[Formula]| formulas.iter().map(|f| f.on(mode)).collect();

        match self {
            Formula::ByMap { default, maps } => maps
                .iter()
                .find(|(arm, _)| *arm == mode)
                .map_or(default.as_ref(), |(_, value)| value)
                .on(mode),
            Formula::NumericTable {
                axis,
                keys,
                values,
                interpolated,
            } => Formula::NumericTable {
                axis: on(axis),
                keys: keys.clone(),
                values: values.clone(),
                interpolated: *interpolated,
            },
            Formula::Sum(terms) => Formula::Sum(all(terms)),
            Formula::Product(factors) => Formula::Product(all(factors)),
            Formula::Div(lhs, rhs) => Formula::Div(on(lhs), on(rhs)),
            Formula::Sub(lhs, rhs) => Formula::Sub(on(lhs), on(rhs)),
            Formula::Neg(value) => Formula::Neg(on(value)),
            Formula::Pow(base, power) => Formula::Pow(on(base), *power),
            Formula::Max(lhs, rhs) => Formula::Max(on(lhs), on(rhs)),
            Formula::Capped {
                value,
                targets,
                cap,
            } => Formula::Capped {
                value: on(value),
                targets: *targets,
                cap: on(cap),
            },
            Formula::Against {
                targets,
                value,
                other,
            } => Formula::Against {
                targets: *targets,
                value: on(value),
                other: on(other),
            },
            other => other.clone(),
        }
    }

    /// The formula with `with` wherever it reads `var`, as Sett's W with his current
    /// Grit instead of his maximum
    pub fn replace_var(&self, var: CtxVar, with: &Formula) -> Formula {
        let go = |formula: &Formula| Box::new(formula.replace_var(var, with));
        let all =
            |formulas: &[Formula]| formulas.iter().map(|f| f.replace_var(var, with)).collect();

        match self {
            Formula::Var(v) if *v == var => with.clone(),
            Formula::Table {
                var: axis,
                keys,
                values,
            } if *axis == var => Formula::NumericTable {
                axis: Box::new(with.clone()),
                keys: keys.iter().map(|key| f64::from(*key)).collect(),
                values: values.clone(),
                interpolated: false,
            },
            Formula::ByRank { rank, values } if *rank == var => {
                if let Formula::Const(value) = with {
                    self.eval(&Sample::new([(var, *value)]))
                        .map(Formula::Const)
                        .unwrap_or_else(|| self.clone())
                } else {
                    Formula::NumericTable {
                        axis: Box::new(with.clone()),
                        keys: (1..=values.len()).map(|i| i as f64).collect(),
                        values: values.clone(),
                        interpolated: Self::linear_step(*rank, values).is_some(),
                    }
                }
            }
            Formula::NumericTable {
                axis,
                keys,
                values,
                interpolated,
            } => Formula::NumericTable {
                axis: go(axis),
                keys: keys.clone(),
                values: values.clone(),
                interpolated: *interpolated,
            },
            Formula::Sum(terms) => Formula::Sum(all(terms)),
            Formula::Product(factors) => Formula::Product(all(factors)),
            Formula::Div(lhs, rhs) => Formula::Div(go(lhs), go(rhs)),
            Formula::Sub(lhs, rhs) => Formula::Sub(go(lhs), go(rhs)),
            Formula::Neg(value) => Formula::Neg(go(value)),
            Formula::Pow(base, power) => Formula::Pow(go(base), *power),
            Formula::Max(lhs, rhs) => Formula::Max(go(lhs), go(rhs)),
            Formula::Capped {
                value,
                targets,
                cap,
            } => Formula::Capped {
                value: go(value),
                targets: *targets,
                cap: go(cap),
            },
            Formula::Against {
                targets,
                value,
                other,
            } => Formula::Against {
                targets: *targets,
                value: go(value),
                other: go(other),
            },
            Formula::ByMap { default, maps } => Formula::ByMap {
                default: go(default),
                maps: maps
                    .iter()
                    .map(|(mode, value)| (*mode, value.replace_var(var, with)))
                    .collect(),
            },
            other => other.clone(),
        }
    }

    /// Whether the formula is 0 everywhere, whatever its shape: `{{ap|0 to 0}}`, `0 * AP`,
    /// or values that game modes change to 0 on every mode. `Raw` is never zero
    pub fn is_zero(&self) -> bool {
        match self {
            Formula::Const(value) => *value == 0.0,
            Formula::ByRank { values, .. }
            | Formula::Table { values, .. }
            | Formula::NumericTable { values, .. } => values.iter().all(|value| *value == 0.0),
            Formula::Sum(terms) => terms.iter().all(Formula::is_zero),
            Formula::Product(factors) => factors.iter().any(Formula::is_zero),
            Formula::Div(value, _)
            | Formula::Neg(value)
            | Formula::Pow(value, _)
            | Formula::Capped { value, .. } => value.is_zero(),
            Formula::Sub(lhs, rhs)
            | Formula::Max(lhs, rhs)
            | Formula::Against {
                value: lhs,
                other: rhs,
                ..
            } => lhs.is_zero() && rhs.is_zero(),
            Formula::ByMap { default, maps } => {
                default.is_zero() && maps.iter().all(|(_, value)| value.is_zero())
            }
            Formula::Var(_) | Formula::Raw(_) => false,
        }
    }

    /// Modes of every value that game modes change, anywhere in the formula
    pub fn modes(&self) -> BTreeSet<MapMode> {
        let mut modes = BTreeSet::new();
        self.collect_modes(&mut modes);
        modes
    }

    fn collect_modes(&self, modes: &mut BTreeSet<MapMode>) {
        match self {
            Formula::ByMap { default, maps } => {
                default.collect_modes(modes);

                for (mode, value) in maps {
                    modes.insert(*mode);
                    value.collect_modes(modes);
                }
            }
            Formula::Sum(formulas) | Formula::Product(formulas) => {
                formulas.iter().for_each(|f| f.collect_modes(modes))
            }
            Formula::Div(lhs, rhs)
            | Formula::Sub(lhs, rhs)
            | Formula::Max(lhs, rhs)
            | Formula::Capped {
                value: lhs,
                cap: rhs,
                ..
            }
            | Formula::Against {
                value: lhs,
                other: rhs,
                ..
            } => {
                lhs.collect_modes(modes);
                rhs.collect_modes(modes);
            }
            Formula::Neg(value)
            | Formula::Pow(value, _)
            | Formula::NumericTable { axis: value, .. } => value.collect_modes(modes),
            _ => {}
        }
    }

    /// Writes the formula in `syntax`, in parentheses unless it is an atom
    fn write_operand(&self, f: &mut fmt::Formatter<'_>, syntax: Syntax) -> fmt::Result {
        match self.is_atom() {
            true => self.write(f, syntax),
            false => {
                f.write_str("(")?;
                self.write(f, syntax)?;
                f.write_str(")")
            }
        }
    }

    fn write_joined(
        f: &mut fmt::Formatter<'_>,
        operands: &[Formula],
        separator: &str,
        syntax: Syntax,
    ) -> fmt::Result {
        for (i, operand) in operands.iter().enumerate() {
            if i != 0 {
                f.write_str(separator)?;
            }

            operand.write_operand(f, syntax)?;
        }

        Ok(())
    }

    fn write(&self, f: &mut fmt::Formatter<'_>, syntax: Syntax) -> fmt::Result {
        match self {
            Formula::Const(value) => write!(f, "{}", Number(*value)),
            Formula::Var(var) => write!(f, "{var}"),
            Formula::ByRank { values, .. }
            | Formula::Table { values, .. }
            | Formula::NumericTable { values, .. }
                if values.len() <= 1 =>
            {
                write!(f, "{}", Number(values.first().copied().unwrap_or(0.0)))
            }
            Formula::ByRank { rank, values } => {
                if let Some(step) = Self::linear_step(*rank, values) {
                    if Self::rank_had_lower_bound(*rank, values) {
                        return write!(
                            f,
                            "({}) + ({} * (({rank} - 1.0).max(0.0)))",
                            Number(values[0]),
                            Number(step)
                        );
                    }
                    return write!(
                        f,
                        "({}) + ({} * ({rank} - 1.0))",
                        Number(values[0]),
                        Number(step)
                    );
                }

                if let Some((keys, runs)) = Self::rank_runs(*rank, values) {
                    return Self::write_runs(*rank, &keys, values, &runs, f);
                }

                let last = values.len();
                let arms = values
                    .iter()
                    .enumerate()
                    .map(|(i, value)| match i + 1 {
                        1 => format!("..=1 => {}", Number(*value)),
                        n if n == last => format!("{n}.. => {}", Number(*value)),
                        n => format!("{n} => {}", Number(*value)),
                    })
                    .collect::<Vec<_>>();

                write!(f, "match {rank} {{{}}}", arms.join(", "))
            }
            // Built only with a key per value, see `PassiveProgression::new`
            Formula::Table { keys, values, .. } if keys.len() != values.len() => {
                write!(f, "{}", Number(values[0]))
            }
            Formula::Table { var, keys, values } => {
                if let Some(step) = Self::level_table_step(*var, keys, values) {
                    return write!(
                        f,
                        "({}) + ({} * (({var} - {}).max(0.0)))",
                        Number(values[0]),
                        Number(step),
                        Number(f64::from(keys[0]))
                    );
                }

                if let Some(runs) = Self::level_runs(*var, keys, values) {
                    return Self::write_runs(*var, keys, values, &runs, f);
                }

                let last = values.len() - 1;
                let arms = values
                    .iter()
                    .enumerate()
                    .map(|(i, value)| match i {
                        0 => format!("..{} => {}", keys[1], Number(*value)),
                        i if i == last => format!("{}.. => {}", keys[i], Number(*value)),
                        i => format!("{}..{} => {}", keys[i], keys[i + 1], Number(*value)),
                    })
                    .collect::<Vec<_>>();

                write!(f, "match {var} {{ {} }}", arms.join(", "))
            }
            Formula::NumericTable {
                axis,
                keys,
                values,
                interpolated,
            } => {
                if let Some(step) = Self::numeric_level_step(axis, keys, values) {
                    write!(f, "({}) + ({} * ((", Number(values[0]), Number(step))?;
                    axis.write(f, syntax)?;

                    return write!(f, " - {}).max(0.0)))", Number(keys[0]));
                }

                f.write_str("{ let axis: f32 = ")?;
                axis.write(f, syntax)?;
                f.write_str("; ")?;

                for i in 0..values.len().saturating_sub(1) {
                    write!(f, "if axis < {} {{ ", Number(keys[i + 1]))?;

                    if *interpolated {
                        write!(
                            f,
                            "{} + {} * (axis - {}).max(0.0) / {}",
                            Number(values[i]),
                            Number(values[i + 1] - values[i]),
                            Number(keys[i]),
                            Number(keys[i + 1] - keys[i])
                        )?;
                    } else {
                        write!(f, "{}", Number(values[i]))?;
                    }

                    f.write_str(" } else ")?;
                }

                write!(
                    f,
                    "{{ {} }} }}",
                    Number(values.last().copied().unwrap_or(0.0))
                )
            }
            Formula::Sum(terms) => Self::write_joined(f, terms, " + ", syntax),
            Formula::Product(factors) => Self::write_joined(f, factors, " * ", syntax),
            Formula::Div(lhs, rhs) => {
                f.write_str("(")?;
                lhs.write(f, syntax)?;
                f.write_str(") / (")?;
                rhs.write(f, syntax)?;
                f.write_str(")")
            }
            Formula::Sub(lhs, rhs) => {
                lhs.write_operand(f, syntax)?;
                f.write_str(" - ")?;
                rhs.write_operand(f, syntax)
            }
            Formula::Neg(value) => {
                f.write_str("-")?;
                value.write_operand(f, syntax)
            }
            Formula::Pow(base, power) => {
                let factors = vec![base.as_ref().clone(); usize::from(*power)];
                Self::write_joined(f, &factors, " * ", syntax)
            }
            Formula::Max(lhs, rhs) => {
                f.write_str("(")?;
                lhs.write(f, syntax)?;
                f.write_str(").max(")?;
                rhs.write(f, syntax)?;
                f.write_str(")")
            }
            Formula::Capped {
                value,
                targets,
                cap,
            } => {
                f.write_str("(")?;
                value.write(f, syntax)?;
                write!(f, ").min(ctx.{}(", targets.cap_method())?;
                cap.write(f, syntax)?;
                f.write_str("))")
            }
            Formula::Against {
                targets,
                value,
                other,
            } => {
                write!(f, "ctx.{}(", targets.against_method())?;
                value.write(f, syntax)?;
                f.write_str(", ")?;
                other.write(f, syntax)?;
                f.write_str(")")
            }
            Formula::Raw(text) => write!(f, "({text})"),
            Formula::ByMap { default, maps } => {
                f.write_str("match ctx.map { ")?;

                for (mode, value) in maps {
                    match syntax {
                        Syntax::Doc => write!(f, "#[cold] {mode:?} => ")?,
                        Syntax::Rust => write!(
                            f,
                            "types::MapMode::{mode:?} => {{ core::hint::cold_path(); "
                        )?,
                    }

                    value.write(f, syntax)?;

                    match syntax {
                        Syntax::Doc => f.write_str(", ")?,
                        Syntax::Rust => f.write_str(" } ")?,
                    }
                }

                f.write_str("_ => ")?;
                default.write(f, syntax)?;
                f.write_str(" }")
            }
        }
    }
}

/// Syntax a [`Formula`] is written in
#[derive(Clone, Copy)]
enum Syntax {
    /// The codec's, as `match ctx.map { #[cold] Aram => …, _ => … }`
    Doc,
    /// The generated code's
    Rust,
}

/// A [`Formula`] written in a [`Syntax`]
struct Written<'a> {
    formula: &'a Formula,
    syntax: Syntax,
}

impl fmt::Display for Written<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.formula.write(f, self.syntax)
    }
}

/// Number as written in formulas, such as `5.0` or `0.065`, without the noise of
/// float arithmetic, as in 0.30000000000000004
struct Number(f64);

impl fmt::Display for Number {
    /// Rounded to 10 decimals and written without an exponent, as `0.00006`, with a
    /// `.0` on whole numbers so the generated code reads it as a float
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = ((self.0 * 1e10).round() / 1e10).to_string();

        match text.contains('.') {
            true => f.write_str(&text),
            false => write!(f, "{text}.0"),
        }
    }
}

impl fmt::Display for Formula {
    /// Writes the formula in the codec's syntax
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write(f, Syntax::Doc)
    }
}

impl Add for Formula {
    type Output = Formula;

    /// Sums are flattened, so `a + b + c` is a single [`Formula::Sum`]
    fn add(self, rhs: Formula) -> Formula {
        let mut terms = match self {
            Formula::Sum(terms) => terms,
            other => vec![other],
        };

        match rhs {
            Formula::Sum(rhs) => terms.extend(rhs),
            rhs => terms.push(rhs),
        }

        Formula::Sum(terms)
    }
}

impl Mul for Formula {
    type Output = Formula;

    /// Products are flattened, so `a * b * c` is a single [`Formula::Product`]
    fn mul(self, rhs: Formula) -> Formula {
        let mut factors = match self {
            Formula::Product(factors) => factors,
            other => vec![other],
        };

        match rhs {
            Formula::Product(rhs) => factors.extend(rhs),
            rhs => factors.push(rhs),
        }

        Formula::Product(factors)
    }
}

impl Div for Formula {
    type Output = Formula;

    fn div(self, rhs: Formula) -> Formula {
        Formula::Div(Box::new(self), Box::new(rhs))
    }
}

impl Add<f64> for Formula {
    type Output = Formula;

    fn add(self, rhs: f64) -> Formula {
        self + Formula::Const(rhs)
    }
}

impl Mul<f64> for Formula {
    type Output = Formula;

    fn mul(self, rhs: f64) -> Formula {
        self * Formula::Const(rhs)
    }
}

impl Div<f64> for Formula {
    type Output = Formula;

    fn div(self, rhs: f64) -> Formula {
        self / Formula::Const(rhs)
    }
}

impl Sub for Formula {
    type Output = Formula;

    fn sub(self, rhs: Formula) -> Formula {
        Formula::Sub(Box::new(self), Box::new(rhs))
    }
}

impl Sub<f64> for Formula {
    type Output = Formula;

    fn sub(self, rhs: f64) -> Formula {
        self - Formula::Const(rhs)
    }
}

impl Neg for Formula {
    type Output = Formula;

    /// `-a`, with constants and double negations folded: `-(-0.3)` is `0.3`
    fn neg(self) -> Formula {
        match self {
            Formula::Const(value) => Formula::Const(-value),
            Formula::Neg(value) => *value,
            other => Formula::Neg(Box::new(other)),
        }
    }
}

/// Values that are a [`Formula`] in `f![…]`: numbers, variables and formulas
pub trait IntoFormula {
    fn to_formula(&self) -> Formula;
}

impl IntoFormula for f64 {
    fn to_formula(&self) -> Formula {
        Formula::Const(*self)
    }
}

impl IntoFormula for i32 {
    fn to_formula(&self) -> Formula {
        Formula::Const(f64::from(*self))
    }
}

impl IntoFormula for CtxVar {
    fn to_formula(&self) -> Formula {
        Formula::Var(*self)
    }
}

impl IntoFormula for Formula {
    fn to_formula(&self) -> Formula {
        self.clone()
    }
}

impl<T: IntoFormula + ?Sized> IntoFormula for &T {
    fn to_formula(&self) -> Formula {
        T::to_formula(*self)
    }
}
