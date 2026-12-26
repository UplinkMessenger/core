//! Every key, signature, hash and seal the app uses. Plain functions: bytes in, bytes out, and nothing kept. Random
//! bytes are the system's.
mod boxes;
mod chain;
#[allow(unsafe_code)]
mod kem;
mod p256;
mod packets;
mod seals;
mod stretch;

pub use boxes::CALLS as BOXES;
pub use chain::CALLS as CHAIN;
pub use kem::CALLS as KEM;
pub use p256::CALLS as P256;
#[allow(unused_imports)]
pub use p256::verify;
pub use packets::CALLS as PACKETS;
pub use seals::CALLS as SEALS;
#[allow(unused_imports)]
pub use seals::sha256;
pub use stretch::CALLS as STRETCH;

/// The name an account or a device goes by: the start of its key's hash, 32 hex digits. None for what can be no key of one.
#[allow(dead_code)] // until the parts it is for are here
pub fn name_of(key: &[u8]) -> Option<String> {
    (key.len() == 33).then(|| crate::files::hex(&sha256(key)[..16]))
}

/// Random bytes that were never anyone else's.
fn random<const N: usize>() -> [u8; N] {
    let mut bytes = [0; N];
    crate::door::random(&mut bytes);
    bytes
}
