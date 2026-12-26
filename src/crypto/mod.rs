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
pub use boxes::{BOUND, Inbox as BoxTo, box_for, unbox};
pub use chain::CALLS as CHAIN;
pub use kem::CALLS as KEM;
pub use kem::{kem_fits, kem_public};
pub use p256::CALLS as P256;
#[cfg(test)]
pub use p256::sign;
pub use p256::{key_fits, new_key, public_key, verify};
pub use packets::CALLS as PACKETS;
pub use seals::CALLS as SEALS;
pub use seals::{hkdf, hmac, seal, sha256, unseal};
pub use stretch::CALLS as STRETCH;
pub use stretch::pbkdf2;

/// The name an account or a device goes by: the start of its key's hash, 32 hex digits. None for what can be no key of one.
pub fn name_of(key: &[u8]) -> Option<String> {
    (key.len() == 33).then(|| crate::files::hex(&sha256(key)[..16]))
}

/// Random bytes that were never anyone else's.
pub fn random<const N: usize>() -> [u8; N] {
    let mut bytes = [0; N];
    crate::door::random(&mut bytes);
    bytes
}
