//! Evaluation context of the generated closures, see [`Ctx`] and [`CtxVar`].
use super::*;

/// Creates the `CtxVar` and `Ctx` structs, associating
/// the appropriate names and numeric types that it will hold. This struct
/// is essential to the application since it is used to evaluate all the
/// generated closures contained in cache static variables.
///
/// `attacker` and `target` become fields of [`Ctx`], and also of [`CtxAttacker`]
/// and [`CtxTarget`], the parts that output tables store once per attacker state
/// and once per target. `methods` are derived from those fields,
/// so they have a [`CtxVar`] variant but no field: each one needs a `const fn`
/// of the same name in `impl Ctx`. Formulas still spell them as `ctx.name`, so
/// the wiki and the simplifier treat them as fields, and the build script turns
/// them into `ctx.name()` calls when it generates the closures
macro_rules! create_eval_struct {
    (
        attacker { $($attacker:ident),*$(,)? }
        compact { $($compact:ident: $compact_ty:ty),*$(,)? }
        target { $($target:ident),*$(,)? }
        methods { $($method:ident),*$(,)? }
    ) => {
        pastey::paste! {
            /// Defines a standard type that implements trait [`core::fmt::Display`]
            /// and is used to create constant closures in the static variables of
            /// this module. For example:
            /// [`CtxVar::QLevel`] is converted to: `ctx.q_level`
            #[derive(
                Copy,
                Clone,
                Debug,
                Eq,
                Hash,
                PartialEq,
                Ord,
                PartialOrd,
                strum::FromRepr,
                strum::EnumIter,
                strum::VariantArray,
                strum::EnumCount,
                strum::EnumString
            )]
            #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
            #[cfg_attr(feature = "ts", derive(ts_rs::TS))]
            #[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::Decode))]
            #[cfg_attr(feature = "bake", derive(databake::Bake), databake(path = types))]
            #[strum(parse_err_ty = ParseError, parse_err_fn = CtxVar::parse_error)]
            #[repr(u8)]
            pub enum CtxVar {
                $(
                    #[strum(serialize = "" $attacker, serialize = "" [<$attacker:camel>])]
                    [<$attacker:camel>],
                )*
                $(
                    #[strum(serialize = "" $compact, serialize = "" [<$compact:camel>])]
                    [<$compact:camel>],
                )*
                $(
                    #[strum(serialize = "" $target, serialize = "" [<$target:camel>])]
                    [<$target:camel>],
                )*
                $(
                    #[strum(serialize = "" $method, serialize = "" [<$method:camel>])]
                    [<$method:camel>],
                )*
            }

            impl CtxVar {
                const fn parse_error(_: &str) -> &'static str {
                    "CtxVar::from_str: Invalid variable provided"
                }

                pub const fn to_snake_case(&self) -> &'static str {
                    match self {
                        $(Self::[<$attacker:camel>] => stringify!($attacker),)*
                        $(Self::[<$compact:camel>] => stringify!($compact),)*
                        $(Self::[<$target:camel>] => stringify!($target),)*
                        $(Self::[<$method:camel>] => stringify!($method),)*
                    }
                }

                /// Variable as written in formulas, such as `ctx.q_level`. Methods
                /// are written the same way, see [`Self::is_method`]
                pub const fn as_var(&self) -> &'static str {
                    match self {
                        $(
                            Self::[<$attacker:camel>] => concat!("ctx.", stringify!($attacker)),
                        )*
                        $(
                            Self::[<$compact:camel>] => concat!("ctx.", stringify!($compact)),
                        )*
                        $(
                            Self::[<$target:camel>] => concat!("ctx.", stringify!($target)),
                        )*
                        $(
                            Self::[<$method:camel>] => concat!("ctx.", stringify!($method)),
                        )*
                    }
                }

                /// Whether this variable is derived by a method of [`Ctx`]
                /// rather than stored in a field
                pub const fn is_method(&self) -> bool {
                    match self {
                        $(Self::[<$method:camel>] => true,)*
                        // Stored compactly, so read through a method of the same name
                        $(Self::[<$compact:camel>] => true,)*
                        _ => false,
                    }
                }
            }

            impl CtxVar {
                /// The field of [`CtxFields`] of the same name, for a variable
                /// stored in [`Ctx`]. Empty for a method, see [`CtxVar::fields`]
                const fn stored_field(&self) -> &'static [&'static str] {
                    match self {
                        $(Self::[<$attacker:camel>] => &[stringify!($attacker)],)*
                        $(Self::[<$compact:camel>] => &[stringify!($compact)],)*
                        $(Self::[<$target:camel>] => &[stringify!($target)],)*
                        $(Self::[<$method:camel>] => &[],)*
                    }
                }
            }

            impl AsRef<str> for CtxVar {
                fn as_ref(&self) -> &str {
                    self.as_var()
                }
            }

            impl Ctx {
                $(
                    /// Reads the compact field of the same name
                    pub const fn $compact(&self) -> f32 {
                        self.$compact.get()
                    }
                )*

                /// Reads a field, or evaluates a method, of this context
                pub const fn get(&self, var: CtxVar) -> f32 {
                    match var {
                        $(CtxVar::[<$attacker:camel>] => self.$attacker,)*
                        $(CtxVar::[<$compact:camel>] => self.$compact.get(),)*
                        $(CtxVar::[<$target:camel>] => self.$target,)*
                        $(CtxVar::[<$method:camel>] => self.$method(),)*
                    }
                }
            }

            #[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
            #[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
            #[cfg_attr(feature = "ts", derive(ts_rs::TS))]
            #[cfg_attr(feature = "bincode", derive(bincode::Decode, bincode::Encode))]
            pub struct Ctx {
                $(pub $attacker: f32,)*
                $(pub $compact: $compact_ty,)*
                $(pub $target: f32,)*
                /// Every per-type multiplier of the row, resists included, see
                /// [`DamageMultipliers`]
                pub multipliers: DamageMultipliers,
                /// Stored as integers, read as `f32` through methods such as
                /// [`Ctx::q_level`]. Last, so that it adds no padding
                pub ability_levels: AbilityLevels,
                /// Branches of the derived multipliers, see [`CtxFlags`]
                pub flags: CtxFlags,
                /// Changes of the game mode, read by the closures it changes. It
                /// fits in the padding after `flags`, so the size is unchanged
                pub map: MapMode,
                /// Bonus attack speed ratio, packed into the existing two-byte padding.
                #[cfg_attr(feature = "serde", serde(default))]
                pub bonus_attack_speed_ratio: AttackSpeedRatio,
            }

            /// Part of [`Ctx`] that comes from the attacker's state. A purchase
            /// only changes this part
            #[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
            #[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
            #[cfg_attr(feature = "ts", derive(ts_rs::TS))]
            #[cfg_attr(feature = "bincode", derive(bincode::Decode, bincode::Encode))]
            pub struct CtxAttacker {
                $(pub $attacker: f32,)*
                $(pub $compact: $compact_ty,)*
                pub ability_levels: AbilityLevels,
                /// Only the bits of [`CtxFlags::ATTACKER`]
                pub flags: CtxFlags,
                /// The map is the same for the whole game, so it comes with the attacker
                pub map: MapMode,
                /// Bonus attack speed ratio, packed into the existing two-byte padding.
                #[cfg_attr(feature = "serde", serde(default))]
                pub bonus_attack_speed_ratio: AttackSpeedRatio,
            }

            /// Part of [`Ctx`] that comes from the target
            #[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
            #[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
            #[cfg_attr(feature = "ts", derive(ts_rs::TS))]
            #[cfg_attr(feature = "bincode", derive(bincode::Decode, bincode::Encode))]
            pub struct CtxTarget {
                $(pub $target: f32,)*
                /// Only the bits of [`CtxFlags::TARGET`]
                pub flags: CtxFlags,
            }

            /// Every input of [`Ctx`] as a plain value: the compact fields as the
            /// numbers they hold, the ability levels apart and the flags as
            /// booleans. [`Self::build`] packs them and derives the multipliers.
            /// Missing fields of its serde form take their [`Self::DEFAULT`], so a
            /// formula can be evaluated with only the fields it reads
            #[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
            #[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize), serde(default))]
            #[cfg_attr(feature = "ts", derive(ts_rs::TS))]
            pub struct CtxFields {
                $(pub $attacker: f32,)*
                $(pub $compact: f32,)*
                $(pub $target: f32,)*
                pub q_level: u8,
                pub w_level: u8,
                pub e_level: u8,
                pub r_level: u8,
                /// Bonus attack speed as a ratio, `0.5` for 50%
                pub bonus_attack_speed_ratio: f32,
                /// Damage type adaptive damage resolves to
                pub adaptive_type: AdaptiveType,
                /// See [`CtxFlags::INFINITY_EDGE`]
                pub infinity_edge: bool,
                /// See [`CtxFlags::STEELCAPS`]
                pub steelcaps: bool,
                /// See [`CtxFlags::RANDUIN`]
                pub randuin: bool,
                /// See [`CtxFlags::ROCKSOLID`]
                pub rocksolid: bool,
                /// What the target is, which some damage caps depend on
                pub target_kind: TargetKind,
                pub map: MapMode,
            }

            impl CtxFields {
                /// Zero everywhere but the level, `1`, and the critical strike
                /// damage, `175`, the base of every champion
                pub const DEFAULT: Self = {
                    let mut fields = Self::ZERO;
                    fields.level = 1.0;
                    fields.crit_damage = 175.0;
                    fields
                };

                const ZERO: Self = Self {
                    $($attacker: 0.0,)*
                    $($compact: 0.0,)*
                    $($target: 0.0,)*
                    q_level: 0,
                    w_level: 0,
                    e_level: 0,
                    r_level: 0,
                    bonus_attack_speed_ratio: 0.0,
                    adaptive_type: AdaptiveType::Physical,
                    infinity_edge: false,
                    steelcaps: false,
                    randuin: false,
                    rocksolid: false,
                    target_kind: TargetKind::Champion,
                    map: MapMode::Default,
                };

                /// The context of these fields, with the multipliers of the
                /// resists alone, as [`Ctx::new`]
                pub const fn build(&self) -> Ctx {
                    let attacker = CtxAttacker {
                        $($attacker: self.$attacker,)*
                        $($compact: <$compact_ty>::new(self.$compact),)*
                        ability_levels: AbilityLevels {
                            q: self.q_level,
                            w: self.w_level,
                            e: self.e_level,
                            r: self.r_level,
                        },
                        flags: CtxFlags::attacker(self.adaptive_type, self.infinity_edge),
                        map: self.map,
                        bonus_attack_speed_ratio: AttackSpeedRatio::new(self.bonus_attack_speed_ratio),
                    };

                    let target = CtxTarget {
                        $($target: self.$target,)*
                        flags: CtxFlags::target(
                            self.steelcaps,
                            self.randuin,
                            self.rocksolid,
                            self.target_kind,
                        ),
                    };

                    Ctx::new(&attacker, &target)
                }
            }

            impl Default for CtxFields {
                fn default() -> Self {
                    Self::DEFAULT
                }
            }

            impl From<CtxFields> for Ctx {
                fn from(fields: CtxFields) -> Self {
                    fields.build()
                }
            }

            impl Ctx {
                /// [`CtxFields::DEFAULT`], built: level `1` and the base critical
                /// strike damage. [`Ctx::default`] is zero everywhere instead, as
                /// the rows of a table start zeroed and read as it
                pub const DEFAULT: Self = CtxFields::DEFAULT.build();
            }

            impl Ctx {
                /// Joins the parts of an attacker and a target
                /// The multipliers are those of the resists alone, see
                /// [`Self::with_multipliers`] for a row's own
                pub const fn new(attacker: &CtxAttacker, target: &CtxTarget) -> Self {
                    let mut ctx = Self {
                        $($attacker: attacker.$attacker,)*
                        $($compact: attacker.$compact,)*
                        $($target: target.$target,)*
                        multipliers: DamageMultipliers::ONE,
                        ability_levels: attacker.ability_levels,
                        flags: attacker.flags.union(target.flags),
                        map: attacker.map,
                        bonus_attack_speed_ratio: attacker.bonus_attack_speed_ratio,
                    };

                    ctx.multipliers = DamageMultipliers {
                        physical: ctx.physical_resist(),
                        magic: ctx.magic_resist(),
                        true_damage: 1.0,
                    };

                    ctx
                }

                pub const fn attacker(&self) -> CtxAttacker {
                    CtxAttacker {
                        $($attacker: self.$attacker,)*
                        $($compact: self.$compact,)*
                        ability_levels: self.ability_levels,
                        flags: self.flags.intersection(CtxFlags::ATTACKER),
                        map: self.map,
                        bonus_attack_speed_ratio: self.bonus_attack_speed_ratio,
                    }
                }

                pub const fn target(&self) -> CtxTarget {
                    CtxTarget {
                        $($target: self.$target,)*
                        flags: self.flags.intersection(CtxFlags::TARGET),
                    }
                }
            }

            impl ::core::fmt::Display for CtxVar {
                fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                    write!(f, "{}", self.as_var())
                }
            }
        }
    };
}

create_eval_struct!(
    attacker {
        ability_power,
        armor,
        armor_penetration_flat,
        attack_damage,
        attack_speed,
        base_ad,
        base_armor,
        base_attack_speed,
        base_health,
        base_magic_resist,
        base_mana,
        bonus_move_speed,
        current_health,
        current_mana,
        level,
        magic_penetration_flat,
        magic_resist,
        max_health,
        max_mana,
        stacks,
    }
    compact {
        armor_penetration_percent: Percent,
        crit_chance: Percent,
        crit_damage: CritDamage,
        magic_penetration_percent: Percent,
    }
    target {
        enemy_armor,
        enemy_bonus_health,
        enemy_current_health,
        enemy_magic_resist,
        enemy_max_health,
    }
    methods {
        adaptive_damage,
        bonus_ad,
        bonus_armor,
        bonus_attack_speed,
        bonus_health,
        bonus_magic_resist,
        bonus_mana,
        e_level,
        enemy_missing_health_flat,
        life_steal,
        magic_multiplier,
        missing_health_ratio,
        physical_multiplier,
        q_level,
        r_level,
        randuin_effect,
        rocksolid_effect,
        steelcaps_effect,
        unknown,
        w_level,
        bonus_attack_speed_ratio,
        true_multiplier,
        infinity_edge,
    }
);

/// Multiplier of each damage type on one row of a table, everything but the
/// global multiplier and the ability ones: resists, items, runes and the enemy's
/// reductions. Formulas of [`DamageType::Mixed`] values multiply each part by
/// its own, since a single multiplier can't fit them
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Decode, bincode::Encode))]
pub struct DamageMultipliers {
    pub physical: f32,
    pub magic: f32,
    pub true_damage: f32,
}

impl DamageMultipliers {
    pub const ONE: Self = Self {
        physical: 1.0,
        magic: 1.0,
        true_damage: 1.0,
    };
}

impl Default for DamageMultipliers {
    fn default() -> Self {
        Self::ONE
    }
}

/// Booleans and the adaptive type behind the multipliers of [`Ctx`], packed
/// so that the context fits in two cache lines
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Decode, bincode::Encode))]
pub struct CtxFlags(u8);

/// Bits of [`CtxFlags`], 7 of 8 used:
///
/// | Bit | Flag | Side |
/// |---|---|---|
/// | 0 | [`CtxFlags::STEELCAPS`] | target |
/// | 1 | [`CtxFlags::RANDUIN`] | target |
/// | 2 | [`CtxFlags::ROCKSOLID`] | target |
/// | 3 | free | |
/// | 4 | [`CtxFlags::MAGIC_ADAPTIVE`] | attacker |
/// | 5 | [`CtxFlags::INFINITY_EDGE`] | attacker |
/// | 6, 7 | [`CtxFlags::target_kind`] | target |
impl CtxFlags {
    /// The enemy owns Plated Steelcaps or Armored Advance
    pub const STEELCAPS: u8 = 1 << 0;
    /// The enemy owns Randuin's Omen
    pub const RANDUIN: u8 = 1 << 1;
    /// The enemy owns an item with the Rocksolid passive
    pub const ROCKSOLID: u8 = 1 << 2;
    /// Adaptive damage is magic rather than physical
    pub const MAGIC_ADAPTIVE: u8 = 1 << 4;
    /// The attacker owns Infinity Edge, see [`Ctx::infinity_edge`]
    pub const INFINITY_EDGE: u8 = 1 << 5;
    /// First bit of the target's [`TargetKind`], stored as its discriminant
    const TARGET_KIND_SHIFT: u32 = 6;

    const fn bit(set: bool, flag: u8) -> u8 {
        if set { flag } else { 0 }
    }

    /// Bits of the attacker's state
    pub const fn attacker(adaptive_type: AdaptiveType, infinity_edge: bool) -> Self {
        Self(
            Self::bit(
                matches!(adaptive_type, AdaptiveType::Magic),
                Self::MAGIC_ADAPTIVE,
            ) | Self::bit(infinity_edge, Self::INFINITY_EDGE),
        )
    }

    /// Bits of the target
    pub const fn target(
        steelcaps: bool,
        randuin: bool,
        rocksolid: bool,
        target_kind: TargetKind,
    ) -> Self {
        Self(
            Self::bit(steelcaps, Self::STEELCAPS)
                | Self::bit(randuin, Self::RANDUIN)
                | Self::bit(rocksolid, Self::ROCKSOLID)
                | (target_kind as u8) << Self::TARGET_KIND_SHIFT,
        )
    }

    /// Bits that come from the attacker's state
    pub const ATTACKER: Self = Self(Self::MAGIC_ADAPTIVE | Self::INFINITY_EDGE);
    /// Bits that come from the target
    pub const TARGET: Self = Self::target(true, true, true, TargetKind::EpicMonster);

    /// What the target is
    pub const fn target_kind(&self) -> TargetKind {
        match self.0 >> Self::TARGET_KIND_SHIFT {
            0 => TargetKind::Champion,
            1 => TargetKind::Minion,
            2 => TargetKind::Monster,
            _ => TargetKind::EpicMonster,
        }
    }

    pub const fn contains(&self, flag: u8) -> bool {
        self.0 & flag != 0
    }

    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub const fn intersection(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
}

/// What the target of a [`Ctx`] is. The first variant is zero, so a zeroed context
/// is against a champion. [`CtxFlags`] stores it in 2 bits, so it can't grow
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
    strum::IntoStaticStr,
)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Decode, bincode::Encode))]
#[repr(u8)]
pub enum TargetKind {
    #[default]
    Champion,
    /// Also the Rift Herald once summoned, which isn't a monster
    Minion,
    /// Every monster that isn't epic
    Monster,
    /// Dragons, Voidgrubs, the Rift Herald, Atakhan and Baron Nashor
    EpicMonster,
}

impl TargetKind {
    /// Whether resists below zero raise the damage, as for a super minion's magic
    /// resist
    pub const fn accepts_negative_resists(self) -> bool {
        !matches!(self, Self::Champion)
    }
}

/// Declares [`TargetGroup`], and for each group its two methods of [`Ctx`]
macro_rules! decl_target_groups {
    ($($(#[$doc:meta])* $Group:ident, $cap:ident, $against:ident, $($kind:ident)|+;)*) => {
        /// Targets that a damage cap or a bonus applies to, as "capped at 100 against
        /// minions and monsters". Formulas write each one as methods of [`Ctx`]
        #[derive(Clone, Copy, Debug, Eq, PartialEq, strum::EnumIter, strum::FromRepr)]
        #[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
        #[repr(u8)]
        pub enum TargetGroup {
            $($(#[$doc])* $Group,)*
        }

        impl TargetGroup {
            /// The targets of the group
            pub const fn kinds(self) -> &'static [TargetKind] {
                match self {
                    $(Self::$Group => &[$(TargetKind::$kind),+],)*
                }
            }

            pub const fn contains(self, target_kind: TargetKind) -> bool {
                match self {
                    $(Self::$Group => matches!(target_kind, $(TargetKind::$kind)|+),)*
                }
            }

            /// Method of [`Ctx`] that gives a cap against these targets
            pub const fn cap_method(self) -> &'static str {
                match self {
                    $(Self::$Group => stringify!($cap),)*
                }
            }

            /// Method of [`Ctx`] that gives a value against these targets, and another
            /// one against the rest
            pub const fn against_method(self) -> &'static str {
                match self {
                    $(Self::$Group => stringify!($against),)*
                }
            }

            /// The group of a method of [`Ctx`], see [`Self::cap_method`]
            pub fn from_cap(method: &str) -> Option<Self> {
                <Self as strum::IntoEnumIterator>::iter()
                    .find(|targets| targets.cap_method() == method)
            }

            /// The group of a method of [`Ctx`], see [`Self::against_method`]
            pub fn from_against(method: &str) -> Option<Self> {
                <Self as strum::IntoEnumIterator>::iter()
                    .find(|targets| targets.against_method() == method)
            }
        }

        impl Ctx {
            $(
                #[doc = concat!(
                    "`cap` against [`TargetGroup::", stringify!($Group), "`] and no limit \
                     against the others, as `(damage).min(ctx.", stringify!($cap), "(100.0))`"
                )]
                pub const fn $cap(&self, cap: f32) -> f32 {
                    self.$against(cap, f32::INFINITY)
                }

                #[doc = concat!(
                    "`value` against [`TargetGroup::", stringify!($Group), "`] and `other` \
                     against the others: `* ctx.", stringify!($against), "(1.5, 1.0)` is a \
                     multiplier, and `+ ctx.", stringify!($against), "(50.0, 0.0)` a flat bonus"
                )]
                pub const fn $against(&self, value: f32, other: f32) -> f32 {
                    match TargetGroup::$Group.contains(self.flags.target_kind()) {
                        true => value,
                        false => other,
                    }
                }
            )*
        }
    };
}

decl_target_groups! {
    /// Minions and monsters
    NonChampions,
        non_champion_cap,
        against_non_champions,
        Minion | Monster | EpicMonster;
    /// Monsters, epic or not
    Monsters,
        monster_cap,
        against_monsters,
        Monster | EpicMonster;
    Minions,
        minion_cap,
        against_minions,
        Minion;
    EpicMonsters,
        epic_monster_cap,
        against_epic_monsters,
        EpicMonster;
    /// Monsters that are not epic
    NonEpicMonsters,
        non_epic_monster_cap,
        against_non_epic_monsters,
        Monster;
    /// Every target but champions and epic monsters
    MinionsAndNonEpics,
        minion_and_non_epic_cap,
        against_minions_and_non_epics,
        Minion | Monster;
}

/// Resist left after penetration and the damage multiplier it grants
#[derive(Copy, Clone, Debug, Default, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Decode, bincode::Encode))]
pub struct ResistValue {
    pub real: f32,
    pub modifier: f32,
}

impl ResistValue {
    /// Returns the real resistence value in a struct [`ResistValue`], after the
    /// percentage and flat penetration values. Penetration only lowers a positive
    /// resistance, down to `0.0`. A resistance that is already negative, as a
    /// super minion's `-30` magic resist, is kept when `accept_negatives` is set
    /// and amplifies the damage, see [`Self::modifier_of`]. Otherwise it reads as
    /// `0.0`
    ///
    /// `percent_pen` is in the range `[0.0, 100.0]`
    pub const fn new(percent_pen: f32, flat_pen: f32, resist: f32, accept_negatives: bool) -> Self {
        let real = if resist > 0.0 {
            ((1.0 - percent_pen / 100.0) * resist - flat_pen).max(0.0)
        } else if accept_negatives {
            resist
        } else {
            0.0
        };

        Self {
            real,
            modifier: Self::modifier_of(real),
        }
    }

    /// Damage multiplier of a resistance: `100 / (100 + resist)`, or
    /// `2 - 100 / (100 - resist)` when it is negative
    pub const fn modifier_of(resist: f32) -> f32 {
        if resist >= 0.0 {
            100.0 / (100.0 + resist)
        } else {
            // Almost never reached, only when we're dealing
            // with Super Troop (-30 magic resist). There are very few
            // cases in which a regular champion can have negative resists
            core::hint::cold_path();
            2.0 - 100.0 / (100.0 - resist)
        }
    }
}

impl Ctx {
    // These are checked against the values extracted from the wiki in
    // `math::libgen::check`, so the build fails if the wiki changes them

    /// Item Plated Steelcaps gives 10% damage reduction for basic attacks
    pub const STEEL_CAPS_PROTECTION: f32 = 0.9;

    /// Plated Steelcaps gives 14% damage reduction in Arena
    pub const STEEL_CAPS_PROTECTION_ARENA: f32 = 0.86;

    /// Item Randuin's Omen gives 30% damage reduction against critical hits
    pub const RANDUIN_CRIT_PROTECTION: f32 = 0.7;

    /// Items with Rock Solid passive give up to 20% damage reduction
    pub const ROCKSOLID_PROTECTION: f32 = 0.8;

    /// Rock Solid reduces each basic attack by this much, up to
    /// [`Self::ROCKSOLID_PROTECTION`]
    pub const ROCKSOLID_FLAT_REDUCTION: f32 = 15.0;

    /// `1.0` when the attacker owns Infinity Edge, else `0.0`, for the formulas
    /// whose critical strikes it increases, as Garen's E
    pub const fn infinity_edge(&self) -> f32 {
        self.flags.contains(CtxFlags::INFINITY_EDGE) as u8 as f32
    }

    const fn select(&self, flag: u8, value: f32) -> f32 {
        if self.flags.contains(flag) {
            value
        } else {
            1.0
        }
    }

    /// [`Self::STEEL_CAPS_PROTECTION`] on the map of `mode`, as Arena changes it
    pub const fn steel_caps_protection(mode: MapMode) -> f32 {
        match mode {
            MapMode::Arena => {
                core::hint::cold_path();
                Self::STEEL_CAPS_PROTECTION_ARENA
            }
            _ => Self::STEEL_CAPS_PROTECTION,
        }
    }

    pub const fn steelcaps_effect(&self) -> f32 {
        self.select(CtxFlags::STEELCAPS, Self::steel_caps_protection(self.map))
    }

    pub const fn randuin_effect(&self) -> f32 {
        self.select(CtxFlags::RANDUIN, Self::RANDUIN_CRIT_PROTECTION)
    }

    pub const fn rocksolid_effect(&self) -> f32 {
        self.select(CtxFlags::ROCKSOLID, Self::ROCKSOLID_PROTECTION)
    }

    /// Post-mitigation damage of one basic attack, or a critical strike if `crit`,
    /// after the target's items: Plated Steelcaps on every attack, Randuin's Omen
    /// on critical strikes, then Rock Solid. Rock Solid reduces by
    /// [`Self::ROCKSOLID_FLAT_REDUCTION`], but by no more than 20%, after the other
    /// modifiers and once per cast instance, so `damage` is the whole attack
    pub const fn attack_taken(&self, damage: f32, crit: bool) -> f32 {
        let mut damage = damage * self.steelcaps_effect();

        if crit {
            damage *= self.randuin_effect();
        }

        match self.flags.contains(CtxFlags::ROCKSOLID) {
            // Only Warden's Mail has Rock Solid, rarely built and lost once it
            // upgrades into Frozen Heart or Randuin's Omen
            true => {
                core::hint::cold_path();
                (damage - Self::ROCKSOLID_FLAT_REDUCTION).max(damage * Self::ROCKSOLID_PROTECTION)
            }
            false => damage,
        }
    }

    /// Every multiplier of physical damage on this row: the enemy's armor, items,
    /// runes and the enemy's damage reductions. Parts of a [`DamageType::Mixed`]
    /// value multiply by it, see [`DamageMultipliers`]
    pub const fn physical_multiplier(&self) -> f32 {
        self.multipliers.physical
    }

    /// Every multiplier of magic damage on this row, see [`Self::physical_multiplier`]
    pub const fn magic_multiplier(&self) -> f32 {
        self.multipliers.magic
    }

    /// Every multiplier of true damage on this row, see [`Self::physical_multiplier`]
    pub const fn true_multiplier(&self) -> f32 {
        self.multipliers.true_damage
    }

    /// This context with the multipliers of a row
    pub const fn with_multipliers(mut self, multipliers: DamageMultipliers) -> Self {
        self.multipliers = multipliers;
        self
    }

    /// Multiplier of physical damage after the enemy's armor alone. Penetration
    /// is clamped as in the shred the enemy's resists were computed with
    pub const fn physical_resist(&self) -> f32 {
        ResistValue::new(
            self.armor_penetration_percent().clamp(0.0, 100.0),
            self.armor_penetration_flat,
            self.enemy_armor,
            self.flags.target_kind().accepts_negative_resists(),
        )
        .modifier
    }

    /// Multiplier of magic damage after the enemy's magic resist alone
    pub const fn magic_resist(&self) -> f32 {
        ResistValue::new(
            self.magic_penetration_percent().clamp(0.0, 100.0),
            self.magic_penetration_flat,
            self.enemy_magic_resist,
            self.flags.target_kind().accepts_negative_resists(),
        )
        .modifier
    }

    /// Multiplier of the damage type the adaptive damage resolves to
    pub const fn adaptive_damage(&self) -> f32 {
        match self.flags.contains(CtxFlags::MAGIC_ADAPTIVE) {
            true => self.magic_multiplier(),
            false => self.physical_multiplier(),
        }
    }

    /// Life steal is not modeled, so its scalings evaluate to zero
    pub const fn life_steal(&self) -> f32 {
        0.0
    }

    pub const fn bonus_ad(&self) -> f32 {
        self.attack_damage - self.base_ad
    }

    pub const fn bonus_armor(&self) -> f32 {
        self.armor - self.base_armor
    }

    pub const fn bonus_attack_speed(&self) -> f32 {
        self.attack_speed - self.base_attack_speed
    }

    /// Bonus attack speed as a ratio, independent of absolute attacks per second.
    pub const fn bonus_attack_speed_ratio(&self) -> f32 {
        self.bonus_attack_speed_ratio.get()
    }

    pub const fn bonus_health(&self) -> f32 {
        self.max_health - self.base_health
    }

    pub const fn bonus_magic_resist(&self) -> f32 {
        self.magic_resist - self.base_magic_resist
    }

    pub const fn bonus_mana(&self) -> f32 {
        self.max_mana - self.base_mana
    }

    pub const fn q_level(&self) -> f32 {
        self.ability_levels.q as f32
    }

    pub const fn w_level(&self) -> f32 {
        self.ability_levels.w as f32
    }

    pub const fn e_level(&self) -> f32 {
        self.ability_levels.e as f32
    }

    pub const fn r_level(&self) -> f32 {
        self.ability_levels.r as f32
    }

    /// Variables that the wiki parser could not identify, always zero
    pub const fn unknown(&self) -> f32 {
        0.0
    }

    /// Health the enemy is missing, as an amount rather than a ratio
    pub const fn enemy_missing_health_flat(&self) -> f32 {
        (self.enemy_max_health - self.enemy_current_health).max(0.0)
    }

    /// Ratio of the maximum health that is missing, from `0.0` at full health
    /// to `1.0` at zero health. The maximum health is at least `1.0` to avoid
    /// division by zero
    pub const fn missing_health_ratio(&self) -> f32 {
        (1.0 - self.current_health / self.max_health.max(1.0)).clamp(0.0, 1.0)
    }
}

impl CtxVar {
    pub const SKIP: usize = Self::SteelcapsEffect as usize + 1;

    pub const ENEMY_VARS: [Self; 5] = [
        CtxVar::EnemyArmor,
        CtxVar::EnemyBonusHealth,
        CtxVar::EnemyCurrentHealth,
        CtxVar::EnemyMagicResist,
        CtxVar::EnemyMaxHealth,
    ];
}

impl CtxVar {
    /// The fields of [`CtxFields`] a formula reading this variable needs: its
    /// own, or those a method derives it from, as `attack_damage` and `base_ad`
    /// for [`CtxVar::BonusAd`]. Multipliers, item effects and flags need none:
    /// their defaults are a valid context
    pub const fn fields(&self) -> &'static [&'static str] {
        match self {
            Self::BonusAd => &["attack_damage", "base_ad"],
            Self::BonusArmor => &["armor", "base_armor"],
            Self::BonusAttackSpeed => &["attack_speed", "base_attack_speed"],
            Self::BonusHealth => &["max_health", "base_health"],
            Self::BonusMagicResist => &["magic_resist", "base_magic_resist"],
            Self::BonusMana => &["max_mana", "base_mana"],
            Self::BonusAttackSpeedRatio => &["bonus_attack_speed_ratio"],
            Self::QLevel => &["q_level"],
            Self::WLevel => &["w_level"],
            Self::ELevel => &["e_level"],
            Self::RLevel => &["r_level"],
            Self::EnemyMissingHealthFlat => &["enemy_max_health", "enemy_current_health"],
            Self::MissingHealthRatio => &["current_health", "max_health"],
            Self::AdaptiveDamage
            | Self::PhysicalMultiplier
            | Self::MagicMultiplier
            | Self::TrueMultiplier
            | Self::SteelcapsEffect
            | Self::RanduinEffect
            | Self::RocksolidEffect
            | Self::InfinityEdge
            | Self::LifeSteal
            | Self::Unknown => &[],
            _ => self.stored_field(),
        }
    }
}
