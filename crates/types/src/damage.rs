//! Damage types, attributes and indexes.
use super::*;

#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
    strum::EnumCount,
    strum::Display,
    strum::EnumIter,
    strum::VariantNames,
    strum::FromRepr,
)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[repr(u8)]
pub enum DamageIndex {
    #[default]
    Min,
    Max,
}

/// Defines what is the damage type of some entity.
/// - [`DamageType::Physical`] and [`DamageType::Magic`] Represents any damage related
///
/// to how much (armor or magic resistence) the enemy player has, and is affected by the
/// percent and flat values or (armor or magic) penetration of the current player
/// - [`DamageType::Mixed`] Damages of this type are treated as a special case of [`DamageType::True`],
///
/// where the closure has to multiply on its own the `physical_mod`
///
/// and `magic_mod` modifiers of the `math::DamageModifiers` struct. It is
/// usually used when a single ability or item deals both physical and magic damage in the same hit.
///
/// - [`DamageType::True`] Damages of this type are not affected by armor or magic resistence,
///
/// their values are in general irreducible.
///
/// - [`DamageType::Adaptive`] Damages of this type will vary into the [`DamageType::Physical`]
///
/// or [`DamageType::Magic`] depending on how much bonus armor or ability power the current player has.
/// - [`DamageType::Unknown`] is the default value when no damage type is set
#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
    strum::EnumIter,
    strum::VariantNames,
    strum::IntoStaticStr,
)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::Decode))]
#[cfg_attr(feature = "bake", derive(databake::Bake), databake(path = types))]
pub enum DamageType {
    Physical,
    Magic,
    Mixed,
    True,
    Adaptive,
    #[default]
    Unspecified,
}

impl Display for DamageType {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let value: &str = self.into();
        write!(f, "{value}")
    }
}

/// When the damage of an item, rune or ability happens, relative to basic attacks.
/// See [`Attrs`]
#[derive(
    Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd, strum::VariantNames,
)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[repr(u8)]
pub enum Trigger {
    /// Not tied to a basic attack: abilities, actives, procs of their own
    #[default]
    Direct,
    /// Every eligible on-hit application, as Nashor's Tooth or Blade of the
    /// Ruined King. Includes abilities that apply on-hit effects.
    EveryHit,
    /// The next basic attack after casting an ability, as Sheen
    Spellblade,
    /// A basic attack once enough energized stacks are built, as Statikk Shiv
    Energized,
    /// A basic attack once a charge or condition is met, as Heartsteel
    Charged,
    /// Every N eligible hits against the target, including on-hit applications
    /// and champion-specific damaging ability hits. For example, Gnar's Q
    /// advances Hyper without applying ordinary on-hit effects.
    /// An empowered attack counts once, not once per damage component.
    NthHit(u8),
    /// Every N on-hit applications, including attacks, abilities that apply
    /// on-hit effects, and eligible additional applications from Guinsoo.
    /// Does not advance from ordinary damaging spells.
    NthOnhit(u8),
    /// Every N basic attack events, including critical strikes and abilities
    /// that count as attacks. An additional on-hit application is not a new
    /// attack. For example, Kennen's W passive.
    NthAttack(u8),
    /// The next N basic attacks after the ability is listed, as Shen's Q. In a
    /// combo, listing the ability empowers them; the listed step itself deals no
    /// damage. The abilities of some champions use them too, as with Nami's E
    NextAttacks(u8),
    /// On-hit damage that counts once, on the first on-hit application: damage over
    /// time that later hits only refresh, as Teemo's poison, or a passive that comes
    /// back after seconds, as Poppy's. Listing it adds one more application
    FirstHit,
    /// Every on-hit application of a critical strike, as the 170% critical
    /// damage of Viego's Blade of the Ruined King. On a critical strike it takes
    /// the place of the `EveryHit` ability of the same key
    EveryCrit,
    /// Every on-hit application while the ability is active, as Master Yi's
    /// Wuju Style. In a combo, listing the ability turns it on and listing it
    /// again turns it off; the listed step itself deals no damage.
    WhileActive,
}

impl Trigger {
    /// Packs a trigger into five bits. Periodic intervals must be in 2..=8, and
    /// `NextAttacks` in 2..=4; one-hit effects use `EveryHit` or the
    /// `EmpowersAttack` role instead.
    pub const fn bits(self) -> u8 {
        match self {
            Self::Direct => 0,
            Self::EveryHit => 1,
            Self::Spellblade => 2,
            Self::Energized => 3,
            Self::Charged => 4,

            Self::NthHit(n @ 2..=8) => n + 3,
            Self::NthOnhit(n @ 2..=8) => n + 10,
            Self::NthAttack(n @ 2..=8) => n + 17,
            Self::NextAttacks(n @ 2..=4) => n + 24,
            Self::FirstHit => 29,
            Self::EveryCrit => 30,
            Self::WhileActive => 31,

            _ => panic!("Invalid attack interval"),
        }
    }

    /// Decodes the five-bit trigger representation used by `Attrs`.
    pub const fn from_bits(bits: u8) -> Self {
        match bits {
            0 => Self::Direct,
            1 => Self::EveryHit,
            2 => Self::Spellblade,
            3 => Self::Energized,
            4 => Self::Charged,

            n @ 5..=11 => Self::NthHit(n - 3),
            n @ 12..=18 => Self::NthOnhit(n - 10),
            n @ 19..=25 => Self::NthAttack(n - 17),
            n @ 26..=28 => Self::NextAttacks(n - 24),
            29 => Self::FirstHit,
            30 => Self::EveryCrit,
            31 => Self::WhileActive,

            _ => Self::Direct,
        }
    }

    /// Whether the combo evaluator resolves the effect automatically from its
    /// hit counters. Listing it manually does not create another hit.
    pub const fn is_periodic(self) -> bool {
        matches!(
            self,
            Self::NthHit(_) | Self::NthOnhit(_) | Self::NthAttack(_)
        )
    }

    /// Whether listing the effect in a combo turns it on or off, see
    /// [`Self::WhileActive`]
    pub const fn is_toggle(self) -> bool {
        matches!(self, Self::WhileActive)
    }

    /// The attacks listing the effect empowers, see [`Self::NextAttacks`]
    pub const fn empowered_attacks(self) -> u8 {
        match self {
            Self::NextAttacks(n) => n,
            _ => 0,
        }
    }
}

/// How an ability relates to basic attacks. See [`Attrs`]
#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
    strum::EnumIter,
    strum::VariantNames,
    strum::FromRepr,
)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[repr(u8)]
pub enum AttackRole {
    /// An independent ability, neither an attack nor applying ordinary on-hit
    /// effects. It may still advance a champion-specific passive (Gnar's Q).
    #[default]
    Standalone,
    /// Applies on-hit effects without being an attack, as Ezreal's Q. The
    /// formula already contains the ability's full intrinsic damage.
    AppliesOnhit,
    /// Counts as a basic attack and applies on-hit effects, as Zeri's Q or
    /// Fiora's second E strike. Its formula includes the full attack damage;
    /// no additional basic attack is inserted.
    IsAttack,
    /// Bonus damage attached to the immediately following Attack or Crit,
    /// as Vayne's Q or Nasus's Q. The formula excludes basic attack damage.
    /// If neither follows, combo expansion inserts an ordinary Attack.
    /// Different ones in a row share the attack. They and the attack are evaluated as one combat event; only the attack advances
    /// attack/on-hit counters and determines whether it critically strikes.
    EmpowersAttack,
}

impl AttackRole {
    /// Whether this ability is itself a complete basic attack.
    pub const fn is_attack(self) -> bool {
        matches!(self, Self::IsAttack)
    }

    /// Whether this ability itself applies on-hit effects.
    pub const fn applies_onhit(self) -> bool {
        matches!(self, Self::AppliesOnhit | Self::IsAttack)
    }

    /// Whether the ability is only the bonus part of a following attack.
    pub const fn requires_attack(self) -> bool {
        matches!(self, Self::EmpowersAttack)
    }
}

/// Attributes of an ability, item or rune, packed in one byte so that
/// [`crate::TypeMetadata`] fits in 4 bytes:
///
/// - bits 0 to 4: the [`Trigger`]
/// - bit 5: whether it deals area damage
/// - bits 6 and 7: the [`AttackRole`]
///
/// What the old `Onhit`, `OnhitMin` and `OnhitMax` meant is derived from them, see
/// [`Attrs::onhit_min`] and [`Attrs::onhit_max`]
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(from = "AttrsFields", into = "AttrsFields")
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(as = "AttrsFields"))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::Decode))]
#[repr(transparent)]
pub struct Attrs(u8);

/// The fields of [`Attrs`], as serde writes them
#[derive(Clone, Copy, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
struct AttrsFields {
    #[cfg_attr(feature = "serde", serde(default))]
    trigger: Trigger,
    #[cfg_attr(feature = "serde", serde(default))]
    area: bool,
    #[cfg_attr(feature = "serde", serde(default))]
    role: AttackRole,
}

impl From<AttrsFields> for Attrs {
    fn from(
        AttrsFields {
            trigger,
            area,
            role,
        }: AttrsFields,
    ) -> Self {
        Self::new(trigger, area, role)
    }
}

impl From<Attrs> for AttrsFields {
    fn from(attrs: Attrs) -> Self {
        Self {
            trigger: attrs.trigger(),
            area: attrs.is_area(),
            role: attrs.role(),
        }
    }
}

impl Attrs {
    /// No attribute: a direct, single target damage
    pub const NONE: Self = Self(0);

    const TRIGGER_MASK: u8 = 0b0001_1111;
    const AREA_BIT: u8 = 0b0010_0000;
    const ROLE_SHIFT: u8 = 6;
    const ROLE_MASK: u8 = 0b1100_0000;

    pub const fn new(trigger: Trigger, area: bool, role: AttackRole) -> Self {
        Self(
            trigger.bits()
                | if area { Self::AREA_BIT } else { 0 }
                | (role as u8) << Self::ROLE_SHIFT,
        )
    }

    /// The packed byte, as [`Self::from_bits`] reads it
    pub const fn bits(self) -> u8 {
        self.0
    }

    /// Reads a byte written by [`Self::bits`]. Unknown triggers and roles read
    /// as their defaults
    pub const fn from_bits(bits: u8) -> Self {
        let trigger = Trigger::from_bits(bits & Self::TRIGGER_MASK);

        let role = match AttackRole::from_repr((bits & Self::ROLE_MASK) >> Self::ROLE_SHIFT) {
            Some(role) => role,
            None => AttackRole::Standalone,
        };

        Self::new(trigger, bits & Self::AREA_BIT != 0, role)
    }

    pub const fn trigger(self) -> Trigger {
        Trigger::from_bits(self.0 & Self::TRIGGER_MASK)
    }

    pub const fn is_area(self) -> bool {
        self.0 & Self::AREA_BIT != 0
    }

    pub const fn role(self) -> AttackRole {
        match AttackRole::from_repr((self.0 & Self::ROLE_MASK) >> Self::ROLE_SHIFT) {
            Some(role) => role,
            None => AttackRole::Standalone,
        }
    }

    pub const fn with_trigger(self, trigger: Trigger) -> Self {
        Self::new(trigger, self.is_area(), self.role())
    }

    pub const fn with_area(self, area: bool) -> Self {
        Self::new(self.trigger(), area, self.role())
    }

    pub const fn with_role(self, role: AttackRole) -> Self {
        Self::new(self.trigger(), self.is_area(), role)
    }

    /// Counts in the minimum on-hit damage: it applies on every basic attack
    pub const fn onhit_min(self) -> bool {
        matches!(self.trigger(), Trigger::EveryHit)
    }

    /// Counts in the maximum on-hit damage: it applies on some basic attack.
    /// The on-hit columns are of attacks that don't critically strike, so a
    /// critical variant counts in neither
    pub const fn onhit_max(self) -> bool {
        !matches!(self.trigger(), Trigger::Direct | Trigger::EveryCrit)
    }

    /// A manually listed proc implies an attack. Automatically evaluated
    /// periodic effects never insert an attack by themselves, and neither does a
    /// listed application of damage over time or an empowerment of the next attacks
    pub const fn implies_attack(self) -> bool {
        !matches!(
            self.trigger(),
            Trigger::Direct | Trigger::FirstHit | Trigger::NextAttacks(_)
        ) && !self.trigger().is_periodic()
    }

    /// Guinsoo's Rageblade's Seething Strike applies it twice on every third
    /// attack. To the best of current knowledge only every-hit effects are, so a
    /// change found in game is a change of this `match`
    pub const fn doubled_by_seething_strike(self) -> bool {
        matches!(self.trigger(), Trigger::EveryHit)
    }
}

impl From<Trigger> for Attrs {
    fn from(trigger: Trigger) -> Self {
        Self::new(trigger, false, AttackRole::Standalone)
    }
}

#[cfg(feature = "bake")]
impl databake::Bake for Attrs {
    fn bake(&self, ctx: &databake::CrateEnv) -> databake::TokenStream {
        ctx.insert("types");
        let bits = self.0;
        databake::quote!(types::Attrs::from_bits(#bits))
    }
}

#[cfg(feature = "bake")]
impl databake::BakeSize for Attrs {
    fn borrows_size(&self) -> usize {
        0
    }
}

impl FromStr for DamageType {
    type Err = !;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "PHYSICAL_DAMAGE" | "Physical" => Ok(DamageType::Physical),
            "MAGIC_DAMAGE" | "Magic" | "magic" => Ok(DamageType::Magic),
            "MIXED_DAMAGE" | "Mixed" | "Magic True" => Ok(DamageType::Mixed),
            "TRUE_DAMAGE" | "True" | "true" => Ok(DamageType::True),
            "ADAPTIVE_DAMAGE" | "adaptive" => Ok(DamageType::Adaptive),
            _ => Ok(DamageType::Unspecified),
        }
    }
}
