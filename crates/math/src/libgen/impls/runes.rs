#[cfg(feature = "engine")]
use {
    crate::{
        libgen::{Closure, DamageFns},
        runes_code::rune_const_eval,
    },
    types::{AttackType, Ctx},
};

#[cfg(feature = "client-data")]
use crate::{bitset, bitset::*};

use {
    crate::RuneId,
    types::{DamageType, TypeMetadata},
};

impl RuneId {
    /// Number of runes whose formula reads their own stacks, see [`Self::STACKED_IDS`]
    pub const L_STACKED: usize = Self::STACKED_IDS.len();

    /// Position of this rune in [`Self::STACKED_IDS`], `None` if its formula does
    /// not read stacks
    pub(crate) const fn stacked_index(&self) -> Option<usize> {
        let mut i = 0;

        while i < Self::L_STACKED {
            if Self::STACKED_IDS[i] as u16 == *self as u16 {
                return Some(i);
            }

            i += 1;
        }

        None
    }

    pub const fn riot_id(&self) -> u32 {
        self.data().riot_id
    }

    /// Its minimum and maximum damage
    #[cfg(feature = "engine")]
    pub const fn closures(&self, attack_type: AttackType) -> &'static [Closure; 2] {
        match self.data().damage {
            Some(damage) => damage.of(attack_type),
            None => &DamageFns::ZERO,
        }
    }

    pub const fn metadata(&self) -> TypeMetadata<Self> {
        self.data().metadata
    }

    pub const fn damage_type(&self) -> DamageType {
        self.metadata().damage_type
    }

    #[cfg(feature = "engine")]
    pub const fn eval(&self, ctx: &Ctx, attack_type: AttackType) -> [f32; 2] {
        rune_const_eval(*self, ctx, attack_type)
    }

    pub const fn deals_damage(&self) -> bool {
        Self::DAMAGING.contains_const(*self as u32)
    }

    pub const fn deals_max_damage(&self) -> bool {
        Self::MAX_DAMAGING.contains_const(*self as u32)
    }

    /// Runes of the current player that need stacks, or a condition to be met, see
    /// [`ValueException`](crate::model::ValueException)
    #[cfg(feature = "client-data")]
    pub const EXCEPTIONS: [Self; 15] = [
        Self::AbsorbLife,
        Self::Conqueror,
        Self::DeepWard,
        Self::EyeballCollection,
        Self::GhostPoro,
        Self::GrislyMementos,
        Self::GatheringStorm,
        Self::GraspOfTheUndying,
        Self::LethalTempo,
        Self::LegendAlacrity,
        Self::LegendBloodline,
        Self::LegendHaste,
        Self::ManaflowBand,
        Self::PressTheAttack,
        Self::ZombieWard,
    ];

    #[cfg(feature = "identifiers")]
    pub const fn identifiers(&self) -> &'static [types::CtxVar] {
        self.data().identifiers
    }

    #[cfg(feature = "client-data")]
    pub const fn exceptions() -> BitSetExc {
        bitset!(RuneId::EXCEPTIONS)
    }
}
