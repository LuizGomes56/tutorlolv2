use {
    crate::{
        Champion, ChampionId, EntityId, Item, ItemId, Rune, RuneId, bitset::BitSet,
        model::ValueException,
    },
    core::{
        any::Any,
        fmt::{Debug, Display},
        str::FromStr,
    },
    types::{DamageType, EntityKind, Position, TypeMetadata},
};

#[cfg(feature = "engine")]
use {crate::Closure, types::AttackType};

macro_rules! impl_methods {
    ($($stru:ident => $repr:ty),+$(,)*) => {
        pastey::paste! {
            $(
                impl Default for $stru {
                    fn default() -> Self {
                        Self::default()
                    }
                }

                impl Display for $stru {
                    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                        write!(f, "{}", self.name())
                    }
                }

                impl FromStr for $stru {
                    type Err = ();

                    fn from_str(s: &str) -> Result<Self, Self::Err> {
                        Self::from_name(s).ok_or(())
                    }
                }

                impl TryFrom<u16> for $stru {
                    type Error = ();

                    fn try_from(value: u16) -> Result<Self, Self::Error> {
                        Self::from_repr(value as _).ok_or(())
                    }
                }

                impl $stru {
                    pub const DATA: &[&[<$stru:replace("Id", "")>]] =
                        &$crate::[<$stru:replace("Id", "s"):lower _code>]
                        ::[<$stru:replace("Id", "S"):upper _DATA>];

                    pub const fn default() -> Self {
                        const { Self::from_repr(0).unwrap() }
                    }

                    pub const fn data(&self) -> &'static [<$stru:replace("Id", "")>] {
                        Self::DATA[self.index()]
                    }

                    pub const fn name(&self) -> &'static str {
                        self.data().name
                    }

                    pub const fn index(&self) -> usize {
                        *self as _
                    }
                }

                impl Sealed for $stru {}

                impl CastId for $stru {
                    const KIND: EntityKind = EntityKind::[<$stru:replace("Id", "")>];

                    fn entity(&self) -> EntityId {
                        EntityId::[<$stru:replace("Id", "")>](*self)
                    }

                    fn name(&self) -> &'static str {
                        self.name()
                    }

                    fn debug(&self) -> &'static str {
                        <Self as strum::VariantNames>::VARIANTS[self.index()]
                    }

                    fn index(&self) -> usize {
                        self.index()
                    }
                }
            )+
        }
    };
}

impl_methods!(
    ChampionId => u8,
    ItemId => u16,
    RuneId => u8
);

trait Sealed {}

#[allow(private_bounds)]
pub trait CastId
where
    Self: Any + Copy + Debug + Default + Sealed + Sized + TryFrom<u16> + 'static,
{
    const KIND: EntityKind;

    fn entity(&self) -> EntityId;
    fn name(&self) -> &'static str;
    fn index(&self) -> usize;
    fn debug(&self) -> &'static str;

    #[cfg(feature = "formula-docs")]
    fn render_global(&self) -> crate::formula_docs::MayFail<alloc::string::String> {
        match self.entity() {
            EntityId::Champion(v) => v.render_global(),
            EntityId::Item(v) => v.render_global(),
            EntityId::Rune(v) => v.render_global(),
        }
    }

    #[cfg(feature = "formula-docs")]
    fn render_global_markup<M: codec::Markup>(&self) -> crate::formula_docs::MayFail<M> {
        match self.entity() {
            EntityId::Champion(v) => v.render_global_markup(),
            EntityId::Item(v) => v.render_global_markup(),
            EntityId::Rune(v) => v.render_global_markup(),
        }
    }

    fn is_champion(&self) -> bool {
        self.entity().is_champion()
    }

    fn is_item(&self) -> bool {
        self.entity().is_item()
    }

    fn is_rune(&self) -> bool {
        self.entity().is_rune()
    }
}

pub trait ValueId: CastId {
    const DAMAGING: &BitSet;

    fn riot_id(&self) -> u32;
    fn metadata(&self) -> TypeMetadata<Self>;
    #[cfg(feature = "engine")]
    fn closures(&self, attack_type: AttackType) -> &'static [Closure; 2];
    fn pack_exc(&self, v: u32) -> ValueException;
    fn recommendations(champion_id: ChampionId, position: Position) -> &'static [Self];

    #[cfg(feature = "client-data")]
    fn exceptions(ally: bool) -> crate::bitset::BitSetExc;

    #[cfg(feature = "client-data")]
    fn identifiers(&self) -> &'static [types::CtxVar];

    #[cfg(feature = "formula-docs")]
    fn render_fn(&self) -> crate::formula_docs::MayFail<alloc::string::String>;

    #[cfg(feature = "formula-docs")]
    fn render_fn_markup<M: codec::Markup>(&self) -> crate::formula_docs::MayFail<M>;

    fn damage_type(&self) -> DamageType {
        self.metadata().damage_type
    }
}

impl ValueId for ItemId {
    const DAMAGING: &BitSet = &Self::DAMAGING;

    #[cfg(feature = "formula-docs")]
    fn render_fn(&self) -> crate::formula_docs::MayFail<alloc::string::String> {
        self.render_fn()
    }

    #[cfg(feature = "formula-docs")]
    fn render_fn_markup<M: codec::Markup>(&self) -> crate::formula_docs::MayFail<M> {
        self.render_fn_markup()
    }

    #[cfg(feature = "client-data")]
    fn exceptions(ally: bool) -> crate::bitset::BitSetExc {
        ItemId::exceptions(ally)
    }

    #[cfg(feature = "client-data")]
    fn identifiers(&self) -> &'static [types::CtxVar] {
        self.identifiers()
    }

    fn riot_id(&self) -> u32 {
        self.riot_id()
    }

    fn pack_exc(&self, v: u32) -> ValueException {
        ValueException::pack_item_id(*self, v)
    }

    fn recommendations(champion_id: ChampionId, position: Position) -> &'static [Self] {
        champion_id.recommended_items(position)
    }

    fn metadata(&self) -> TypeMetadata<Self> {
        self.metadata()
    }

    #[cfg(feature = "engine")]
    fn closures(&self, attack_type: AttackType) -> &'static [Closure; 2] {
        self.closures(attack_type)
    }
}

impl ValueId for RuneId {
    const DAMAGING: &BitSet = &Self::DAMAGING;

    #[cfg(feature = "formula-docs")]
    fn render_fn(&self) -> crate::formula_docs::MayFail<alloc::string::String> {
        self.render_fn()
    }

    #[cfg(feature = "formula-docs")]
    fn render_fn_markup<M: codec::Markup>(&self) -> crate::formula_docs::MayFail<M> {
        self.render_fn_markup()
    }

    #[cfg(feature = "client-data")]
    fn exceptions(_: bool) -> crate::bitset::BitSetExc {
        RuneId::exceptions()
    }

    #[cfg(feature = "client-data")]
    fn identifiers(&self) -> &'static [types::CtxVar] {
        self.identifiers()
    }

    fn riot_id(&self) -> u32 {
        self.riot_id()
    }

    fn pack_exc(&self, v: u32) -> ValueException {
        ValueException::pack_rune_id(*self, v)
    }

    fn recommendations(champion_id: ChampionId, position: Position) -> &'static [Self] {
        champion_id.recommended_runes(position)
    }

    fn metadata(&self) -> TypeMetadata<Self> {
        self.metadata()
    }

    #[cfg(feature = "engine")]
    fn closures(&self, attack_type: AttackType) -> &'static [Closure; 2] {
        self.closures(attack_type)
    }
}
