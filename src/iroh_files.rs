//! A private Files range on an already authenticated Direct connection.
//! The request contains only the opaque Files room and blob ids and the range.
//! The answer is the same sealed chunks, in order, that the Files relay has.
//! Neither the descriptor nor the decryption key travels on this channel.
use crate::calls::Refusal;
use crate::circles::{Record, SpaceKind};
use crate::crypto::{self, is_key, name_of};
use crate::files::{Checksum, SealedFile, checksum_of, hex, is_hex, seal_chunks, unhex};
use crate::json::Json;
use crate::net::direct;
use crate::running::Core;
use crate::shared_files::{TAG, chunks};
use crate::spaces::file::File;
use crate::spaces::roster::Roster;
use crate::{calls, json, wire};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::fs;
use std::io::{Read, Seek, SeekFrom};

const LOT: u32 = 16;
const VERSION: u8 = 1;
const FRAME: u32 = 64 * 1024;
const DIGEST: usize = 32;
// One small index per explicitly shared file. 8 MiB covers 64 GiB with current Files chunks.
const MOST_CHUNKS: i64 = 1 << 18;
const SCAN: i64 = 64 << 20;
const SECOND: i64 = 1_000_000;
const DAY: i64 = 86_400 * SECOND;
const SHARES: u32 = 8;

wire! {
    /// Current local state, never sent to the other device. A rename is harmless,
    /// but the original key, nonce prefix, size, chunk size and digest must match.
    pub struct IrohFileScope<'a> {
        pub kind: &'a str,
        pub left: bool,
        pub blend: bool,
        pub removed: bool,
        pub gone: bool,
        pub owner: &'a str,
        pub held_owner: Option<&'a str>,
        pub drive: bool,
        pub banned: bool,
        pub circle: Option<&'a str>,
        pub held_circle: Option<&'a str>,
        pub circle_kind: Option<&'a str>,
        pub expelled: bool,
        pub out: bool,
        pub file: SealedFile<'a>,
        pub held: Option<SealedFile<'a>>,
        pub sha: &'a str,
        pub held_sha: Option<&'a str>,
    }
    /// The latest trusted records held by the local Files space. No claims
    /// about membership received on the transfer channel are consulted.
    pub struct IrohFileMembers<'a> {
        pub me: &'a str,
        pub seed: &'a str,
        pub owner: &'a str,
        pub drive: bool,
        pub circle: bool,
        pub manifest: Option<&'a str>,
        pub roster: Option<&'a str>,
        pub revision: i64,
    }
    pub struct IrohFileMeeting {
        pub room: String,
        pub token: String,
        pub key: Vec<u8>,
    }
    pub struct IrohFileTicket {
        pub room: String,
        pub account: String,
        pub node: String,
        pub inbox: Vec<u8>,
        pub until: i64,
        pub hint: Option<String>,
    }
    pub struct IrohFilePeer {
        pub account: String,
        pub node: String,
    }
    pub struct IrohFileGrant {
        pub micros: i64,
        pub rate: i64,
    }
    pub struct IrohFilePace {
        pub wait: i64,
        pub next: i64,
    }
    pub struct IrohFileRequest {
        pub room: String,
        pub blob: String,
        pub first: u32,
        pub count: u32,
    }
    pub struct IrohFileIndex {
        pub after: Checksum,
        pub hashes: Vec<u8>,
    }
    pub struct IrohFileLimits {
        pub frame: u32,
        pub digest: u32,
        pub streams: u32,
        pub shares: u32,
        pub dial_ms: u32,
        pub idle_ms: u32,
    }
}

// An implicit "newcomer" role is not proof that someone ever joined.
fn members(space: IrohFileMembers, friends: Vec<&str>) -> Option<Vec<String>> {
    if space.drive || !is_key(space.owner) || !is_hex(space.seed, 64) || !is_hex(space.me, 32) {
        return None;
    }
    let owner = name_of(&unhex(space.owner)?)?;
    let mut names = BTreeSet::from([owner]);
    let roster = match space.roster {
        Some(raw) => {
            let roster = Roster::read(&Json::read(raw)?)?;
            let initial = roster.version == 0 && roster.write() == Roster::first(space.owner, true).write();
            if roster.version < space.revision || !initial && !roster.trusted(space.owner) {
                return None;
            }
            Some(roster)
        }
        None if space.revision == 0 => None,
        None => return None,
    };
    // Only a live, proved Direct friendship may use a newcomer's role.
    // The caller supplies Direct's current allowed accounts for that path,
    // never for room discovery. Every transfer also requires a file proof.
    let contacts = !friends.is_empty();
    if contacts {
        names = friends.into_iter().map(str::to_owned).collect();
        names.insert(space.me.to_owned());
    }
    if space.circle {
        let record = Record::read(&Json::read(space.manifest?)?)?;
        if !record.trusted_for(space.owner) || record.space(space.seed)?.kind != SpaceKind::Files {
            return None;
        }
        if !contacts {
            for id in record.given.keys().chain(record.admins.keys()) {
                if record.is_admin(id) || record.roles_of(id).next().is_some() {
                    names.insert(id.clone());
                }
            }
        }
        names.retain(|id| !record.banned.contains(id) && !record.kicked.contains_key(id));
    } else if !contacts {
        let held = roster.as_ref()?;
        for (id, role) in &held.assigned {
            if held.role(role).is_some() {
                names.insert(id.clone());
            }
        }
    }
    if let Some(roster) = roster {
        names.retain(|id| !roster.banned.contains(id));
    }
    if !names.remove(space.me) {
        return None;
    }
    Some(names.into_iter().filter(|id| is_hex(id, 32)).collect())
}

const NOTICE: &[u8] = b"uplink files location v1\n";
const NOTICE_LIFE: i64 = 60_000;
const NOTICE_SIZE: usize = 4096;

fn unseal_notice(meeting: &IrohFileMeeting, sealed: &[u8], own: Option<&[u8]>) -> Option<Vec<u8>> {
    if sealed.len() > NOTICE_SIZE || meeting.key.len() != 32 || !is_hex(&meeting.room, 32) {
        return None;
    }
    match own {
        Some(own) => {
            let (once, body) = sealed.split_at_checked(33)?;
            crypto::unbox(&meeting.key, &meeting.room, own, None, once, None, body)
        }
        None => crypto::unseal(&meeting.key, crypto::BOUND, sealed),
    }
}

fn descriptor(file: &str) -> Option<File> {
    let f = File::read(&Json::read(file)?)?;
    (!f.sha.is_empty() && chunks(f.size, f.chunk) <= MOST_CHUNKS).then_some(f)
}

fn plain_len(f: &File, n: u32) -> Option<usize> {
    let n = i64::from(n);
    (n < chunks(f.size, f.chunk)).then(|| (f.size - n * f.chunk).min(f.chunk) as usize)
}

fn open(path: &str, size: i64, at: i64) -> Result<Option<fs::File>, Refusal> {
    let entry = fs::symlink_metadata(path)?;
    if !entry.is_file() || entry.len() != size as u64 {
        return Ok(None);
    }
    let mut input = fs::File::open(path)?;
    input.seek(SeekFrom::Start(at as u64))?;
    Ok(Some(input))
}

calls! {
    now {
        pub fn iroh_file_limits() -> IrohFileLimits {
            IrohFileLimits { frame: FRAME, digest: DIGEST as u32, streams: 4, shares: SHARES, dial_ms: 1500, idle_ms: 8000 }
        }
        pub fn iroh_file_identity(browser: bool, enabled: bool, account: Option<&str>, me: Option<&str>, signer: Option<&str>) -> bool {
            !browser && enabled && account.is_some_and(|id| is_hex(id, 32)) && account == me && account == signer
        }
        pub fn iroh_file_offer(s: IrohFileScope) -> bool {
            s.kind == "files" && !s.left && !s.blend && !s.removed && !s.gone
                && s.held_owner == Some(s.owner) && (s.drive || !s.banned)
                && s.held_circle == s.circle
                && (s.circle.is_none() || s.circle_kind == Some("files") && !s.expelled && !s.out)
                && s.held.as_ref() == Some(&s.file) && is_hex(s.sha, 64) && s.held_sha == Some(s.sha)
        }
        /// A separate ephemeral meeting room per exact file; the relay sees
        /// neither the space seed nor the file's id. Use the existing room KDF.
        pub fn iroh_file_meeting(key: &[u8], room: &str, blob: &str) -> Option<IrohFileMeeting> {
            if key.len() != 32 || !is_hex(room, 32) || !is_hex(blob, 32) {
                return None;
            }
            let seed = crypto::derive(key, &format!("files meeting {room} {blob}"));
            Some(IrohFileMeeting {
                room: hex(&crypto::derive(&seed, "hangout room")[..16]),
                token: hex(&crypto::derive(&seed, "hangout token")),
                key: crypto::derive(&seed, "voice key").to_vec(),
            })
        }
        /// The reader asks with an ephemeral inbox. A location is sealed to
        /// that inbox alone, including when another member already has the file.
        pub fn iroh_file_mail(meeting: IrohFileMeeting, words: &[u8], signature: &[u8], inbox: Option<&[u8]>) -> Option<Vec<u8>> {
            if meeting.key.len() != 32 || words.len() > NOTICE_SIZE - 160 || !words.starts_with(NOTICE) || signature.len() != 64 {
                return None;
            }
            let body = [signature, words].concat();
            match inbox {
                Some(key) => {
                    let packet = crypto::box_for(&meeting.key, &body, crypto::BoxTo { key, kem: None, about: &meeting.room })?;
                    Some([packet.once, packet.sealed].concat())
                }
                None => Some(crypto::seal(&meeting.key, crypto::BOUND, &body)),
            }
        }
        pub fn iroh_file_members(space: IrohFileMembers, friends: Vec<&str>) -> Vec<String> {
            members(space, friends).unwrap_or_default()
        }
        /// Session grants have a bounded rate and lifetime even when the UI supplies neither.
        pub fn iroh_file_grant(micros: Option<i64>, rate: Option<i64>, others: u32, duplicate: bool) -> Option<IrohFileGrant> {
            let grant = IrohFileGrant { micros: micros.unwrap_or(DAY), rate: rate.unwrap_or(1 << 20) };
            (!duplicate && others < SHARES && iroh_file_active(grant.clone(), 0)).then_some(grant)
        }
        pub fn iroh_file_active(grant: IrohFileGrant, elapsed: i64) -> bool {
            (1..=DAY).contains(&grant.micros) && ((64 << 10)..=(1 << 30)).contains(&grant.rate) && (0..grant.micros).contains(&elapsed)
        }
        /// All readers reserve against the same monotonic clock. Round fractions up,
        /// never borrow unused credit from before a reader arrived.
        pub fn iroh_file_pace(grant: IrohFileGrant, elapsed: i64, next: i64, bytes: u32) -> Option<IrohFilePace> {
            if !(1..=FRAME).contains(&bytes) || next < 0 || !iroh_file_active(grant.clone(), elapsed) {
                return None;
            }
            let start = elapsed.max(next);
            let cost = (i64::from(bytes) * SECOND + grant.rate - 1) / grant.rate;
            Some(IrohFilePace { wait: start.min(grant.micros) - elapsed, next: start.checked_add(cost)? })
        }
        pub fn iroh_file_valid(file: &str) -> bool {
            descriptor(file).is_some()
        }
        /// A download lot, or just its suffix after a source was lost. Never accept a partial chunk.
        pub fn iroh_file_sizes(file: &str, first: u32, length: i64) -> Option<Vec<u32>> {
            let file = descriptor(file)?;
            let mut left = length;
            let mut sizes = vec![];
            for i in 0..LOT {
                let size = plain_len(&file, first.checked_add(i)?)? as i64 + TAG;
                if size > left {
                    return None;
                }
                sizes.push(size as u32);
                left -= size;
                if left == 0 {
                    return Some(sizes);
                }
            }
            None
        }
        pub fn iroh_file_ask(request: IrohFileRequest) -> Option<Vec<u8>> {
            let IrohFileRequest { room, blob, first, count } = request;
            if !is_hex(&room, 32) || !is_hex(&blob, 32) || !(1..=LOT).contains(&count) || first.checked_add(count)? > MOST_CHUNKS as u32 {
                return None;
            }
            let mut out = vec![VERSION];
            out.extend(unhex(&room)?);
            out.extend(unhex(&blob)?);
            out.extend(first.to_be_bytes());
            out.push(count as u8);
            Some(out)
        }
        pub fn iroh_file_read(bytes: &[u8]) -> Option<IrohFileRequest> {
            if bytes.len() != 38 || bytes[0] != VERSION {
                return None;
            }
            let first = u32::from_be_bytes(bytes[33..37].try_into().ok()?);
            let count = u32::from(bytes[37]);
            if !(1..=LOT).contains(&count) || first.checked_add(count)? > MOST_CHUNKS as u32 {
                return None;
            }
            Some(IrohFileRequest { room: hex(&bytes[1..17]), blob: hex(&bytes[17..33]), first, count })
        }
    }
    aside {
        /// Hash the actual bytes behind this descriptor, in bounded turns so sharing can be stopped.
        /// Only the last turn, after matching the file's SHA-256, permits publishing the index.
        pub fn iroh_file_index(file: &str, path: &str, after: Option<Checksum>) -> Result<Option<IrohFileIndex>, Refusal> {
            let Some(f) = descriptor(file) else { return Ok(None) };
            let mut at = after.as_ref().map_or(0, |c| c.read);
            if at < 0 || at > f.size || at % f.chunk != 0 || after.as_ref().is_some_and(|c| c.sha.is_some()) {
                return Ok(None);
            }
            let Some(mut input) = open(path, f.size, at)? else { return Ok(None) };
            let end = f.size.min(at + SCAN);
            let mut hashes = vec![];
            let mut sum = after;
            let mut buffer = vec![0; f.chunk as usize];
            loop {
                let part = &mut buffer[..(end - at).min(f.chunk) as usize];
                input.read_exact(part)?;
                hashes.extend_from_slice(&Sha256::digest(&*part));
                at += part.len() as i64;
                let after = checksum_of(sum, part, at == f.size);
                if at == end {
                    if after.sha.as_ref().is_some_and(|sha| sha != &f.sha) {
                        return Ok(None);
                    }
                    return Ok(Some(IrohFileIndex { after, hashes }));
                }
                sum = Some(after);
            }
        }
        /// Check the very buffer we will seal against its verified digest. A changed cache file
        /// must never cause different bytes to be sealed under a previously used chunk nonce.
        pub fn iroh_file_piece(file: &str, path: &str, number: u32, expected: &[u8]) -> Result<Option<Vec<u8>>, Refusal> {
            let Some(f) = descriptor(file) else { return Ok(None) };
            let Some(length) = plain_len(&f, number) else { return Ok(None) };
            let Some(mut input) = open(path, f.size, i64::from(number) * f.chunk)? else { return Ok(None) };
            let mut bytes = vec![0; length];
            input.read_exact(&mut bytes)?;
            if Sha256::digest(&bytes)[..] != *expected {
                return Ok(None);
            }
            let sealed = SealedFile { id: &f.id, key: &f.key, prefix: &f.prefix, size: f.size, chunk: f.chunk as u32 };
            Ok(Some(seal_chunks(sealed, number, &bytes)))
        }
    }
    turn {
        /// Sign using the existing install signer, including the whole address
        /// hint, both parties and the reader's one-use inbox in its statement.
        pub fn iroh_file_notice(core: &mut Core, room: &str, target: &str, inbox: &[u8], hint: Option<&str>) -> Option<Vec<u8>> {
            if !direct::file_meeting(core, target) || !is_hex(room, 32) || inbox.len() != 33 {
                return None;
            }
            let at = match hint {
                Some(raw) => Some(direct::file_location(core, raw)?),
                None => None,
            };
            let card = direct::file_identity(core)?;
            let text = json!({"r":room,"to":target,"i":hex(inbox),"h":at.as_deref(),"t":core.now,"c":card.as_str()}).to_string();
            Some([NOTICE, text.as_bytes()].concat())
        }
        pub fn iroh_file_ticket(core: &mut Core, meeting: IrohFileMeeting, from: &str, sealed: &[u8], own: Option<&[u8]>) -> Option<IrohFileTicket> {
            if !direct::file_meeting(core, from) {
                return None;
            }
            let clear = unseal_notice(&meeting, sealed, own)?;
            let (signature, words) = clear.split_at_checked(64)?;
            let json = Json::read(std::str::from_utf8(words.strip_prefix(NOTICE)?).ok()?)?;
            let sent = json.get("t")?.int()?;
            if json.get_str("r")? != meeting.room || json.get_str("to")? != hex(&core.net.board.me())
                || sent.abs_diff(core.now) > NOTICE_LIFE as u64 {
                return None;
            }
            let card = direct::direct_card(json.get_str("c")?, core.now, false)?;
            if card.account != from || !crypto::signed_by(from, &card.key, words, signature) {
                return None;
            }
            let inbox = unhex(json.get_str("i")?)?;
            let hint = json.maybe_str("h")?;
            if inbox.len() != 33 || own.is_some() != hint.is_some() || own.is_some_and(|k| crypto::public_key(k).as_ref() != Some(&inbox)) {
                return None;
            }
            let hint = match hint {
                Some(raw) => Some(direct::file_location(core, &raw)?),
                None => None,
            };
            Some(IrohFileTicket { room: meeting.room, node: card.node, account: card.account, until: card.until, hint, inbox })
        }
        pub fn iroh_file_present(core: &mut Core, account: &str, until: i64) -> bool {
            direct::file_meeting(core, account) && until > core.now
        }
        /// Probe only signed members' existing Direct routes. These are ordinary
        /// packet dials, without file, room or sharing metadata.
        pub fn iroh_file_sources(core: &mut Core, others: Vec<&str>, seek: bool) -> Vec<IrohFilePeer> {
            let me = hex(&core.net.board.me());
            if !direct::may_link(core, &me) {
                return Vec::new();
            }
            let mut accounts = vec![me];
            for id in others {
                if accounts.len() >= 17 {
                    break;
                }
                if direct::reaches(core, id) && !accounts.iter().any(|known| known == id) {
                    accounts.push(id.to_owned());
                }
            }
            let mut peers = Vec::new();
            for account in accounts {
                if seek {
                    direct::reach(core, &account);
                }
                for node in direct::file_peers(core, &account) {
                    peers.push(IrohFilePeer { account: account.clone(), node });
                    if peers.len() == 24 {
                        return peers;
                    }
                }
            }
            peers
        }
        pub fn iroh_file_permits(core: &mut Core, account: &str, node: &str) -> bool {
            direct::file_peers(core, account).iter().any(|held| held == node)
        }
        /// A node id, account name or signed device card alone is not a live account proof.
        /// Ask Direct to establish its normal packet connection before opening the range channel.
        pub fn iroh_file_peers(core: &mut Core, seek: bool) -> Vec<String> {
            let me = hex(&core.net.board.me());
            if !direct::may_link(core, &me) {
                return vec![];
            }
            if seek {
                direct::reach(core, &me);
            }
            direct::file_peers(core, &me)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::open_chunks;

    fn example(bytes: &[u8]) -> File {
        File {
            id: "21".repeat(16),
            name: "private.txt".into(),
            size: bytes.len() as i64,
            mime: "text/plain".into(),
            sha: hex(&Sha256::digest(bytes)),
            key: [9; 32],
            prefix: [5; 8],
            chunk: 4096,
            folder: None,
            thumb: None,
            width: 0,
            height: 0,
        }
    }

    #[test]
    fn signed_named_members_and_proved_friends_are_separate() {
        let own = crypto::new_key();
        let key = crypto::public_key(&own).unwrap();
        let owner = hex(&key);
        let me = name_of(&key).unwrap();
        let (seed, reader, outside) = ("11".repeat(32), "22".repeat(16), "33".repeat(16));
        let signed = |mut roster: Roster| {
            roster.signature = Some(hex(&crypto::sign(&own, &roster.words_to_sign()).unwrap()));
            Json::Map(roster.write()).to_string()
        };
        let roster = Roster::first(&owner, true).next(&key, |r| {
            r.assigned.insert(reader.clone(), "member".into());
        });
        let raw = signed(roster.clone());
        let space =
            IrohFileMembers { me: &me, seed: &seed, owner: &owner, drive: false, circle: false, manifest: None, roster: Some(&raw), revision: 1 };
        assert_eq!(iroh_file_members(space.clone(), vec![]), std::slice::from_ref(&reader));
        assert_eq!(iroh_file_members(space.clone(), vec![&outside]), std::slice::from_ref(&outside));
        let unknown = IrohFileMembers { me: &outside, ..space.clone() };
        assert!(iroh_file_members(unknown.clone(), vec![]).is_empty());
        assert_eq!(iroh_file_members(unknown, vec![&me]), std::slice::from_ref(&me));
        let banned = signed(roster.next(&key, |r| {
            r.banned.insert(reader.clone());
        }));
        for denied in [
            IrohFileMembers { drive: true, ..space.clone() },
            IrohFileMembers { circle: true, ..space.clone() },
            IrohFileMembers { revision: 2, ..space.clone() },
            IrohFileMembers { roster: None, ..space.clone() },
            IrohFileMembers { roster: Some("{}"), ..space.clone() },
            IrohFileMembers { roster: Some(&banned), ..space },
        ] {
            assert!(iroh_file_members(denied.clone(), vec![]).is_empty());
            assert!(iroh_file_members(denied, vec![&reader]).is_empty());
        }
    }

    #[test]
    fn introductions_are_bound_to_one_file_and_one_ephemeral_inbox() {
        let room = "34".repeat(16);
        let blob = "56".repeat(16);
        let meeting = iroh_file_meeting(&[7; 32], &room, &blob).unwrap();
        let other = iroh_file_meeting(&[7; 32], &room, &room).unwrap();
        assert_ne!(meeting.room, other.room);
        assert_ne!(meeting.room, room);
        assert_ne!(meeting.token, other.token);
        assert!(iroh_file_meeting(&[], &room, &blob).is_none());
        let message = [NOTICE, b"signed location"].concat();
        let signature = [9; 64];
        let plain = [&signature[..], &message].concat();
        let ask = iroh_file_mail(meeting.clone(), &message, &signature, None).unwrap();
        assert_eq!(unseal_notice(&meeting, &ask, None), Some(plain.clone()));
        assert!(unseal_notice(&other, &ask, None).is_none());
        let own = crypto::new_key();
        let inbox = crypto::public_key(&own).unwrap();
        let reply = iroh_file_mail(meeting.clone(), &message, &signature, Some(&inbox)).unwrap();
        assert_eq!(unseal_notice(&meeting, &reply, Some(&own)), Some(plain));
        assert!(unseal_notice(&meeting, &reply, None).is_none());
        assert!(unseal_notice(&meeting, &reply, Some(&crypto::new_key())).is_none());
        assert!(unseal_notice(&other, &reply, Some(&own)).is_none());
        assert!(unseal_notice(&meeting, &reply[..32], Some(&own)).is_none());
        assert!(unseal_notice(&meeting, &[0; NOTICE_SIZE + 1], None).is_none());
    }

    #[test]
    fn only_the_current_account_and_exact_room_entry_can_offer() {
        let me = "a1".repeat(16);
        let account = Some(me.as_str());
        assert!(iroh_file_identity(false, true, account, account, account));
        assert!(!iroh_file_identity(true, true, account, account, account));
        assert!(!iroh_file_identity(false, false, account, account, account));
        assert!(!iroh_file_identity(false, true, account, Some("someone"), account));
        assert!(!iroh_file_identity(false, true, account, account, None));
        assert!(!iroh_file_identity(false, true, None, None, None));

        let f = example(&[7; 3]);
        let file = SealedFile { id: &f.id, key: &f.key, prefix: &f.prefix, size: f.size, chunk: 4096 };
        let scope = IrohFileScope {
            kind: "files",
            left: false,
            blend: false,
            removed: false,
            gone: false,
            owner: &me,
            held_owner: account,
            drive: false,
            banned: false,
            circle: None,
            held_circle: None,
            circle_kind: None,
            expelled: false,
            out: false,
            held: Some(file.clone()),
            file,
            sha: &f.sha,
            held_sha: Some(&f.sha),
        };
        assert!(iroh_file_offer(scope.clone()));
        let other = SealedFile { key: &[8; 32], ..scope.file.clone() };
        for denied in [
            IrohFileScope { left: true, ..scope.clone() },
            IrohFileScope { blend: true, ..scope.clone() },
            IrohFileScope { removed: true, ..scope.clone() },
            IrohFileScope { gone: true, ..scope.clone() },
            IrohFileScope { kind: "text", ..scope.clone() },
            IrohFileScope { held_owner: None, ..scope.clone() },
            IrohFileScope { banned: true, ..scope.clone() },
            IrohFileScope { held: None, ..scope.clone() },
            IrohFileScope { held: Some(other), ..scope.clone() },
            IrohFileScope { held_sha: None, ..scope.clone() },
            IrohFileScope { held_circle: Some("other"), ..scope.clone() },
        ] {
            assert!(!iroh_file_offer(denied));
        }
        let circle = IrohFileScope { circle: Some("abc"), held_circle: Some("abc"), circle_kind: Some("files"), ..scope };
        assert!(iroh_file_offer(circle.clone()));
        assert!(!iroh_file_offer(IrohFileScope { circle_kind: None, ..circle.clone() }));
        assert!(!iroh_file_offer(IrohFileScope { expelled: true, ..circle.clone() }));
        assert!(!iroh_file_offer(IrohFileScope { out: true, ..circle }));
    }

    #[test]
    fn only_bounded_unique_grants_are_active_and_never_at_expiry() {
        let default = iroh_file_grant(None, None, 0, false).unwrap();
        assert_eq!((default.micros, default.rate), (DAY, 1 << 20));
        assert!(iroh_file_grant(Some(1), Some(64 << 10), SHARES - 1, false).is_some());
        assert!(iroh_file_grant(Some(DAY), Some(1 << 30), 0, false).is_some());
        for (micros, rate) in [(0, 64 << 10), (DAY + 1, 64 << 10), (DAY, (64 << 10) - 1), (DAY, (1 << 30) + 1)] {
            assert!(iroh_file_grant(Some(micros), Some(rate), 0, false).is_none());
        }
        assert!(iroh_file_grant(None, None, SHARES, false).is_none());
        assert!(iroh_file_grant(None, None, 1, true).is_none());
        assert!(iroh_file_active(default.clone(), DAY - 1));
        assert!(!iroh_file_active(default.clone(), DAY));
        assert!(!iroh_file_active(default, -1));
    }

    #[test]
    fn simultaneous_readers_share_one_clock_without_rounding_credit() {
        let grant = iroh_file_grant(None, Some(64 << 10), 0, false).unwrap();
        let pace = |elapsed, next, bytes| iroh_file_pace(grant.clone(), elapsed, next, bytes);
        let first = pace(0, 0, FRAME).unwrap();
        assert_eq!((first.wait, first.next), (0, SECOND));
        let second = pace(10, first.next, 1).unwrap();
        assert_eq!((second.wait, second.next), (SECOND - 10, SECOND + 16));
        let later = pace(5 * SECOND, second.next, FRAME).unwrap();
        assert_eq!((later.wait, later.next), (0, 6 * SECOND));
        assert_eq!(pace(DAY - 1, DAY + 10, 1).unwrap().wait, 1);
        assert!(pace(DAY, 0, 1).is_none());
        assert!(pace(0, -1, 1).is_none());
        assert!(pace(0, i64::MAX, 1).is_none());
        assert!(pace(0, 0, 0).is_none());
        assert!(pace(0, 0, FRAME + 1).is_none());
        assert!(iroh_file_pace(IrohFileGrant { rate: 0, ..grant }, 0, 0, 1).is_none());
    }

    #[test]
    fn an_opaque_exact_request_is_bounded_and_versioned() {
        let request = IrohFileRequest { room: "13".repeat(16), blob: "24".repeat(16), first: 19, count: 4 };
        let mut bytes = iroh_file_ask(request.clone()).unwrap();
        assert_eq!(bytes.len(), 38);
        assert_eq!(iroh_file_read(&bytes), Some(request.clone()));
        assert!(iroh_file_ask(IrohFileRequest { first: u32::MAX, ..request.clone() }).is_none());
        assert!(iroh_file_ask(IrohFileRequest { count: LOT + 1, ..request.clone() }).is_none());
        assert!(iroh_file_ask(IrohFileRequest { room: "../".into(), ..request }).is_none());
        for n in 0..bytes.len() {
            assert!(iroh_file_read(&bytes[..n]).is_none());
        }
        bytes[0] += 1;
        assert!(iroh_file_read(&bytes).is_none());
        bytes[0] = VERSION;
        bytes[37] = 0;
        assert!(iroh_file_read(&bytes).is_none());
        bytes[37] = 1;
        bytes[33..37].fill(255);
        assert!(iroh_file_read(&bytes).is_none());
    }

    #[test]
    fn exact_lots_include_the_partial_last_chunk_and_its_tag() {
        let mut file = example(&vec![3; 8193]);
        let raw = file.write().to_string();
        assert_eq!(iroh_file_sizes(&raw, 0, 8241), Some(vec![4112, 4112, 17]));
        assert_eq!(iroh_file_sizes(&raw, 1, 4129), Some(vec![4112, 17]));
        assert!(iroh_file_sizes(&raw, 1, 4128).is_none());
        assert!(iroh_file_sizes(&raw, 1, 4130).is_none());
        assert!(iroh_file_sizes(&raw, 3, 1).is_none());
        assert_eq!(iroh_file_sizes(&example(&[]).write().to_string(), 0, TAG), Some(vec![16]));
        file.size = MOST_CHUNKS * file.chunk + 1;
        assert!(!iroh_file_valid(&file.write().to_string()));
        file.size = 1;
        file.sha.clear();
        assert!(!iroh_file_valid(&file.write().to_string()));
    }

    #[test]
    fn only_bytes_of_the_original_file_can_be_served_and_the_relay_can_finish_them() {
        let mut data = vec![3; 8193];
        let file = example(&data);
        let raw = file.write().to_string();
        let path = std::env::temp_dir().join(format!("uplink-pieces-{}", hex(&crate::crypto::random::<12>())));
        let path = path.to_str().unwrap();
        fs::write(path, &data).unwrap();
        let after = checksum_of(None, &data[..4096], false);
        let page = iroh_file_index(&raw, path, Some(after)).unwrap().unwrap();
        assert_eq!(page.after.sha.as_deref(), Some(file.sha.as_str()));
        assert_eq!(page.hashes.len(), 2 * DIGEST);
        let sealed = || SealedFile { id: &file.id, key: &file.key, prefix: &file.prefix, size: file.size, chunk: 4096 };
        let mut piece = iroh_file_piece(&raw, path, 1, &page.hashes[..DIGEST]).unwrap().unwrap();
        assert_eq!(piece, seal_chunks(sealed(), 1, &data[4096..8192]));
        piece.extend(seal_chunks(sealed(), 2, &data[8192..]));
        assert_eq!(open_chunks(sealed(), 1, &piece).unwrap(), data[4096..]);
        piece[0] ^= 1;
        assert!(open_chunks(sealed(), 1, &piece).is_none());
        data[4096] ^= 1;
        fs::write(path, &data).unwrap();
        assert!(iroh_file_index(&raw, path, None).unwrap().is_none());
        assert!(iroh_file_piece(&raw, path, 1, &page.hashes[..DIGEST]).unwrap().is_none());
        assert!(iroh_file_piece(&raw, path, 3, &page.hashes[..DIGEST]).unwrap().is_none());
        fs::write(path, &data[..8192]).unwrap();
        assert!(iroh_file_piece(&raw, path, 2, &page.hashes[DIGEST..]).unwrap().is_none());
        fs::remove_file(path).unwrap();
    }
}
