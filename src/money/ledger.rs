//! Direct desktop Ledger access. The host can request a Ledger Live account
//! and a fresh local proof of possession. No generic signing or HID interface
//! is exposed to plugins or to the app.
use super::amount::Amount;
use super::chain::{MON, MONAD, PLAIN_GAS, read_payee, same_address};
use super::collectibles::monad::{CollectiblePayment, CollectibleSent, ledger_transaction};
use super::payments::read_target;
use super::tx::Tx;
use super::tx::{Signature, keccak, signer, text_hash};
use super::wallet::PaymentAsked;
use crate::crypto::{checksummed, random};
use crate::files::hex;
use crate::{calls, names, wire};

#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
mod usb;
#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
mod usb {
    use super::*;
    pub(super) fn using<T>(_: impl FnOnce(&mut dyn Transport) -> Reply<T>) -> Reply<T> {
        Err(Fault::Unsupported)
    }
}

names! {
    pub enum LedgerIssue { Unsupported, Missing, Multiple, Busy, Access, Disconnected, Timeout, Rejected, OpenEthereum, Mismatch, Invalid }
}
use LedgerIssue as Fault;
type Reply<T> = Result<T, Fault>;

wire! {
    pub struct LedgerTransfer {
        pub from: String,
        pub to: String,
        pub amount: String,
        pub held: String,
        pub nonce: i64,
        pub price: i64,
    }
    pub struct LedgerSigned {
        pub sent: Option<CollectibleSent>,
        pub issue: Option<LedgerIssue>,
    }
    pub struct LedgerAccount {
        pub address: Option<String>,
        pub issue: Option<LedgerIssue>,
    }
}

calls! {
    now {
        pub fn ledger_review(order: LedgerTransfer) -> Option<PaymentAsked> {
            Some(transfer(&order)?.1)
        }
    }
    aside {
        /// Only the exact plain MON transfer shown in the app can reach the signer.
        pub fn ledger_mon(account: u32, order: LedgerTransfer, review: PaymentAsked, approved: bool) -> LedgerSigned {
            signed(transfer(&order).filter(|(_, shown)| approved && *shown == review).ok_or(Fault::Invalid)
                .and_then(|(tx, _)| usb::using(|device| sign(device,account,&order.from,&tx))))
        }
        /// Only a confirmed checkout or a proof binding a name to the same account.
        pub fn ledger_username(account: u32, expected: &str, payment: CollectiblePayment) -> LedgerSigned {
            if !same_address(expected,&payment.reviewed.wallet) || !payment.approved {
                return signed(Err(Fault::Mismatch));
            }
            signed(ledger_transaction(payment).ok_or(Fault::Invalid)
                .and_then(|tx| usb::using(|device| sign(device,account,expected,&tx))))
        }
        /// Read the public address first, so it can be compared to the device display.
        pub fn ledger_preview(account: u32) -> LedgerAccount {
            report(usb::using(|device| address(device, account, false)))
        }
        /// The challenge stays local to this call. Only an address is returned.
        pub fn ledger_login(account: u32, expected: &str) -> LedgerAccount {
            report(usb::using(|device| login(device, account, expected)))
        }
    }
}

fn transfer(order: &LedgerTransfer) -> Option<(Tx, PaymentAsked)> {
    let from = read_payee(&order.from)?;
    let to = read_target(&MON, &order.to, &from).ok()?;
    let value = Amount::read(&order.amount)?;
    let held = Amount::read(&order.held)?;
    let nonce = u64::try_from(order.nonce).ok()?;
    let price = u64::try_from(order.price).ok()?;
    if value.is_zero() || !(2_000_000_000..=250_000_000_000).contains(&price) {
        return None;
    }
    let most = price.checked_mul(11)?.div_ceil(10);
    if most > 250_000_000_000 {
        return None;
    }
    let tx = Tx {
        chain: MONAD.id,
        nonce: nonce.into(),
        tip: 2_000_000_000.into(),
        most: most.into(),
        gas: PLAIN_GAS.into(),
        to,
        value,
        data: "0x".into(),
    };
    let max = tx.most_fee()?;
    if value.plus(max)? > held {
        return None;
    }
    let review = PaymentAsked {
        coin: MON.id(),
        to: tx.to.clone(),
        amount: tx.value.digits(),
        fee: tx.gas.times(price.into())?.digits(),
        most_fee: max.digits(),
        held: held.digits(),
        what: String::new(),
    };
    Some((tx, review))
}

fn signed(answer: Reply<CollectibleSent>) -> LedgerSigned {
    match answer {
        Ok(sent) => LedgerSigned { sent: Some(sent), issue: None },
        Err(issue) => LedgerSigned { sent: None, issue: Some(issue) },
    }
}

fn sign(device: &mut dyn Transport, account: u32, expected: &str, tx: &Tx) -> Reply<CollectibleSent> {
    if tx.chain != MONAD.id || tx.gas < PLAIN_GAS.into() || tx.gas > 1_500_000.into() || tx.most > 250_000_000_000.into() {
        return Err(Fault::Invalid);
    }
    let who = address(device, account, false)?;
    if !same_address(expected, &who) {
        return Err(Fault::Mismatch);
    }
    let unsigned = tx.unsigned();
    let data = [path(account)?, unsigned.clone()].concat();
    let mut parts = data.chunks(150).peekable();
    let mut option = 0;
    while let Some(part) = parts.next() {
        let reply = command(device, 4, option, part)?;
        if parts.peek().is_none() {
            let signature = proof(&reply)?;
            if signer(&keccak(&unsigned), &signature).as_deref() != Some(&who) {
                return Err(Fault::Mismatch);
            }
            let (raw, hash) = tx.signed(&signature);
            return Ok(CollectibleSent { raw, hash });
        }
        if !reply.is_empty() {
            return Err(Fault::Invalid);
        }
        option = 0x80;
    }
    Err(Fault::Invalid)
}

fn report(answer: Reply<String>) -> LedgerAccount {
    match answer {
        Ok(address) => LedgerAccount { address: Some(address), issue: None },
        Err(issue) => LedgerAccount { address: None, issue: Some(issue) },
    }
}

trait Transport {
    fn exchange(&mut self, request: &[u8]) -> Reply<Vec<u8>>;
}

fn command(device: &mut dyn Transport, instruction: u8, option: u8, bytes: &[u8]) -> Reply<Vec<u8>> {
    let length = u8::try_from(bytes.len()).map_err(|_| Fault::Invalid)?;
    let mut response = device.exchange(&[&[0xe0, instruction, option, 0, length][..], bytes].concat())?;
    let end = response.len().checked_sub(2).ok_or(Fault::Invalid)?;
    match &response[end..] {
        [0x90, 0] => {
            response.truncate(end);
            Ok(response)
        }
        [0x69, 0x85] | [0x55, 0x01] => Err(Fault::Rejected),
        [0x6e, _] | [0x6d, _] | [0x65, 0x11] | [0x55, 0x15] | [0x69, 0x82] => Err(Fault::OpenEthereum),
        _ => Err(Fault::Invalid),
    }
}

// Account 1 in Ledger Wallet is m/44'/60'/0'/0/0. No caller-specified paths.
fn path(account: u32) -> Reply<Vec<u8>> {
    const HARD: u32 = 1 << 31;
    if !(1..=100).contains(&account) {
        return Err(Fault::Invalid);
    }
    let mut bytes = vec![5];
    for step in [HARD + 44, HARD + 60, HARD + (account - 1), 0, 0] {
        bytes.extend(step.to_be_bytes());
    }
    Ok(bytes)
}

fn address(device: &mut dyn Transport, account: u32, display: bool) -> Reply<String> {
    let data = command(device, 2, u8::from(display), &path(account)?)?;
    if data.len() != 107 || data[..2] != [65, 4] || data[66] != 40 {
        return Err(Fault::OpenEthereum);
    }
    let address = checksummed(&hex(&keccak(&data[2..66])[12..]));
    if !data[67..].eq_ignore_ascii_case(&address.as_bytes()[2..]) || read_payee(&address).is_none() {
        return Err(Fault::Mismatch);
    }
    Ok(address)
}

fn proof(response: &[u8]) -> Reply<Signature> {
    if response.len() != 65 {
        return Err(Fault::Invalid);
    }
    let mut signature = [0u8; 65];
    signature[..64].copy_from_slice(&response[1..]);
    signature[64] = match response[0] {
        0 | 1 => response[0] + 27,
        27 | 28 => response[0],
        _ => return Err(Fault::Invalid),
    };
    Ok(signature)
}

fn login(device: &mut dyn Transport, account: u32, expected: &str) -> Reply<String> {
    let who = address(device, account, true)?;
    if !same_address(&who, expected) {
        return Err(Fault::Mismatch);
    }
    let challenge = format!("Uplink wallet sign-in\n{who}\nLocal session only. No payment.\nNonce {}", hex(&random::<16>()));
    let mut request = path(account)?;
    request.extend((challenge.len() as u32).to_be_bytes());
    request.extend(challenge.as_bytes());
    let signature = proof(&command(device, 8, 0, &request)?)?;
    if signer(&text_hash(&challenge), &signature).as_deref() != Some(&who) {
        return Err(Fault::Mismatch);
    }
    Ok(who)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::{chain_public, chain_sign};

    struct Fake {
        other: bool,
        login: Vec<String>,
        refused: bool,
        tx: Vec<u8>,
    }
    fn fake() -> Fake {
        Fake { other: false, login: vec![], refused: false, tx: vec![] }
    }

    fn public() -> (Vec<u8>, String) {
        let key = chain_public(&[1; 32]).unwrap();
        let name = checksummed(&hex(&keccak(&key[1..])[12..]));
        (key, name)
    }
    impl Transport for Fake {
        fn exchange(&mut self, r: &[u8]) -> Reply<Vec<u8>> {
            assert_eq!(r[0], 0xe0);
            assert_eq!(r[3], 0);
            assert_eq!(usize::from(r[4]), r.len() - 5);
            if r[2] != 0x80 {
                assert_eq!(&r[5..26], &path(1)?);
            }
            if r[1] == 2 {
                let (key, who) = public();
                return Ok([&[65][..], &key, &[40], &who.as_bytes()[2..], &[0x90, 0]].concat());
            }
            if self.refused {
                return Ok(vec![0x69, 0x85]);
            }
            let digest = match r[1] {
                8 => {
                    let message = String::from_utf8(r[30..].into()).unwrap();
                    assert_eq!(&r[26..30], (message.len() as u32).to_be_bytes());
                    self.login.push(message.clone());
                    text_hash(&message)
                }
                4 => {
                    if r[2] == 0 {
                        self.tx.clear();
                        self.tx.extend(&r[26..]);
                    } else {
                        self.tx.extend(&r[5..]);
                    }
                    if super::super::tx::Tx::read(&self.tx).is_none() {
                        return Ok(vec![0x90, 0]);
                    }
                    keccak(&self.tx)
                }
                _ => panic!(),
            };
            let signed = chain_sign(&[if self.other { 2 } else { 1 }; 32], &digest).unwrap();
            Ok([&[signed[64]][..], &signed[..64], &[0x90, 0]].concat())
        }
    }
    #[test]
    fn signing_rechecks_account_and_whole_transaction_including_multi_frame_calls() {
        let mut d = fake();
        let mut order = LedgerTransfer {
            from: public().1,
            to: "0x3535353535353535353535353535353535353535".into(),
            amount: "123".into(),
            held: "1000000000000000000".into(),
            nonce: 5,
            price: 102_000_000_000,
        };
        let (mut tx, mut quote) = transfer(&order).unwrap();
        assert_eq!(quote.most_fee, "2356200000000000");
        assert_eq!(tx.chain, 143);
        assert_eq!(ledger_mon(1, order.clone(), quote.clone(), false).issue, Some(Fault::Invalid));
        quote.to = order.from.clone();
        assert_eq!(ledger_mon(1, order.clone(), quote, true).issue, Some(Fault::Invalid));
        let sent = sign(&mut d, 1, &order.from, &tx).unwrap();
        assert_eq!(d.tx, tx.unsigned());
        assert!(sent.raw.starts_with("0x02"));
        d.other = true;
        assert_eq!(sign(&mut d, 1, &order.from, &tx), Err(Fault::Mismatch));
        d.other = false;
        tx.data = format!("0x{}", "34".repeat(812));
        sign(&mut d, 1, &order.from, &tx).unwrap();
        assert_eq!(d.tx, tx.unsigned());
        assert_eq!(sign(&mut d, 1, &order.to, &tx), Err(Fault::Mismatch));
        order.held = "124".into();
        assert!(transfer(&order).is_none());
        order.to = order.from.clone();
        assert!(transfer(&order).is_none());
    }
    #[test]
    fn account_numbers_follow_ledger_live_and_are_bounded() {
        assert_eq!(hex(&path(1).unwrap()), "058000002c8000003c800000000000000000000000");
        assert_eq!(hex(&path(2).unwrap()), "058000002c8000003c800000010000000000000000");
        assert_eq!(path(0), Err(Fault::Invalid));
        assert_eq!(path(101), Err(Fault::Invalid));
    }
    #[test]
    fn a_login_proves_the_displayed_address_with_a_new_local_nonce_each_time() {
        let mut device = fake();
        let preview = address(&mut device, 1, false).unwrap();
        for _ in 0..2 {
            assert_eq!(login(&mut device, 1, &preview), Ok(preview.clone()));
        }
        assert_ne!(device.login[0], device.login[1]);
        assert!(device.login[0].contains(&preview));
        assert_eq!(login(&mut device, 1, "some other wallet"), Err(Fault::Mismatch));
        assert_eq!(device.login.len(), 2);
        device.other = true;
        assert_eq!(login(&mut device, 1, &preview), Err(Fault::Mismatch));
        device.refused = true;
        assert_eq!(login(&mut device, 1, &preview), Err(Fault::Rejected));
        assert_eq!(proof(&[0; 64]), Err(Fault::Invalid));
    }
}
