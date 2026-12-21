use crate::{ChampionId, ItemId, RuneId};
use strum::EnumCount;

pub use const_sized_bit_set::{self, prelude::BitSetArray};

pub(crate) const fn max_usize(a: usize, b: usize) -> usize {
    if a > b { a } else { b }
}

#[cfg(feature = "client-data")]
pub(crate) const fn bitset_size<const N: usize>(array: [usize; N]) -> usize {
    let mut i = 0;
    let mut max = 0;

    while i < N {
        max = max_usize(max, array[i]);
        i += 1;
    }

    sizeof_bitset(max)
}

pub const fn sizeof_bitset(n: usize) -> usize {
    n.div_ceil(64)
}

pub const BITSET_SIZE: usize =
    max_usize(ChampionId::COUNT, max_usize(ItemId::COUNT, RuneId::COUNT));

pub type BitSet = BitSetArray<{ sizeof_bitset(BITSET_SIZE) }>;

#[cfg(feature = "client-data")]
pub const BITSET_EXC_SIZE: usize = {
    let ie = max_usize(
        bitset_size(crate::bitset!(ItemId::ALLY_EXCEPTIONS => [usize])),
        bitset_size(crate::bitset!(ItemId::ENEMY_EXCEPTIONS => [usize])),
    );

    let re = bitset_size(crate::bitset!(RuneId::EXCEPTIONS => [usize]));

    max_usize(ie, re)
};

#[cfg(feature = "client-data")]
pub type BitSetExc = BitSetArray<{ BITSET_EXC_SIZE }>;

#[cfg(feature = "client-data")]
pub(crate) const fn make_bitset<const N: usize, const L: usize>(
    values: [u32; L],
) -> BitSetArray<N> {
    let mut array = BitSetArray::EMPTY;
    let mut i = 0;

    while i < L {
        array.insert_const(values[i]);
        i += 1;
    }

    array
}

/// Bit sets of ids at compile time, used by the generated data
#[doc(hidden)]
#[macro_export]
macro_rules! bitset {
    ($array:expr => [$ty:ty]) => {
        const {
            const LEN: usize = $array.len();
            let mut array = [0 as $ty; LEN];
            let mut i = 0;

            while i < LEN {
                array[i] = $array[i] as $ty;
                i += 1;
            }

            array
        }
    };
    ($array:expr) => {
        const {
            let cast = $crate::bitset!($array => [u32]);
            $crate::bitset::make_bitset(cast)
        }
    };
}
