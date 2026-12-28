//! Prove possession of a Files descriptor on a non-self Direct stream.
//! The sender provides a fresh challenge for every stream. The wire carries
//! only a version, requested range and tag; even the room and blob stay local.
//! Membership and current permission to serve are checked separately.
use crate::calls;
use crate::files::{is_hex, unhex};
use crate::iroh_files::{IrohFileRequest, iroh_file_ask};
use hkdf::Hkdf;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

const VERSION: u8 = 2;
const HEADER: usize = 6;
const TAG: usize = 32;

fn authenticate(key: &[u8], request: IrohFileRequest, sender: &str, reader: &str, challenge: &[u8]) -> Option<Hmac<Sha256>> {
    if key.len() != 32 || challenge.len() != 32 || !is_hex(sender, 64) || !is_hex(reader, 64) || reader == sender {
        return None;
    }
    let range = iroh_file_ask(request)?;
    let mut secret = [0; 32];
    Hkdf::<Sha256>::new(Some(b"uplink/iroh/files/v2"), key).expand(b"range proof", &mut secret).ok()?;
    let mut mac = Hmac::<Sha256>::new_from_slice(&secret).ok()?;
    mac.update(&[VERSION]);
    mac.update(&unhex(sender)?);
    mac.update(&unhex(reader)?);
    mac.update(challenge);
    mac.update(&range);
    Some(mac)
}

calls! {
    now {
        pub fn iroh_prove_range(key: &[u8], request: IrohFileRequest, sender: &str, reader: &str, challenge: &[u8]) -> Option<Vec<u8>> {
            let mut wire = Vec::with_capacity(HEADER + TAG);
            wire.push(VERSION);
            wire.extend(request.first.to_be_bytes());
            wire.push(request.count as u8);
            let mac = authenticate(key, request, sender, reader, challenge)?;
            wire.extend(mac.finalize().into_bytes());
            Some(wire)
        }
        pub fn iroh_match_proof(key: &[u8], room: &str, blob: &str, sender: &str, reader: &str, challenge: &[u8], proof: &[u8]) -> Option<IrohFileRequest> {
            if proof.len() != HEADER + TAG || proof[0] != VERSION || !is_hex(room, 32) || !is_hex(blob, 32) {
                return None;
            }
            let request = IrohFileRequest {
                room: room.into(),
                blob: blob.into(),
                first: u32::from_be_bytes(proof[1..5].try_into().ok()?),
                count: u32::from(proof[5]),
            };
            let mac = authenticate(key, request.clone(), sender, reader, challenge)?;
            mac.verify_slice(&proof[HEADER..]).ok()?;
            Some(request)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proof_binds_both_nodes_the_challenge_and_one_exact_file_range() {
        let sender = "a1".repeat(32);
        let reader = "b2".repeat(32);
        let room = "cd".repeat(16);
        let blob = "ef".repeat(16);
        let request = IrohFileRequest { room: room.clone(), blob: blob.clone(), first: 257, count: 2 };
        let key = [3; 32];
        let nonce = [4; 32];
        let wire = iroh_prove_range(&key, request.clone(), &sender, &reader, &nonce).unwrap();
        assert_eq!(&wire[..6], &[2, 0, 0, 1, 1, 2]);
        let check = |proof: &[u8]| iroh_match_proof(&key, &room, &blob, &sender, &reader, &nonce, proof);
        assert_eq!(check(&wire), Some(request.clone()));
        assert!(iroh_match_proof(&[5; 32], &room, &blob, &sender, &reader, &nonce, &wire).is_none());
        assert!(iroh_match_proof(&key, &blob, &blob, &sender, &reader, &nonce, &wire).is_none());
        assert!(iroh_match_proof(&key, &room, &room, &sender, &reader, &nonce, &wire).is_none());
        assert!(iroh_match_proof(&key, &room, &blob, &reader, &sender, &nonce, &wire).is_none());
        assert!(iroh_match_proof(&key, &room, &blob, &sender, &reader, &[6; 32], &wire).is_none());
        for i in 0..wire.len() {
            assert!(check(&wire[..i]).is_none());
            let mut changed = wire.clone();
            changed[i] ^= 1;
            assert!(check(&changed).is_none());
        }
        assert!(iroh_prove_range(&key, request.clone(), &reader, &reader, &nonce).is_none());
        assert!(iroh_prove_range(&key, request.clone(), &sender, &reader, &[]).is_none());
        assert!(iroh_prove_range(&[], request.clone(), &sender, &reader, &nonce).is_none());
        assert!(iroh_prove_range(&key, IrohFileRequest { count: 17, ..request }, &sender, &reader, &nonce).is_none());
    }
}
