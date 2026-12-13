//! Generates the gold value of each stat from the wiki's gold value module.

use crate::MayFail;
use quote::{format_ident, quote};
use strum::IntoEnumIterator;
use types::StatName;
use wiki::gold_value::GoldValues;

pub fn gold_value_code(data: &GoldValues) -> MayFail<String> {
    let price = |stat| data.0.get(&stat).copied().unwrap_or(0.0);

    // The only stat priced here: adaptive force gives ability power, or 60% as much
    // attack damage, so it is worth the average of both
    let adaptive_force =
        (price(StatName::AbilityPower) + 0.6 * price(StatName::AttackDamage)) / 2.0;

    // Every stat has an arm: the ones the module doesn't price are worth nothing
    let arms = StatName::iter().map(|stat| {
        let variant = format_ident!("{stat:?}");
        let value = match stat {
            StatName::AdaptiveForce => adaptive_force,
            _ => price(stat),
        } as f32;

        quote! { types::StatName::#variant => #value }
    });

    Ok(quote! {
        /// Gold value of one point of `stat`, from the wiki's `Module:Gold_value/data`:
        /// the price of the stat on the cheapest item that gives only it. Adaptive
        /// force is the average of ability power and 60% of attack damage. Other
        /// stats it doesn't price are worth `0.0`
        pub const fn stat_gold_value(stat: types::StatName) -> f32 {
            match stat {
                #(#arms,)*
            }
        }
    }
    .to_string())
}
