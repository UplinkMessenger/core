// Written by `make`. Change it there.
// ignore_for_file: type=lint
part of '../uplink_core.dart';

const _contract = 0x92c2f2e1;

/// An account, and its key in base64.
typedef AccountKey = ({
  String id,
  String key,
});
AccountKey _readAccountKey(In i) => (id: i.text(), key: i.text());
void _putAccountKey(Out o, AccountKey v) {
  o.text(v.id);
  o.text(v.key);
}

/// What a link says that adds someone.
typedef AddLink = ({
  String username,
  /// The name of the account, or the start of it: at least eight of its digits.
  String? key,
  /// The relay the username is on, where it is not Uplink's own; only ever with a key.
  String? relay,
  /// The code of whoever invited.
  String? referral,
});
AddLink _readAddLink(In i) => (username: i.text(), key: i.maybe(() => i.text()), relay: i.maybe(() => i.text()), referral: i.maybe(() => i.text()));

/// Some of what a browser keeps for the core, sealed by whoever writes it. No bytes: it is to be deleted.
typedef Block = ({
  String name,
  Uint8List? bytes,
});
void _putBlock(Out o, Block v) {
  o.text(v.name);
  o.maybe(v.bytes, (v) => o.bytes(v));
}

/// What goes to an inbox.
typedef Boxed = ({
  /// The key made for this box.
  Uint8List once,
  /// What tells the holder of the ML-KEM key of the second secret.
  Uint8List? sent,
  Uint8List sealed,
});
Boxed _readBoxed(In i) => (once: i.bytes(), sent: i.maybe(() => i.bytes()), sealed: i.bytes());

/// The card of files sent to a friend, as it goes.
typedef Card = ({
  /// What a list and an older version show.
  String line,
  /// The line, and the card under it.
  String words,
  /// The card alone, as JSON.
  String json,
});
Card _readCard(In i) => (line: i.text(), words: i.text(), json: i.text());

/// Where a message that came is kept.
typedef ChatKept = ({
  int thread,
  /// When it is kept as written, which is later than it says where it is news to someone who has read further.
  int at,
  /// Whether it was not here before.
  bool added,
  /// Whether the person is to be told: it is new, and the conversation unread and not muted.
  bool tell,
});
ChatKept _readChatKept(In i) => (thread: i.i64(), at: i.i64(), added: i.flag(), tell: i.flag());

/// A conversation as the list has it.
typedef ChatLine = ({
  int id,
  /// The friend's `@username`.
  String address,
  /// Another number whenever something in it changed that its page shows.
  int rev,
  int made,
  /// The last message in it, of a very long one the start.
  ChatRow? last,
  bool unread,
  /// What was written up to then has been read, on this device or another of the account's.
  int readAt,
  bool archived,
  bool pinned,
  bool muted,
  String? draft,
});
ChatLine _readChatLine(In i) => (id: i.i64(), address: i.text(), rev: i.u32(), made: i.i64(), last: i.maybe(() => _readChatRow(i)), unread: i.flag(), readAt: i.i64(), archived: i.flag(), pinned: i.flag(), muted: i.flag(), draft: i.maybe(() => i.text()));

typedef ChatList = ({
  /// Whether this is all of it, and not only what changed.
  bool whole,
  /// Another number whenever the list itself changed.
  int rev,
  List<ChatLine> chats,
  /// The conversations that are no longer there.
  List<int> gone,
});
ChatList _readChatList(In i) => (whole: i.flag(), rev: i.u32(), chats: i.list(() => _readChatLine(i)), gone: i.i64s());

/// What a person can say of a conversation.
enum ChatMark { pinned, muted, archived }

/// One message, or a line about a call.
typedef ChatRow = ({
  int id,
  String body,
  /// When it was written, in milliseconds.
  int at,
  /// Whether it is the person's own.
  bool out,
  ChatState state,
  /// What a line that is no message is about: `call`.
  String? notice,
});
ChatRow _readChatRow(In i) => (id: i.i64(), body: i.text(), at: i.i64(), out: i.flag(), state: ChatState.values[i.u8()], notice: i.maybe(() => i.text()));

/// The person's word on a conversation.
typedef ChatSaid = ({
  /// The mark and the address, as in `pinned:@maya`.
  String name,
  /// When it was said; below 0 where it was taken off.
  int at,
});
void _putChatSaid(Out o, ChatSaid v) {
  o.text(v.name);
  o.i64(v.at);
}

/// What has become of a message: the first four of the person's own, `Received` of anyone else's.
enum ChatState { sending, sent, delivered, failed, received }

/// The friend's messages nobody has read yet.
typedef ChatUnread = ({
  int total,
  /// The newest of them, the oldest first.
  List<ChatRow> rows,
});
ChatUnread _readChatUnread(In i) => (total: i.u32(), rows: i.list(() => _readChatRow(i)));

/// A file's checksum, or as far as it has got.
typedef Checksum = ({
  /// The SHA-256 in hex, once the file has been read to its end.
  String? sha,
  /// How many bytes have been read.
  int read,
  /// What to go on from.
  Uint8List state,
});
Checksum _readChecksum(In i) => (sha: i.maybe(() => i.text()), read: i.i64(), state: i.bytes());
void _putChecksum(Out o, Checksum v) {
  o.maybe(v.sha, (v) => o.text(v));
  o.i64(v.read);
  o.bytes(v.state);
}

/// How something a person did came out.
typedef Did = ({
  /// Why it was not done; none where it was.
  No? no,
  /// The account it was about, the name as it was typed, and the relay it was typed with.
  String id,
  String name,
  String host,
  /// In how many minutes the directory may be asked again.
  int minutes,
  /// What the directory said was wrong.
  String words,
});
Did _readDid(In i) => (no: i.maybe(() => No.values[i.u8()]), id: i.text(), name: i.text(), host: i.text(), minutes: i.u32(), words: i.text());

/// One of the devices a packet is for, and which of its keys opens it.
typedef Entry = ({
  Uint8List device,
  Uint8List prekey,
});
Entry _readEntry(In i) => (device: i.bytes(), prekey: i.bytes());

/// Files on the card a friend sent.
typedef FilesSent = ({
  /// What the space they are kept in is made of: 64 hex digits.
  String seed,
  /// Each of them as the files' own rules read it, a JSON list.
  String files,
});
FilesSent _readFilesSent(In i) => (seed: i.text(), files: i.text());

/// Who changed in the list of friends. All of them are said once, `whole`, and then only those.
typedef FriendList = ({
  bool whole,
  List<FriendRow> friends,
  /// Who is to be taken out of it before those are put in.
  List<String> gone,
});
FriendList _readFriendList(In i) => (whole: i.flag(), friends: i.list(() => _readFriendRow(i)), gone: i.list(() => i.text()));

/// What happened between this account and someone, for the app to sound, count or pay for.
enum FriendNews { asked, askedAgain, asks, saidYes, accepted, blocked, paidBack, paidKept, plays }

typedef FriendNow = ({
  /// As the record has it, a number or `@username`.
  String address,
  Stands stands,
  /// The installs that are theirs, by the names of their keys, the one they are written to first.
  List<String> installs,
});
FriendNow _readFriendNow(In i) => (address: i.text(), stands: Stands.values[i.u8()], installs: i.list(() => i.text()));

/// The record of someone keys were exchanged with, or of a friend by username.
typedef FriendRecord = ({
  /// A phone number, or `@username`.
  String address,
  /// Whether what goes to them is encrypted: both have the other's key.
  bool on,
  Stands stands,
  /// Their install, by the name of its key, and others that are theirs too.
  String? id,
  List<String> others,
});
void _putFriendRecord(Out o, FriendRecord v) {
  o.text(v.address);
  o.flag(v.on);
  o.u8(v.stands.index);
  o.maybe(v.id, (v) => o.text(v));
  o.list(v.others, (v) => o.text(v));
}

typedef FriendRecords = ({
  List<FriendRecord> all,
  /// Every install in the list of friends by username, whatever they stand at.
  List<String> listed,
  /// The usernames of those who are blocked, each with its `@`.
  List<String> blocked,
});
void _putFriendRecords(Out o, FriendRecords v) {
  o.list(v.all, (v) => _putFriendRecord(o, v));
  o.list(v.listed, (v) => o.text(v));
  o.list(v.blocked, (v) => o.text(v));
}

/// Someone in the list of friends.
typedef FriendRow = ({
  /// The name of their account.
  String id,
  /// How they are kept, where that changed: a JSON object, to which the pictures go as `p` and `bp`.
  String? line,
  /// Their pictures in base64, where those changed.
  String? picture,
  String? banner,
  /// Their wallet, where they signed that it is.
  WalletSaid? wallet,
  /// The host of the relay they are on, where that is another; and whether it is on a network of its own.
  String relay,
  bool beyond,
  /// What was last sent to them there did not reach it.
  bool unreached,
  /// The accounts that claim to be them now, where the person has to choose.
  List<AccountKey> claims,
});
FriendRow _readFriendRow(In i) => (id: i.text(), line: i.maybe(() => i.text()), picture: i.maybe(() => i.text()), banner: i.maybe(() => i.text()), wallet: i.maybe(() => _readWalletSaid(i)), relay: i.text(), beyond: i.flag(), unreached: i.flag(), claims: i.list(() => _readAccountKey(i)));

/// Who vouches for someone, and until when this account does.
typedef FriendVouches = ({
  List<String> by,
  int? until,
});
FriendVouches _readFriendVouches(In i) => (by: i.list(() => i.text()), until: i.maybe(() => i.i64()));

typedef FriendsName = ({
  String friend,
  NameChange change,
});
FriendsName _readFriendsName(In i) => (friend: i.text(), change: _readNameChange(i));

typedef FriendsNow = ({
  /// Whether these are all, and not only those who changed.
  bool whole,
  /// Whether friends can be offered: a relay has answered this device, now or before.
  bool offered,
  List<FriendNow> people,
  /// The addresses there is no record for any more.
  List<String> gone,
});
FriendsNow _readFriendsNow(In i) => (whole: i.flag(), offered: i.flag(), people: i.list(() => _readFriendNow(i)), gone: i.list(() => i.text()));

typedef GainPoint = ({
  int sample,
  double gain,
});
void _putGainPoint(Out o, GainPoint v) {
  o.i64(v.sample);
  o.f64(v.gain);
}

typedef GroupMember = ({
  String id,
  String key,
  /// The address the group has for them, which is what one of its admins wrote.
  String address,
  /// What they are called on this phone; empty where it knows nothing of them.
  String name,
  bool admin,
  bool me,
});
GroupMember _readGroupMember(In i) => (id: i.text(), key: i.text(), address: i.text(), name: i.text(), admin: i.flag(), me: i.flag());
void _putGroupMember(Out o, GroupMember v) {
  o.text(v.id);
  o.text(v.key);
  o.text(v.address);
  o.text(v.name);
  o.flag(v.admin);
  o.flag(v.me);
}

/// A group of friends as the phone keeps it.
typedef GroupRecord = ({
  String id,
  String name,
  /// How many times it has been changed.
  int v,
  /// The person has left it or was taken out.
  bool gone,
  List<GroupMember> members,
});
GroupRecord _readGroupRecord(In i) => (id: i.text(), name: i.text(), v: i.i64(), gone: i.flag(), members: i.list(() => _readGroupMember(i)));
void _putGroupRecord(Out o, GroupRecord v) {
  o.text(v.id);
  o.text(v.name);
  o.i64(v.v);
  o.flag(v.gone);
  o.list(v.members, (v) => _putGroupMember(o, v));
}

/// Where a device takes boxes.
typedef Inbox = ({
  Uint8List key,
  /// Its ML-KEM key, for a post-quantum box.
  Uint8List? kem,
  /// What is in the box and who it is for, in words both ends have.
  String about,
});
void _putInbox(Out o, Inbox v) {
  o.bytes(v.key);
  o.maybe(v.kem, (v) => o.bytes(v));
  o.text(v.about);
}

/// Which of the three this account is in an introduction.
enum IntroRole { asker, mutual, guest }

typedef IntroRow = ({
  String id,
  int at,
  IntroRole role,
  String question,
  /// The friend it came from or went to, and their username.
  String friend,
  String friendName,
  /// Empty while nobody was offered.
  String note,
  /// Whom this person offered.
  String candidateName,
  /// This person said yes; and all of them have.
  bool approved,
  bool connected,
  /// Whom it led to. `peer` is their account, where a message can be written to them.
  String username,
  String peer,
});
IntroRow _readIntroRow(In i) => (id: i.text(), at: i.i64(), role: IntroRole.values[i.u8()], question: i.text(), friend: i.text(), friendName: i.text(), note: i.text(), candidateName: i.text(), approved: i.flag(), connected: i.flag(), username: i.text(), peer: i.text());

typedef Introductions = ({
  /// Whether there can be any now.
  bool open,
  List<IntroRow> items,
});
Introductions _readIntroductions(In i) => (open: i.flag(), items: i.list(() => _readIntroRow(i)));

/// Something kept from one run of the app to the next.
typedef Kept = ({
  String name,
  String value,
});
void _putKept(Out o, Kept v) {
  o.text(v.name);
  o.text(v.value);
}

/// A kind that is on.
typedef KindChoice = ({
  TextKind kind,
  /// The person's own words for it, each as good as a sure sign.
  List<String> words,
});
void _putKindChoice(Out o, KindChoice v) {
  o.u8(v.kind.index);
  o.list(v.words, (v) => o.text(v));
}

/// Which kinds texts are sorted into, and how readily.
typedef KindChoices = ({
  /// The kinds that are on.
  List<KindChoice> on,
  /// How many lesser signs do for a sure one; 0 where none do.
  int lesser,
  /// A text that looks like spam isn't a delivery, a bill or the like, so that "your parcel is held, pay the fee"
  /// doesn't pass for one.
  bool spamFirst,
});
void _putKindChoices(Out o, KindChoices v) {
  o.list(v.on, (v) => _putKindChoice(o, v));
  o.u32(v.lesser);
  o.flag(v.spamFirst);
}

/// Which rows are found, and in what order.
enum Matching { ranked, every, phrase, words, menu, choices, exact, chats }

/// An account that started over with new keys.
typedef Moved = ({
  String old,
  /// Which one it is now, after every move there was. None where that is not certain.
  AccountKey? to,
  /// Those that claim to be it, where they are two or more and the person has not chosen yet.
  List<AccountKey> claims,
});
void _putMoved(Out o, Moved v) {
  o.text(v.old);
  o.maybe(v.to, (v) => _putAccountKey(o, v));
  o.list(v.claims, (v) => _putAccountKey(o, v));
}

/// The person's pictures, in base64: the small one, the sharp one, which is the same where there is no sharper, and the
/// banner.
typedef MyPictures = ({
  String picture,
  String sharp,
  String banner,
});
void _putMyPictures(Out o, MyPictures v) {
  o.text(v.picture);
  o.text(v.sharp);
  o.text(v.banner);
}

/// What this account says of itself.
typedef MyProfile = ({
  /// Empty where it has none.
  String username,
  String name,
  String bio,
  String status,
  /// The pictures, where one of them changed since they were last said.
  MyPictures? pictures,
  /// The accounts on other networks it shows, `{"github": "maya"}`.
  String links,
  /// What it wears, and the links it put there itself, as they are sent.
  String cosmetics,
  String own,
  List<ProfilePart> parts,
  /// Which of the account's devices this one is, and how many there are.
  int device,
  int devices,
});
void _putMyProfile(Out o, MyProfile v) {
  o.text(v.username);
  o.text(v.name);
  o.text(v.bio);
  o.text(v.status);
  o.maybe(v.pictures, (v) => _putMyPictures(o, v));
  o.text(v.links);
  o.text(v.cosmetics);
  o.text(v.own);
  o.list(v.parts, (v) => _putProfilePart(o, v));
  o.u32(v.device);
  o.u32(v.devices);
}

typedef NameChange = ({
  String username,
  /// The account it leads to.
  String other,
  int at,
  NameKind kind,
  /// The friend who said so.
  String? by,
});
NameChange _readNameChange(In i) => (username: i.text(), other: i.text(), at: i.i64(), kind: NameKind.values[i.u8()], by: i.maybe(() => i.text()));

/// Why a name is not as it was.
enum NameKind { friend, none, changed, old, contradicts, told }

/// Someone under a username, and since when.
typedef NamedSince = ({
  String username,
  int at,
});
void _putNamedSince(Out o, NamedSince v) {
  o.text(v.username);
  o.i64(v.at);
}

/// What the watch on names found.
typedef NamesWatched = ({
  /// This account's own name, where something is wrong with it.
  NameChange? own,
  /// What friends say of it.
  List<NameChange> told,
  List<FriendsName> friends,
  /// When a name was last asked about, 0 where none was, and how many are watched.
  int asked,
  int watched,
});
NamesWatched _readNamesWatched(In i) => (own: i.maybe(() => _readNameChange(i)), told: i.list(() => _readNameChange(i)), friends: i.list(() => _readFriendsName(i)), asked: i.i64(), watched: i.u32());

/// What became of something given to the routes.
typedef NetSent = ({
  /// Whether the routes know anyone of that name.
  bool known,
  /// Whether one of them took it.
  bool sent,
  /// Whether it is kept for them until they are there.
  bool held,
  /// Whether they have said already that it came.
  bool acked,
  /// Whether what goes to them waits at this app's relay for theirs to be reached.
  bool waits,
  /// What each route that did not take it said, after its name: `hub: not up`.
  List<String> why,
});
void _putNetSent(Out o, NetSent v) {
  o.flag(v.known);
  o.flag(v.sent);
  o.flag(v.held);
  o.flag(v.acked);
  o.flag(v.waits);
  o.list(v.why, (v) => o.text(v));
}

/// So many new devices of a friend's were heard from at about the same time.
typedef NewDevices = ({
  int at,
  int count,
});
NewDevices _readNewDevices(In i) => (at: i.i64(), count: i.i64());

/// Why something a person did was not done.
enum No { chooseName, notAnAddress, unlinked, nobody, elsewhere, notPassedOn, oldVersion, otherKey, you, notTheirs, unknown, busy, cannotCheck, trouble, notHere, onlyFriends, notSigned, gone, question, settings }

/// What can be seen of a packet without opening it.
typedef Outside = ({
  /// The key made for it, which no other packet has.
  Uint8List once,
  bool postQuantum,
  List<Entry> entries,
});
Outside _readOutside(In i) => (once: i.bytes(), postQuantum: i.flag(), entries: i.list(() => _readEntry(i)));

typedef PastChat = ({
  String address,
  /// Oldest first.
  List<PastRow> rows,
});
PastChat _readPastChat(In i) => (address: i.text(), rows: i.list(() => _readPastRow(i)));

/// A message as the devices of an account hand it to one another.
typedef PastRow = ({
  String body,
  int at,
  bool out,
  /// Its own name; empty where it has none.
  String mid,
  /// When the device that hands it over kept it.
  int kept,
});
PastRow _readPastRow(In i) => (body: i.text(), at: i.i64(), out: i.flag(), mid: i.text(), kept: i.i64());
void _putPastRow(Out o, PastRow v) {
  o.text(v.body);
  o.i64(v.at);
  o.flag(v.out);
  o.text(v.mid);
  o.i64(v.kept);
}

/// One part of the person's own profile, and when it was last changed on any of the account's devices.
typedef ProfilePart = ({
  String part,
  int at,
});
void _putProfilePart(Out o, ProfilePart v) {
  o.text(v.part);
  o.i64(v.at);
}

/// A profile picture at its three sizes, each a square JPEG. Empty where none is small enough.
typedef ProfileSizes = ({
  Uint8List sharp,
  Uint8List small,
  Uint8List full,
});
ProfileSizes _readProfileSizes(In i) => (sharp: i.bytes(), small: i.bytes(), full: i.bytes());

/// The rail's order as it is kept.
typedef Rail = ({
  String order,
  /// The same as the account's other devices are given it, which is without what is open here.
  String shared,
  /// When the person last changed it, on any device.
  int at,
});
Rail _readRail(In i) => (order: i.text(), shared: i.text(), at: i.i64());

/// A folder on the rail.
typedef RailFolder = ({
  String id,
  /// Empty where the person gave it none: the names of what is in it stand for it.
  String name,
  /// One of the circles' colours, or empty.
  String hue,
  bool open,
  /// The keys in it, in order, of what is there now and what is not.
  List<String> items,
});
RailFolder _readRailFolder(In i) => (id: i.text(), name: i.text(), hue: i.text(), open: i.flag(), items: i.list(() => i.text()));

/// One place on the rail as it is drawn: a folder with the things of it that are there now, or a thing alone.
typedef RailSlot = ({
  RailFolder? folder,
  List<String> items,
});
RailSlot _readRailSlot(In i) => (folder: i.maybe(() => _readRailFolder(i)), items: i.list(() => i.text()));

/// A device a packet is for, and the short-lived keys it offered.
typedef Reader = ({
  /// Its name, 16 bytes.
  Uint8List device,
  /// The name of its keys, 4 bytes.
  Uint8List prekey,
  Uint8List key,
  /// Its ML-KEM key, for a post-quantum packet.
  Uint8List? kem,
});
void _putReader(Out o, Reader v) {
  o.bytes(v.device);
  o.bytes(v.prekey);
  o.bytes(v.key);
  o.maybe(v.kem, (v) => o.bytes(v));
}

/// A picture as an assistant takes one.
typedef ReadyPicture = ({
  /// `image/png`, `image/jpeg`, `image/gif` or `image/webp`.
  String mime,
  Uint8List picture,
});
ReadyPicture _readReadyPicture(In i) => (mime: i.text(), picture: i.bytes());

/// A message to put in a summary's words, and how many bytes there are for it after the name it is said under.
typedef RecapLine = ({
  String text,
  int room,
});
void _putRecapLine(Out o, RecapLine v) {
  o.text(v.text);
  o.u32(v.room);
}

/// A piece of one message: as many of its letters (UTF-16's, as Dart counts them), and how they read there, with
/// one space for every gap and none at its ends.
typedef RecapPiece = ({
  int letters,
  String text,
});
RecapPiece _readRecapPiece(In i) => (letters: i.u32(), text: i.text());

/// The relay this account is signed in to.
typedef RelayHere = ({
  /// Where it says it is, and where it was dialled. Both are empty where there is none.
  String address,
  String dialled,
  /// Whether the account is signed in to it now.
  bool up,
  /// Since when it runs, in milliseconds; 0 where it does not say.
  int since,
  /// Where this account lives, as it signed it itself; empty where it has not yet.
  String home,
});
void _putRelayHere(Out o, RelayHere v) {
  o.text(v.address);
  o.text(v.dialled);
  o.flag(v.up);
  o.i64(v.since);
  o.text(v.home);
}

/// The routes as they are now.
typedef Routes = ({
  /// Whether one that costs nothing is up.
  bool up,
  /// The relay this device is signed in to; empty where that is not known.
  String relay,
  /// This device's number on the account's list; none where it is in no account.
  String? device,
});
void _putRoutes(Out o, Routes v) {
  o.flag(v.up);
  o.text(v.relay);
  o.maybe(v.device, (v) => o.text(v));
}

/// A sign that a chat with a stranger is a scam, those of the name first. What each is in words is the screens' to
/// say (lib/inbox/scams.dart).
enum ScamSign { telegram, hearts, dressed, romance, flirt, emoji, invest, support, money, job }

/// What the code on the other's screen is.
enum Scanned { same, other, notOne }

/// Something `seal` sealed, with what opens it.
typedef Sealed = ({
  Uint8List key,
  Uint8List bound,
  Uint8List sealed,
});
void _putSealed(Out o, Sealed v) {
  o.bytes(v.key);
  o.bytes(v.bound);
  o.bytes(v.sealed);
}

/// A file that is sealed, as what tells of it in the space says.
typedef SealedFile = ({
  Uint8List key,
  /// What each chunk's nonce begins with: eight bytes.
  Uint8List prefix,
  /// Its id, in hex.
  String id,
  /// How many bytes it has, unsealed.
  int size,
  /// And each chunk of it but the last.
  int chunk,
});
void _putSealedFile(Out o, SealedFile v) {
  o.bytes(v.key);
  o.bytes(v.prefix);
  o.text(v.id);
  o.i64(v.size);
  o.u32(v.chunk);
}

/// Some chunks as they are sent, and the SHA-256 of them all, in hex.
typedef SealedPiece = ({
  Uint8List bytes,
  String sha,
});
SealedPiece _readSealedPiece(In i) => (bytes: i.bytes(), sha: i.text());

typedef SearchFound = ({
  /// How many there are, with those left out.
  int total,
  /// The places of those found, among the rows asked about.
  List<int> places,
  /// Those a menu has only for what is said about them.
  List<int> about,
});
SearchFound _readSearchFound(In i) => (total: i.u32(), places: i.u32s(), about: i.u32s());

/// A message as it is searched.
typedef SearchMessage = ({
  int at,
  String title,
  /// What it is found by too: who said it, and where. None where that is what the one before it has.
  String? about,
});
void _putSearchMessage(Out o, SearchMessage v) {
  o.i64(v.at);
  o.text(v.title);
  o.maybe(v.about, (v) => o.text(v));
}

typedef SearchRow = ({
  /// Rows of a lower one come first.
  int group,
  int at,
  /// What decides between two alike.
  String title,
  String text,
  String about,
});
void _putSearchRow(Out o, SearchRow v) {
  o.i32(v.group);
  o.i64(v.at);
  o.text(v.title);
  o.text(v.text);
  o.text(v.about);
}

/// A signature to check: whose it says it is, and over what.
typedef Signed = ({
  /// The public key.
  Uint8List by,
  Uint8List message,
  Uint8List signature,
});
void _putSigned(Out o, Signed v) {
  o.bytes(v.by);
  o.bytes(v.message);
  o.bytes(v.signature);
}

/// A small picture, and the size of the one it is of.
typedef SmallPicture = ({
  int width,
  int height,
  Uint8List png,
});
SmallPicture _readSmallPicture(In i) => (width: i.u32(), height: i.u32(), png: i.bytes());

/// How far a space has been read.
typedef SpaceRead = ({
  String seed,
  int at,
});
void _putSpaceRead(Out o, SpaceRead v) {
  o.text(v.seed);
  o.i64(v.at);
}

/// How strict the Spam filter is, and the person's own lists, which come before any sign.
typedef SpamChoices = ({
  /// The signs that aren't looked for.
  List<SpamSign> off,
  /// How many of the rest make a text spam.
  int signs,
  /// It takes one more where the text has a sign-in code: that often comes with a link and "act immediately".
  bool spareCodes,
  /// And one more from a short code: a company's, whose bills speak of paying and of links.
  bool spareShortCodes,
  /// A strong sign counts as two.
  bool strongDouble,
  List<String> alwaysWords,
  List<String> neverWords,
  /// Numbers, addresses or parts of names.
  List<String> alwaysSenders,
  List<String> neverSenders,
});
void _putSpamChoices(Out o, SpamChoices v) {
  o.list(v.off, (v) => o.u8(v.index));
  o.u32(v.signs);
  o.flag(v.spareCodes);
  o.flag(v.spareShortCodes);
  o.flag(v.strongDouble);
  o.list(v.alwaysWords, (v) => o.text(v));
  o.list(v.neverWords, (v) => o.text(v));
  o.list(v.alwaysSenders, (v) => o.text(v));
  o.list(v.neverSenders, (v) => o.text(v));
}

/// A sign that a text is spam. What each is in words is the screens' to say (lib/plugins/spam.dart).
enum SpamSign { link, email, prize, pressure, money, delivery, job, abroad, hidden, lonely, toll, replyy, shortlink, opener, brand }

/// Whether a text is spam, and why.
typedef SpamVerdict = ({
  bool spam,
  /// Those it shows. None were looked for where one of the person's lists decided.
  List<SpamSign> signs,
  /// How many it would take.
  int needed,
  /// The word on the person's list that made it spam.
  String? word,
  /// Its sender is on the person's list of spam.
  bool sender,
});
SpamVerdict _readSpamVerdict(In i) => (spam: i.flag(), signs: i.list(() => SpamSign.values[i.u8()]), needed: i.u32(), word: i.maybe(() => i.text()), sender: i.flag());

/// How far two people are with being friends, as this device has it.
enum Stands { nothing, want, asked, invited, yes }

/// What a stranger likely is.
enum StrangerGuess { spam, business, person }

/// What a text from a stranger is about, in the order they are asked.
enum TextKind { debt, political, sales, scams, reminders, food, deliveries, appointments, notices }

/// What came of making a small picture.
typedef Thumbnail = ({
  /// Only this device's own codec may open it (HEIC, or too large to open whole).
  bool codec,
  SmallPicture? made,
});
Thumbnail _readThumbnail(In i) => (codec: i.flag(), made: i.maybe(() => _readSmallPicture(i)));

/// What the map goes by in a message.
typedef TopicMark = ({
  int at,
  /// Someone else wrote the one before.
  bool turn,
  bool mine,
  /// Ends on a question.
  bool asks,
  /// The first of its day.
  bool day,
  bool bookmark,
  /// The place after the last message of a fold that begins here; 0 where none does.
  int fold,
});
void _putTopicMark(Out o, TopicMark v) {
  o.i64(v.at);
  o.flag(v.turn);
  o.flag(v.mine);
  o.flag(v.asks);
  o.flag(v.day);
  o.flag(v.bookmark);
  o.u32(v.fold);
}

/// How a chat is cut.
typedef TopicRules = ({
  /// The fewest messages a section is ended after, but for a day, a long pause or a bookmark.
  int fewest,
  /// The most it has.
  int most,
  /// How many of the newest messages are read for what they are about.
  int reach,
  /// Only our own messages begin a section: a chat with an assistant.
  bool turns,
});
void _putTopicRules(Out o, TopicRules v) {
  o.u32(v.fewest);
  o.u32(v.most);
  o.u32(v.reach);
  o.flag(v.turns);
}

/// A section, from where the one before it ended.
typedef TopicSection = ({
  /// The place after its last message.
  int end,
  /// The same for all sections about the same thing.
  int group,
});
TopicSection _readTopicSection(In i) => (end: i.u32(), group: i.u32());

/// A username as it is typed, and the relay it is on, where one is typed after it.
typedef Username = ({
  String name,
  String? relay,
});
Username _readUsername(In i) => (name: i.text(), relay: i.maybe(() => i.text()));

/// A voice for the mix.
typedef VoiceTrack = ({
  String path,
  /// How loud it is to be, from each of these samples on. As it was recorded until the first.
  List<GainPoint> gains,
  /// Where its samples are to go too, as they are.
  String? alone,
});
void _putVoiceTrack(Out o, VoiceTrack v) {
  o.text(v.path);
  o.list(v.gains, (v) => _putGainPoint(o, v));
  o.maybe(v.alone, (v) => o.text(v));
}

typedef WalletSaid = ({
  int chain,
  String address,
});
WalletSaid _readWalletSaid(In i) => (chain: i.i64(), address: i.text());

/// What a waveform is drawn from.
typedef Waveform = ({
  /// How loud it gets in each stretch of it, 0 to 1.
  List<double> peaks,
  /// How many samples it has.
  int samples,
});
Waveform _readWaveform(In i) => (peaks: i.f64s(), samples: i.i64());

/// How something goes to someone.
enum Way { sealed, quiet, every, clear }

/// What became of something that was sent to someone.
typedef Went = ({
  bool sent,
  /// Another relay took it for them.
  bool passedOn,
  /// The relay keeps it until they are there.
  bool held,
  /// They are there now.
  bool here,
});
void _putWent(Out o, Went v) {
  o.flag(v.sent);
  o.flag(v.passedOn);
  o.flag(v.held);
  o.flag(v.here);
}

/// What a directory of usernames answered.
typedef WhoIs = ({
  /// Whose the name is; none where it is nobody's.
  AccountKey? who,
  /// Where they live, as they signed it; empty where that is not known.
  String home,
  /// Whether this account's own relay answered for its own names.
  bool here,
  /// Whether the relay they are on passes packets on to other relays.
  bool talks,
  /// Why it could not be asked, in words for the person. Empty where it was.
  String trouble,
  /// It could not, because this account has asked too often within the hour.
  bool tooMany,
});
void _putWhoIs(Out o, WhoIs v) {
  o.maybe(v.who, (v) => _putAccountKey(o, v));
  o.text(v.home);
  o.flag(v.here);
  o.flag(v.talks);
  o.text(v.trouble);
  o.flag(v.tooMany);
}

/// A secret for the holder of a key, and what tells them of it.
typedef Wrapped = ({
  /// What goes to them: 1,088 bytes.
  Uint8List sent,
  /// The secret, 32 bytes, which both have then.
  Uint8List secret,
});
Wrapped _readWrapped(In i) => (sent: i.bytes(), secret: i.bytes());

/// Finds `query` in rows whose texts are folded as it is, `words` being its words. No more than `limit`; 0 for
/// all.
SearchFound searchRows({required List<SearchRow> rows, required Matching matching, required String query, required List<String> words, required int limit}) => _door.call(0, (o) {
      o.list(rows, (v) => _putSearchRow(o, v));
      o.u8(matching.index);
      o.text(query);
      o.list(words, (v) => o.text(v));
      o.u32(limit);
    }, (i) => _readSearchFound(i));

/// Begins to keep messages, and gives the number they are asked for by.
Future<int> searchOpen() => _door.ask(1, (o) {}, (i) => i.u32());

/// Keeps more, after those already there. Their places are counted from the first.
Future<void> searchAdd(int search, List<SearchMessage> messages) => _door.ask(2, (o) {
      o.u32(search);
      o.list(messages, (v) => _putSearchMessage(o, v));
    }, (i) {});

/// The sixty messages that best answer what was typed, as `Ranked` has them. `ask` is higher each time: once a
/// later one has come this one is given up, and there is none.
Future<SearchFound?> searchFind({required int search, required String typed, required int ask}) => _door.ask(3, (o) {
      o.u32(search);
      o.text(typed);
      o.i64(ask);
    }, (i) => i.maybe(() => _readSearchFound(i)));

/// Lets them go. One being searched is given up.
Future<void> searchClose(int search) => _door.ask(4, (o) => o.u32(search), (i) {});

/// Cuts a chat, given oldest first, into sections. `words` are those of its newest messages, the last of them
/// the newest's: as many as `reach`, and five more to look back on.
List<TopicSection> topicSections({required TopicRules rules, required List<TopicMark> marks, required List<List<int>> words}) => _door.call(5, (o) {
      _putTopicRules(o, rules);
      o.list(marks, (v) => _putTopicMark(o, v));
      o.list(words, (v) => o.u32s(v));
    }, (i) => i.list(() => _readTopicSection(i)));

/// Cuts each message into as few pieces as fit its room. One that fits, or says nothing, is one piece.
List<List<RecapPiece>> recapPieces(List<RecapLine> lines) => _door.call(6, (o) => o.list(lines, (v) => _putRecapLine(o, v)), (i) => i.list(() => i.list(() => _readRecapPiece(i))));

/// The sign-in code in a text, its digits alone: 4 to 8 of them, or 123-456, in 400 letters at most that speak of
/// a code. What the Codes section, Android's "Copy 482913" and Ghost Keyboard all go by.
String? signInCode(String text) => _door.call(7, (o) => o.text(text), (i) => i.maybe(() => i.text()));

/// What a text from a stranger is about: the first of the kinds that are on to find itself in it.
TextKind? textKind({required String text, required List<String> senders, required KindChoices choices}) => _door.call(8, (o) {
      o.text(text);
      o.list(senders, (v) => o.text(v));
      _putKindChoices(o, choices);
    }, (i) => i.maybe(() => TextKind.values[i.u8()]));

/// Whether a text from a stranger is spam, and why.
SpamVerdict judgeSpam({required String text, required List<String> senders, required SpamChoices choices}) => _door.call(9, (o) {
      o.text(text);
      o.list(senders, (v) => o.text(v));
      _putSpamChoices(o, choices);
    }, (i) => _readSpamVerdict(i));

/// What a stranger likely is, by their number and their last words.
StrangerGuess strangerGuess(String sender, String text) => _door.call(10, (o) {
      o.text(sender);
      o.text(text);
    }, (i) => StrangerGuess.values[i.u8()]);

/// The signs of a scam in a chat's name and what a stranger last wrote in it.
List<ScamSign> scamSigns(String name, String text) => _door.call(11, (o) {
      o.text(name);
      o.text(text);
    }, (i) => i.list(() => ScamSign.values[i.u8()]));

/// Whether Android makes no notification for a text, because the list hides it. `choices` is what
/// lib/plugins/notify_hush.dart wrote; with none written, or none that can be read, every text is told of.
bool hushesText({required String choices, required int thread, required List<String> senders, required bool group, required bool stranger, required String text}) => _door.call(12, (o) {
      o.text(choices);
      o.i64(thread);
      o.list(senders, (v) => o.text(v));
      o.flag(group);
      o.flag(stranger);
      o.text(text);
    }, (i) => i.flag());

/// Gets the rules ready before the first text is asked about, so that a list about to be drawn doesn't wait.
Future<void> readyTextRules() => _door.ask(13, (o) {}, (i) {});

/// A PNG of `picture`, no more than 160 pixels either way and `most` bytes.
Future<Thumbnail> thumbnail(Uint8List picture, int most) => _door.ask(14, (o) {
      o.bytes(picture);
      o.u32(most);
    }, (i) => _readThumbnail(i));

/// The same of the picture in the file at `path`.
Future<Thumbnail> fileThumbnail(String path, int most) => _door.ask(15, (o) {
      o.text(path);
      o.u32(most);
    }, (i) => _readThumbnail(i));

/// A profile picture of a square of pixels (RGBA), `side` each way. None where not even the sharp one fits.
Future<ProfileSizes?> profileSizes(Uint8List rgba, int side) => _door.ask(16, (o) {
      o.bytes(rgba);
      o.u32(side);
    }, (i) => i.maybe(() => _readProfileSizes(i)));

/// Pixels (RGBA) as a JPEG of the first of `qualities` that takes no more than `most` bytes. None where none
/// does.
Future<Uint8List?> jpegWithin({required Uint8List rgba, required int width, required int height, required Uint8List qualities, required int most}) => _door.ask(17, (o) {
      o.bytes(rgba);
      o.u32(width);
      o.u32(height);
      o.bytes(qualities);
      o.u32(most);
    }, (i) => i.maybe(() => i.bytes()));

/// Pixels (RGBA) as a JPEG with every pixel's colour kept.
Future<Uint8List?> jpegWhole({required Uint8List rgba, required int width, required int height, required int quality}) => _door.ask(18, (o) {
      o.bytes(rgba);
      o.u32(width);
      o.u32(height);
      o.u8(quality);
    }, (i) => i.maybe(() => i.bytes()));

/// Cuts a drawing (RGBA pixels) out of its plain or checkered ground and gives it a white rim, as a PNG. None
/// where it has no such ground: it can be seen through already, or its edges are part of it.
Future<Uint8List?> stickerCutout({required Uint8List rgba, required int width, required int height}) => _door.ask(19, (o) {
      o.bytes(rgba);
      o.u32(width);
      o.u32(height);
    }, (i) => i.maybe(() => i.bytes()));

/// The picture at `path` as Claude takes one: as it is where that fits, else smaller, or a JPEG. None where it
/// is no picture that can be opened here.
Future<ReadyPicture?> assistantPicture(String path) => _door.ask(20, (o) => o.text(path), (i) => i.maybe(() => _readReadyPicture(i)));

/// Mixes voices into one, at `out`. Their files begin with `header` bytes that are no sound; what is written has
/// none.
Future<void> mixVoices({required List<VoiceTrack> voices, required int header, required String out}) => _door.ask(21, (o) {
      o.list(voices, (v) => _putVoiceTrack(o, v));
      o.u32(header);
      o.text(out);
    }, (i) {});

/// The waveform of the sound at `path`, past a `header` of so many bytes: the loudest of each `step` samples.
Future<Waveform> waveform({required String path, required int header, required int step}) => _door.ask(22, (o) {
      o.text(path);
      o.u32(header);
      o.u32(step);
    }, (i) => _readWaveform(i));

/// Makes a voice of the sound a device decoded to `raw` (`rate` samples a second for each of its `channels`, side
/// by side): a WAV at `wav`, for a player, there only once all of it is on the disk. Until then it is
/// `.part.wav`. Its waveform has a reading for each tenth of a second.
Future<Waveform> voiceWav({required String raw, required int rate, required int channels, required String wav}) => _door.ask(23, (o) {
      o.text(raw);
      o.u32(rate);
      o.u32(channels);
      o.text(wav);
    }, (i) => _readWaveform(i));

/// Goes on from `after` with `bytes`, of a file that comes a piece at a time; its last piece ends it.
Checksum checksumOf({Checksum? after, required Uint8List bytes, required bool last}) => _door.call(24, (o) {
      o.maybe(after, (v) => _putChecksum(o, v));
      o.bytes(bytes);
      o.flag(last);
    }, (i) => _readChecksum(i));

/// Bytes made smaller, as gzip has them.
Uint8List gzip(Uint8List bytes) => _door.call(25, (o) => o.bytes(bytes), (i) => i.bytes());

/// What `gzip` packed; none for what is not that, whole.
Uint8List? gunzip(Uint8List packed) => _door.call(26, (o) => o.bytes(packed), (i) => i.maybe(() => i.bytes()));

/// Seals `count` chunks of the file at `path`, from `first` on, or as many as there are. None where it has
/// become shorter than it was said to be.
Future<SealedPiece?> sealPiece({required SealedFile file, required String path, required int first, required int count}) => _door.ask(27, (o) {
      _putSealedFile(o, file);
      o.text(path);
      o.u32(first);
      o.u32(count);
    }, (i) => i.maybe(() => _readSealedPiece(i)));

/// Seals the chunks in `plain`, which begins with the `first` and ends where one does.
Future<Uint8List> sealChunks({required SealedFile file, required int first, required Uint8List plain}) => _door.ask(28, (o) {
      _putSealedFile(o, file);
      o.u32(first);
      o.bytes(plain);
    }, (i) => i.bytes());

/// Opens the sealed chunks in `sealed`, which begins with the `first`. None where one was changed, moved, cut
/// short or sealed with another key.
Future<Uint8List?> openChunks({required SealedFile file, required int first, required Uint8List sealed}) => _door.ask(29, (o) {
      _putSealedFile(o, file);
      o.u32(first);
      o.bytes(sealed);
    }, (i) => i.maybe(() => i.bytes()));

/// Reads at most `most` bytes more of the file at `path` into its checksum, from where `after` left off (none
/// at its start). A large file is asked for in parts, so that it can be told how far it is and never keeps a
/// thread from the rest for long.
Future<Checksum> checksum({required String path, Checksum? after, required int most}) => _door.ask(30, (o) {
      o.text(path);
      o.maybe(after, (v) => _putChecksum(o, v));
      o.i64(most);
    }, (i) => _readChecksum(i));

/// A new private key.
Uint8List newKey() => _door.call(31, (o) {}, (i) => i.bytes());

/// Whether 32 bytes are a private key, as all but one in 2^32 are.
bool keyFits(Uint8List own) => _door.call(32, (o) => o.bytes(own), (i) => i.flag());

/// The public key of a private one; none for 32 bytes that are no private key, as one in 2^32 is.
Uint8List? publicKey(Uint8List own) => _door.call(33, (o) => o.bytes(own), (i) => i.maybe(() => i.bytes()));

/// The whole point a public key stands for: 4, then x and y, 65 bytes. None for one that is no public key.
Uint8List? publicPoint(Uint8List key) => _door.call(34, (o) => o.bytes(key), (i) => i.maybe(() => i.bytes()));

/// What the holders of two keys both arrive at: the x of one's private times the other's public. Never a key
/// by itself, always through `hkdf` first. None for a peer that is no public key.
Uint8List? agree(Uint8List own, Uint8List peer) => _door.call(35, (o) {
      o.bytes(own);
      o.bytes(peer);
    }, (i) => i.maybe(() => i.bytes()));

/// The key two people share for their conversation, by the private key of one and the public key of the other.
/// None for a peer that is no public key.
Uint8List? conversationKey(Uint8List own, Uint8List peer) => _door.call(36, (o) {
      o.bytes(own);
      o.bytes(peer);
    }, (i) => i.maybe(() => i.bytes()));

/// A signature over `message`, the same each time.
Uint8List? sign(Uint8List own, Uint8List message) => _door.call(37, (o) {
      o.bytes(own);
      o.bytes(message);
    }, (i) => i.maybe(() => i.bytes()));

/// Whether `signature` is over `message` by the holder of `by`: a public key, or the whole point of one.
bool verify({required Uint8List by, required Uint8List message, required Uint8List signature}) => _door.call(38, (o) {
      o.bytes(by);
      o.bytes(message);
      o.bytes(signature);
    }, (i) => i.flag());

/// `verify`, for many.
Future<List<bool>> verifyAll(List<Signed> signed) => _door.ask(39, (o) => o.list(signed, (v) => _putSigned(o, v)), (i) => i.list(() => i.flag()));

/// The key for what goes by a route between this device, whose private key is `own`, and each of `peers`, by
/// their public keys. None for one that is no public key.
Future<List<Uint8List?>> routeKeys(Uint8List own, List<Uint8List> peers) => _door.ask(40, (o) {
      o.bytes(own);
      o.list(peers, (v) => o.bytes(v));
    }, (i) => i.list(() => i.maybe(() => i.bytes())));

/// `clear` from one name to another (16 bytes each), who share the key `pair`, for each of `readers`. It is
/// post-quantum where all of them have an ML-KEM key here, `bound` in the way older builds can't read. None
/// where a key is none.
Uint8List? packetSeal({required Uint8List from, required Uint8List to, required Uint8List pair, required Uint8List clear, required List<Reader> readers, required bool bound}) => _door.call(41, (o) {
      o.bytes(from);
      o.bytes(to);
      o.bytes(pair);
      o.bytes(clear);
      o.list(readers, (v) => _putReader(o, v));
      o.flag(bound);
    }, (i) => i.maybe(() => i.bytes()));

/// What was said in a packet, to the holder of the private key `own` and the seed of an ML-KEM key, which are
/// those its entry for `device` names. None where anything does not fit.
Uint8List? packetOpen({required Uint8List from, required Uint8List to, required Uint8List pair, required Uint8List packet, required Uint8List device, required Uint8List own, Uint8List? seed}) => _door.call(42, (o) {
      o.bytes(from);
      o.bytes(to);
      o.bytes(pair);
      o.bytes(packet);
      o.bytes(device);
      o.bytes(own);
      o.maybe(seed, (v) => o.bytes(v));
    }, (i) => i.maybe(() => i.bytes()));

/// A packet's outside; none for what is no packet, or of a scheme from after this build.
Outside? packetOutside(Uint8List packet) => _door.call(43, (o) => o.bytes(packet), (i) => i.maybe(() => _readOutside(i)));

/// SHA-256: 32 bytes.
Uint8List sha256(Uint8List bytes) => _door.call(44, (o) => o.bytes(bytes), (i) => i.bytes());

/// Keccak-256, as Ethereum has it: not the SHA-3 it became.
Uint8List keccak256(Uint8List bytes) => _door.call(45, (o) => o.bytes(bytes), (i) => i.bytes());

/// HMAC-SHA256: 32 bytes.
Uint8List hmac(Uint8List key, Uint8List bytes) => _door.call(46, (o) {
      o.bytes(key);
      o.bytes(bytes);
    }, (i) => i.bytes());

/// HKDF-SHA256 (RFC 5869): `length` bytes for one purpose, `info`, out of a secret that is no key yet.
Uint8List hkdf({required Uint8List secret, required Uint8List salt, required Uint8List info, required int length}) => _door.call(47, (o) {
      o.bytes(secret);
      o.bytes(salt);
      o.bytes(info);
      o.u32(length);
    }, (i) => i.bytes());

/// Random bytes for a key, a name or a salt.
Uint8List randomBytes(int count) => _door.call(48, (o) => o.u32(count), (i) => i.bytes());

/// `clear` sealed with AES-256-GCM and bound to some words, which have to be said again to open it: a nonce of
/// 12 random bytes, what was sealed, and a tag of 16.
Uint8List seal({required Uint8List key, required Uint8List bound, required Uint8List clear}) => _door.call(49, (o) {
      o.bytes(key);
      o.bytes(bound);
      o.bytes(clear);
    }, (i) => i.bytes());

/// What `seal` sealed; none where any of it is not what it was sealed with.
Uint8List? unseal({required Uint8List key, required Uint8List bound, required Uint8List sealed}) => _door.call(50, (o) {
      o.bytes(key);
      o.bytes(bound);
      o.bytes(sealed);
    }, (i) => i.maybe(() => i.bytes()));

/// `seal` for the two ends that count a nonce of their own and so need not send it. It must never be the same
/// twice for one key.
Uint8List sealAt({required Uint8List key, required Uint8List nonce, required Uint8List bound, required Uint8List clear}) => _door.call(51, (o) {
      o.bytes(key);
      o.bytes(nonce);
      o.bytes(bound);
      o.bytes(clear);
    }, (i) => i.bytes());

Uint8List? unsealAt({required Uint8List key, required Uint8List nonce, required Uint8List bound, required Uint8List sealed}) => _door.call(52, (o) {
      o.bytes(key);
      o.bytes(nonce);
      o.bytes(bound);
      o.bytes(sealed);
    }, (i) => i.maybe(() => i.bytes()));

/// `seal_at`, with ChaCha20-Poly1305 (RFC 8439).
Uint8List chachaSeal({required Uint8List key, required Uint8List nonce, required Uint8List bound, required Uint8List clear}) => _door.call(53, (o) {
      o.bytes(key);
      o.bytes(nonce);
      o.bytes(bound);
      o.bytes(clear);
    }, (i) => i.bytes());

Uint8List? chachaUnseal({required Uint8List key, required Uint8List nonce, required Uint8List bound, required Uint8List sealed}) => _door.call(54, (o) {
      o.bytes(key);
      o.bytes(nonce);
      o.bytes(bound);
      o.bytes(sealed);
    }, (i) => i.maybe(() => i.bytes()));

/// `sha256`, for what is large.
Future<Uint8List> sha256Large(Uint8List bytes) => _door.ask(55, (o) => o.bytes(bytes), (i) => i.bytes());

/// `unseal`, for many; none for one there is none of, too.
Future<List<Uint8List?>> unsealAll(List<Sealed?> all) => _door.ask(56, (o) => o.list(all, (v) => o.maybe(v, (v) => _putSealed(o, v))), (i) => i.list(() => i.maybe(() => i.bytes())));

/// The seed of an account's recovery words, written with one space between them (BIP-39): 64 bytes.
Uint8List wordsSeed(String words, String passphrase) => _door.call(57, (o) {
      o.text(words);
      o.text(passphrase);
    }, (i) => i.bytes());

/// PBKDF2 with HMAC-SHA256: a key of 32 bytes.
Future<Uint8List> pbkdf2({required Uint8List words, required Uint8List salt, required int rounds}) => _door.ask(58, (o) {
      o.bytes(words);
      o.bytes(salt);
      o.u32(rounds);
    }, (i) => i.bytes());

/// Argon2id (RFC 9106): a key of 32 bytes, in `memory` KiB gone over `passes` times.
Future<Uint8List> argon2id({required Uint8List password, required Uint8List salt, required int memory, required int passes, required int lanes}) => _door.ask(59, (o) {
      o.bytes(password);
      o.bytes(salt);
      o.u32(memory);
      o.u32(passes);
      o.u32(lanes);
    }, (i) => i.bytes());

/// scrypt (RFC 7914) in blocks of 8: a key of 32 bytes, at a cost of 2 to the `cost`.
Future<Uint8List> scrypt({required Uint8List password, required Uint8List salt, required int cost}) => _door.ask(60, (o) {
      o.bytes(password);
      o.bytes(salt);
      o.u8(cost);
    }, (i) => i.bytes());

/// The private key at the end of `path` from a seed (BIP-32). None where a step comes to no key, as one in
/// 2^127 does.
Uint8List? chainKey(Uint8List seed, List<int> path) => _door.call(61, (o) {
      o.bytes(seed);
      o.u32s(path);
    }, (i) => i.maybe(() => i.bytes()));

/// The public key of a private one.
Uint8List? chainPublic(Uint8List own) => _door.call(62, (o) => o.bytes(own), (i) => i.maybe(() => i.bytes()));

/// A signature over `hash`, the same each time, with the lower s of the two there are, as chains ask.
Uint8List? chainSign(Uint8List own, Uint8List hash) => _door.call(63, (o) {
      o.bytes(own);
      o.bytes(hash);
    }, (i) => i.maybe(() => i.bytes()));

/// Whose signature over `hash` it is: their public key. The last byte may be 0 or 1 too.
Uint8List? chainSigner(Uint8List hash, Uint8List signature) => _door.call(64, (o) {
      o.bytes(hash);
      o.bytes(signature);
    }, (i) => i.maybe(() => i.bytes()));

/// The public key of a private one, by its seed: 1,184 bytes.
Uint8List kemPublic(Uint8List seed) => _door.call(65, (o) => o.bytes(seed), (i) => i.bytes());

/// Whether it is a public key: of the right length, and each number in it below the most there is.
bool kemFits(Uint8List key) => _door.call(66, (o) => o.bytes(key), (i) => i.flag());

/// A new secret for the holder of `key`. None for what is no such key.
Wrapped? kemWrap(Uint8List key) => _door.call(67, (o) => o.bytes(key), (i) => i.maybe(() => _readWrapped(i)));

/// The secret `sent` tells of. One that was changed on the way comes to another secret, and nothing says so.
/// None for what is not as long as one.
Uint8List? kemUnwrap(Uint8List seed, Uint8List sent) => _door.call(68, (o) {
      o.bytes(seed);
      o.bytes(sent);
    }, (i) => i.maybe(() => i.bytes()));

/// `key` for one inbox, from someone who has `circle` too. None where a key of the inbox's is none.
Boxed? boxFor({required Uint8List circle, required Uint8List key, required Inbox inbox}) => _door.call(69, (o) {
      o.bytes(circle);
      o.bytes(key);
      _putInbox(o, inbox);
    }, (i) => i.maybe(() => _readBoxed(i)));

/// What is in a box, to the holder of the inbox's private key `own` and the seed of its ML-KEM key.
Uint8List? unbox({required Uint8List circle, required String about, required Uint8List own, Uint8List? seed, required Uint8List once, Uint8List? sent, required Uint8List sealed}) => _door.call(70, (o) {
      o.bytes(circle);
      o.text(about);
      o.bytes(own);
      o.maybe(seed, (v) => o.bytes(v));
      o.bytes(once);
      o.maybe(sent, (v) => o.bytes(v));
      o.bytes(sealed);
    }, (i) => i.maybe(() => i.bytes()));

/// `box_for`, for each of many.
Future<List<Boxed?>> boxAll({required Uint8List circle, required Uint8List key, required List<Inbox> inboxes}) => _door.ask(71, (o) {
      o.bytes(circle);
      o.bytes(key);
      o.list(inboxes, (v) => _putInbox(o, v));
    }, (i) => i.list(() => i.maybe(() => _readBoxed(i))));

/// Writes to a new file at `out` the pieces of `map` that are in the packages at `bases`. Says of each piece
/// whether it is there: 1, or 0.
Future<Uint8List> stageUpdate({required Uint8List map, required String out, required List<String> bases}) => _door.ask(72, (o) {
      o.bytes(map);
      o.text(out);
      o.list(bases, (v) => o.text(v));
    }, (i) => i.bytes());

/// The map of the package at `path`, as a release publishes it.
Future<Uint8List> updateMap(String path) => _door.ask(73, (o) => o.text(path), (i) => i.bytes());

/// The rail as it is drawn, of the things in `present`: each where it was put, the new ones at the end. A folder
/// with fewer than two of its things there is drawn as those things alone.
List<RailSlot> railArrange(String order, List<String> present) => _door.call(81, (o) {
      o.text(order);
      o.list(present, (v) => o.text(v));
    }, (i) => i.list(() => _readRailSlot(i)));

/// The folders of an order.
List<RailFolder> railFolders(String order) => _door.call(82, (o) => o.text(order), (i) => i.list(() => _readRailFolder(i)));

/// Which of two orders is kept, each with when it was made: above 0 the first, below 0 the second. Of two made at the
/// same time, or before orders had one, the one with more folders, then the longer, so that all devices keep the same.
int railNewer({required int at, required String order, required int otherAt, required String other}) => _door.call(83, (o) {
      o.i64(at);
      o.text(order);
      o.i64(otherAt);
      o.text(other);
    }, (i) => i.i32());

/// The order that puts `times` oldest first, those of one moment staying as they were.
List<int> oldestFirst(List<int> times) => _door.call(96, (o) => o.i64s(times), (i) => i.u32s());

/// Which of some friends are shown, by their places among them: of those under one username, the newest.
List<int> friendsShown(List<NamedSince> all) => _door.call(152, (o) => o.list(all, (v) => _putNamedSince(o, v)), (i) => i.u32s());

/// What a link says that adds someone. None for any other text.
AddLink? addLinkRead(String text) => _door.call(190, (o) => o.text(text), (i) => i.maybe(() => _readAddLink(i)));

/// The link that adds the account `id` by its `username`. The relay it is on is said only with the account, which holds
/// what that relay answers to it.
String addLink({required String username, String? id, String? relay, String? referral}) => _door.call(191, (o) {
      o.text(username);
      o.maybe(id, (v) => o.text(v));
      o.maybe(relay, (v) => o.text(v));
      o.maybe(referral, (v) => o.text(v));
    }, (i) => i.text());

/// Whether it can be a username.
bool usernameFits(String typed) => _door.call(192, (o) => o.text(typed), (i) => i.flag());

Username usernameSplit(String typed) => _door.call(193, (o) => o.text(typed), (i) => _readUsername(i));

/// The sixty digits two accounts share, by their names and keys. None where one is no key.
String? safetyNumber({required String myId, required String myKey, required String theirId, required String theirKey}) => _door.call(194, (o) {
      o.text(myId);
      o.text(myKey);
      o.text(theirId);
      o.text(theirKey);
    }, (i) => i.maybe(() => i.text()));

/// What the code on the other's screen carries.
String safetyCode(String digits) => _door.call(195, (o) => o.text(digits), (i) => i.text());

Scanned safetyCompare(String scanned, String digits) => _door.call(196, (o) {
      o.text(scanned);
      o.text(digits);
    }, (i) => Scanned.values[i.u8()]);

/// Whether a friend was compared under the key held for them now. `kept` is every friend who was.
bool safetyWasCompared({required String kept, required String id, required String key}) => _door.call(197, (o) {
      o.text(kept);
      o.text(id);
      o.text(key);
    }, (i) => i.flag());

/// The friends who were compared, with this one under `key`, or without them.
String safetyMark({required String kept, required String id, String? key}) => _door.call(198, (o) {
      o.text(kept);
      o.text(id);
      o.maybe(key, (v) => o.text(v));
    }, (i) => i.text());

/// The 33 bytes of an account's key, in base64 or in hex.
Uint8List? accountKey(String key) => _door.call(199, (o) => o.text(key), (i) => i.maybe(() => i.bytes()));

/// The files that some words from a friend are the card of. None for any other words.
FilesSent? filesSentRead(String words) => _door.call(200, (o) => o.text(words), (i) => i.maybe(() => _readFilesSent(i)));

/// The files of a card that came without its words, as JSON.
FilesSent? filesSentOf(String card) => _door.call(201, (o) => o.text(card), (i) => i.maybe(() => _readFilesSent(i)));

/// The card of some files, the JSON of `s`, their seed, and `a`, a list of them. None where they are too many.
Card? filesSentCard(String card) => _door.call(202, (o) => o.text(card), (i) => i.maybe(() => _readCard(i)));

/// What a list shows of a message: a card's line, or the message as it is.
String filesSentPreview(String words) => _door.call(203, (o) => o.text(words), (i) => i.text());

/// How many bytes the small picture of each may have where so many files go together.
int filesSentPictureRoom(int files) => _door.call(204, (o) => o.u32(files), (i) => i.u32());

/// The seed of the space an account keeps the files it sends friends in, from the key its devices share.
String filesSentSeed(Uint8List sharedKey) => _door.call(205, (o) => o.bytes(sharedKey), (i) => i.text());

/// Whether it can be the relay in `maya@relay.example.com`.
bool relayHostFits(String host) => _door.call(206, (o) => o.text(host), (i) => i.flag());

/// Whether a relay someone else named may be asked: one on the public internet, at the usual port.
bool relayHostMayBeAsked(String host) => _door.call(207, (o) => o.text(host), (i) => i.flag());

/// The address of the hub at a relay's host.
String? relayHubOfHost(String host) => _door.call(208, (o) => o.text(host), (i) => i.maybe(() => i.text()));

/// A hub's address in the one way it is kept and compared. None for what is none.
String? relayHub(String address) => _door.call(209, (o) => o.text(address), (i) => i.maybe(() => i.text()));

/// The host an account is shown at, of one of its homes, with its port where that is not the usual one.
String? relayHostOfHome(String address) => _door.call(210, (o) => o.text(address), (i) => i.maybe(() => i.text()));

/// What can be asked of a core that is running. Each is a turn of its own, in the order they are asked.
extension Turns on Core {
/// Begins, with nothing in it yet.
Future<void> _begin() => _turn(74, (o) {}, (i) {});

/// What was kept by a part of it that begins next.
Future<void> _know(List<Kept> kept, List<Block> blocks) => _turn(75, (o) {
      o.list(kept, (v) => _putKept(o, v));
      o.list(blocks, (v) => _putBlock(o, v));
    }, (i) {});

/// Ends, and lets go of the files it had open. The next that comes for it is a new beginning.
Future<void> _end() => _turn(76, (o) {}, (i) {});

/// Nothing but the time.
Future<void> _wake() => _turn(77, (o) {}, (i) {});

/// The answer to a question; none where it could not be done.
Future<void> _said(int ticket, Uint8List? said) => _turn(78, (o) {
      o.u32(ticket);
      o.maybe(said, (v) => o.bytes(v));
    }, (i) {});

/// A watch nobody looks at any more.
Future<void> _unwatch(int watch) => _turn(79, (o) => o.u32(watch), (i) {});

/// Whose account is signed in to.
Future<void> signedIn(String me) => _turn(80, (o) => o.text(me), (i) {});

/// The rail begins, in the order it was kept in.
Future<void> railBegin() => _turn(84, (o) {}, (i) {});

/// Puts a thing or a folder before or after another on the rail, or at its end; a thing into a folder, there.
Future<void> railPlace({required List<String> present, required String id, String? folder, String? before, String? after}) => _turn(85, (o) {
      o.list(present, (v) => o.text(v));
      o.text(id);
      o.maybe(folder, (v) => o.text(v));
      o.maybe(before, (v) => o.text(v));
      o.maybe(after, (v) => o.text(v));
    }, (i) {});

/// A thing dropped onto another: a new folder of both in the other's place, or into the folder the other is in,
/// after it. The folder's id, or none where one of the two is not there any more.
Future<String?> railCombine({required List<String> present, required String key, required String onto}) => _turn(86, (o) {
      o.list(present, (v) => o.text(v));
      o.text(key);
      o.text(onto);
    }, (i) => i.maybe(() => i.text()));

/// Moves a thing or a folder up (-1) or down (1) by one among what is drawn beside it.
Future<void> railMove({required List<String> present, required String id, required int by}) => _turn(87, (o) {
      o.list(present, (v) => o.text(v));
      o.text(id);
      o.i32(by);
    }, (i) {});

/// Takes a thing out of its folder, to just after the folder.
Future<void> railTakeOut(List<String> present, String key) => _turn(88, (o) {
      o.list(present, (v) => o.text(v));
      o.text(key);
    }, (i) {});

/// Opens or closes a folder, on this device alone.
Future<void> railToggle(String folder) => _turn(89, (o) => o.text(folder), (i) {});

Future<void> railRename(String folder, String name) => _turn(90, (o) {
      o.text(folder);
      o.text(name);
    }, (i) {});

Future<void> railRecolor(String folder, String hue) => _turn(91, (o) {
      o.text(folder);
      o.text(hue);
    }, (i) {});

/// Takes a folder away and leaves its things in its place.
Future<void> railDissolve(String folder) => _turn(92, (o) => o.text(folder), (i) {});

/// Says the order to the account's other devices, and from now on each change of it: kept for them where it has one
/// they were not told of, or else to those that are there, which answer where theirs is newer.
Future<void> railSay() => _turn(93, (o) {}, (i) {});

/// What another device of the account said of its rail, and whether it asked for a newer one.
Future<void> railHeard({required int at, required String order, required bool ask}) => _turn(94, (o) {
      o.i64(at);
      o.text(order);
      o.flag(ask);
    }, (i) {});

/// The rail's order.
Stream<Rail> rail() => _watch(95, (o) {}, (i) => _readRail(i));

/// Opens the conversations kept in the database at `file`; without one, those in the blocks the core began with,
/// and what changes is handed over as such. Their numbers start from `base`. A database that is damaged is put
/// aside beside its place, and a new one begun. `again`: a turn failed since they were opened.
///
/// Before the core had them they were one JSON text, and an older version of the app that is put back reads and
/// writes them so. The file `old_form` has that ([`chats_keep_old_form`]), or in a browser the block `old`; it is
/// where a new database begins from, and what another has written there is taken in. So is `record`, which such a
/// version left somewhere else. False where that can't be read, while one that can't be read in its own place is
/// put aside.
Future<bool> chatsBegin({String? file, String? oldForm, required int base, Uint8List? record, required bool again}) => _turn(97, (o) {
      o.maybe(file, (v) => o.text(v));
      o.maybe(oldForm, (v) => o.text(v));
      o.i64(base);
      o.maybe(record, (v) => o.bytes(v));
      o.flag(again);
    }, (i) => i.flag());

/// Lets go of them, and of the file they are in.
Future<void> chatsEnd() => _turn(98, (o) {}, (i) {});

/// All of them in the form they had before.
Future<Uint8List> chatsExport() => _turn(99, (o) {}, (i) => i.bytes());

/// Keeps them in that form for an older version to find, unless that was done less than `after` milliseconds ago and
/// nothing was deleted since.
Future<void> chatsKeepOldForm(int after) => _turn(100, (o) => o.i64(after), (i) {});

/// Tells who the friends are: the usernames of those who said yes, and all that are in the list for any reason.
/// Whether two conversations became one, where a friend was known by another name for a while.
Future<bool> chatsFriends(List<String> yes, List<String> all) => _turn(101, (o) {
      o.list(yes, (v) => o.text(v));
      o.list(all, (v) => o.text(v));
    }, (i) => i.flag());

/// Tells whether the person's notes to themself are kept here.
Future<void> chatsNotes(bool here) => _turn(102, (o) => o.flag(here), (i) {});

/// Something a friend wrote. `fresh`: it comes from the friend, and is news whatever its time says; else it is
/// a copy another device of the account passed on. `mid` is its own name, and one that is here is not kept again.
Future<ChatKept> chatIn({required String address, required String body, required int at, required bool fresh, String? mid}) => _turn(103, (o) {
      o.text(address);
      o.text(body);
      o.i64(at);
      o.flag(fresh);
      o.maybe(mid, (v) => o.text(v));
    }, (i) => _readChatKept(i));

/// Something the person wrote; the row it is. `at`: when, for one written on another device of the account, whose
/// `state` it then has.
Future<int> chatOut({required String address, required String body, int? at, String? mid, ChatState? state}) => _turn(104, (o) {
      o.text(address);
      o.text(body);
      o.maybe(at, (v) => o.i64(v));
      o.maybe(mid, (v) => o.text(v));
      o.maybe(state, (v) => o.u8(v.index));
    }, (i) => i.i64());

/// Something the person wrote that no way would take.
Future<int> chatNotSent(String address, String body) => _turn(105, (o) {
      o.text(address);
      o.text(body);
    }, (i) => i.i64());

/// What became of a message of the person's. That it was sent is news only of one on its way: another device
/// that passes it back knows no more than that it went.
Future<void> chatState(int id, ChatState state) => _turn(106, (o) {
      o.i64(id);
      o.u8(state.index);
    }, (i) {});

/// Takes back a message that is still on its way.
Future<void> chatTakeBack(int id) => _turn(107, (o) => o.i64(id), (i) {});

/// Takes a message away, whatever became of it. Whether it was here.
Future<bool> chatDeleteRow(int id) => _turn(108, (o) => o.i64(id), (i) => i.flag());

/// A line about a call. One that was missed is unread.
Future<void> chatCall({required String address, required String body, required int at, required bool out}) => _turn(109, (o) {
      o.text(address);
      o.text(body);
      o.i64(at);
      o.flag(out);
    }, (i) {});

/// The conversation with `address`, made where there is none.
Future<int> chatWith(String address) => _turn(110, (o) => o.text(address), (i) => i.i64());

/// The newest `most` rows, the newest first; all of them where that is 0.
Future<List<ChatRow>> chatRows(int thread, int most) => _turn(111, (o) {
      o.i64(thread);
      o.u32(most);
    }, (i) => i.list(() => _readChatRow(i)));

/// What the friend wrote that nobody has read yet, and the newest `most` of it.
Future<ChatUnread> chatUnread(int thread, int most) => _turn(112, (o) {
      o.i64(thread);
      o.u32(most);
    }, (i) => _readChatUnread(i));

/// The conversation in front of the person, what comes into it being read as it comes; none, or another's number.
Future<void> chatOpen(int thread) => _turn(113, (o) => o.i64(thread), (i) {});

/// The person has read a conversation up to its newest message. The account's other devices are told.
Future<void> chatRead(int thread) => _turn(114, (o) => o.i64(thread), (i) {});

/// Another device of the account has read a conversation up to `at`. Whether that is news here.
Future<bool> chatReadUpTo(String address, int at) => _turn(115, (o) {
      o.text(address);
      o.i64(at);
    }, (i) => i.flag());

/// Puts a conversation in the archive, pins it or mutes it, or no longer.
Future<void> chatMark({required int thread, required ChatMark mark, required bool on}) => _turn(116, (o) {
      o.i64(thread);
      o.u8(mark.index);
      o.flag(on);
    }, (i) {});

/// Notes how the conversations stood before the person's words on them were kept.
Future<void> chatsFindMarks() => _turn(117, (o) {}, (i) {});

/// Takes the account's words on the conversations, the newer of each and this device's being what stands.
Future<void> chatsTakeMarks(List<ChatSaid> said) => _turn(118, (o) => o.list(said, (v) => _putChatSaid(o, v)), (i) {});

/// Keeps what is half written in a conversation; nothing, where it is empty.
Future<void> chatDraft(int thread, String text) => _turn(119, (o) {
      o.i64(thread);
      o.text(text);
    }, (i) {});

Future<void> chatsDelete(List<int> threads) => _turn(120, (o) => o.i64s(threads), (i) {});

/// What is held here of the conversations with friends, for another device of the account: the newest `most` of
/// each, of those this device kept at or after `since` and before `before`. All of them where nothing is said.
Future<List<PastChat>> chatsHistory({int? most, int? since, int? before}) => _turn(121, (o) {
      o.maybe(most, (v) => o.u32(v));
      o.maybe(since, (v) => o.i64(v));
      o.maybe(before, (v) => o.i64(v));
    }, (i) => i.list(() => _readPastChat(i)));

/// Keeps what another device of the account holds of a conversation, [`HANDED`] rows at most, each in its place
/// and none twice. `read_at` is how far that device has read it, where it says. How many were new.
Future<int> chatKeepHistory({required String address, required List<PastRow> rows, int? readAt}) => _turn(122, (o) {
      o.text(address);
      o.list(rows, (v) => _putPastRow(o, v));
      o.maybe(readAt, (v) => o.i64(v));
    }, (i) => i.u32());

/// Every conversation there is.
Stream<ChatList> chats() => _watch(123, (o) {}, (i) => _readChatList(i));

/// Begins with what was kept: the texts, copies and read marks that nobody said they have, and the askings of the
/// account's other devices that are open. What is of the conversations waits until those are open. `phone`: this device
/// keeps the records for numbers and acts on them. Any other goes by usernames alone.
Future<void> friendsBegin(bool phone, Routes routes) => _turn(124, (o) {
      o.flag(phone);
      _putRoutes(o, routes);
    }, (i) {});

Future<void> friendsEnd() => _turn(125, (o) {}, (i) {});

/// The account is signed out of: what is left of its copies, its marks and its catching up is nobody's.
Future<void> friendsForget() => _turn(126, (o) {}, (i) {});

/// Something about the routes or the people changed, and the routes are as they say now.
Future<void> friendsRoutes(Routes routes) => _turn(127, (o) => _putRoutes(o, routes), (i) {});

/// An envelope came, sealed, from the install named `from`. `mine`: that is this account, on its device the relay calls
/// `device`. `via`: the route it came by. False where it can't be taken yet, as it is not known who is whose friend or
/// there is nowhere to keep it: it is to be given once more when [`friends_hear_again`] says so.
Future<bool> friendsHeard({required String from, required bool mine, String? device, String? via, required Uint8List envelope}) => _turn(128, (o) {
      o.text(from);
      o.flag(mine);
      o.maybe(device, (v) => o.text(v));
      o.maybe(via, (v) => o.text(v));
      o.bytes(envelope);
    }, (i) => i.flag());

/// The app something was sent to says that it has it, however late.
Future<void> friendsAcked(String id) => _turn(129, (o) => o.text(id), (i) {});

/// What went to an install and is still waiting for its answer, as it went. It said that it never came.
Future<Uint8List?> friendsHeldFor(String to, String id) => _turn(130, (o) {
      o.text(to);
      o.text(id);
    }, (i) => i.maybe(() => i.bytes()));

/// Looks whether a relay answers, where that is not known. The person sees something that friends could be offered in.
Future<void> friendsLook() => _turn(131, (o) {}, (i) {});

/// Asks someone to be friends. Where no key of theirs is here this phone's goes first, and the asking waits for
/// theirs. [`friends_did`] says when it is done, as for all that has a ticket.
Future<void> contactAdd(int ticket, String address) => _turn(132, (o) {
      o.u32(ticket);
      o.text(address);
    }, (i) {});

Future<void> contactAccept(String address) => _turn(133, (o) => o.text(address), (i) {});

Future<void> contactDecline(String address) => _turn(134, (o) => o.text(address), (i) {});

/// Stops being friends, or takes the asking back.
Future<void> contactRemove(String address) => _turn(135, (o) => o.text(address), (i) {});

/// Sends words to a friend, or keeps them with the person's notes. It did not go where this is no friend, where no route
/// is up that costs nothing, or where every route refused it, one of them maybe saying why. `tune`: the person's own.
Future<void> friendSend({required int ticket, required String address, required String words, String? tune}) => _turn(136, (o) {
      o.u32(ticket);
      o.text(address);
      o.text(words);
      o.maybe(tune, (v) => o.text(v));
    }, (i) {});

/// Tells a friend who is using the app now that the person is typing to them, or has stopped; and whether they have the
/// conversation open, where that is to be said.
Future<void> friendTypes({required String address, required bool on, bool? here}) => _turn(137, (o) {
      o.text(address);
      o.flag(on);
      o.maybe(here, (v) => o.flag(v));
    }, (i) {});

/// The person has read a conversation up to `at`, or a space, which is `s:` and its seed.
Future<void> friendsRead(String key, int at) => _turn(138, (o) {
      o.text(key);
      o.i64(at);
    }, (i) {});

/// Friends were taken in from the account's kept copy. What they said was passed over while they were nobody here, so
/// all of it is asked for again.
Future<void> friendsCatchUpAgain() => _turn(139, (o) {}, (i) {});

/// This device has just become one of an account's: it asks for all that the others hold.
Future<void> friendsNowOfAccount() => _turn(140, (o) {}, (i) {});

/// Where everyone stands, once the records have been read, and again each time they are.
Stream<FriendsNow> friends() => _watch(141, (o) {}, (i) => _readFriendsNow(i));

/// Begins with the groups the phone keeps, and what members are still owed. Before friends are begun nobody is one.
Future<void> groupsBegin() => _turn(142, (o) {}, (i) {});

Future<void> groupsEnd() => _turn(143, (o) {}, (i) {});

/// Makes a group out of friends, with the person as its admin. [`friends_did`] says which it is.
Future<void> groupMake({required int ticket, required String name, required List<String> addresses}) => _turn(144, (o) {
      o.u32(ticket);
      o.text(name);
      o.list(addresses, (v) => o.text(v));
    }, (i) {});

Future<void> groupRename({required int ticket, required String id, required String name}) => _turn(145, (o) {
      o.u32(ticket);
      o.text(id);
      o.text(name);
    }, (i) {});

/// Adds a friend to a group.
Future<void> groupAdd({required int ticket, required String id, required String address}) => _turn(146, (o) {
      o.u32(ticket);
      o.text(id);
      o.text(address);
    }, (i) {});

/// Takes a member out of a group.
Future<void> groupRemove({required int ticket, required String id, required String member}) => _turn(147, (o) {
      o.u32(ticket);
      o.text(id);
      o.text(member);
    }, (i) {});

/// Makes a member an admin, or no longer one.
Future<void> groupSetAdmin({required int ticket, required String id, required String member, required bool admin}) => _turn(148, (o) {
      o.u32(ticket);
      o.text(id);
      o.text(member);
      o.flag(admin);
    }, (i) {});

/// Leaves a group. Its conversation is kept.
Future<void> groupLeave(int ticket, String id) => _turn(149, (o) {
      o.u32(ticket);
      o.text(id);
    }, (i) {});

/// Sends words to everyone in a group. They did not go where the person is not in it or no route is up. Else they are
/// kept in its conversation, as sent where a route took them for anyone.
Future<void> groupSend({required int ticket, required String id, required String words}) => _turn(150, (o) {
      o.u32(ticket);
      o.text(id);
      o.text(words);
    }, (i) {});

/// Tells those of a group who are using the app now that the person is typing there, or has stopped.
Future<void> groupTypes(String id, bool on) => _turn(151, (o) {
      o.text(id);
      o.flag(on);
    }, (i) {});

/// Begins as the account `me`, with the list of friends as it was kept, and before anything else here is asked.
Future<void> peopleBegin(AccountKey me, String list) => _turn(153, (o) {
      _putAccountKey(o, me);
      o.text(list);
    }, (i) {});

/// Has what waits be said, in a moment and then every few minutes: the app runs with this account from now on.
Future<void> peopleStart() => _turn(154, (o) {}, (i) {});

/// Lets go of everyone, and of all that was to be done.
Future<void> peopleEnd() => _turn(155, (o) {}, (i) {});

/// What this account says of itself, whenever something of it changed.
Future<void> peopleMine(MyProfile mine) => _turn(156, (o) => _putMyProfile(o, mine), (i) {});

/// A part of the profile was changed by the person on this device, after [`people_mine`] was told so: `words`,
/// `picture`, `banner` or `callsign`. The account's other devices are told.
Future<void> peopleChangedMine(String part) => _turn(157, (o) => o.text(part), (i) {});

/// The relay this account is signed in to, whenever something of it changed; with no addresses where there is none.
/// Where the routes were begun anew they know nobody's home, and are told of all after it was said there is none.
Future<void> peopleRelay(RelayHere relay) => _turn(158, (o) => _putRelayHere(o, relay), (i) {});

/// Every account known to have started over with new keys.
Future<void> peopleMoved(List<Moved> moved) => _turn(159, (o) => o.list(moved, (v) => _putMoved(o, v)), (i) {});

/// Something came that is for here: an envelope's kind and body, and whether it was `sealed` by the account `from`.
Future<void> personSaid({required String from, required String kind, required String body, required bool sealed}) => _turn(160, (o) {
      o.text(from);
      o.text(kind);
      o.text(body);
      o.flag(sealed);
    }, (i) {});

/// Finds out who has a username, which [`outside::friend_did`] answers with their account, or why it has none.
Future<void> friendFind(int number, String username) => _turn(161, (o) {
      o.u32(number);
      o.text(username);
    }, (i) {});

/// Asks someone to be friends, or says yes where they asked already. A link says how the name of their account has
/// to begin (`key`); `pay` is what was paid to ask, empty for nothing.
Future<void> friendAdd({required int number, required String username, String? key, required String pay}) => _turn(162, (o) {
      o.u32(number);
      o.text(username);
      o.maybe(key, (v) => o.text(v));
      o.text(pay);
    }, (i) {});

Future<void> friendAccept(int number, String id) => _turn(163, (o) {
      o.u32(number);
      o.text(id);
    }, (i) {});

Future<void> friendDecline(int number, String id) => _turn(164, (o) {
      o.u32(number);
      o.text(id);
    }, (i) {});

/// Lets go of a friend, who is told.
Future<void> friendRemove(int number, String id) => _turn(165, (o) {
      o.u32(number);
      o.text(id);
    }, (i) {});

/// Blocks an account. Its key and username are for one that is not in the list.
Future<void> friendBlock({required int number, required String id, required String key, required String username}) => _turn(166, (o) {
      o.u32(number);
      o.text(id);
      o.text(key);
      o.text(username);
    }, (i) {});

Future<void> friendUnblock(String id) => _turn(167, (o) => o.text(id), (i) {});

/// Says which of the accounts that claim to be a friend is the friend. The others are blocked.
Future<void> friendChoose(String id, String to) => _turn(168, (o) {
      o.text(id);
      o.text(to);
    }, (i) {});

/// Vouches for a friend, or takes it back.
Future<void> friendVouch({required int number, required String id, required bool on}) => _turn(169, (o) {
      o.u32(number);
      o.text(id);
      o.flag(on);
    }, (i) {});

/// Whether friends are told who vouches for this account.
Future<void> vouchesHide(bool hide) => _turn(170, (o) => o.flag(hide), (i) {});

/// Tells every friend the profile as it is now.
Future<void> friendsTell() => _turn(171, (o) {}, (i) {});

/// Tells every friend what this person plays or listens to, as a JSON object; nothing, where it is empty.
Future<void> friendsTellPlaying(String playing) => _turn(172, (o) => o.text(playing), (i) {});

/// Tells every friend which wallet is this account's, signed, each of them once.
Future<void> friendsTellWallet(int chain, String address) => _turn(173, (o) {
      o.i64(chain);
      o.text(address);
    }, (i) {});

/// Tells the friends on this relay that the account goes elsewhere, before it does.
Future<void> friendsTellLeaving(int number) => _turn(174, (o) => o.u32(number), (i) {});

/// Joins a list of friends that another device or a copy of the account held, and `gone`, whom it let go of and
/// when, to the one here. How many friends are new.
Future<int> friendsJoin(String list, String gone) => _turn(175, (o) {
      o.text(list);
      o.text(gone);
    }, (i) => i.u32());

/// Puts a question to friends: whether they know somebody for it.
Future<void> introductionAsk({required int number, required String question, required List<String> friends}) => _turn(176, (o) {
      o.u32(number);
      o.text(question);
      o.list(friends, (v) => o.text(v));
    }, (i) {});

/// Offers the friend `candidate` for the question of an introduction, with a word about them.
Future<void> introductionOffer({required int number, required String id, required String candidate, required String note}) => _turn(177, (o) {
      o.u32(number);
      o.text(id);
      o.text(candidate);
      o.text(note);
    }, (i) {});

Future<void> introductionAccept(int number, String id) => _turn(178, (o) {
      o.u32(number);
      o.text(id);
    }, (i) {});

Future<void> introductionClose(String id) => _turn(179, (o) => o.text(id), (i) {});

/// A friend was heard from on a device: its name, 32 hex digits, which it takes the place of, where it says so, and
/// whether they had one before that said no name.
Future<void> friendDevice({required String id, required String device, String? replaces, required bool unnamedOld}) => _turn(180, (o) {
      o.text(id);
      o.text(device);
      o.maybe(replaces, (v) => o.text(v));
      o.flag(unnamedOld);
    }, (i) {});

/// A friend was heard from on a device of an old version, which says no name.
Future<void> friendDeviceUnnamed(String id) => _turn(181, (o) => o.text(id), (i) {});

/// Lets go of what is only this account's own: its introductions and what the watch on names found.
Future<void> peopleForget() => _turn(182, (o) {}, (i) {});

/// Who vouches for someone; for this account, where `id` is empty.
Stream<FriendVouches> friendVouches(String id) => _watch(183, (o) => o.text(id), (i) => _readFriendVouches(i));

/// Whether friends are not told who vouches for this account.
Stream<bool> vouchesHidden() => _watch(184, (o) {}, (i) => i.flag());

Stream<Introductions> introductions() => _watch(185, (o) {}, (i) => _readIntroductions(i));

/// The friends who can be asked for an introduction, or introduced.
Stream<List<String>> introducible() => _watch(186, (o) {}, (i) => i.list(() => i.text()));

Stream<NamesWatched> namesWatched() => _watch(187, (o) {}, (i) => _readNamesWatched(i));

/// When new devices of a friend's were heard from, the oldest first.
Stream<List<NewDevices>> friendDevices(String id) => _watch(188, (o) => o.text(id), (i) => i.list(() => _readNewDevices(i)));

/// Everyone in the list of friends, in the order they came to it.
Stream<FriendList> friendList() => _watch(189, (o) {}, (i) => _readFriendList(i));
}

/// What a core that is running asks of whoever runs it. What throws an [Exception] could not be done.
abstract interface class Host {
/// Sends `body`, a JSON object, to the account's own devices as a `kind` of envelope: kept for those that are away,
/// or for those that are there alone. Whether it went.
Future<bool> sendMine({required String kind, required String body, required bool keep});

/// This account's signature of `words`.
Future<Uint8List> sign(Uint8List words);

/// Sends `body`, a JSON object, to the account `to` as a `kind` of envelope. What became of it.
Future<Went> say({required String to, required String kind, required String body, required Way way});

/// Who has the username `name` on the relay `host`; where that is empty, on the network this account is on. `dial` where
/// the person waits for it, so that a relay that is not connected is dialled.
Future<WhoIs> whoIs({required String name, required String host, required bool dial});

/// What the relay has as the hash of this account's username; empty where it has none.
Future<String> heldName();

/// Whether the person lets people who are no friends write to them for nothing, and so may be introduced.
Future<bool> mayIntroduce();

/// Which of these accounts are there now.
Future<List<String>> friendsHere(List<String> ids);

/// Whether this account's devices are handing messages over to each other.
Future<bool> handingOver();

/// A part of the person's own profile, as its other devices are told of it: in pieces, JSON objects, that each fit in a
/// packet.
Future<List<String>> myPart(String part);

/// Another device changed a part of the profile at `at`; `said` has what its pieces said.
void takeMyPart({required String part, required int at, required String said});

/// It is time to look whether the words of the profile are the same in the account's sealed copy.
void myWordsDue();

/// Where a friend lives, as they signed it, for the routes to know; empty where that is to be forgotten.
void friendHome(String id, String home);

/// Another device of this account signed this as where the account lives.
void ownHome(String record);

/// An account that is known here said that it started over with new keys.
void moveHeard(String moved);

/// Of those that claim to be the account `old` now, the person says it is `to`.
void chooseMove(String old, String to);

/// Something happened between this account and another: `what` has the payment, or what they play.
void friendNews({required String id, required FriendNews news, required String what});

/// Something is wrong with this account's username, which the person is to be told.
void nameNotice(NameChange change);

/// What the person did came out so. `number` is the one it was begun with.
void friendDid(int number, Did did);

/// What could not be taken before ([`crate::friends::friends_heard`]) is to be given once more.
void friendsHearAgain();

/// Everyone encryption is on or meant to be on with, and the list of friends by username.
Future<FriendRecords> friendRecords();

/// Keeps where this device stands with someone.
void friendSet(String address, Stands stands);

/// Sends this phone's key to a number by text, which turns encryption on or asks for it. Whether it went.
Future<bool> friendOfferKeys(String address);

/// Looks whether a relay answers where the app would look for one.
Future<bool> relayAnswers();

/// Sends an envelope, sealed, to an install by the name of its key. `metered`: by a text too, where nothing else is up.
Future<NetSent> netSend({required String to, required Uint8List envelope, required bool metered});

/// Sends one to someone who is using the app now, and to nobody who is not.
void netSendNow(String to, Uint8List envelope);

/// Sends one to the account's other devices, sealed. `hub`: by the relay alone, which says which device it is from.
/// `room`: by the account's own room too, `kept` for each device or `live` for those that are there. `relay` false: by
/// the room and by nothing else.
Future<NetSent> netSendOwn({required Uint8List envelope, required bool hub, String? room, required bool relay});

/// One text with nothing in it to the number of an install, whose app is closed and has something waiting.
void friendWake(String id, String address);

/// The name on the account's list of the device with this number, where the relay calls that device `hub`.
Future<String?> deviceVouch(String device, String hub);

/// The numbers of the devices on the account's list; none where this one can't read it.
Future<List<String>?> devicesListed();

/// The account's conversations were handed to its device of that name just now, which the person is to be able to see.
void historySent(String name);

/// How far the spaces have been read here, and that one was read up to `at` on another device: whether that is news.
Future<List<SpaceRead>> spacesReadMarks();

Future<bool> spaceRead(String seed, int at);

/// What is written to a friend by number is kept with the phone's messages: the row it is, what became of it, and
/// that no way would take it.
Future<int> phoneTextOut({required String address, required String words, required int at, required String id});

void phoneTextState(int row, ChatState state);

void phoneTextDrop(int row);

/// Something a friend by number wrote, kept with the phone's messages once, whatever its time says. Whether it is.
Future<bool> phoneTextIn({required String address, required String words, required int at, required String id, String? tune});

/// A friend by username wrote, in the conversation `thread`; and that conversation has been read elsewhere.
void friendNotice({required int thread, required String words, String? tune});

void friendNoticeGone(int thread);

/// Something about being friends is news.
void friendSound();

/// A friend is typing or has stopped, and whether they have the conversation open, where they say.
void friendTyping({required String address, required String id, required bool on, bool? here, required int at});

/// What a person did is done, by the ticket it was given: whether it went, why not, or which group it made.
void friendsDid({required int ticket, required bool went, String? said});

/// The groups the phone keeps.
Future<List<GroupRecord>> groupsKept();

/// A group of the person's making, with them as its admin, and a friend as a member of one.
Future<GroupRecord> groupDraft({required String id, required String name, required List<String> addresses});

Future<GroupMember> groupMember(String address);

/// Keeps a group. Its members can be sent to from then on, and are what they are called here in the answer.
Future<GroupRecord> groupSave(GroupRecord group);

/// What is written in a group is kept with the phone's messages: the person's, with what became of it, a member's, and
/// a line about the group itself. What goes is kept once by its name, however often it is asked for.
Future<int> groupTextOut({required String group, required String words, required String id});

void groupTextState(int row, ChatState state);

void groupTextIn({required String group, required String from, required String words, required int at});

void groupNote(String group, String words);

void groupTyping({required String group, required String id, required bool on, required int at});
}

Future<void> _ask(Host host, int question, In i, Out o) async {
  switch (question) {
    case 0:
      o.flag(await host.sendMine(kind: i.text(), body: i.text(), keep: i.flag()));
    case 1:
      o.bytes(await host.sign(i.bytes()));
    case 2:
      _putWent(o, await host.say(to: i.text(), kind: i.text(), body: i.text(), way: Way.values[i.u8()]));
    case 3:
      _putWhoIs(o, await host.whoIs(name: i.text(), host: i.text(), dial: i.flag()));
    case 4:
      o.text(await host.heldName());
    case 5:
      o.flag(await host.mayIntroduce());
    case 6:
      o.list(await host.friendsHere(i.list(() => i.text())), (v) => o.text(v));
    case 7:
      o.flag(await host.handingOver());
    case 8:
      o.list(await host.myPart(i.text()), (v) => o.text(v));
    case 9:
      host.takeMyPart(part: i.text(), at: i.i64(), said: i.text());
    case 10:
      host.myWordsDue();
    case 11:
      host.friendHome(i.text(), i.text());
    case 12:
      host.ownHome(i.text());
    case 13:
      host.moveHeard(i.text());
    case 14:
      host.chooseMove(i.text(), i.text());
    case 15:
      host.friendNews(id: i.text(), news: FriendNews.values[i.u8()], what: i.text());
    case 16:
      host.nameNotice(_readNameChange(i));
    case 17:
      host.friendDid(i.u32(), _readDid(i));
    case 18:
      host.friendsHearAgain();
    case 19:
      _putFriendRecords(o, await host.friendRecords());
    case 20:
      host.friendSet(i.text(), Stands.values[i.u8()]);
    case 21:
      o.flag(await host.friendOfferKeys(i.text()));
    case 22:
      o.flag(await host.relayAnswers());
    case 23:
      _putNetSent(o, await host.netSend(to: i.text(), envelope: i.bytes(), metered: i.flag()));
    case 24:
      host.netSendNow(i.text(), i.bytes());
    case 25:
      _putNetSent(o, await host.netSendOwn(envelope: i.bytes(), hub: i.flag(), room: i.maybe(() => i.text()), relay: i.flag()));
    case 26:
      host.friendWake(i.text(), i.text());
    case 27:
      o.maybe(await host.deviceVouch(i.text(), i.text()), (v) => o.text(v));
    case 28:
      o.maybe(await host.devicesListed(), (v) => o.list(v, (v) => o.text(v)));
    case 29:
      host.historySent(i.text());
    case 30:
      o.list(await host.spacesReadMarks(), (v) => _putSpaceRead(o, v));
    case 31:
      o.flag(await host.spaceRead(i.text(), i.i64()));
    case 32:
      o.i64(await host.phoneTextOut(address: i.text(), words: i.text(), at: i.i64(), id: i.text()));
    case 33:
      host.phoneTextState(i.i64(), ChatState.values[i.u8()]);
    case 34:
      host.phoneTextDrop(i.i64());
    case 35:
      o.flag(await host.phoneTextIn(address: i.text(), words: i.text(), at: i.i64(), id: i.text(), tune: i.maybe(() => i.text())));
    case 36:
      host.friendNotice(thread: i.i64(), words: i.text(), tune: i.maybe(() => i.text()));
    case 37:
      host.friendNoticeGone(i.i64());
    case 38:
      host.friendSound();
    case 39:
      host.friendTyping(address: i.text(), id: i.text(), on: i.flag(), here: i.maybe(() => i.flag()), at: i.i64());
    case 40:
      host.friendsDid(ticket: i.u32(), went: i.flag(), said: i.maybe(() => i.text()));
    case 41:
      o.list(await host.groupsKept(), (v) => _putGroupRecord(o, v));
    case 42:
      _putGroupRecord(o, await host.groupDraft(id: i.text(), name: i.text(), addresses: i.list(() => i.text())));
    case 43:
      _putGroupMember(o, await host.groupMember(i.text()));
    case 44:
      _putGroupRecord(o, await host.groupSave(_readGroupRecord(i)));
    case 45:
      o.i64(await host.groupTextOut(group: i.text(), words: i.text(), id: i.text()));
    case 46:
      host.groupTextState(i.i64(), ChatState.values[i.u8()]);
    case 47:
      host.groupTextIn(group: i.text(), from: i.text(), words: i.text(), at: i.i64());
    case 48:
      host.groupNote(i.text(), i.text());
    case 49:
      host.groupTyping(group: i.text(), id: i.text(), on: i.flag(), at: i.i64());
  }
}
