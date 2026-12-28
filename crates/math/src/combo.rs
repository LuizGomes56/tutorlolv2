//! Sequential evaluation of a combo against one target. Each combat event
//! sees the health left by previous events. An empowerment and its following
//! attack share the same context and are resolved together, so they cannot
//! apply on-hit effects or armor reduction twice.
//! Steps can also change the fight: Black Cleaver's armor reduction and the
//! stacks of some champions grow as the combo goes on, see [`FightState`].
//! Abilities of [`ChampionId::buffs`] raise the attack damage of the steps after
//! them, for this combo alone: the rows keep the attack damage they were given
//!
//! Before evaluation, a combo is expanded with [`ComboSource::expand`]: procs
//! listed without a basic attack get one inserted, see its documentation
use {
    crate::{
        ChampionId, ItemId, RuneId,
        helpers::round,
        libgen::{Closure, champions, items},
        model::*,
        rules,
    },
    alloc::{boxed::Box, vec::Vec},
    types::{
        AbilityId, AbilityName, AdaptiveType, AttackType, Attrs, Ctx, DamageType, TargetKind,
        Trigger, TypeMetadata,
    },
};

pub use crate::model::MAX_COMBO_STEPS;

/// Largest damage table a combo may produce, in bytes
pub const MAX_TABLE_BYTES: usize = 1 << 20;

/// Guinsoo's Rageblade's Seething Strike applies on-hit effects twice on every
/// this many attacks, once it has all of its stacks
pub const SEETHING_STRIKE_ATTACKS: u32 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub enum ComboError {
    /// The combo has more than [`MAX_COMBO_STEPS`] steps
    TooLong(usize),
    /// The champion has no such ability
    UnknownAbility(AbilityId),
    /// The step names a damaging rune the player doesn't own, or a damaging item
    /// that is neither owned nor a simulated purchase, see [`ComboSource::candidates`]
    NotOwned(ComboStep),
    /// Every-hit effects apply on every attack, so they are never listed
    EveryHitListed(ComboStep),
    /// The damage table would exceed [`MAX_TABLE_BYTES`]
    TooLarge(usize),
}

impl core::fmt::Display for ComboError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::TooLong(len) => write!(f, "combo of {len} steps, the limit is {MAX_COMBO_STEPS}"),
            Self::UnknownAbility(id) => write!(f, "the champion has no ability {id}"),
            Self::NotOwned(step) => write!(f, "{step:?} is not owned"),
            Self::EveryHitListed(step) => {
                write!(f, "{step:?} applies on every attack and can't be listed")
            }
            Self::TooLarge(bytes) => {
                write!(
                    f,
                    "the combo needs {bytes} bytes, the limit is {MAX_TABLE_BYTES}"
                )
            }
        }
    }
}

impl core::error::Error for ComboError {}

/// How a step relates to basic attacks, see [`ComboSource::expand`]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StepKind {
    /// A basic attack, or an ability that counts as one
    Attack,
    /// Happens on a basic attack the combo may not list
    Proc,
    /// Bonus damage of the immediately following attack; does not count as
    /// another attack or break the surrounding attack group.
    Empowerment,
    /// An explicitly listed automatic effect; accepted but contributes no
    /// manual damage, attacks or stacks.
    Automatic,
    /// An independent combat event that ends the preceding attack group.
    Standalone,
}

/// Everything about the attacker that the evaluation of a combo reads
pub struct ComboSource<'a> {
    pub champion_id: ChampionId,
    pub data: &'a DamageEvalData,
    pub owned_items: &'a [ItemId],
    /// Simulated purchases with rows of their own, which the combo may list
    /// though they are not owned. Empty in the calculator, see
    /// [`ChampionId::siml_items`]
    pub candidates: &'a [ItemId],
    pub owned_runes: &'a [RuneId],
    pub attack_type: AttackType,
    pub level: core::num::NonZeroU8,
    /// Stacks of Spear of Shojin before the combo, which the row's modifiers hold
    pub focused_will: u32,
    /// Stacks of Guinsoo's Rageblade before the combo, whose attacks add the others
    pub seething_strike: u32,
}

/// The target of one row, as the table evaluated it
#[derive(Clone, Copy)]
pub struct ComboTarget<'a> {
    pub ctx: Ctx,
    pub state: EnemyFullState,
    /// Final modifiers of the row, health-gated ones included
    pub modifiers: Modifiers,
    pub shred: ResistShred,
    /// Items that count for Shadowflame, which differ for its own candidate row
    pub shadowflame_items: &'a [ItemId],
    /// The simulated purchase of the row, if it deals damage
    pub extra_item: Option<(TypeMetadata<ItemId>, &'a [Closure; 2])>,
    /// The item simulated on the row, owned while it is evaluated: its listed
    /// steps deal damage, and Guinsoo's Rageblade and Black Cleaver apply
    pub candidate: Option<ItemId>,
    /// Owned items the candidate consumed, which no longer deal damage
    pub consumed: &'a [ItemId],
}

/// The row's candidate damage and the items it consumed, see [`ComboTarget`]
type Extras<'a> = (
    Option<(TypeMetadata<ItemId>, &'a [Closure; 2])>,
    &'a [ItemId],
);

/// State of the fight that steps change, see [`ChampionId::after_step`]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct FightState {
    /// The champion's `ctx.stacks`, which their formulas read
    pub stacks: f32,
    /// A counter a hook may keep beside `stacks`, as Kalista's spears
    pub counter: u8,
    /// The hits against the target so far, see [`HitCounters::passive_hits`]
    pub hits: u32,
    /// The target is marked: the next attack strikes again, see
    /// [`ChampionId::marked_strike`]
    pub marked: bool,
}

/// Health below which an ability kills a champion, see [`ChampionId::execute`]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Execute {
    /// Who already is below it when the ability hits, as Pyke's R
    Already(f32),
    /// Who the ability leaves below it, as Draven's R
    OnHit(f32),
    /// As [`Self::OnHit`], and who any later damage leaves below it: it leaves a mark,
    /// a burn or a leash that lasts, as Urgot's R. As a buff, it is taken to last until
    /// the end of the combo, whose duration is unknown
    Lasting(f32),
}

/// Cumulative event counts for periodic effects, starting at zero for each row.
/// The counters need not reset: crossing a multiple determines proc count.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct HitCounters {
    /// Complete basic attack events, including critical and replacement attacks.
    attacks: u32,
    /// On-hit applications, including eligible additional Guinsoo applications.
    onhits: u32,
    /// On-hit applications and champion-specific ability hits (e.g. Gnar Q).
    passive_hits: u32,
}

impl HitCounters {
    /// Ability hits and on-hits from the same step overlap, rather than being
    /// independent damage events. Multi-hit exceptions are supplied by the
    /// champion hook. This is a step-level approximation, not a hit timeline.
    fn advance(&mut self, is_attack: bool, onhits: u32, ability_hits: u32) {
        self.attacks += is_attack as u32;
        self.onhits += onhits;
        self.passive_hits += onhits.max(ability_hits);
    }

    /// Counts crossed thresholds, including a step that advances by two hits.
    /// Damage over time that later hits refresh counts on the first on-hit
    fn procs(self, after: Self, trigger: Trigger) -> u32 {
        let (before, after, interval) = match trigger {
            Trigger::FirstHit => return (self.onhits == 0 && after.onhits > 0) as u32,
            Trigger::NthHit(n) => (self.passive_hits, after.passive_hits, n),
            Trigger::NthOnhit(n) => (self.onhits, after.onhits, n),
            Trigger::NthAttack(n) => (self.attacks, after.attacks, n),
            _ => return 0,
        };

        Self::proc_count(before, after, interval as u32)
    }

    /// Makes the step that just advanced the counters the one `trigger` procs
    /// on: its counter moves to the next multiple of its interval, so the next
    /// proc comes a whole interval later. A listed periodic ability, as Neeko's
    /// W at the start of a combo
    fn align(&mut self, trigger: Trigger) {
        let (counter, interval) = match trigger {
            Trigger::NthHit(n) => (&mut self.passive_hits, n),
            Trigger::NthOnhit(n) => (&mut self.onhits, n),
            Trigger::NthAttack(n) => (&mut self.attacks, n),
            _ => return,
        };

        *counter = counter.next_multiple_of(interval.max(1) as u32);
    }

    const fn proc_count(before: u32, after: u32, interval: u32) -> u32 {
        if interval == 0 {
            0
        } else {
            after / interval - before / interval
        }
    }
}

impl ChampionId {
    /// Number of champion-passive stacks produced by an eligible damaging
    /// ability step, independently of ordinary on-hit effects. Akshan's Q(Max)
    /// represents both the outward and returning hit; Vayne's E advances
    /// Silver Bolts, Vi's Q Denting Blows and Xin Zhao's W Determination
    /// without applying ordinary on-hits. Both passes of Ekko's Q add Resonance,
    /// and Kai'Sa's W adds two stacks of Plasma.
    pub(crate) const fn ability_hits(self, id: AbilityId) -> u8 {
        match (self, id) {
            // Wind Becomes Lightning's slashes and thrust each add a stack
            (Self::Akshan, AbilityId::Q(AbilityName::Max))
            | (Self::Ekko, AbilityId::Q(AbilityName::Void))
            | (Self::Kaisa, AbilityId::W(_))
            | (Self::XinZhao, AbilityId::W(AbilityName::Max)) => 2,
            (Self::Akshan, AbilityId::Q(_) | AbilityId::E(_) | AbilityId::R(_))
            | (Self::Braum, AbilityId::Q(_))
            | (Self::Ekko, AbilityId::Q(_) | AbilityId::R(_))
            | (Self::Vayne, AbilityId::E(_))
            | (Self::Vi, AbilityId::Q(_))
            | (Self::XinZhao, AbilityId::W(_)) => 1,
            (Self::Gnar, _)
                if !matches!(id.ability_name(), AbilityName::Mega)
                    && !matches!(id, AbilityId::R(_)) =>
            {
                1
            }
            _ => 0,
        }
    }

    /// Whether the abilities of the champion use what [`Trigger::NextAttacks`]
    /// empowers, as the "next 3 basic attacks or abilities" of Nami's E
    pub(crate) const fn empowers_abilities(self) -> bool {
        matches!(self, Self::Evelynn | Self::Hwei | Self::Nami)
    }

    /// The hits of [`HitCounters::passive_hits`] a fight that starts with `stacks`
    /// has, for the champions whose stacks those hits are, as Kai'Sa's Plasma
    const fn starting_hits(self, stacks: f32) -> u32 {
        match self {
            Self::Kaisa => stacks as u32,
            _ => 0,
        }
    }

    /// On-hit applications of an ability step that applies on-hit effects, and
    /// their combined effectiveness, one full application being `1.0`: the
    /// strikes of Renekton's W, and the reduced on-hit damage of Akshan's shots.
    /// Values come from the wiki, see the champions' generators
    pub const fn onhits(self, id: AbilityId) -> (u8, f32) {
        use AbilityName::*;

        match (self, id) {
            (Self::Akshan, AbilityId::E(_)) => (1, champions::akshan::E_ONHIT_EFFECTIVENESS),
            (Self::Akshan, AbilityId::R(_)) => (1, champions::akshan::R_ONHIT_EFFECTIVENESS),
            (Self::Aphelios, AbilityId::Q(_2)) => {
                (1, champions::aphelios::Q_ONSLAUGHT_ONHIT_EFFECTIVENESS)
            }
            // The primary detonation, then each lesser mark at a share of it
            (Self::MasterYi, AbilityId::Q(Min)) => (1, champions::master_yi::Q_ONHIT_EFFECTIVENESS),
            (Self::MasterYi, AbilityId::Q(_1)) => (
                1,
                champions::master_yi::Q_ONHIT_EFFECTIVENESS * champions::master_yi::Q_LESSER_DAMAGE,
            ),
            (Self::MasterYi, AbilityId::Q(Max)) => {
                use champions::master_yi::*;

                (
                    1 + Q_LESSER_MARKS as u8,
                    Q_ONHIT_EFFECTIVENESS * (1.0 + Q_LESSER_DAMAGE * Q_LESSER_MARKS),
                )
            }
            (Self::Pantheon, AbilityId::W(_2)) => {
                let strikes = champions::pantheon::W_EMPOWERED_STRIKES;
                (strikes as u8, strikes)
            }
            (Self::Renekton, AbilityId::W(Void)) => {
                let strikes = champions::renekton::W_STRIKES;
                (strikes as u8, strikes)
            }
            (Self::Renekton, AbilityId::W(Max)) => {
                let strikes = champions::renekton::W_EMPOWERED_STRIKES;
                (strikes as u8, strikes)
            }
            (Self::Yunara, AbilityId::Q(_2)) => {
                (1, champions::yunara::Q_SPREAD_ONHIT_EFFECTIVENESS)
            }
            (Self::Zaahen, AbilityId::Q(Max)) => {
                let strikes = champions::zaahen::Q_STRIKES;
                (strikes as u8, strikes)
            }
            _ => (1, 1.0),
        }
    }

    /// The ability a basic attack against a marked target deals as a second
    /// strike, which applies on-hit effects again, as Viego's Blade of the
    /// Ruined King. Abilities mark the target in [`Self::after_step`]
    pub(crate) const fn marked_strike(self) -> Option<AbilityId> {
        match self {
            Self::Viego => Some(AbilityId::Q(AbilityName::_2)),
            _ => None,
        }
    }

    /// The damage by stack an ability detonates, the stacks being the fight's
    /// `counter`, which attacks raise in [`Self::after_step`]: Varus's Blight,
    /// which his Q, E and R detonate
    pub const fn detonation(self, id: AbilityId) -> Option<AbilityId> {
        match (self, id) {
            (Self::Varus, AbilityId::Q(_) | AbilityId::E(_) | AbilityId::R(_)) => {
                Some(AbilityId::W(AbilityName::_1Min))
            }
            _ => None,
        }
    }

    /// Execute threshold of an ability that hits a champion. Those that only execute
    /// minions or monsters are left out
    pub(crate) fn execute(self, id: AbilityId, ctx: &Ctx) -> Option<Execute> {
        use AbilityName::*;

        let max_health = ctx.enemy_max_health;

        Some(match (self, id) {
            (Self::AurelionSol, AbilityId::E(_)) => {
                use champions::aurelion_sol::*;

                Execute::Lasting(
                    max_health
                        * (E_EXECUTE_MAX_HEALTH_RATIO
                            + E_EXECUTE_MAX_HEALTH_RATIO_PER_STACK * ctx.stacks),
                )
            }
            // Each stack of Adoration is a point of health
            (Self::Draven, AbilityId::R(_)) => Execute::OnHit(ctx.stacks),
            (Self::Locke, AbilityId::R(_)) => {
                use champions::locke::*;

                Execute::Lasting(
                    max_health
                        * (formulas::by_rank(&R_EXECUTE_MAX_HEALTH_RATIO, ctx.ability_levels.r)
                            + R_EXECUTE_MAX_HEALTH_RATIO_PER_STACK * ctx.stacks),
                )
            }
            // The threshold is a value of the ability
            (Self::Pyke, AbilityId::R(Void)) => {
                let index = self.index_of_ability(AbilityId::R(_1))?;

                Execute::Already(self.data().closures[index](ctx))
            }
            (Self::Smolder, AbilityId::Q(_))
                if ctx.stacks >= champions::smolder::Q_EXECUTE_STACKS =>
            {
                Execute::Lasting(max_health * champions::smolder::Q_EXECUTE_MAX_HEALTH_RATIO)
            }
            (Self::Syndra, AbilityId::R(_))
                if ctx.stacks >= champions::syndra::R_EXECUTE_STACKS =>
            {
                Execute::OnHit(max_health * champions::syndra::R_EXECUTE_MAX_HEALTH_RATIO)
            }
            (Self::Urgot, AbilityId::R(_)) => {
                Execute::Lasting(max_health * champions::urgot::R_EXECUTE_MAX_HEALTH_RATIO)
            }
            (Self::Zeri, AbilityId::P(Min)) => {
                use champions::zeri::*;

                let level = core::num::NonZeroU8::new(ctx.level as u8)?;

                Execute::Already(
                    formulas::by_level(P_EXECUTE_MIN_HEALTH, P_EXECUTE_MAX_HEALTH, level)
                        + P_EXECUTE_AP_RATIO * ctx.ability_power,
                )
            }
            _ => return None,
        })
    }

    /// Changes the fight after `step` dealt its damage. Hand-written for the
    /// champions whose `ctx.stacks` count something in the current fight, see
    /// D17 of the combo spec. `damage` is what the step dealt, and `onhit` is
    /// whether it applied on-hit effects
    pub(crate) const fn after_step(
        self,
        step: ComboStep,
        damage: f32,
        onhit: bool,
        fight: &mut FightState,
    ) {
        use ComboStep::*;

        match (self, step) {
            // Each Rampage cast raises the next ones, up to 2 stacks
            (ChampionId::Hecarim, Ability(AbilityId::Q(_))) => {
                fight.stacks = (fight.stacks + 1.0).min(2.0)
            }
            // Rend's `stacks` are the spears after the first. Attacks and Pierce
            // add one, and Rend's spears-after-the-first damage consumes them
            (ChampionId::Kalista, Attack | Crit | Ability(AbilityId::Q(_))) => {
                fight.counter = fight.counter.saturating_add(1);
                fight.stacks = fight.counter.saturating_sub(1) as f32;
            }
            (ChampionId::Kalista, Ability(AbilityId::E(AbilityName::_1))) => {
                fight.counter = 0;
                fight.stacks = 0.0;
            }
            // Plasma: every hit adds a stack, and the fifth ruptures and consumes them
            (ChampionId::Kaisa, _) => fight.stacks = (fight.hits % 5) as f32,
            // Zed's Death Mark and Yone's Soul Unbound store the damage dealt until
            // they pop. The whole combo before the popping ability is taken as
            // stored, so it pops with all of it, and nothing after it is stored
            (ChampionId::Zed, Ability(AbilityId::R(_)))
            | (ChampionId::Yone, Ability(AbilityId::E(_))) => fight.counter = 1,
            // Each on-hit applies a stack of Blight, see `Self::detonation`
            (ChampionId::Varus, _)
                if onhit && fight.counter < champions::varus::BLIGHT_MAX_STACKS as u8 =>
            {
                fight.counter += 1
            }
            // His damaging abilities mark the target, see `Self::marked_strike`
            (
                ChampionId::Viego,
                Ability(AbilityId::Q(AbilityName::_1) | AbilityId::W(_) | AbilityId::R(_)),
            ) if damage > 0.0 => fight.marked = true,
            (ChampionId::Zed | ChampionId::Yone, _) if fight.counter == 0 => fight.stacks += damage,
            _ => {}
        }
    }
}

impl ComboSource<'_> {
    /// Attributes of an ability step, if the champion has the ability
    fn ability_index(&self, ability_id: AbilityId) -> Result<usize, ComboError> {
        self.data
            .abilities
            .metadata
            .iter()
            .position(|metadata| metadata.kind == ability_id)
            .ok_or(ComboError::UnknownAbility(ability_id))
    }

    /// The index in [`ChampionId::buffs`] of a step that deals no damage, but
    /// raises the attack damage of the steps after it
    fn buff_index(&self, step: ComboStep) -> Option<usize> {
        match step {
            ComboStep::Ability(id) => self
                .champion_id
                .buffs()
                .iter()
                .position(|&buff_id| buff_id == id),
            _ => None,
        }
    }

    /// Static attributes of a listed effect, if it has any.
    fn step_attrs(&self, step: ComboStep) -> Option<Attrs> {
        match step {
            ComboStep::Ability(id) => self
                .ability_index(id)
                .ok()
                .map(|index| self.data.abilities.metadata[index].attributes),
            ComboStep::Item(id) => Some(id.metadata().attributes),
            ComboStep::Rune(id) => Some(id.metadata().attributes),
            _ => None,
        }
    }

    fn kind(&self, step: ComboStep) -> Result<StepKind, ComboError> {
        let proc = |attributes: Attrs| match attributes.trigger() {
            trigger if trigger.is_periodic() => Ok(StepKind::Automatic),
            Trigger::EveryHit | Trigger::EveryCrit => Err(ComboError::EveryHitListed(step)),
            _ if attributes.implies_attack() => Ok(StepKind::Proc),
            _ => Ok(StepKind::Standalone),
        };

        match step {
            ComboStep::Attack | ComboStep::Crit => Ok(StepKind::Attack),
            ComboStep::OnhitMin | ComboStep::OnhitMax => Ok(StepKind::Proc),
            ComboStep::Ignite => Ok(StepKind::Standalone),
            ComboStep::Ability(_) if self.buff_index(step).is_some() => Ok(StepKind::Standalone),
            ComboStep::Ability(ability_id) => {
                let index = self.ability_index(ability_id)?;
                let attributes = self.data.abilities.metadata[index].attributes;
                let role = attributes.role();

                Ok(if attributes.trigger().is_periodic() {
                    // An attack the ability procs on, see `HitCounters::align`
                    StepKind::Attack
                } else if attributes.trigger().is_toggle()
                    || attributes.trigger().empowered_attacks() != 0
                {
                    // Turning an effect on or off, or empowering the next attacks,
                    // is a cast, see `Trigger::WhileActive` and `Trigger::NextAttacks`
                    StepKind::Standalone
                } else if role.requires_attack() {
                    StepKind::Empowerment
                } else if role.is_attack() {
                    StepKind::Attack
                } else {
                    StepKind::Standalone
                })
            }
            ComboStep::Item(item_id) => {
                // A candidate deals its damage on its own row only, see `ComboTarget`
                let available =
                    self.owned_items.contains(&item_id) || self.candidates.contains(&item_id);

                match available && item_id.deals_damage() {
                    true => proc(item_id.data().metadata.attributes),
                    false => Err(ComboError::NotOwned(step)),
                }
            }
            ComboStep::Rune(rune_id) => {
                match self.owned_runes.contains(&rune_id) && rune_id.deals_damage() {
                    true => proc(rune_id.data().metadata.attributes),
                    false => Err(ComboError::NotOwned(step)),
                }
            }
        }
    }

    /// Validates `combo` and normalizes empowered attacks first: an empowerment
    /// binds to the following Attack or Crit, or inserts Attack if absent. Different
    /// empowerments in a row share one attack, as Shaco's Deceive and Backstab.
    /// Then inserts any attacks implied by manual procs (D14). The normalized
    /// combo is split in *attack groups*, runs of attacks and procs. A group has as
    /// many attacks as the most of what it lists: its attacks, or the repeats of
    /// one proc. Missing attacks are inserted at the start of the group, so every
    /// proc follows the attack it happens on:
    ///
    /// | Combo | Expanded |
    /// |---|---|
    /// | `[Lich Bane]` | `[Attack, Lich Bane]` |
    /// | `[Empowerment, Crit]` | `[Empowerment, Crit]` |
    /// | `[Attack, Empowerment]` | `[Attack, Empowerment, Attack]` |
    /// | `[Empowerment A, Empowerment B]` | `[Empowerment A, Empowerment B, Attack]` |
    /// | `[Empowerment A, Empowerment A]` | `[Empowerment A, Attack, Empowerment A, Attack]` |
    /// | `[OnhitMin, OnhitMin]` | `[Attack, Attack, OnhitMin, OnhitMin]` |
    /// | `[Q, Lich Bane, W]` | `[Q, Attack, Lich Bane, W]` |
    pub fn expand(&self, combo: &[ComboStep]) -> Result<Box<[ComboStep]>, ComboError> {
        if combo.len() > MAX_COMBO_STEPS {
            return Err(ComboError::TooLong(combo.len()));
        }

        let mut normalized = Vec::with_capacity(combo.len() * 2);
        let mut kinds = Vec::with_capacity(combo.len() * 2);
        // Where the empowerments of the next attack start
        let mut chain = 0;

        for (i, &step) in combo.iter().enumerate() {
            let kind = self.kind(step)?;

            normalized.push(step);
            kinds.push(kind);

            if kind != StepKind::Empowerment {
                chain = i + 1;
                continue;
            }

            // Different empowerments share the attack that follows them
            let shares_attack = match combo.get(i + 1) {
                Some(ComboStep::Attack | ComboStep::Crit) => true,
                Some(&next) => {
                    self.kind(next)? == StepKind::Empowerment && !combo[chain..=i].contains(&next)
                }
                None => false,
            };

            if !shares_attack {
                normalized.push(ComboStep::Attack);
                kinds.push(StepKind::Attack);
                chain = i + 1;
            }
        }

        let combo = normalized.as_slice();
        let mut expanded = Vec::with_capacity(combo.len() * 2);
        let mut i = 0;

        while i < combo.len() {
            if kinds[i] == StepKind::Standalone {
                expanded.push(combo[i]);
                i += 1;
                continue;
            }

            let end = (i..combo.len())
                .find(|&j| kinds[j] == StepKind::Standalone)
                .unwrap_or(combo.len());

            let group = &combo[i..end];
            let attacks = kinds[i..end]
                .iter()
                .filter(|&&kind| kind == StepKind::Attack)
                .count();

            let repeats = (i..end)
                .filter(|&j| kinds[j] == StepKind::Proc)
                .map(|j| group.iter().filter(|&&step| step == combo[j]).count())
                .max()
                .unwrap_or(0);

            expanded.extend((attacks..repeats).map(|_| ComboStep::Attack));
            expanded.extend_from_slice(group);
            i = end;
        }

        Ok(expanded.into_boxed_slice())
    }

    /// Damage of an item or rune entry: the larger of its two closures, the
    /// strongest proc
    fn entry_damage(
        ctx: &Ctx,
        modifiers: &Modifiers,
        damage_type: DamageType,
        closures: &[Closure],
    ) -> f32 {
        let modifier = modifiers.damages.modifier(damage_type);

        modifier * closures[0](ctx).max(closures[1](ctx))
    }

    /// Damage and whether any contribution is physical, for each owned item
    /// or rune. The callback returns the number of applications (zero skips
    /// the effect). Consumed components are omitted and candidate purchases
    /// participate only on their own row.
    fn sum_entries(
        &self,
        ctx: &Ctx,
        modifiers: &Modifiers,
        (extra_item, consumed): Extras,
        count: impl Fn(Attrs) -> u32,
    ) -> (f32, bool) {
        let DamageEvalData {
            items,
            runes,
            rune_stacks,
            ..
        } = self.data;

        let mut sum = 0.0;
        let mut physical = false;
        let mut add = |ctx: &_, attributes, damage_type, closures: &[Closure]| {
            let n = count(attributes);

            if n != 0 {
                let damage = Self::entry_damage(ctx, modifiers, damage_type, closures) * n as f32;

                sum += damage;
                physical |= damage_type == DamageType::Physical && damage > 0.0;
            }
        };

        for (metadata, closures) in items.metadata.iter().zip(items.closures.as_chunks::<2>().0) {
            if !consumed.contains(&metadata.kind) {
                add(ctx, metadata.attributes, metadata.damage_type, closures);
            }
        }

        if let Some((metadata, closures)) = extra_item {
            add(ctx, metadata.attributes, metadata.damage_type, closures);
        }

        for (metadata, closures) in runes.metadata.iter().zip(runes.closures.as_chunks::<2>().0) {
            let ctx = match rune_stacks.get(metadata.kind) {
                Some(stacks) => &Ctx { stacks, ..*ctx },
                None => ctx,
            };

            add(ctx, metadata.attributes, metadata.damage_type, closures);
        }

        (sum, physical)
    }

    /// Passive abilities are only available after learning the corresponding
    /// ability. Mini Gnar's Hyper is disabled in the initial Mega Gnar form.
    fn ability_available(&self, id: AbilityId, ctx: &Ctx) -> bool {
        if self.champion_id == ChampionId::Gnar
            && self.attack_type == AttackType::Melee
            && id == AbilityId::W(AbilityName::Void)
        {
            core::hint::cold_path();

            // If Gnar is in its Mega form, we don't count the passive of
            // Mini Gnar W (Hyper). Cold branch because most of the time
            // Gnar is Mini, and the its pick frequency is low

            return false;
        }

        match id {
            // Passives are always available
            AbilityId::P(_) => true,
            AbilityId::Q(_) => ctx.ability_levels.q > 0,
            AbilityId::W(_) => ctx.ability_levels.w > 0,
            AbilityId::E(_) => ctx.ability_levels.e > 0,
            AbilityId::R(_) => ctx.ability_levels.r > 0,
        }
    }

    /// Resolves automatic periodic effects from the thresholds crossed by the
    /// current combat event. Ability closures use ability-specific modifiers;
    /// items and runes use their usual per-type modifiers.
    fn periodic_damage(
        &self,
        ctx: &Ctx,
        modifiers: &Modifiers,
        extras: Extras,
        before: HitCounters,
        after: HitCounters,
        onhit_ratio: f32,
    ) -> (f32, bool) {
        if before == after {
            return (0.0, false);
        }

        // Effects counted by on-hit applications deal their damage at the
        // effectiveness of the on-hits that proc them, see `ChampionId::onhits`
        let by_onhit = |trigger| matches!(trigger, Trigger::NthOnhit(_) | Trigger::FirstHit);
        let mut sum = 0.0;
        let mut physical = false;

        for onhit_counted in [false, true] {
            let ratio = match onhit_counted {
                true => onhit_ratio,
                false => 1.0,
            };

            if ratio == 0.0 {
                continue;
            }

            let count = |attributes: Attrs| match by_onhit(attributes.trigger()) == onhit_counted {
                true => before.procs(after, attributes.trigger()),
                false => 0,
            };

            let (entries, entries_physical) = self.sum_entries(ctx, modifiers, extras, count);
            let (abilities, abilities_physical) =
                self.sum_abilities(ctx, modifiers, |_, _, attributes| count(attributes));

            sum += (entries + abilities) * ratio;
            physical |= entries_physical || abilities_physical;
        }

        (sum, physical)
    }

    /// Keys with an `EveryCrit` ability, as bits by `Key`: their `EveryHit`
    /// ability doesn't apply on critical strikes, see [`Trigger::EveryCrit`]
    fn crit_keys(&self) -> u8 {
        self.data
            .abilities
            .metadata
            .iter()
            .filter(|metadata| matches!(metadata.attributes.trigger(), Trigger::EveryCrit))
            .fold(0, |keys, metadata| keys | 1 << metadata.kind.as_key() as u8)
    }

    /// Damage and whether any contribution is physical, for each available
    /// ability. The callback returns its number of applications, as
    /// [`Self::sum_entries`]
    fn sum_abilities(
        &self,
        ctx: &Ctx,
        modifiers: &Modifiers,
        mut count: impl FnMut(usize, AbilityId, Attrs) -> u32,
    ) -> (f32, bool) {
        let mut sum = 0.0;
        let mut physical = false;

        for (index, (metadata, closure)) in self
            .data
            .abilities
            .metadata
            .iter()
            .zip(self.data.abilities.closures)
            .enumerate()
        {
            let n = count(index, metadata.kind, metadata.attributes);

            if n == 0 || !self.ability_available(metadata.kind, ctx) {
                continue;
            }

            let damage = modifiers.ability_id_mod(metadata.kind, metadata.damage_type)
                * closure(ctx)
                * n as f32;

            sum += damage;
            physical |= metadata.damage_type == DamageType::Physical && damage > 0.0;
        }

        (sum, physical)
    }

    /// Damage of one on-hit application from the abilities turned on in
    /// `active`, a mask of their indexes, see `Trigger::WhileActive`
    fn active_damage(&self, ctx: &Ctx, modifiers: &Modifiers, active: u64) -> (f32, bool) {
        let mut sum = 0.0;
        let mut physical = false;

        if active == 0 {
            return (sum, physical);
        }

        for (index, (metadata, closure)) in self
            .data
            .abilities
            .metadata
            .iter()
            .zip(self.data.abilities.closures)
            .enumerate()
        {
            if active & (1 << index) == 0 {
                continue;
            }

            let damage =
                modifiers.ability_id_mod(metadata.kind, metadata.damage_type) * closure(ctx);

            sum += damage;
            physical |= metadata.damage_type == DamageType::Physical && damage > 0.0;
        }

        (sum, physical)
    }

    /// Closures of an owned item for this champion's attack type
    fn item_closures(&self, item_id: ItemId) -> &'static [Closure; 2] {
        let item = item_id.data();

        match self.attack_type {
            AttackType::Melee => &item.melee,
            AttackType::Ranged => &item.ranged,
        }
    }

    /// Damage of `step` alone, whether it deals physical damage, whether it
    /// applies on-hit effects and whether it is a basic attack
    fn step_damage(
        &self,
        step: ComboStep,
        ctx: &Ctx,
        modifiers: &Modifiers,
        extras: Extras,
    ) -> (f32, bool, bool, bool) {
        let attack = || (self.data.basic_attack)(ctx) * modifiers.damages.global_mod;

        match step {
            // When crit chance is near 100%, it is sound to consider that this arm
            // should be replaced with [`ComboStep::Crit`], but I'll leave it for the
            // UI to hide the Basic Attack selector instead
            // The target's items reduce each hit as a whole, after the crit multiplier
            ComboStep::Attack => (ctx.attack_taken(attack(), false), true, true, true),
            ComboStep::Crit => (
                ctx.attack_taken(attack() * ctx.crit_damage() / 100.0, true),
                true,
                true,
                true,
            ),
            // The implied attack deals the every-hit part
            ComboStep::OnhitMin => (0.0, false, false, false),
            ComboStep::OnhitMax => {
                let (procs, _) = self.sum_entries(ctx, modifiers, extras, |attributes| {
                    (attributes.onhit_max()
                        && !attributes.onhit_min()
                        && !attributes.trigger().is_periodic()) as u32
                });

                (procs, false, false, false)
            }
            ComboStep::Ignite => (
                modifiers.damages.global_mod
                    * modifiers.damages.true_mod
                    * crate::ignite(self.level) as f32,
                false,
                false,
                false,
            ),
            ComboStep::Ability(ability_id) => {
                let index = self.ability_index(ability_id).unwrap_or_default();

                let TypeMetadata {
                    kind,
                    damage_type,
                    attributes,
                } = self.data.abilities.metadata[index];

                let role = attributes.role();

                let damage = modifiers.ability_id_mod(kind, damage_type)
                    * self.data.abilities.closures[index](ctx);

                (
                    damage,
                    damage_type == DamageType::Physical,
                    role.applies_onhit(),
                    role.is_attack(),
                )
            }
            ComboStep::Item(item_id) => {
                let damage_type = item_id.data().metadata.damage_type;
                let damage =
                    Self::entry_damage(ctx, modifiers, damage_type, self.item_closures(item_id));

                (damage, damage_type == DamageType::Physical, false, false)
            }
            ComboStep::Rune(rune_id) => {
                let rune = rune_id.data();
                let closures = match self.attack_type {
                    AttackType::Melee => &rune.melee,
                    AttackType::Ranged => &rune.ranged,
                };

                let ctx = match self.data.rune_stacks.get(rune_id) {
                    Some(stacks) => &Ctx { stacks, ..*ctx },
                    None => ctx,
                };

                let damage_type = rune.metadata.damage_type;
                let damage = Self::entry_damage(ctx, modifiers, damage_type, closures);

                (damage, damage_type == DamageType::Physical, false, false)
            }
        }
    }

    /// Evaluates the expanded `steps` against `target`, writing the columns of
    /// [`ComboRow`] in `out`, which holds `steps.len() + ComboRow::SUMMARY` values
    pub fn eval(&self, steps: &[ComboStep], target: ComboTarget, out: &mut [i32]) {
        let ComboTarget {
            mut ctx,
            mut state,
            modifiers,
            shred,
            shadowflame_items,
            extra_item,
            candidate,
            consumed,
        } = target;

        debug_assert_eq!(out.len(), steps.len() + ComboRow::SUMMARY);

        // The row's modifiers already hold the health-gated multipliers at the
        // starting health, so each step applies the ratio to them
        let start_runes = state.rune_damage_modifier(self.owned_runes);
        let start_shadowflame = state.shadowflame_modifier(shadowflame_items);
        let owns = |item_id| {
            (self.owned_items.contains(&item_id) && !consumed.contains(&item_id))
                || candidate == Some(item_id)
        };

        let guinsoo = owns(ItemId::GuinsoosRageblade);
        let cleaver = owns(ItemId::BlackCleaver);
        let shojin = owns(ItemId::SpearOfShojin);
        // Abilities that dealt damage so far, each a stack of Focused Will
        let mut casts = 0u32;
        // Abilities cast that will deal damage on a later step, by their index. Each
        // counts as a cast on the first of them
        let mut prepared = 0u64;
        let base_armor = state.armor_values.modifier;

        let mut armor_ratio = 1.0;
        let mut carve = 0.0;
        let mut fight = FightState {
            stacks: ctx.stacks,
            counter: 0,
            hits: 0,
            marked: false,
        };

        let crit_keys = self.crit_keys();
        // Attacks left that each ability empowers, by its index
        let mut charges = [0u8; u64::BITS as usize];
        let marked_strike = self.champion_id.marked_strike();

        let mut health = state.current_stats.current_health;
        let mut total = 0.0;
        let mut kill_step = -1;
        // Health below which any damage kills the target. Only champions are executed
        let executable = matches!(state.target_kind, TargetKind::Champion);
        let mut execute = 0.0f32;

        if executable {
            let mut ratio = 0.0f32;

            if owns(ItemId::TheCollector) {
                ratio = items::the_collector::DEATH_EXECUTE_MAX_HEALTH_RATIO;
            }

            if self.data.dragons.aspect.is_some() {
                ratio = ratio.max(rules::aspect_of_the_dragon::EXECUTE_MAX_HEALTH_RATIO);
            }

            execute = ratio * ctx.enemy_max_health;
        }

        // Buffs of dragons that didn't deal their damage yet. Each does once, as the
        // combo has no time to tell whether their cooldowns end
        let mut buffs = !self.data.buffs.is_empty();
        let mut counters = HitCounters {
            passive_hits: self.champion_id.starting_hits(ctx.stacks),
            ..HitCounters::default()
        };
        // Abilities turned on by the combo, by their index, see `Trigger::WhileActive`
        let mut active = 0u64;
        // Buffs cast by the combo, by their index: a second cast doesn't add up
        let mut buffed = 0u8;
        let mut i = 0;

        while i < steps.len() {
            let step = steps[i];
            let attributes = self.step_attrs(step);

            let trigger = attributes.map(Attrs::trigger);

            // The row keeps its attack damage, which is the current one in a live
            // game: `ctx` is a copy that only this combo reads. The buff lasts until
            // the end of the combo, whose duration is unknown
            if let Some(index) = self.buff_index(step)
                && let ComboStep::Ability(id) = step
            {
                if buffed & (1 << index) == 0 && self.ability_available(id, &ctx) {
                    ctx.attack_damage += self.champion_id.data().buff_closures[index](&ctx);
                    buffed |= 1 << index;
                }

                out[i] = 0;
                i += 1;

                continue;
            }

            // A periodic item or rune has no event of its own. A listed periodic
            // ability is an attack it procs on, see `HitCounters::align`
            let listed_proc = match step {
                ComboStep::Ability(_) => trigger.filter(|trigger| trigger.is_periodic()),
                _ if trigger.is_some_and(Trigger::is_periodic) => {
                    out[i] = 0;
                    i += 1;
                    continue;
                }
                _ => None,
            };

            // Listing an ability that empowers the next attacks charges them, and
            // deals nothing itself
            if let ComboStep::Ability(id) = step
                && let Some(attacks) = trigger.map(Trigger::empowered_attacks)
                && attacks != 0
            {
                if let Ok(index) = self.ability_index(id) {
                    charges[index] = attacks;

                    if step.is_cast() && self.ability_available(id, &ctx) {
                        prepared |= 1 << index;
                    }
                }

                out[i] = 0;
                i += 1;

                continue;
            }

            // Listing a toggled ability turns it on or off, and deals nothing itself
            if let ComboStep::Ability(id) = step
                && attributes.is_some_and(|attrs| attrs.trigger().is_toggle())
            {
                if let Ok(index) = self.ability_index(id) {
                    debug_assert!(index < u64::BITS as usize);
                    active ^= 1 << index;
                    prepared &= !(1 << index);

                    if step.is_cast() && self.ability_available(id, &ctx) {
                        prepared |= active & (1 << index);
                    }
                }

                out[i] = 0;
                i += 1;

                continue;
            }
            // D5: formulas never see negative health
            let current_health = health.max(0.0);

            ctx.enemy_current_health = current_health;
            ctx.stacks = fight.stacks;
            state.current_stats.current_health = current_health;

            let mut modifiers = modifiers;
            let damages = &mut modifiers.damages;
            let shadowflame = state.shadowflame_modifier(shadowflame_items) / start_shadowflame;

            damages.global_mod *= state.rune_damage_modifier(self.owned_runes) / start_runes;
            damages.magic_mod *= shadowflame;
            damages.true_mod *= shadowflame;
            damages.physical_mod *= armor_ratio;

            // An ability doesn't increase its own damage
            if shojin {
                modifiers.abilities.amplify(
                    formulas::get_focused_will(self.focused_will + casts)
                        / formulas::get_focused_will(self.focused_will),
                );
            }

            // Parts of mixed values read them from the context
            let ctx = ctx.with_multipliers(modifiers.damages.multipliers());
            // Empowerments contribute bonus damage, but only the Attack/Crit that
            // follows them is an event. All of them read this same context.
            let mut bonus = 0.0;
            let mut bonus_physical = false;
            let mut attack_step = match listed_proc {
                Some(_) => ComboStep::Attack,
                None => step,
            };

            // [`Self::expand`] ends every chain of empowerments with an attack
            while self
                .step_attrs(attack_step)
                .is_some_and(|attrs| attrs.role().requires_attack())
                && let Some(&next) = steps.get(i + 1)
            {
                let (damage, physical, _, _) =
                    self.step_damage(attack_step, &ctx, &modifiers, (extra_item, consumed));

                bonus += damage;
                bonus_physical |= physical && damage > 0.0;
                casts += (damage > 0.0 && attack_step.is_cast()) as u32;
                out[i] = round(damage);
                i += 1;
                attack_step = next;
            }

            let (mut damage, physical, onhit, is_attack) = match attack_step {
                // A candidate listed in the combo, on another row
                ComboStep::Item(item_id) if !owns(item_id) => (0.0, false, false, false),
                _ => self.step_damage(attack_step, &ctx, &modifiers, (extra_item, consumed)),
            };

            let mut physical = (physical && damage > 0.0) || bonus_physical;

            casts += (damage > 0.0 && attack_step.is_cast()) as u32;

            let ability_hits = match attack_step {
                ComboStep::Ability(id)
                    if damage > 0.0
                        && self.ability_available(id, &ctx)
                        && !attributes.is_some_and(|attrs| attrs.role().requires_attack()) =>
                {
                    self.champion_id.ability_hits(id) as u32
                }
                _ => 0,
            };

            // Every third attack at maximum stacks applies on-hits twice, but is only
            // one attack: the seventh is the first from no stacks
            let seething_strike = guinsoo && is_attack && {
                const MAX_STACKS: u32 =
                    items::guinsoos_rageblade::SEETHING_STRIKE_MAX_STACKS as u32;

                let attacks = counters.attacks + 1 + self.seething_strike.min(MAX_STACKS);

                attacks > MAX_STACKS
                    && (attacks - MAX_STACKS).is_multiple_of(SEETHING_STRIKE_ATTACKS)
            };

            let crit = matches!(attack_step, ComboStep::Crit);

            // An attack against a marked target strikes again, applying on-hit
            // effects again. The strike critically strikes with the attack
            let second_strike = match marked_strike {
                Some(id) if is_attack && fight.marked && self.ability_available(id, &ctx) => {
                    fight.marked = false;

                    let (strike, strike_physical, _, _) = self.step_damage(
                        ComboStep::Ability(id),
                        &ctx,
                        &modifiers,
                        (extra_item, consumed),
                    );

                    damage += match crit {
                        true => strike * ctx.crit_damage() / 100.0,
                        false => strike,
                    };

                    physical |= strike_physical && strike > 0.0;

                    true
                }
                _ => false,
            };

            // An ability may apply on-hit effects several times, or at a reduced
            // effectiveness, see `ChampionId::onhits`
            let (applications, effectiveness) = match attack_step {
                ComboStep::Ability(id) => self.champion_id.onhits(id),
                _ => (1, 1.0),
            };

            let extra_onhits = seething_strike as u32 + second_strike as u32;

            let (onhits, onhit_scale) = match onhit {
                true => (
                    applications as u32 + extra_onhits,
                    effectiveness + extra_onhits as f32,
                ),
                false => (0, 0.0),
            };

            let before = counters;

            counters.advance(is_attack, onhits, ability_hits);

            if let Some(trigger) = listed_proc {
                counters.align(trigger);
            }

            // Attacks the abilities listed before empower, see `Trigger::NextAttacks`
            let uses_charge = is_attack
                || (self.champion_id.empowers_abilities()
                    && matches!(attack_step, ComboStep::Ability(_))
                    && damage > 0.0);

            // Prepared abilities that deal damage on this step
            let mut dealt = 0;

            if uses_charge {
                let (empowered, empowered_physical) =
                    self.sum_abilities(&ctx, &modifiers, |index, _, _| {
                        let charged = charges[index] != 0;

                        charges[index] = charges[index].saturating_sub(1);
                        dealt |= (charged as u64) << index;
                        charged as u32
                    });

                damage += empowered;
                physical |= empowered_physical;
            }

            // Abilities detonating the stacks attacks applied, as Varus's Blight
            if let ComboStep::Ability(id) = attack_step
                && damage > 0.0
                && fight.counter != 0
                && let Some(detonation) = self.champion_id.detonation(id)
                && self.ability_available(detonation, &ctx)
            {
                let (per_stack, per_stack_physical, _, _) = self.step_damage(
                    ComboStep::Ability(detonation),
                    &ctx,
                    &modifiers,
                    (extra_item, consumed),
                );

                damage += per_stack * fight.counter as f32;
                physical |= per_stack_physical && per_stack > 0.0;
                fight.counter = 0;
            }

            if onhits != 0 {
                let every_hit = |attributes: Attrs| attributes.onhit_min() as u32;
                let (entries, entries_physical) =
                    self.sum_entries(&ctx, &modifiers, (extra_item, consumed), every_hit);

                // Champion on-hit passives, as Viego's Blade of the Ruined King,
                // with their critical variant on a critical strike
                let (abilities, abilities_physical) =
                    self.sum_abilities(&ctx, &modifiers, |_, id, attributes| {
                        let has_crit = crit_keys & 1 << id.as_key() as u8 != 0;

                        match attributes.trigger() {
                            Trigger::EveryHit if !(crit && has_crit) => 1,
                            Trigger::EveryCrit if crit => 1,
                            _ => 0,
                        }
                    });

                damage += (entries + abilities) * onhit_scale;
                physical |= entries_physical || abilities_physical;

                let (toggled, toggled_physical) = self.active_damage(&ctx, &modifiers, active);

                dealt |= active;
                damage += toggled * onhit_scale;
                physical |= toggled_physical;
            }

            casts += (prepared & dealt).count_ones();
            prepared &= !dealt;

            // The share of a full application each on-hit of the step has
            let onhit_ratio = match onhits {
                0 => 1.0,
                n => onhit_scale / n as f32,
            };

            let (periodic, periodic_physical) = self.periodic_damage(
                &ctx,
                &modifiers,
                (extra_item, consumed),
                before,
                counters,
                onhit_ratio,
            );

            damage += periodic;
            physical |= periodic_physical;

            if buffs && bonus + damage > 0.0 {
                core::hint::cold_path();
                buffs = false;

                for metadata in &self.data.buffs {
                    let buff = modifiers.damages.modifier(metadata.damage_type)
                        * self.data.dragons.buff_damage(metadata.kind, &ctx);

                    damage += buff;
                    physical |= metadata.damage_type == DamageType::Adaptive
                        && matches!(modifiers.damages.adaptive_type, AdaptiveType::Physical);
                }
            }

            // The bonus column and attack column are separate for display,
            // but the state, total, kill step and Carve see a single event.
            out[i] = round(damage);

            let damage = bonus + damage;

            health -= damage;
            total += damage;

            // What the step leaves the target below, or found it below
            let mut executed = damage > 0.0 && health < execute;

            if executable
                && damage > 0.0
                && let ComboStep::Ability(id) = attack_step
                && self.ability_available(id, &ctx)
                && let Some(threshold) = self.champion_id.execute(id, &ctx)
            {
                core::hint::cold_path();

                executed |= match threshold {
                    Execute::Already(threshold) => current_health < threshold,
                    Execute::OnHit(threshold) => health < threshold,
                    Execute::Lasting(threshold) => {
                        execute = execute.max(threshold);
                        health < threshold
                    }
                };
            }

            if kill_step < 0 && (health <= 0.0 || executed) {
                kill_step = i as i32;
            }

            // Carve: each physical hit reduces the target's armor for the next ones
            if cleaver && physical && damage > 0.0 && carve < items::black_cleaver::CARVE_MAX_STACKS
            {
                carve += 1.0;

                let armor_values = ResistValue::new(
                    formulas::compose_percentage(
                        shred.armor_penetration_percent,
                        items::black_cleaver::CARVE_ARMOR_REDUCTION_PER_STACK * carve,
                    ),
                    shred.armor_penetration_flat,
                    state.current_stats.armor,
                    state.target_kind.accepts_negative_resists(),
                );

                armor_ratio = armor_values.modifier / base_armor;
            }

            fight.hits = counters.passive_hits;
            self.champion_id
                .after_step(attack_step, damage, onhit, &mut fight);

            i += 1;
        }

        let n = steps.len();

        out[n] = round(total);
        out[n + 1] = round(health);
        out[n + 2] = kill_step;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hit_counters_keep_event_types_independent() {
        let mut counters = HitCounters::default();

        // Ordinary damaging spell: only champion-specific passive stacks.
        let before = counters;
        counters.advance(false, 0, 2);
        assert_eq!(
            counters,
            HitCounters {
                attacks: 0,
                onhits: 0,
                passive_hits: 2
            }
        );
        assert_eq!(before.procs(counters, Trigger::NthHit(2)), 1);
        assert_eq!(before.procs(counters, Trigger::NthOnhit(2)), 0);
        assert_eq!(before.procs(counters, Trigger::NthAttack(2)), 0);

        // An on-hit spell is not an attack. Its ability hit overlaps its on-hit.
        let before = counters;
        counters.advance(false, 1, 1);
        assert_eq!(
            counters,
            HitCounters {
                attacks: 0,
                onhits: 1,
                passive_hits: 3
            }
        );
        assert_eq!(before.procs(counters, Trigger::NthHit(3)), 1);

        // A basic attack plus Phantom Hit: one attack, two on-hit applications.
        let before = counters;
        counters.advance(true, 2, 0);
        assert_eq!(
            counters,
            HitCounters {
                attacks: 1,
                onhits: 3,
                passive_hits: 5
            }
        );
        assert_eq!(before.procs(counters, Trigger::NthOnhit(3)), 1);
        assert_eq!(before.procs(counters, Trigger::NthAttack(2)), 0);

        let before = counters;
        counters.advance(true, 1, 0);
        assert_eq!(before.procs(counters, Trigger::NthAttack(2)), 1);
        assert_eq!(before.procs(counters, Trigger::NthHit(3)), 1);
        assert_eq!(before.procs(counters, Trigger::NthOnhit(2)), 1);
        assert_eq!(counters.procs(counters, Trigger::NthHit(3)), 0);
        assert_eq!(before.procs(counters, Trigger::EveryHit), 0);
    }

    #[test]
    fn proc_count_handles_multiple_threshold_crossings() {
        for interval in 2..=10 {
            for before in 0..=30 {
                for increment in 0..=20 {
                    let after = before + increment;
                    let expected =
                        ((before + 1)..=after).filter(|n| n % interval == 0).count() as u32;
                    assert_eq!(HitCounters::proc_count(before, after, interval), expected);
                }
            }
        }
    }
}
