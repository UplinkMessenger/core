//! Price planning only. A live checkout must independently authenticate the
//! pinned Pyth MON/USD feed and enforce its rate, age and payment on chain.
//! In particular the portfolio's much older display quote is not sufficient.
use crate::money::amount::Amount;

const WEI: u64 = 1_000_000_000_000_000_000;
const MAX_AGE: i64 = 60;
const VALID_FOR: i64 = 120;
const MAX_MON: u64 = 1_000;
// The proposed username price of 5,000 SDUST at 2,000 SDUST/USDC
// corresponds to a fixed USD 2.50 target in this feed's 1e-8 USD units.
const TARGET: u64 = 250_000_000;

#[derive(Debug, PartialEq)]
pub(crate) struct NameTarget {
    pub base_wei: Amount,
    pub supplement_wei: Amount,
    pub total_wei: Amount,
    pub valid_until: i64,
}

/// The spot midpoint is used without adding the confidence width to
/// the charge. Read the feed within 60 seconds, then hold the quote for
/// 120 seconds from issuance. Only Unix seconds through year 9999 are accepted.
pub(crate) fn quote(price: i64, confidence: u64, exponent: i32, published: i64, now: i64) -> Option<NameTarget> {
    let price = u64::try_from(price).ok()?;
    let observed_until = published.checked_add(MAX_AGE)?;
    let valid_until = now.checked_add(VALID_FOR)?;
    if exponent != -8
        || price == 0
        || confidence > price / 100
        || published <= 0
        || !(published..=observed_until).contains(&now)
        || valid_until > 253_402_300_799
    {
        return None;
    }
    // The base is included in the target. Only the excess is rounded up
    // to the nearest wei. Do not clamp an out-of-bounds quote to the cap.
    let base_wei = Amount::from(WEI);
    let difference = TARGET.saturating_sub(price);
    let (extra, remainder) = base_wei.times(difference.into())?.split(price);
    let supplement_wei = extra.plus(u64::from(remainder != 0).into())?;
    let total_wei = base_wei.plus(supplement_wei)?;
    if total_wei > base_wei.times(MAX_MON.into())? {
        return None;
    }
    Some(NameTarget { base_wei, supplement_wei, total_wei, valid_until })
}

#[cfg(test)]
mod tests {
    use super::*;
    const PUBLISHED: i64 = 1_798_651_661;

    #[test]
    fn observed_midpoint_has_one_included_base_and_ceil_to_one_wei() {
        let usd = crate::money::stardust::sale::stardust_sale_preview("2.50", 2_000).unwrap();
        assert_eq!(usd.stardust, 5000);
        assert_eq!(usd.units.parse::<u64>().unwrap() * 100, TARGET);
        let result = quote(942681, 222, -8, PUBLISHED, PUBLISHED + 3).unwrap();
        assert_eq!(result.base_wei.digits(), "1000000000000000000");
        assert_eq!(result.supplement_wei.digits(), "264201059531273039343");
        assert_eq!(result.total_wei.digits(), "265201059531273039343");
        assert_eq!(result.valid_until, PUBLISHED + 3 + 120);
        assert_eq!(result.base_wei.plus(result.supplement_wei).unwrap(), result.total_wei);
        let target = u128::from(WEI) * u128::from(TARGET);
        let total: u128 = result.total_wei.digits().parse().unwrap();
        assert!((total - 1) * 942681 < target && total * 942681 >= target);
    }

    #[test]
    fn exact_price_minimum_and_safety_ceiling() {
        let at = |price| quote(price, 1, -8, PUBLISHED, PUBLISHED);
        for price in [250_000_000, 400_000_000] {
            let minimum = at(price).unwrap();
            assert_eq!(minimum.total_wei, Amount::from(WEI));
            assert!(minimum.supplement_wei.is_zero());
        }
        assert_eq!(at(100_000_000).unwrap().total_wei.digits(), "2500000000000000000");
        assert_eq!(at(250_000).unwrap().total_wei.digits(), "1000000000000000000000");
        assert!(at(249_999).is_none());
    }

    #[test]
    fn stale_future_unreliable_or_malformed_observations_cannot_set_a_price() {
        assert_eq!(quote(942681, 222, -8, PUBLISHED, PUBLISHED + 60).unwrap().valid_until, PUBLISHED + 180);
        assert!(quote(942681, 222, -8, PUBLISHED * 1000, PUBLISHED * 1000).is_none());
        assert!(quote(942681, 222, -8, PUBLISHED, PUBLISHED + 61).is_none());
        assert!(quote(942681, 222, -8, PUBLISHED, PUBLISHED - 1).is_none());
        assert!(quote(942681, 222, -8, i64::MAX, i64::MAX).is_none());
        assert!(quote(942681, 222, -8, 0, 0).is_none());
        for price in [0, -1, i64::MIN] {
            assert!(quote(price, 0, -8, PUBLISHED, PUBLISHED).is_none());
        }
        for expo in [-9, -7, 0, i32::MAX, i32::MIN] {
            assert!(quote(942681, 222, expo, PUBLISHED, PUBLISHED).is_none());
        }
        assert!(quote(1_000_000, 10_000, -8, PUBLISHED, PUBLISHED).is_some());
        assert!(quote(1_000_000, 10_001, -8, PUBLISHED, PUBLISHED).is_none());
        assert!(quote(1_000_000, u64::MAX, -8, PUBLISHED, PUBLISHED).is_none());
    }
}
