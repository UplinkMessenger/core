//! Read-only wallet snapshots. One eth_call via the account relay per block.
//! Nothing in this module is accepted as an input to a payment or approval.
use super::amount::Amount;
use super::chain::{STARDUST, USDC, USDM, read_payee};
use super::wallet::PortfolioSample;
use crate::files::unhex;

// https://github.com/mds1/multicall3/blob/main/deployments.json (chain 143)
pub(super) const MULTICALL: &str = "0xcA11bde05977b3631167028862bE2a173976CA11";
// Pyth Core on Monad, https://docs.pyth.network/price-feeds/contract-addresses/evm
const PYTH: &str = "0x2880aB155794e7179c9eE2e38200202908C17B43";
const MON_USD: &str = "31491744e2dbf6df7fcf4ac0820d18a609b49076d45066d3568424e62f686cd1";
const USDC_USD: &str = "eaa020c61cc479712813461ce153894a96a6c00b21ed0cfc2798d1f9a9e9c94a";
const MAX_AGE: u64 = 7200;

pub(super) fn query(holder: &str) -> Option<String> {
    // tryAggregate(false, calls) tolerates a token not deployed at an earlier block.
    let holder = read_payee(holder)?.to_lowercase();
    let wallet = format!("{:0>64}", holder.strip_prefix("0x")?);
    let price = |feed: &str| format!("a4ae35e0{feed}{MAX_AGE:064x}");
    let calls = [
        (MULTICALL, "0f28c97d".to_owned()),       // getCurrentBlockTimestamp
        (MULTICALL, format!("4d2301cc{wallet}")), // getEthBalance
        (USDC.token?, format!("70a08231{wallet}")),
        (USDM.token?, format!("70a08231{wallet}")),
        (STARDUST.token?, format!("70a08231{wallet}")),
        (PYTH, price(MON_USD)),
        (PYTH, price(USDC_USD)),
    ];
    let mut encoded = format!("0xbce38bd7{:064x}{:064x}{:064x}", 0, 64, calls.len());
    let mut tail = String::new();
    for (target, data) in &calls {
        let offset = calls.len() * 32 + tail.len() / 2;
        encoded.push_str(&format!("{offset:064x}"));
        let target = target.strip_prefix("0x")?.to_lowercase();
        let length = data.len() / 2;
        let width = data.len().next_multiple_of(64);
        tail.push_str(&format!("{target:0>64}{:064x}{length:064x}{data:0<width$}", 64));
    }
    encoded.push_str(&tail);
    Some(encoded)
}

fn word(bytes: &[u8], start: usize) -> Option<Amount> {
    Some(Amount::from_word(bytes.get(start..start.checked_add(32)?)?.try_into().ok()?))
}

// Canonical offsets and bounded lengths, including failed inner reads.
fn unpack(bytes: &[u8]) -> Option<[&[u8]; 7]> {
    let mut rows = [&[][..]; 7];
    if word(bytes, 0)?.int()? != 32 || word(bytes, 32)?.int()? != rows.len() as i64 {
        return None;
    }
    let mut next = 64 + 32 * rows.len();
    for (index, row) in rows.iter_mut().enumerate() {
        if word(bytes, 64 + index * 32)?.int()? != (next - 64) as i64 || word(bytes, next + 32)?.int()? != 64 {
            return None;
        }
        let ok = word(bytes, next)?.int()?;
        let size = usize::try_from(word(bytes, next + 64)?.int()?).ok()?;
        if ok > 1 || size > 512 {
            return None;
        }
        next += 96;
        let content = bytes.get(next..next + size)?;
        if ok == 1 {
            *row = content
        }
        next += size.next_multiple_of(32);
    }
    (next == bytes.len()).then_some(rows)
}

fn balance(row: &[u8]) -> Option<Amount> {
    (row.len() == 32).then(|| word(row, 0))?
}

// Pyth getPriceNoOlderThan returns price, confidence, exponent and publish time.
// Both pinned USD feeds quote in 1e-8 USD. Omit stale or uncertain valuations.
fn price(row: &[u8], at: i64) -> Option<Amount> {
    if row.len() != 128 || row[64..95] != [0xff; 31] || row[95] != 0xf8 {
        return None;
    }
    let price = word(row, 0)?;
    let value = price.int()?;
    let confidence = word(row, 32)?.int()?;
    let timestamp = word(row, 96)?.int()?;
    if value <= 0 || confidence > value / 20 || !(0..=MAX_AGE as i64).contains(&(at - timestamp)) {
        return None;
    }
    Some(price)
}

fn valuation(amount: Amount, quote: &[u8], at: i64, scale: u64) -> Option<Amount> {
    if amount.is_zero() {
        return Some(amount);
    }
    Some(amount.times(price(quote, at)?)?.over(scale))
}

pub(super) fn snapshot(raw: &str) -> Option<PortfolioSample> {
    if raw.len() > 12_000 {
        return None;
    }
    let bytes = unhex(raw.strip_prefix("0x")?)?;
    let [time, native, stable, dollar, stardust, mon_price, usdc_price] = unpack(&bytes)?;
    let at = balance(time)?.int()?;
    let mon = balance(native)?;
    let usdc = balance(stable);
    let usdm = balance(dollar);
    // USDm at face value (disclosed in the app), SDUST excluded. Round only the
    // combined estimate to cents. Missing data never contributes a false zero.
    let cents = (|| {
        let a = valuation(mon, mon_price, at, 1_000_000_000_000_000_000)?;
        let b = valuation(usdc?, usdc_price, at, 1_000_000)?;
        let c = usdm?.over(10_000_000_000);
        Some(a.plus(b)?.plus(c)?.plus(500_000.into())?.over(1_000_000).digits())
    })();
    Some(PortfolioSample {
        at,
        mon: mon.digits(),
        usdc: usdc.map(Amount::digits),
        usdm: usdm.map(Amount::digits),
        stardust: balance(stardust).map(Amount::digits),
        cents,
    })
}
