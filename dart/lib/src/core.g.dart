// Written by `make`. Change it there.
// ignore_for_file: type=lint
part of '../uplink_core.dart';

const _contract = 0x9f7f0453;

/// How the account stands on this device, for something to be asked of the relay.
typedef AccountHere = ({
  /// The key of the account's blob; none where no account is signed in to here.
  Uint8List? key,
  /// The lists' key as this device has it, and the one it had before that; empty where there is none.
  String lists,
  String before,
  /// Whether that key is known to open the lists.
  bool good,
  /// The name the relay knows this device by, and the one it spoke under as it left an account.
  String me,
  String left,
  /// Whether the lists at that name are this computer's phone's.
  bool lent,
  /// The relay's address, and whether it says which question an answer is to.
  String relay,
  bool numbers,
});
void _putAccountHere(Out o, AccountHere v) {
  o.maybe(v.key, (v) => o.bytes(v));
  o.text(v.lists);
  o.text(v.before);
  o.flag(v.good);
  o.text(v.me);
  o.text(v.left);
  o.flag(v.lent);
  o.text(v.relay);
  o.flag(v.numbers);
}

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

typedef AccountWords = ({
  String words,
  String address,
});
AccountWords _readAccountWords(In i) => (words: i.text(), address: i.text());

/// What becomes of a message, the mildest first.
enum Action { allow, hold, block }

typedef ActivityBeat = ({
  bool capture,
  bool front,
  int elapsed,
  bool recent,
});
ActivityBeat _readActivityBeat(In i) => (capture: i.flag(), front: i.flag(), elapsed: i.i64(), recent: i.flag());

typedef ActivityConnection = ({
  bool up,
  int? lost,
  String? change,
  int? after,
});
ActivityConnection _readActivityConnection(In i) => (up: i.flag(), lost: i.maybe(() => i.i64()), change: i.maybe(() => i.text()), after: i.maybe(() => i.i64()));

typedef ActivityFront = ({
  String? screen,
  String? sheet,
});
ActivityFront _readActivityFront(In i) => (screen: i.maybe(() => i.text()), sheet: i.maybe(() => i.text()));

typedef ActivityLayer = ({
  String layer,
  String? page,
  String? floor,
  String? sheet,
});
void _putActivityLayer(Out o, ActivityLayer v) {
  o.text(v.layer);
  o.maybe(v.page, (v) => o.text(v));
  o.maybe(v.floor, (v) => o.text(v));
  o.maybe(v.sheet, (v) => o.text(v));
}

typedef ActivityScreen = ({
  bool changed,
  String group,
  String? previous,
  int? seconds,
});
ActivityScreen _readActivityScreen(In i) => (changed: i.flag(), group: i.text(), previous: i.maybe(() => i.text()), seconds: i.maybe(() => i.i64()));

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

typedef AgentBook = ({
  List<String> agents,
  List<String> revoked,
});
AgentBook _readAgentBook(In i) => (agents: i.list(() => i.text()), revoked: i.list(() => i.text()));

typedef AgentCircle = ({
  String seed,
  String record,
  bool out,
});
void _putAgentCircle(Out o, AgentCircle v) {
  o.text(v.seed);
  o.text(v.record);
  o.flag(v.out);
}

typedef AgentIssue = ({
  String paper,
  Uint8List words,
});
AgentIssue _readAgentIssue(In i) => (paper: i.text(), words: i.bytes());

typedef AgentLine = ({
  String id,
  String by,
  int at,
  String? thread,
});
void _putAgentLine(Out o, AgentLine v) {
  o.text(v.id);
  o.text(v.by);
  o.i64(v.at);
  o.maybe(v.thread, (v) => o.text(v));
}

/// From when on the calendar of a place is how far ahead of UTC, in milliseconds. Summer time changes it.
typedef Ahead = ({
  int from,
  int by,
});
void _putAhead(Out o, Ahead v) {
  o.i64(v.from);
  o.i64(v.by);
}

typedef AllMoved = ({
  /// Whether these are all there are, and not only those that changed.
  bool whole,
  List<StartedOver> moved,
});
AllMoved _readAllMoved(In i) => (whole: i.flag(), moved: i.list(() => _readStartedOver(i)));

/// A message that answers another: what it quotes of that, and the answer.
typedef Answer = ({
  String quote,
  String text,
});
Answer _readAnswer(In i) => (quote: i.text(), text: i.text());

enum ApiAccess { master, agent, localOnly, denied }

typedef ApiLink = ({
  int line,
  ApiPhase phase,
  int seconds,
  String why,
});
ApiLink _readApiLink(In i) => (line: i.u32(), phase: ApiPhase.values[i.u8()], seconds: i.i64(), why: i.text());

typedef ApiLog = ({
  String method,
  String via,
  int at,
  bool ok,
  int ms,
  String? error,
});
ApiLog _readApiLog(In i) => (method: i.text(), via: i.text(), at: i.i64(), ok: i.flag(), ms: i.i64(), error: i.maybe(() => i.text()));

enum ApiPhase { off, connecting, waiting, connected, refused, retry }

/// Only a call without an answer has work for the device.
typedef ApiRoute = ({
  String? id,
  String method,
  String params,
  String? answer,
  int status,
});
ApiRoute _readApiRoute(In i) => (id: i.maybe(() => i.text()), method: i.text(), params: i.text(), answer: i.maybe(() => i.text()), status: i.u32());

/// The checks for an HTTP request, before the host reads its body.
typedef ApiServing = ({
  bool local,
  bool agents,
  bool lan,
  bool remote,
  int port,
});
ApiServing _readApiServing(In i) => (local: i.flag(), agents: i.flag(), lan: i.flag(), remote: i.flag(), port: i.i64());

typedef ApiStep = ({
  int number,
  ApiRoute request,
});
ApiStep _readApiStep(In i) => (number: i.u32(), request: _readApiRoute(i));

typedef ArchiveAddition = ({
  List<int> keep,
  int hidden,
  bool reorder,
});
ArchiveAddition _readArchiveAddition(In i) => (keep: i.u32s(), hidden: i.u32(), reorder: i.flag());

typedef ArchivePageEntry = ({
  int at,
  bool allow,
});
void _putArchivePageEntry(Out o, ArchivePageEntry v) {
  o.i64(v.at);
  o.flag(v.allow);
}

/// What the relay said of the payment that someone who asks to be a friend named.
typedef AskerPaid = ({
  String asker,
  String id,
  /// None where it isn't theirs, isn't for this account, or isn't held any more.
  FirstMessage? paid,
});
AskerPaid _readAskerPaid(In i) => (asker: i.text(), id: i.text(), paid: i.maybe(() => _readFirstMessage(i)));

enum Asks { written, again, later, together }

/// Whose model it is. Each has a chat, a set of keys and a folder of its own.
enum Assistant { claude, codex, local }

typedef AssistantDraft = ({
  String text,
  String? root,
  bool isIts,
  bool progress,
  String? files,
  String model,
  String effort,
});
void _putAssistantDraft(Out o, AssistantDraft v) {
  o.text(v.text);
  o.maybe(v.root, (v) => o.text(v));
  o.flag(v.isIts);
  o.flag(v.progress);
  o.maybe(v.files, (v) => o.text(v));
  o.text(v.model);
  o.text(v.effort);
}

typedef AssistantMessage = ({
  String text,
  int at,
  bool mine,
  String? root,
  bool progress,
  String? files,
  String model,
  String effort,
});
AssistantMessage _readAssistantMessage(In i) => (text: i.text(), at: i.i64(), mine: i.flag(), root: i.maybe(() => i.text()), progress: i.flag(), files: i.maybe(() => i.text()), model: i.text(), effort: i.text());

typedef AssistantOptions = ({
  List<String> models,
  List<String> efforts,
  List<double> budgets,
  bool run,
  bool local,
  double budget,
});
AssistantOptions _readAssistantOptions(In i) => (models: i.list(() => i.text()), efforts: i.list(() => i.text()), budgets: i.f64s(), run: i.flag(), local: i.flag(), budget: i.f64());

typedef AssistantPresence = ({
  List<String> computers,
  int? last,
});
AssistantPresence _readAssistantPresence(In i) => (computers: i.list(() => i.text()), last: i.maybe(() => i.i64()));

/// A message, the state of its task and whether it was put away. Any of them may arrive first.
typedef AssistantRow = ({
  String id,
  AssistantMessage? message,
  bool removed,
  TaskState? state,
  TaskView view,
});
AssistantRow _readAssistantRow(In i) => (id: i.text(), message: i.maybe(() => _readAssistantMessage(i)), removed: i.flag(), state: i.maybe(() => _readTaskState(i)), view: TaskView.values[i.u8()]);

typedef AssistantRows = ({
  AssistantStats stats,
  bool reset,
  List<AssistantRow> rows,
  int unread,
  int asking,
  int working,
  String? said,
});
AssistantRows _readAssistantRows(In i) => (stats: _readAssistantStats(i), reset: i.flag(), rows: i.list(() => _readAssistantRow(i)), unread: i.u32(), asking: i.u32(), working: i.u32(), said: i.maybe(() => i.text()));

typedef AssistantStats = ({
  int total,
  int needsYou,
  int running,
  double cost,
  List<String> runners,
  bool archived,
});
AssistantStats _readAssistantStats(In i) => (total: i.u32(), needsYou: i.u32(), running: i.u32(), cost: i.f64(), runners: i.list(() => i.text()), archived: i.flag());

typedef AssistantTaskItem = ({
  TaskStatus status,
  int latest,
  int at,
});
void _putAssistantTaskItem(Out o, AssistantTaskItem v) {
  o.u8(v.status.index);
  o.i64(v.latest);
  o.i64(v.at);
}

typedef AuthorCheck = ({
  bool valid,
  List<AuthorIssue> issues,
  int more,
  Uint8List? canonical,
  String? sha256,
});
AuthorCheck _readAuthorCheck(In i) => (valid: i.flag(), issues: i.list(() => _readAuthorIssue(i)), more: i.u32(), canonical: i.maybe(() => i.bytes()), sha256: i.maybe(() => i.text()));

typedef AuthorDraft = ({
  /// The same fields as the saved draft. New pictures stay on the device.
  String fields,
  List<String> keep,
  bool ownShots,
});
AuthorDraft _readAuthorDraft(In i) => (fields: i.text(), keep: i.list(() => i.text()), ownShots: i.flag());

typedef AuthorEarlier = ({
  String plugin,
  List<String> shots,
  bool listed,
  bool approved,
});
void _putAuthorEarlier(Out o, AuthorEarlier v) {
  o.text(v.plugin);
  o.list(v.shots, (v) => o.text(v));
  o.flag(v.listed);
  o.flag(v.approved);
}

typedef AuthorForm = ({
  /// A submission, including its unchanged rules.
  String merged,
  AuthorCheck check,
  bool versionNeeded,
  bool newsNeeded,
  String? notesProblem,
  bool ready,
});
AuthorForm _readAuthorForm(In i) => (merged: i.text(), check: _readAuthorCheck(i), versionNeeded: i.flag(), newsNeeded: i.flag(), notesProblem: i.maybe(() => i.text()), ready: i.flag());

typedef AuthorIssue = ({
  String code,
  String path,
  String section,
});
AuthorIssue _readAuthorIssue(In i) => (code: i.text(), path: i.text(), section: i.text());

typedef AuthorVersion = ({
  String next,
  bool bump,
  String suggested,
});
AuthorVersion _readAuthorVersion(In i) => (next: i.text(), bump: i.flag(), suggested: i.text());

typedef Away = ({
  List<PutAway> chats,
  List<PutAway> messages,
  /// Messages that are back, and stand at the top of their chat until they are shown or put away. The first to come back
  /// is before the others.
  List<PutAway> back,
  /// Chats that are back and were not opened since.
  List<String> woken,
  /// What another device of the account put away, which tells the person itself.
  List<String> mirrored,
});
Away _readAway(In i) => (chats: i.list(() => _readPutAway(i)), messages: i.list(() => _readPutAway(i)), back: i.list(() => _readPutAway(i)), woken: i.list(() => i.text()), mirrored: i.list(() => i.text()));

typedef BlendArrival = ({
  String seed,
  String circle,
  String space,
});
BlendArrival _readBlendArrival(In i) => (seed: i.text(), circle: i.text(), space: i.text());

typedef BlendLink = ({
  String seed,
  String secret,
  String owner,
  String hostName,
  String hostHue,
  String name,
  SpaceKind kind,
  int made,
});
BlendLink _readBlendLink(In i) => (seed: i.text(), secret: i.text(), owner: i.text(), hostName: i.text(), hostHue: i.text(), name: i.text(), kind: SpaceKind.values[i.u8()], made: i.i64());
void _putBlendLink(Out o, BlendLink v) {
  o.text(v.seed);
  o.text(v.secret);
  o.text(v.owner);
  o.text(v.hostName);
  o.text(v.hostHue);
  o.text(v.name);
  o.u8(v.kind.index);
  o.i64(v.made);
}

typedef BlendOpened = ({
  Uint8List? clear,
  bool unknown,
  bool stale,
  bool plain,
});
BlendOpened _readBlendOpened(In i) => (clear: i.maybe(() => i.bytes()), unknown: i.flag(), stale: i.flag(), plain: i.flag());

enum BlendRefusal { lapsed, host, joined, rights }

typedef BlendSpeaker = ({
  String seed,
  String circle,
  List<String> here,
  bool blended,
  int newestAt,
  String members,
});
BlendSpeaker _readBlendSpeaker(In i) => (seed: i.text(), circle: i.text(), here: i.list(() => i.text()), blended: i.flag(), newestAt: i.i64(), members: i.text());

typedef BlendView = ({
  String text,
  List<String> fresh,
  List<BlendArrival> came,
  List<String> outside,
  List<BlendSpeaker> speaking,
  String? offered,
});
BlendView _readBlendView(In i) => (text: i.text(), fresh: i.list(() => i.text()), came: i.list(() => _readBlendArrival(i)), outside: i.list(() => i.text()), speaking: i.list(() => _readBlendSpeaker(i)), offered: i.maybe(() => i.text()));

/// Some of what a browser keeps for the core, sealed by whoever writes it. No bytes: it is to be deleted.
typedef Block = ({
  String name,
  Uint8List? bytes,
});
void _putBlock(Out o, Block v) {
  o.text(v.name);
  o.maybe(v.bytes, (v) => o.bytes(v));
}

typedef BlockedPerson = ({
  String chat,
  String name,
});
BlockedPerson _readBlockedPerson(In i) => (chat: i.text(), name: i.text());
void _putBlockedPerson(Out o, BlockedPerson v) {
  o.text(v.chat);
  o.text(v.name);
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

typedef BrowserChord = ({
  String? error,
  List<String> down,
  String? repeat,
  List<String> up,
});
BrowserChord _readBrowserChord(In i) => (error: i.maybe(() => i.text()), down: i.list(() => i.text()), repeat: i.maybe(() => i.text()), up: i.list(() => i.text()));

typedef BrowserInput = ({
  bool enabled,
  String button,
  int clicks,
  int modifiers,
  int repeat,
  double seconds,
  int waitMs,
  int depth,
  int scroll,
  int dx,
  int dy,
  bool validDirection,
});
BrowserInput _readBrowserInput(In i) => (enabled: i.flag(), button: i.text(), clicks: i.i64(), modifiers: i.i64(), repeat: i.i64(), seconds: i.f64(), waitMs: i.i64(), depth: i.i64(), scroll: i.i64(), dx: i.i64(), dy: i.i64(), validDirection: i.flag());

typedef BrowserState = ({
  String block,
  List<String> pending,
});
BrowserState _readBrowserState(In i) => (block: i.text(), pending: i.list(() => i.text()));

typedef BrowserTab = ({
  String id,
  String title,
  String url,
});
void _putBrowserTab(Out o, BrowserTab v) {
  o.text(v.id);
  o.text(v.title);
  o.text(v.url);
}

typedef BrowserZoom = ({
  double x,
  double y,
  double width,
  double height,
  double scale,
});
BrowserZoom _readBrowserZoom(In i) => (x: i.f64(), y: i.f64(), width: i.f64(), height: i.f64(), scale: i.f64());

/// How the bubble of a message comes.
enum BubbleEffect { slam, loud, gentle, invisibleInk }

typedef BuiltInPlugin = ({
  String id,
  PluginArea area,
  PluginGroup group,
  BuiltInScope scope,
  bool defaultOn,
  bool storeBuild,
  int order,
});
BuiltInPlugin _readBuiltInPlugin(In i) => (id: i.text(), area: PluginArea.values[i.u8()], group: PluginGroup.values[i.u8()], scope: BuiltInScope.values[i.u8()], defaultOn: i.flag(), storeBuild: i.flag(), order: i.i32());

enum BuiltInScope { device, circle, both }

enum CallAction { raiseHand, captions, camera, deafen, mute, quietMute, away }

typedef CallBox = ({
  double width,
  double height,
});
CallBox _readCallBox(In i) => (width: i.f64(), height: i.f64());
void _putCallBox(Out o, CallBox v) {
  o.f64(v.width);
  o.f64(v.height);
}

/// A space, a group's call or a friend's, as whoever comes into it has to know it.
typedef CallChannel = ({
  /// 32 bytes in hex.
  String seed,
  String name,
  String? group,
  /// It was made on this device.
  bool mine,
  /// The public key of whoever made it, who decides on its roles. Empty where that is not known.
  String owner,
  SpaceKind kind,
  /// The circle it is one of, and whether other circles share it.
  String? circle,
  bool blend,
  /// The owner whose signed list of admins the relay lets into the call.
  String? adminsOnlyBy,
});
CallChannel _readCallChannel(In i) => (seed: i.text(), name: i.text(), group: i.maybe(() => i.text()), mine: i.flag(), owner: i.text(), kind: SpaceKind.values[i.u8()], circle: i.maybe(() => i.text()), blend: i.flag(), adminsOnlyBy: i.maybe(() => i.text()));
void _putCallChannel(Out o, CallChannel v) {
  o.text(v.seed);
  o.text(v.name);
  o.maybe(v.group, (v) => o.text(v));
  o.flag(v.mine);
  o.text(v.owner);
  o.u8(v.kind.index);
  o.maybe(v.circle, (v) => o.text(v));
  o.flag(v.blend);
  o.maybe(v.adminsOnlyBy, (v) => o.text(v));
}

/// An empty id means the system's own device.
typedef CallChoice = ({
  String id,
  bool missing,
});
CallChoice _readCallChoice(In i) => (id: i.text(), missing: i.flag());

typedef CallDevice = ({
  String id,
  String name,
});
void _putCallDevice(Out o, CallDevice v) {
  o.text(v.id);
  o.text(v.name);
}

/// Why the call is over with nobody here having left it: the relay did not answer, it put this account out, or another
/// of this account's devices took the call over.
enum CallEnded { unanswered, putOut, moved }

enum CallEvent { came, went, lost, back, replaced, putOut, keyCame }

typedef CallFace = ({
  String id,
  bool me,
  bool music,
  bool muted,
  bool video,
  double level,
  int? heard,
});
void _putCallFace(Out o, CallFace v) {
  o.text(v.id);
  o.flag(v.me);
  o.flag(v.music);
  o.flag(v.muted);
  o.flag(v.video);
  o.f64(v.level);
  o.maybe(v.heard, (v) => o.i64(v));
}

typedef CallFriend = ({
  String id,
  String name,
  bool reachable,
  bool apart,
});
void _putCallFriend(Out o, CallFriend v) {
  o.text(v.id);
  o.text(v.name);
  o.flag(v.reachable);
  o.flag(v.apart);
}

typedef CallGrid = ({
  int cols,
  int rows,
  CallBox tile,
  int shown,
  int more,
  double face,
});
CallGrid _readCallGrid(In i) => (cols: i.u32(), rows: i.u32(), tile: _readCallBox(i), shown: i.u32(), more: i.u32(), face: i.f64());

/// What the conversation with a friend keeps of a call: one from them that was missed, or that came from a relay
/// calls don't cross to, and what became of one to them.
enum CallLine { missed, otherRelay, noAnswer, declined, cancelled }

/// How a connection stands: still finding its way or having lost it, through, or with no way there.
enum CallLink { finding, through, failed }

typedef CallNames = ({
  String room,
  String adminsOnlyBase,
  String token,
  Uint8List key,
  String chatRoom,
  String chatToken,
});
CallNames _readCallNames(In i) => (room: i.text(), adminsOnlyBase: i.text(), token: i.text(), key: i.bytes(), chatRoom: i.text(), chatToken: i.text());

typedef CallNews = ({
  CallState? state,
  WhisperState? whispers,
  List<CallPerson> changed,
  List<String> gone,
});
CallNews _readCallNews(In i) => (state: i.maybe(() => _readCallState(i)), whispers: i.maybe(() => _readWhisperState(i)), changed: i.list(() => _readCallPerson(i)), gone: i.list(() => i.text()));

typedef CallPath = ({
  int line,
  CallLink way,
});
void _putCallPath(Out o, CallPath v) {
  o.u32(v.line);
  o.u8(v.way.index);
}

typedef CallPerson = ({
  String id,
  CallSays says,
  bool silent,
});
CallPerson _readCallPerson(In i) => (id: i.text(), says: _readCallSays(i), silent: i.flag());

/// By how much smaller each copy of a picture is, and the bits a second it may take.
typedef CallPicture = ({
  double smaller,
  int bits,
});
CallPicture _readCallPicture(In i) => (smaller: i.f64(), bits: i.u32());

typedef CallRatios = ({
  double widest,
  double tallest,
});
CallRatios _readCallRatios(In i) => (widest: i.f64(), tallest: i.f64());

/// A recording someone makes of the call.
typedef CallRecording = ({
  String id,
  /// It takes cameras and shared screens too.
  bool video,
  /// Who will be able to hear it, where it goes further than the device it is made on.
  String? destination,
});
CallRecording _readCallRecording(In i) => (id: i.text(), video: i.flag(), destination: i.maybe(() => i.text()));
void _putCallRecording(Out o, CallRecording v) {
  o.text(v.id);
  o.flag(v.video);
  o.maybe(v.destination, (v) => o.text(v));
}

typedef CallRights = ({
  List<String> refused,
  List<String> listening,
  List<String> direct,
  List<String> unheard,
  bool locked,
  bool videoLocked,
});
void _putCallRights(Out o, CallRights v) {
  o.list(v.refused, (v) => o.text(v));
  o.list(v.listening, (v) => o.text(v));
  o.list(v.direct, (v) => o.text(v));
  o.list(v.unheard, (v) => o.text(v));
  o.flag(v.locked);
  o.flag(v.videoLocked);
}

typedef CallRing = ({
  CallChannel channel,
  String name,
  int at,
  bool invite,
  bool offer,
  bool video,
  String? caller,
  String? number,
});
CallRing _readCallRing(In i) => (channel: _readCallChannel(i), name: i.text(), at: i.i64(), invite: i.flag(), offer: i.flag(), video: i.flag(), caller: i.maybe(() => i.text()), number: i.maybe(() => i.text()));
void _putCallRing(Out o, CallRing v) {
  _putCallChannel(o, v.channel);
  o.text(v.name);
  o.i64(v.at);
  o.flag(v.invite);
  o.flag(v.offer);
  o.flag(v.video);
  o.maybe(v.caller, (v) => o.text(v));
  o.maybe(v.number, (v) => o.text(v));
}

typedef CallRings = ({
  CallRing? top,
  CallWaiting? waiting,
  List<CallRing> offers,
});
CallRings _readCallRings(In i) => (top: i.maybe(() => _readCallRing(i)), waiting: i.maybe(() => _readCallWaiting(i)), offers: i.list(() => _readCallRing(i)));

typedef CallRow = ({
  double face,
  int shown,
  int more,
});
CallRow _readCallRow(In i) => (face: i.f64(), shown: i.u32(), more: i.u32());

/// What someone in a call says of themselves, this device among them.
typedef CallSays = ({
  String name,
  String? username,
  /// Came in from a browser, by a link.
  bool guest,
  bool muted,
  /// A picture is sent: the camera's, or the screen where that is shared.
  bool video,
  bool screen,
  /// What the computer plays goes with the screen.
  bool screenSound,
  /// Wants to speak, listening on a stage.
  bool hand,
  /// Wants what is said in writing.
  bool captions,
  /// Shows that a call is recorded, and asks.
  bool asks,
  CallRecording? recording,
  /// The recordings their voice may be in and may not, those their picture may be in, and those that may go where they
  /// were said to go.
  List<String> agreed,
  List<String> declined,
  List<String> pictured,
  List<String> shared,
});
CallSays _readCallSays(In i) => (name: i.text(), username: i.maybe(() => i.text()), guest: i.flag(), muted: i.flag(), video: i.flag(), screen: i.flag(), screenSound: i.flag(), hand: i.flag(), captions: i.flag(), asks: i.flag(), recording: i.maybe(() => _readCallRecording(i)), agreed: i.list(() => i.text()), declined: i.list(() => i.text()), pictured: i.list(() => i.text()), shared: i.list(() => i.text()));

typedef CallSeat = ({
  String me,
  Uint8List key,
  String name,
  String? username,
  bool relay,
  bool able,
  bool liveMic,
  int kbps,
  bool stereo,
  CallTimes? times,
});
void _putCallSeat(Out o, CallSeat v) {
  o.text(v.me);
  o.bytes(v.key);
  o.text(v.name);
  o.maybe(v.username, (v) => o.text(v));
  o.flag(v.relay);
  o.flag(v.able);
  o.flag(v.liveMic);
  o.u32(v.kbps);
  o.flag(v.stereo);
  o.maybe(v.times, (v) => _putCallTimes(o, v));
}

enum CallSound { connected, moved, disconnected, userJoined, mute, unmute, deafen, undeafen, streamStarted, streamEnded }

enum CallStage { before, microphone, relay, joined, left }

typedef CallStageLayout = ({
  bool side,
  CallBox large,
  CallBox strip,
  CallBox tile,
  int lanes,
});
CallStageLayout _readCallStageLayout(In i) => (side: i.flag(), large: _readCallBox(i), strip: _readCallBox(i), tile: _readCallBox(i), lanes: i.u32());

typedef CallState = ({
  CallStage stage,
  int since,
  bool lost,
  CallSays mine,
  bool deafened,
  bool locked,
  bool videoLocked,
  List<String> unanswered,
});
CallState _readCallState(In i) => (stage: CallStage.values[i.u8()], since: i.i64(), lost: i.flag(), mine: _readCallSays(i), deafened: i.flag(), locked: i.flag(), videoLocked: i.flag(), unanswered: i.list(() => i.text()));

/// The waits for mending a connection in a test, in milliseconds.
typedef CallTimes = ({
  int every,
  int first,
  int second,
  int finding,
});
void _putCallTimes(Out o, CallTimes v) {
  o.i64(v.every);
  o.i64(v.first);
  o.i64(v.second);
  o.i64(v.finding);
}

typedef CallWaitReason = ({
  WaitFor what,
  bool again,
  List<String> who,
});
CallWaitReason _readCallWaitReason(In i) => (what: WaitFor.values[i.u8()], again: i.flag(), who: i.list(() => i.text()));

typedef CallWaiting = ({
  String friend,
  CallChannel channel,
  bool ringing,
  bool video,
  String number,
});
CallWaiting _readCallWaiting(In i) => (friend: i.text(), channel: _readCallChannel(i), ringing: i.flag(), video: i.flag(), number: i.text());

typedef CaptionBook = ({
  int next,
  List<CaptionWords> lines,
  int? translate,
});
CaptionBook _readCaptionBook(In i) => (next: i.i64(), lines: i.list(() => _readCaptionWords(i)), translate: i.maybe(() => i.i64()));
void _putCaptionBook(Out o, CaptionBook v) {
  o.i64(v.next);
  o.list(v.lines, (v) => _putCaptionWords(o, v));
  o.maybe(v.translate, (v) => o.i64(v));
}

typedef CaptionWords = ({
  int id,
  String who,
  String words,
  int at,
  String? shown,
  bool done,
});
CaptionWords _readCaptionWords(In i) => (id: i.i64(), who: i.text(), words: i.text(), at: i.i64(), shown: i.maybe(() => i.text()), done: i.flag());
void _putCaptionWords(Out o, CaptionWords v) {
  o.i64(v.id);
  o.text(v.who);
  o.text(v.words);
  o.i64(v.at);
  o.maybe(v.shown, (v) => o.text(v));
  o.flag(v.done);
}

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

enum CardKind { ask, address, payment, request }

/// A message that is a card. Each kind has what it needs of this, and the rest empty.
typedef CardSeen = ({
  CardKind kind,
  /// Whose it is, or where the coins go.
  String address,
  /// The chains that an address is good on.
  List<int> chains,
  String coin,
  /// In the coin's smallest unit, as digits.
  String amount,
  String note,
  /// What it was paid by.
  String hash,
  /// The request itself, or the one that is paid.
  String request,
  /// By what a payment is known in [`WalletNews`].
  String claim,
});
CardSeen _readCardSeen(In i) => (kind: CardKind.values[i.u8()], address: i.text(), chains: i.i64s(), coin: i.text(), amount: i.text(), note: i.text(), hash: i.text(), request: i.text(), claim: i.text());
void _putCardSeen(Out o, CardSeen v) {
  o.u8(v.kind.index);
  o.text(v.address);
  o.i64s(v.chains);
  o.text(v.coin);
  o.text(v.amount);
  o.text(v.note);
  o.text(v.hash);
  o.text(v.request);
  o.text(v.claim);
}

typedef CardStands = ({
  String claim,
  PaymentStands stands,
});
CardStands _readCardStands(In i) => (claim: i.text(), stands: PaymentStands.values[i.u8()]);

/// An account at another app, or a workspace of one, on any of the devices.
typedef CarriedConnection = ({
  String name,
  String network,
  String? label,
  /// Where the person put it, below others with a higher number.
  int? place,
  bool hidden,
  /// Whether it was forgotten on the others.
  bool forgotten,
});
CarriedConnection _readCarriedConnection(In i) => (name: i.text(), network: i.text(), label: i.maybe(() => i.text()), place: i.maybe(() => i.i64()), hidden: i.flag(), forgotten: i.flag());

typedef CarriedDraft = ({
  String id,
  String text,
  int until,
  /// Which change of it this is, and the device that made it.
  int n,
  String device,
});
CarriedDraft _readCarriedDraft(In i) => (id: i.text(), text: i.text(), until: i.i64(), n: i.i64(), device: i.text());
void _putCarriedDraft(Out o, CarriedDraft v) {
  o.text(v.id);
  o.text(v.text);
  o.i64(v.until);
  o.i64(v.n);
  o.text(v.device);
}

/// How carrying goes.
typedef CarriedNow = ({
  String account,
  /// The numbers of what is.
  List<int> on,
  /// Whether something is still to be sent.
  bool pending,
  CarryNot? not,
  /// Whether what was lost is being mended, and how many records were mended last and how many couldn't be.
  bool mending,
  CarryMended? mended,
});
CarriedNow _readCarriedNow(In i) => (account: i.text(), on: i.i64s(), pending: i.flag(), not: i.maybe(() => CarryNot.values[i.u8()]), mending: i.flag(), mended: i.maybe(() => _readCarryMended(i)));

typedef CarryMended = ({
  int went,
  int failed,
});
CarryMended _readCarryMended(In i) => (went: i.i64(), failed: i.i64());

/// Why something is not carried now.
enum CarryNot { damaged, review, oldRelay, passing, full, longDraft, waiting }

typedef ChainSeen = ({
  int id,
  String name,
  /// The site that shows what is on it.
  String explorer,
});
ChainSeen _readChainSeen(In i) => (id: i.i64(), name: i.text(), explorer: i.text());

/// A group as it is drawn.
typedef ChannelGroup = ({
  String id,
  String name,
  /// Made by the person.
  bool own,
  /// Its channels in order.
  List<String> channels,
});
ChannelGroup _readChannelGroup(In i) => (id: i.text(), name: i.text(), own: i.flag(), channels: i.list(() => i.text()));
void _putChannelGroup(Out o, ChannelGroup v) {
  o.text(v.id);
  o.text(v.name);
  o.flag(v.own);
  o.list(v.channels, (v) => o.text(v));
}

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

enum ChatKind { texts, friend, network, thread, space }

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

/// Someone with chats on several networks.
typedef ChatPerson = ({
  String id,
  /// The addresses of their chats, in the order they were linked.
  List<String> chats,
  /// The one they were last chosen to be written to on.
  String? chosen,
  /// When that was, in microseconds.
  int chosenAt,
});
ChatPerson _readChatPerson(In i) => (id: i.text(), chats: i.list(() => i.text()), chosen: i.maybe(() => i.text()), chosenAt: i.i64());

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

/// What has become of a message: the first four of the person's own, `Received` of anyone else's.
enum ChatState { sending, sent, delivered, failed, received }

/// The friend's messages nobody has read yet.
typedef ChatUnread = ({
  int total,
  /// The newest of them, the oldest first.
  List<ChatRow> rows,
});
ChatUnread _readChatUnread(In i) => (total: i.u32(), rows: i.list(() => _readChatRow(i)));

/// How it went to open the conversations.
typedef ChatsBegun = ({
  /// Whether `record` could be read, where one was given.
  bool read,
  /// How many bytes of room there have to be on the disk first, where there are too few. The conversations are not
  /// open then, and all is as it was.
  int? needs,
});
ChatsBegun _readChatsBegun(In i) => (read: i.flag(), needs: i.maybe(() => i.i64()));

/// What a question of the Human check is.
enum CheckKind { sum, word, riddle }

typedef CheckQuestion = ({
  CheckKind kind,
  String text,
  /// What counts as right, in small letters and digits alone.
  List<String> answers,
});
CheckQuestion _readCheckQuestion(In i) => (kind: CheckKind.values[i.u8()], text: i.text(), answers: i.list(() => i.text()));
void _putCheckQuestion(Out o, CheckQuestion v) {
  o.u8(v.kind.index);
  o.text(v.text);
  o.list(v.answers, (v) => o.text(v));
}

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

typedef CircleActivity = ({
  List<int> live,
  int mentions,
  List<String> voices,
});
CircleActivity _readCircleActivity(In i) => (live: i.u32s(), mentions: i.i64(), voices: i.list(() => i.text()));

/// An admin went on under another key: whether they are one again is the owner's to say.
typedef CircleAdminAsk = ({
  String seed,
  String old,
  String now,
  String name,
});
CircleAdminAsk _readCircleAdminAsk(In i) => (seed: i.text(), old: i.text(), now: i.text(), name: i.text());

typedef CircleAdmission = ({
  bool mark,
  bool answer,
});
CircleAdmission _readCircleAdmission(In i) => (mark: i.flag(), answer: i.flag());

typedef CircleAnswerer = ({
  String? host,
  String? device,
  String name,
  String? speaker,
  String? board,
  String model,
});
CircleAnswerer _readCircleAnswerer(In i) => (host: i.maybe(() => i.text()), device: i.maybe(() => i.text()), name: i.text(), speaker: i.maybe(() => i.text()), board: i.maybe(() => i.text()), model: i.text());
void _putCircleAnswerer(Out o, CircleAnswerer v) {
  o.maybe(v.host, (v) => o.text(v));
  o.maybe(v.device, (v) => o.text(v));
  o.text(v.name);
  o.maybe(v.speaker, (v) => o.text(v));
  o.maybe(v.board, (v) => o.text(v));
  o.text(v.model);
}

typedef CircleAuthor = ({
  String id,
  String name,
});
void _putCircleAuthor(Out o, CircleAuthor v) {
  o.text(v.id);
  o.text(v.name);
}

enum CircleBanner { hidden, invite, offer, alpha, joined }

typedef CircleBoardQuestion = ({
  String tool,
  String input,
  String? board,
  String? page,
  String asker,
  String askerId,
  String author,
  String circle,
});
void _putCircleBoardQuestion(Out o, CircleBoardQuestion v) {
  o.text(v.tool);
  o.text(v.input);
  o.maybe(v.board, (v) => o.text(v));
  o.maybe(v.page, (v) => o.text(v));
  o.text(v.asker);
  o.text(v.askerId);
  o.text(v.author);
  o.text(v.circle);
}

typedef CircleBoardTurn = ({
  String method,
  String path,
  String? body,
  String? answer,
});
CircleBoardTurn _readCircleBoardTurn(In i) => (method: i.text(), path: i.text(), body: i.maybe(() => i.text()), answer: i.maybe(() => i.text()));

typedef CircleCandidate = ({
  bool asks,
  int at,
  bool answered,
  bool replied,
  bool fromCircle,
});
void _putCircleCandidate(Out o, CircleCandidate v) {
  o.flag(v.asks);
  o.i64(v.at);
  o.flag(v.answered);
  o.flag(v.replied);
  o.flag(v.fromCircle);
}

/// What the device knows beside the rooms. A joined call takes the place of the relay's list.
typedef CircleCompany = ({
  String space,
  bool joined,
  List<String> voices,
});
void _putCircleCompany(Out o, CircleCompany v) {
  o.text(v.space);
  o.flag(v.joined);
  o.list(v.voices, (v) => o.text(v));
}

typedef CircleContextLine = ({
  String id,
  int at,
  String date,
  String? thread,
  bool asks,
  bool private,
  bool empty,
  bool answer,
  String name,
  String text,
});
void _putCircleContextLine(Out o, CircleContextLine v) {
  o.text(v.id);
  o.i64(v.at);
  o.text(v.date);
  o.maybe(v.thread, (v) => o.text(v));
  o.flag(v.asks);
  o.flag(v.private);
  o.flag(v.empty);
  o.flag(v.answer);
  o.text(v.name);
  o.text(v.text);
}

typedef CircleControls = ({
  CircleReason? reason,
  List<CircleReason?> blocked,
  int review,
  int cleared,
});
CircleControls _readCircleControls(In i) => (reason: i.maybe(() => CircleReason.values[i.u8()]), blocked: i.list(() => i.maybe(() => CircleReason.values[i.u8()])), review: i.u32(), cleared: i.u32());

enum CircleDestination { blend, circle, word }

/// How something came out that a person asked for.
enum CircleDid { done, same, refused }

/// What a space allows and refuses one role, or `@` for everyone. Rights are bits, each by its place in `CircleRight`.
typedef CircleException = ({
  String role,
  int allow,
  int deny,
});
CircleException _readCircleException(In i) => (role: i.text(), allow: i.u32(), deny: i.u32());

typedef CircleFixPlan = ({
  String action,
  String? setup,
});
CircleFixPlan _readCircleFixPlan(In i) => (action: i.text(), setup: i.maybe(() => i.text()));

typedef CircleFixPolicy = ({
  bool computer,
  String space,
  String me,
  String owner,
  String from,
  String name,
  bool working,
});
void _putCircleFixPolicy(Out o, CircleFixPolicy v) {
  o.flag(v.computer);
  o.text(v.space);
  o.text(v.me);
  o.text(v.owner);
  o.text(v.from);
  o.text(v.name);
  o.flag(v.working);
}

typedef CircleGives = ({
  int give,
  int take,
});
CircleGives _readCircleGives(In i) => (give: i.u32(), take: i.u32());

typedef CircleGrant = ({
  int rights,
  bool give,
  bool signing,
});
CircleGrant _readCircleGrant(In i) => (rights: i.u32(), give: i.flag(), signing: i.flag());

typedef CircleGroup = ({
  String? name,
  List<int> rows,
});
CircleGroup _readCircleGroup(In i) => (name: i.maybe(() => i.text()), rows: i.u32s());

/// A room that the relay lets no one into, or write in, but by the circle's list of admins.
typedef CircleGuard = ({
  String room,
  /// What it is joined with, as JSON.
  String join,
});
CircleGuard _readCircleGuard(In i) => (room: i.text(), join: i.text());

/// The way to one of a circle's relays over another.
typedef CircleHop = ({
  /// What is dialled so.
  String url,
  String circle,
  /// The device that is dialled, the relay behind it, and the device that is on.
  String via,
  String relay,
  String target,
});
CircleHop _readCircleHop(In i) => (url: i.text(), circle: i.text(), via: i.text(), relay: i.text(), target: i.text());
void _putCircleHop(Out o, CircleHop v) {
  o.text(v.url);
  o.text(v.circle);
  o.text(v.via);
  o.text(v.relay);
  o.text(v.target);
}

typedef CircleHttp = ({
  String url,
  String body,
  bool fallback,
});
CircleHttp _readCircleHttp(In i) => (url: i.text(), body: i.text(), fallback: i.flag());

typedef CircleInvite = ({
  CircleShown circle,
  /// Who sent it; empty for a link alone.
  String from,
  int at,
  bool later,
  bool byLink,
  /// It came in this run of the app, and the person has not seen it yet.
  bool fresh,
});
CircleInvite _readCircleInvite(In i) => (circle: _readCircleShown(i), from: i.text(), at: i.i64(), later: i.flag(), byLink: i.flag(), fresh: i.flag());

typedef CircleLayout = ({
  List<CircleGroup> groups,
  int unread,
  List<int> live,
  int? open,
});
CircleLayout _readCircleLayout(In i) => (groups: i.list(() => _readCircleGroup(i)), unread: i.i64(), live: i.u32s(), open: i.maybe(() => i.u32()));

typedef CircleLeft = ({
  String seed,
  /// Not to be taken in again by what another device has.
  bool gone,
  /// When the person left it, for the account's other devices; 0 where they did not themself.
  int at,
});
CircleLeft _readCircleLeft(In i) => (seed: i.text(), gone: i.flag(), at: i.i64());

/// What is so of a circle on this device.
typedef CircleLine = ({
  /// The key of its owner in hex; empty where a link from long ago named none.
  String owner,
  /// It was made by this identity.
  bool mine,
  /// Its own room on the relay.
  String room,
  /// Its link, without the relay it is on.
  String link,
  /// More of its first records is to come, so that nothing in it is to be shown as missing.
  bool loading,
  /// All its people were gathered once.
  bool gathered,
  /// When the person last came into it, and when this device did.
  int joined,
  int since,
  /// Whether this device is in its room.
  bool open,
  /// The number of its newest key, and whether this device still lacks that one.
  int key,
  bool lacking,
  /// What `circle_seal` and `circle_open` take of its keys.
  Uint8List keys,
  bool mayRenew,
  bool renewing,
  /// The keys of all who say they are its owner, where more than one does.
  List<String> claims,
  /// Those who are out of it, by one of their ids.
  List<String> out,
});
CircleLine _readCircleLine(In i) => (owner: i.text(), mine: i.flag(), room: i.text(), link: i.text(), loading: i.flag(), gathered: i.flag(), joined: i.i64(), since: i.i64(), open: i.flag(), key: i.u32(), lacking: i.flag(), keys: i.bytes(), mayRenew: i.flag(), renewing: i.flag(), claims: i.list(() => i.text()), out: i.list(() => i.text()));

/// How a circle is to look; none where that stays.
typedef CircleLook = ({
  String? name,
  String? hue,
  String? icon,
  CirclePicture? picture,
  CirclePicture? banner,
});
void _putCircleLook(Out o, CircleLook v) {
  o.maybe(v.name, (v) => o.text(v));
  o.maybe(v.hue, (v) => o.text(v));
  o.maybe(v.icon, (v) => o.text(v));
  o.maybe(v.picture, (v) => _putCirclePicture(o, v));
  o.maybe(v.banner, (v) => _putCirclePicture(o, v));
}

typedef CircleMember = ({
  String id,
  String name,
  bool owner,
  bool admin,
  bool guest,
  bool here,
  bool present,
  bool me,
  String? hue,
  String? role,
  String? title,
  String status,
  String plate,
  String? room,
  String? call,
  String? participant,
  bool edit,
  bool quick,
  bool remove,
});
CircleMember _readCircleMember(In i) => (id: i.text(), name: i.text(), owner: i.flag(), admin: i.flag(), guest: i.flag(), here: i.flag(), present: i.flag(), me: i.flag(), hue: i.maybe(() => i.text()), role: i.maybe(() => i.text()), title: i.maybe(() => i.text()), status: i.text(), plate: i.text(), room: i.maybe(() => i.text()), call: i.maybe(() => i.text()), participant: i.maybe(() => i.text()), edit: i.flag(), quick: i.flag(), remove: i.flag());

/// Each changed person once. An order also drops the people no longer listed.
typedef CircleMembers = ({
  String seed,
  List<String>? order,
  List<CircleMember> changed,
});
CircleMembers _readCircleMembers(In i) => (seed: i.text(), order: i.maybe(() => i.list(() => i.text())), changed: i.list(() => _readCircleMember(i)));

typedef CircleMention = ({
  String id,
  int start,
  int end,
});
void _putCircleMention(Out o, CircleMention v) {
  o.text(v.id);
  o.u32(v.start);
  o.u32(v.end);
}

typedef CircleMoved = ({
  String id,
  bool here,
});
CircleMoved _readCircleMoved(In i) => (id: i.text(), here: i.flag());

/// What a line of news is of.
enum CircleNews { joined, banned, kicked, admin, noAdmin, blendIn, blendOut, blendAdded, blendLeft, relayOffered, relayAccepted, relayWithdrawn, relayDeclined }

typedef CircleNote = ({
  CircleNews news,
  /// Whom or what it is of, and the name it went by.
  String id,
  String name,
  /// The host of a blend.
  String more,
  int at,
});
CircleNote _readCircleNote(In i) => (news: CircleNews.values[i.u8()], id: i.text(), name: i.text(), more: i.text(), at: i.i64());

/// What a link says of the circle it is to.
typedef CircleOfLink = ({
  String seed,
  /// Its owner's key; empty where the link names none.
  String owner,
  String name,
  String hue,
});
CircleOfLink _readCircleOfLink(In i) => (seed: i.text(), owner: i.text(), name: i.text(), hue: i.text());

/// A packet as it opened.
typedef CircleOpened = ({
  /// None where it stayed shut.
  Uint8List? clear,
  /// It names a key this device lacks: that is to be asked for, and `circle_key` tells when to try again.
  bool unknown,
  /// It opened under a key from before the newest whose time is over.
  bool stale,
});
CircleOpened _readCircleOpened(In i) => (clear: i.maybe(() => i.bytes()), unknown: i.flag(), stale: i.flag());

typedef CirclePerson = ({
  String id,
  /// None where they are to be forgotten.
  String? name,
});
CirclePerson _readCirclePerson(In i) => (id: i.text(), name: i.maybe(() => i.text()));

typedef CirclePicture = ({
  /// The small one the record holds; none to take it away.
  String? small,
  /// Where the whole one is, as a JSON object.
  String? file,
});
void _putCirclePicture(Out o, CirclePicture v) {
  o.maybe(v.small, (v) => o.text(v));
  o.maybe(v.file, (v) => o.text(v));
}

/// A circle's small pictures, and as JSON where each whole one is.
typedef CirclePictures = ({
  String? picture,
  String? pictureFile,
  String? banner,
  String? bannerFile,
});
CirclePictures _readCirclePictures(In i) => (picture: i.maybe(() => i.text()), pictureFile: i.maybe(() => i.text()), banner: i.maybe(() => i.text()), bannerFile: i.maybe(() => i.text()));

typedef CirclePlace = ({
  String name,
  String circle,
  RelayAt place,
  bool up,
  int? ms,
});
CirclePlace _readCirclePlace(In i) => (name: i.text(), circle: i.text(), place: _readRelayAt(i), up: i.flag(), ms: i.maybe(() => i.i64()));

typedef CirclePlugin = ({
  String id,
  bool on,
  /// All that is set of it, as JSON.
  String choices,
});
CirclePlugin _readCirclePlugin(In i) => (id: i.text(), on: i.flag(), choices: i.text());

typedef CirclePrompt = ({
  bool asks,
  String question,
  bool stop,
  bool land,
  String? release,
  String? fix,
});
CirclePrompt _readCirclePrompt(In i) => (asks: i.flag(), question: i.text(), stop: i.flag(), land: i.flag(), release: i.maybe(() => i.text()), fix: i.maybe(() => i.text()));
void _putCirclePrompt(Out o, CirclePrompt v) {
  o.flag(v.asks);
  o.text(v.question);
  o.flag(v.stop);
  o.flag(v.land);
  o.maybe(v.release, (v) => o.text(v));
  o.maybe(v.fix, (v) => o.text(v));
}

/// What a seal is for, beside the circle's own room.
enum CirclePurpose { space, files, webMember, call }

typedef CirclePutOut = ({
  String id,
  int at,
});
CirclePutOut _readCirclePutOut(In i) => (id: i.text(), at: i.i64());

typedef CircleQuota = ({
  bool allowed,
  List<int> times,
});
CircleQuota _readCircleQuota(In i) => (allowed: i.flag(), times: i.i64s());

enum CircleReason { protected, tooHigh, manageRoles, ownRight, everyone, owner }

/// What a circle's record says, as it is for the person who is signed in to.
typedef CircleRecord = ({
  /// The record itself, as it is said to others.
  String said,
  /// Whether it has come: of a circle joined by a link only the name is known before.
  bool signed,
  int version,
  /// Its owner's key in hex.
  String key,
  /// The ids of its owner and of who signed it last.
  String owner,
  String by,
  String name,
  String hue,
  String icon,
  /// As they are listed.
  List<CircleSpace> spaces,
  List<String> groupings,
  /// The highest first.
  List<CircleRole> roles,
  /// What everyone may do.
  int everyone,
  /// People with a part in it, those who stand alike together, and then anyone else.
  List<CircleStand> stands,
  CircleStand rest,
  /// Its owner, then its admins.
  List<String> admins,
  List<String> banned,
  List<CirclePutOut> kicked,
  /// Those let in for nothing.
  List<String> comped,
  /// The word it is found by.
  String? word,
  String welcome,
  /// Where who comes in lands, where they are greeted, and where the circle's news is told.
  String? welcomeSpace,
  String? greetSpace,
  String? systemSpace,
  List<CirclePlugin> plugins,
  /// The automod's rules, and what is asked for being in it, as JSON.
  String? automod,
  String? pay,
  /// It asks for something that this version can't make out.
  bool payBroken,
});
CircleRecord _readCircleRecord(In i) => (said: i.text(), signed: i.flag(), version: i.i64(), key: i.text(), owner: i.text(), by: i.text(), name: i.text(), hue: i.text(), icon: i.text(), spaces: i.list(() => _readCircleSpace(i)), groupings: i.list(() => i.text()), roles: i.list(() => _readCircleRole(i)), everyone: i.u32(), stands: i.list(() => _readCircleStand(i)), rest: _readCircleStand(i), admins: i.list(() => i.text()), banned: i.list(() => i.text()), kicked: i.list(() => _readCirclePutOut(i)), comped: i.list(() => i.text()), word: i.maybe(() => i.text()), welcome: i.text(), welcomeSpace: i.maybe(() => i.text()), greetSpace: i.maybe(() => i.text()), systemSpace: i.maybe(() => i.text()), plugins: i.list(() => _readCirclePlugin(i)), automod: i.maybe(() => i.text()), pay: i.maybe(() => i.text()), payBroken: i.flag());

/// A relay that someone runs for a circle.
typedef CircleRelay = ({
  String relay,
  CircleRelayState state,
  /// It is over, and it was the circle that ended it.
  bool endedByCircle,
  CircleRelayWord? offer,
  CircleRelayWord? grant,
});
CircleRelay _readCircleRelay(In i) => (relay: i.text(), state: CircleRelayState.values[i.u8()], endedByCircle: i.flag(), offer: i.maybe(() => _readCircleRelayWord(i)), grant: i.maybe(() => _readCircleRelayWord(i)));

enum CircleRelayState { offered, accepted, declined, withdrawn }

typedef CircleRelayWord = ({
  String by,
  String address,
  String? direct,
  int disk,
  int up,
  int down,
  int at,
  /// Of a grant, when it is over.
  int until,
  /// The word as it was signed, as JSON.
  String said,
});
CircleRelayWord _readCircleRelayWord(In i) => (by: i.text(), address: i.text(), direct: i.maybe(() => i.text()), disk: i.i64(), up: i.i64(), down: i.i64(), at: i.i64(), until: i.i64(), said: i.text());

typedef CircleResponse = ({
  String outcome,
  String words,
  String content,
  List<CircleTool> tools,
});
CircleResponse _readCircleResponse(In i) => (outcome: i.text(), words: i.text(), content: i.text(), tools: i.list(() => _readCircleTool(i)));

/// What can be allowed in a circle.
enum CircleRight { circle, spaces, roles, invite, write, voice, files, claude, codex, delegate }

typedef CircleRole = ({
  String id,
  String name,
  String hue,
  int rights,
  int holders,
  /// Whether the person may change it and give it.
  bool mine,
});
CircleRole _readCircleRole(In i) => (id: i.text(), name: i.text(), hue: i.text(), rights: i.u32(), holders: i.u32(), mine: i.flag());

typedef CircleRoom = ({
  bool live,
  bool voice,
  int mentions,
  List<String> people,
});
void _putCircleRoom(Out o, CircleRoom v) {
  o.flag(v.live);
  o.flag(v.voice);
  o.i64(v.mentions);
  o.list(v.people, (v) => o.text(v));
}

typedef CircleRow = ({
  String seed,
  String? grouping,
  int unread,
  bool live,
});
void _putCircleRow(Out o, CircleRow v) {
  o.text(v.seed);
  o.maybe(v.grouping, (v) => o.text(v));
  o.i64(v.unread);
  o.flag(v.live);
}

typedef CircleSame = ({
  String old,
  String now,
});
CircleSame _readCircleSame(In i) => (old: i.text(), now: i.text());

enum CircleSection { overview, paid, members, roles, spaces, invite, welcome, automod, plugins }

/// One circle, each part of it only where it changed.
typedef CircleShown = ({
  String seed,
  CircleLine? line,
  CircleRecord? record,
  CirclePictures? pictures,
  /// Those who were ever heard of there: the new ones, those with another name, and those to be forgotten.
  List<CirclePerson> people,
  /// Everyone who is in its room now but this device, and who came and went since.
  List<String>? here,
  List<CircleMoved> moved,
  /// What happened in it, the oldest first. Who came in after `since` is to be greeted.
  List<CircleNote>? notes,
  List<CircleRelay>? relays,
});
CircleShown _readCircleShown(In i) => (seed: i.text(), line: i.maybe(() => _readCircleLine(i)), record: i.maybe(() => _readCircleRecord(i)), pictures: i.maybe(() => _readCirclePictures(i)), people: i.list(() => _readCirclePerson(i)), here: i.maybe(() => i.list(() => i.text())), moved: i.list(() => _readCircleMoved(i)), notes: i.maybe(() => i.list(() => _readCircleNote(i))), relays: i.maybe(() => i.list(() => _readCircleRelay(i))));

typedef CircleSpace = ({
  String seed,
  String name,
  SpaceKind kind,
  /// Its kind is one that a newer version of the app made.
  bool odd,
  String? grouping,
  SpaceWriters writers,
  bool readOnly,
  bool adminsOnly,
  /// How many seconds lie between two messages of one person.
  int slow,
  /// Whose word counts there, by their key.
  String owner,
  /// Several circles share it, or may; and whether one more is in it.
  bool blend,
  bool shared,
  /// Since when it is open to the web, 0 once it was closed; and whether it can be.
  int? web,
  bool mayBeOnWeb,
  /// The rooms the relay guards for it.
  CircleGuard? chat,
  CircleGuard? call,
  List<CircleException> exceptions,
  /// All else that is said of it, as JSON: other parts of the app write it.
  String rest,
});
CircleSpace _readCircleSpace(In i) => (seed: i.text(), name: i.text(), kind: SpaceKind.values[i.u8()], odd: i.flag(), grouping: i.maybe(() => i.text()), writers: SpaceWriters.values[i.u8()], readOnly: i.flag(), adminsOnly: i.flag(), slow: i.i64(), owner: i.text(), blend: i.flag(), shared: i.flag(), web: i.maybe(() => i.i64()), mayBeOnWeb: i.flag(), chat: i.maybe(() => _readCircleGuard(i)), call: i.maybe(() => _readCircleGuard(i)), exceptions: i.list(() => _readCircleException(i)), rest: i.text());

/// How some people stand in a circle.
typedef CircleStand = ({
  List<String> ids,
  /// Their roles, the highest first, and the colour of their names.
  List<String> roles,
  String? hue,
  /// The less the higher.
  int rank,
  bool admin,
  /// What they may do in the circle, and in each of its spaces in order.
  int rights,
  List<int> inSpaces,
  /// What they were allowed in each by name.
  List<int> direct,
  /// Whether the person may put them out, change what they may do, and do that from the short menu.
  bool removable,
  bool editable,
  bool quickly,
});
CircleStand _readCircleStand(In i) => (ids: i.list(() => i.text()), roles: i.list(() => i.text()), hue: i.maybe(() => i.text()), rank: i.i32(), admin: i.flag(), rights: i.u32(), inSpaces: i.u32s(), direct: i.u32s(), removable: i.flag(), editable: i.flag(), quickly: i.flag());

typedef CircleSteps = ({
  RoleStep step,
  /// A role, or `@` for none at all.
  String role,
  List<String> ids,
});
CircleSteps _readCircleSteps(In i) => (step: RoleStep.values[i.u8()], role: i.text(), ids: i.list(() => i.text()));

typedef CircleTarget = ({
  CircleDestination kind,
  String value,
  String? seed,
});
CircleTarget _readCircleTarget(In i) => (kind: CircleDestination.values[i.u8()], value: i.text(), seed: i.maybe(() => i.text()));

typedef CircleTool = ({
  String id,
  String name,
  String input,
});
CircleTool _readCircleTool(In i) => (id: i.text(), name: i.text(), input: i.text());

typedef CircleTools = ({
  List<String> allowed,
  List<String> denied,
  List<String> prefixes,
  int limitMs,
});
CircleTools _readCircleTools(In i) => (allowed: i.list(() => i.text()), denied: i.list(() => i.text()), prefixes: i.list(() => i.text()), limitMs: i.i64());

typedef CircleWork = ({
  String branch,
  String dir,
  String title,
  int timeout,
});
CircleWork _readCircleWork(In i) => (branch: i.text(), dir: i.text(), title: i.text(), timeout: i.i64());

typedef CirclesReach = ({
  /// The person chose Direct, it is on, and it may be used straight.
  bool direct,
  List<RelaysOfCircle> circles,
});
void _putCirclesReach(Out o, CirclesReach v) {
  o.flag(v.direct);
  o.list(v.circles, (v) => _putRelaysOfCircle(o, v));
}

/// The circles, or what changed of them.
typedef CirclesShown = ({
  /// Every circle's seed, in order; none where they are the same as before.
  List<String>? order,
  List<CircleShown> circles,
  List<CircleInvite>? invites,
  /// For the owner: admins who went on under another key.
  List<CircleAdminAsk>? asks,
  /// People who go by another id now, by the old one.
  List<CircleSame>? same,
  /// The circles that were left.
  List<CircleLeft>? left,
});
CirclesShown _readCirclesShown(In i) => (order: i.maybe(() => i.list(() => i.text())), circles: i.list(() => _readCircleShown(i)), invites: i.maybe(() => i.list(() => _readCircleInvite(i))), asks: i.maybe(() => i.list(() => _readCircleAdminAsk(i))), same: i.maybe(() => i.list(() => _readCircleSame(i))), left: i.maybe(() => i.list(() => _readCircleLeft(i))));

typedef ClassificationRules = ({
  bool codes,
  bool kinds,
  bool spam,
  List<Kept> choices,
});
void _putClassificationRules(Out o, ClassificationRules v) {
  o.flag(v.codes);
  o.flag(v.kinds);
  o.flag(v.spam);
  o.list(v.choices, (v) => _putKept(o, v));
}

typedef ClassifiedText = ({
  String? code,
  TextKind? kind,
  SpamVerdict? spam,
});
ClassifiedText _readClassifiedText(In i) => (code: i.maybe(() => i.text()), kind: i.maybe(() => TextKind.values[i.u8()]), spam: i.maybe(() => _readSpamVerdict(i)));

typedef ClassifyText = ({
  int thread,
  List<String> senders,
  String text,
  bool contact,
  bool group,
  bool? outgoing,
});
void _putClassifyText(Out o, ClassifyText v) {
  o.i64(v.thread);
  o.list(v.senders, (v) => o.text(v));
  o.text(v.text);
  o.flag(v.contact);
  o.flag(v.group);
  o.maybe(v.outgoing, (v) => o.flag(v));
}

typedef CleanGroup = ({
  String id,
  List<int> threads,
});
void _putCleanGroup(Out o, CleanGroup v) {
  o.text(v.id);
  o.i64s(v.threads);
}

typedef CleanProgress = ({
  int job,
  int total,
  int done,
  int failed,
  CleanThread? next,
  bool reload,
});
CleanProgress _readCleanProgress(In i) => (job: i.u32(), total: i.u32(), done: i.u32(), failed: i.u32(), next: i.maybe(() => _readCleanThread(i)), reload: i.flag());

typedef CleanThread = ({
  int thread,
  int group,
});
CleanThread _readCleanThread(In i) => (thread: i.i64(), group: i.u32());
void _putCleanThread(Out o, CleanThread v) {
  o.i64(v.thread);
  o.u32(v.group);
}

enum CloneAction { layout, icon, make, page, download, chunk, topic, index, publish }

typedef CloneChannel = ({
  String id,
  String name,
  String seed,
  CloneState state,
  int messages,
  int files,
  double? waiting,
  String? error,
});
CloneChannel _readCloneChannel(In i) => (id: i.text(), name: i.text(), seed: i.text(), state: CloneState.values[i.u8()], messages: i.u32(), files: i.u32(), waiting: i.maybe(() => i.f64()), error: i.maybe(() => i.text()));

typedef CloneDates = ({
  int after,
  int before,
});
CloneDates _readCloneDates(In i) => (after: i.i64(), before: i.i64());

enum CloneFault { offline, empty, make, publish }

typedef CloneProgress = ({
  CloneStage stage,
  bool stopped,
  bool over,
  List<CloneChannel> channels,
  int tooBig,
  int failed,
  int overStore,
  int missed,
  String? error,
  CloneFault? fault,
});
CloneProgress _readCloneProgress(In i) => (stage: CloneStage.values[i.u8()], stopped: i.flag(), over: i.flag(), channels: i.list(() => _readCloneChannel(i)), tooBig: i.u32(), failed: i.u32(), overStore: i.u32(), missed: i.u32(), error: i.maybe(() => i.text()), fault: i.maybe(() => CloneFault.values[i.u8()]));

typedef CloneRequest = ({
  String server,
  bool ready,
  List<String>? picked,
  bool files,
  bool threads,
  int fileMost,
  int? after,
  int? before,
});
void _putCloneRequest(Out o, CloneRequest v) {
  o.text(v.server);
  o.flag(v.ready);
  o.maybe(v.picked, (v) => o.list(v, (v) => o.text(v)));
  o.flag(v.files);
  o.flag(v.threads);
  o.i64(v.fileMost);
  o.maybe(v.after, (v) => o.i64(v));
  o.maybe(v.before, (v) => o.i64(v));
}

enum CloneStage { reading, making, messages, finishing, done, cancelled, failed }

enum CloneState { waiting, running, done, failed, cancelled }

typedef CloneTask = ({
  int number,
  CloneAction action,
  String target,
  String body,
  String mime,
});
CloneTask _readCloneTask(In i) => (number: i.u32(), action: CloneAction.values[i.u8()], target: i.text(), body: i.text(), mime: i.text());

typedef CodeCompany = ({
  String name,
  String domain,
  int colour,
  List<String> aliases,
});
CodeCompany _readCodeCompany(In i) => (name: i.text(), domain: i.text(), colour: i.u32(), aliases: i.list(() => i.text()));

typedef CoinSeen = ({
  String id,
  int chain,
  String symbol,
  String name,
  int places,
  /// The contract that keeps it; none for the chain's own coin.
  String? token,
  /// The built-in wallet has it; the others are a connected wallet's.
  bool own,
});
CoinSeen _readCoinSeen(In i) => (id: i.text(), chain: i.i64(), symbol: i.text(), name: i.text(), places: i.u32(), token: i.maybe(() => i.text()), own: i.flag());

/// Uplink's own contracts, on the chain of the built-in wallet.
typedef Contracts = ({
  /// Mints Stardust that leaves the app.
  String bridge,
  String passes,
  String names,
});
Contracts _readContracts(In i) => (bridge: i.text(), passes: i.text(), names: i.text());

typedef Cookie = ({
  String name,
  String value,
});
Cookie _readCookie(In i) => (name: i.text(), value: i.text());
void _putCookie(Out o, Cookie v) {
  o.text(v.name);
  o.text(v.value);
}

typedef CopyChannelResult = ({
  int messages,
  int files,
  bool failed,
});
void _putCopyChannelResult(Out o, CopyChannelResult v) {
  o.i64(v.messages);
  o.i64(v.files);
  o.flag(v.failed);
}

typedef CopyPage = ({
  bool starting,
  bool running,
  bool layout,
  List<String> picked,
  String span,
  String? first,
  String? last,
  bool files,
  bool threads,
  int fileMost,
});
void _putCopyPage(Out o, CopyPage v) {
  o.flag(v.starting);
  o.flag(v.running);
  o.flag(v.layout);
  o.list(v.picked, (v) => o.text(v));
  o.text(v.span);
  o.maybe(v.first, (v) => o.text(v));
  o.maybe(v.last, (v) => o.text(v));
  o.flag(v.files);
  o.flag(v.threads);
  o.i64(v.fileMost);
}

typedef CopyPageProgress = ({
  bool cancel,
  bool stopping,
  bool report,
  String hint,
});
CopyPageProgress _readCopyPageProgress(In i) => (cancel: i.flag(), stopping: i.flag(), report: i.flag(), hint: i.text());

typedef CopyReportSummary = ({
  int messages,
  int files,
  List<int> failed,
  List<String> left,
  int roles,
});
CopyReportSummary _readCopyReportSummary(In i) => (messages: i.i64(), files: i.i64(), failed: i.u32s(), left: i.list(() => i.text()), roles: i.u32());

typedef CopySelection = ({
  bool canStart,
  bool canRead,
  int days,
  String? first,
  String? last,
  List<String> picked,
  bool files,
  bool threads,
  int fileMost,
});
CopySelection _readCopySelection(In i) => (canStart: i.flag(), canRead: i.flag(), days: i.u32(), first: i.maybe(() => i.text()), last: i.maybe(() => i.text()), picked: i.list(() => i.text()), files: i.flag(), threads: i.flag(), fileMost: i.i64());

enum DashboardAction { load, edit, move, resize, reorder, add, remove, configure, reset, undo, save, cancel, preview }

typedef DashboardBadge = ({
  String name,
  /// paused, changes, suggestions or no label. The app supplies the words.
  String? label,
  int count,
  bool selected,
});
DashboardBadge _readDashboardBadge(In i) => (name: i.text(), label: i.maybe(() => i.text()), count: i.i32(), selected: i.flag());

typedef DashboardEditor = ({
  String preference,
  String saved,
  String? editing,
  List<String> undo,
  String? reveal,
  List<String> available,
  List<String> choices,
  String? source,
  bool unreadOnly,
  String? write,
});
DashboardEditor _readDashboardEditor(In i) => (preference: i.text(), saved: i.text(), editing: i.maybe(() => i.text()), undo: i.list(() => i.text()), reveal: i.maybe(() => i.text()), available: i.list(() => i.text()), choices: i.list(() => i.text()), source: i.maybe(() => i.text()), unreadOnly: i.flag(), write: i.maybe(() => i.text()));
void _putDashboardEditor(Out o, DashboardEditor v) {
  o.text(v.preference);
  o.text(v.saved);
  o.maybe(v.editing, (v) => o.text(v));
  o.list(v.undo, (v) => o.text(v));
  o.maybe(v.reveal, (v) => o.text(v));
  o.list(v.available, (v) => o.text(v));
  o.list(v.choices, (v) => o.text(v));
  o.maybe(v.source, (v) => o.text(v));
  o.flag(v.unreadOnly);
  o.maybe(v.write, (v) => o.text(v));
}

typedef DashboardScope = ({
  String? key,
  bool network,
  bool dms,
});
void _putDashboardScope(Out o, DashboardScope v) {
  o.maybe(v.key, (v) => o.text(v));
  o.flag(v.network);
  o.flag(v.dms);
}

typedef DashboardSelection = ({
  String? source,
  bool unreadOnly,
  String? picked,
  bool missed,
  bool browseMentions,
});
void _putDashboardSelection(Out o, DashboardSelection v) {
  o.maybe(v.source, (v) => o.text(v));
  o.flag(v.unreadOnly);
  o.maybe(v.picked, (v) => o.text(v));
  o.flag(v.missed);
  o.flag(v.browseMentions);
}

typedef DashboardThreads = ({
  List<String> all,
  List<String> inboxAll,
  List<String> inboxUnread,
  List<String> visible,
  List<String> unread,
  String? selected,
  List<String> queue,
  List<String> inbox,
  int mentions,
  bool onlyMentions,
});
DashboardThreads _readDashboardThreads(In i) => (all: i.list(() => i.text()), inboxAll: i.list(() => i.text()), inboxUnread: i.list(() => i.text()), visible: i.list(() => i.text()), unread: i.list(() => i.text()), selected: i.maybe(() => i.text()), queue: i.list(() => i.text()), inbox: i.list(() => i.text()), mentions: i.i32(), onlyMentions: i.flag());

typedef DashboardTopic = ({
  String name,
  bool suggest,
  int changes,
  int suggestions,
});
void _putDashboardTopic(Out o, DashboardTopic v) {
  o.text(v.name);
  o.flag(v.suggest);
  o.i32(v.changes);
  o.i32(v.suggestions);
}

typedef DashboardWeek = ({
  List<String> apps,
  List<int> rows,
});
DashboardWeek _readDashboardWeek(In i) => (apps: i.list(() => i.text()), rows: i.u32s());

typedef DashboardWeekRow = ({
  String source,
  bool direct,
});
void _putDashboardWeekRow(Out o, DashboardWeekRow v) {
  o.text(v.source);
  o.flag(v.direct);
}

typedef DeckChange = ({
  SongState state,
  bool ours,
  SongButton? button,
  String? track,
  int? added,
  SongRefusal? why,
});
DeckChange _readDeckChange(In i) => (state: _readSongState(i), ours: i.flag(), button: i.maybe(() => SongButton.values[i.u8()]), track: i.maybe(() => i.text()), added: i.maybe(() => i.i64()), why: i.maybe(() => SongRefusal.values[i.u8()]));

typedef DeskChange = ({
  String key,
  String? base,
  String value,
  bool changed,
});
void _putDeskChange(Out o, DeskChange v) {
  o.text(v.key);
  o.maybe(v.base, (v) => o.text(v));
  o.text(v.value);
  o.flag(v.changed);
}

typedef DeskLevel = ({
  double peak,
  double rms,
  double gain,
});
void _putDeskLevel(Out o, DeskLevel v) {
  o.f64(v.peak);
  o.f64(v.rms);
  o.f64(v.gain);
}

typedef DeskMeter = ({
  double peak,
  double rms,
});
DeskMeter _readDeskMeter(In i) => (peak: i.f64(), rms: i.f64());

typedef DeskPatch = ({
  String file,
  String text,
});
DeskPatch _readDeskPatch(In i) => (file: i.text(), text: i.text());

typedef DeskPaths = ({
  String data,
  String cache,
  bool isolated,
});
DeskPaths _readDeskPaths(In i) => (data: i.text(), cache: i.text(), isolated: i.flag());

typedef DeskSamples = ({
  List<double> levels,
  List<GainPoint> points,
  double? fixed,
});
void _putDeskSamples(Out o, DeskSamples v) {
  o.f64s(v.levels);
  o.list(v.points, (v) => _putGainPoint(o, v));
  o.maybe(v.fixed, (v) => o.f64(v));
}

typedef DeskTimes = ({
  int claim,
  int beat,
  int doing,
  int? ready,
});
void _putDeskTimes(Out o, DeskTimes v) {
  o.i64(v.claim);
  o.i64(v.beat);
  o.i64(v.doing);
  o.maybe(v.ready, (v) => o.i64(v));
}

typedef DeskTrack = ({
  String key,
  String name,
  bool live,
});
DeskTrack _readDeskTrack(In i) => (key: i.text(), name: i.text(), live: i.flag());

typedef DeskVoice = ({
  String id,
  String name,
  bool live,
  bool recorded,
});
void _putDeskVoice(Out o, DeskVoice v) {
  o.text(v.id);
  o.text(v.name);
  o.flag(v.live);
  o.flag(v.recorded);
}

typedef DeviceModel = ({
  String name,
  String file,
  int bytes,
  String url,
  String sha,
  bool summaryOnly,
  bool supported,
});
DeviceModel _readDeviceModel(In i) => (name: i.text(), file: i.text(), bytes: i.i64(), url: i.text(), sha: i.text(), summaryOnly: i.flag(), supported: i.flag());

typedef DeviceName = ({
  String device,
  String? replaced,
  int at,
});
DeviceName _readDeviceName(In i) => (device: i.text(), replaced: i.maybe(() => i.text()), at: i.i64());

typedef DialPlan = ({
  WayOut way,
  bool secure,
  String host,
  int port,
  String? isolation,
  int within,
  int proxyWithin,
});
DialPlan _readDialPlan(In i) => (way: WayOut.values[i.u8()], secure: i.flag(), host: i.text(), port: i.u32(), isolation: i.maybe(() => i.text()), within: i.i64(), proxyWithin: i.i64());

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

typedef DirectChat = ({
  String? team,
  String who,
  String? chat,
});
DirectChat _readDirectChat(In i) => (team: i.maybe(() => i.text()), who: i.text(), chat: i.maybe(() => i.text()));
void _putDirectChat(Out o, DirectChat v) {
  o.maybe(v.team, (v) => o.text(v));
  o.text(v.who);
  o.maybe(v.chat, (v) => o.text(v));
}

typedef DirectLink = ({
  String account,
  String node,
  int line,
});
DirectLink _readDirectLink(In i) => (account: i.text(), node: i.text(), line: i.u32());

typedef DirectNow = ({
  bool loaded,
  bool on,
  bool up,
  bool failed,
  String node,
  List<String> helpers,
  bool helpersOnly,
  int ownDevices,
  int friendDevices,
  List<DirectLink> links,
  List<String> allowed,
  List<String> reachable,
  int dropped,
});
DirectNow _readDirectNow(In i) => (loaded: i.flag(), on: i.flag(), up: i.flag(), failed: i.flag(), node: i.text(), helpers: i.list(() => i.text()), helpersOnly: i.flag(), ownDevices: i.u32(), friendDevices: i.u32(), links: i.list(() => _readDirectLink(i)), allowed: i.list(() => i.text()), reachable: i.list(() => i.text()), dropped: i.u32());

/// The account's own device and the system's answers about what it kept. None where the key store could not be read.
typedef DirectStart = ({
  String device,
  Uint8List publicKey,
  String? secret,
  String? places,
  bool computer,
  bool wanted,
  bool invisible,
  bool away,
});
void _putDirectStart(Out o, DirectStart v) {
  o.text(v.device);
  o.bytes(v.publicKey);
  o.maybe(v.secret, (v) => o.text(v));
  o.maybe(v.places, (v) => o.text(v));
  o.flag(v.computer);
  o.flag(v.wanted);
  o.flag(v.invisible);
  o.flag(v.away);
}

typedef DownloadJob = ({
  DownloadStep step,
  int number,
  int first,
  int start,
  int length,
  int wait,
  FileFailure? failure,
});
DownloadJob _readDownloadJob(In i) => (step: DownloadStep.values[i.u8()], number: i.i64(), first: i.i64(), start: i.i64(), length: i.i64(), wait: i.i64(), failure: i.maybe(() => _readFileFailure(i)));

enum DownloadStep { cut, read, write, forget, hash, place, drop, here, failed, moved }

typedef DrawerGroup = ({
  String id,
  List<int> rows,
});
DrawerGroup _readDrawerGroup(In i) => (id: i.text(), rows: i.u32s());

typedef DrawerPerson = ({
  String id,
  String name,
  bool here,
  bool admin,
  String? role,
});
void _putDrawerPerson(Out o, DrawerPerson v) {
  o.text(v.id);
  o.text(v.name);
  o.flag(v.here);
  o.flag(v.admin);
  o.maybe(v.role, (v) => o.text(v));
}

typedef DriveEntry = ({
  String path,
  String id,
  int size,
  String sha,
  int at,
});
void _putDriveEntry(Out o, DriveEntry v) {
  o.text(v.path);
  o.text(v.id);
  o.i64(v.size);
  o.text(v.sha);
  o.i64(v.at);
}

typedef DropItem = ({
  int until,
  String peer,
  String body,
});
DropItem _readDropItem(In i) => (until: i.i64(), peer: i.text(), body: i.text());
void _putDropItem(Out o, DropItem v) {
  o.i64(v.until);
  o.text(v.peer);
  o.text(v.body);
}

/// The reply to one device, and what it handed over where there was something.
typedef DropReply = ({
  String? packet,
  String? arrived,
  bool pulled,
  int? clipboard,
});
DropReply _readDropReply(In i) => (packet: i.maybe(() => i.text()), arrived: i.maybe(() => i.text()), pulled: i.flag(), clipboard: i.maybe(() => i.u32()));

typedef Earned = ({
  int count,
  int until,
});
Earned _readEarned(In i) => (count: i.i64(), until: i.i64());
void _putEarned(Out o, Earned v) {
  o.i64(v.count);
  o.i64(v.until);
}

/// One that is offered for what is written, with the code of its that fits.
typedef EmojiOffered = ({
  String emoji,
  String label,
  String code,
});
EmojiOffered _readEmojiOffered(In i) => (emoji: i.text(), label: i.text(), code: i.text());

/// An emoji as it is shown: the tab it is under, what it is called, and its five skin tones where it has them.
typedef EmojiShown = ({
  String emoji,
  int group,
  String label,
  List<String> tones,
});
EmojiShown _readEmojiShown(In i) => (emoji: i.text(), group: i.u32(), label: i.text(), tones: i.list(() => i.text()));

/// One of the devices a packet is for, and which of its keys opens it.
typedef Entry = ({
  Uint8List device,
  Uint8List prekey,
});
Entry _readEntry(In i) => (device: i.bytes(), prekey: i.bytes());

enum EntryAct { ask, stretch, wait, choose, secret, become, take, turn, opened, done, wipeInbox, switchKeys, moved, tell, unanswered, refused, nobody, needsCode, needsApproval, mustWait, wrongPassword, unreadable, notListed, badWords, needsPassword, sameWords, wrongAccount }

typedef EntryAnswer = ({
  String request,
  bool yes,
});
EntryAnswer _readEntryAnswer(In i) => (request: i.text(), yes: i.flag());
void _putEntryAnswer(Out o, EntryAnswer v) {
  o.text(v.request);
  o.flag(v.yes);
}

typedef EntryAsk = ({
  String request,
  String by,
  String name,
  String platform,
  int at,
  int? until,
});
EntryAsk _readEntryAsk(In i) => (request: i.text(), by: i.text(), name: i.text(), platform: i.text(), at: i.i64(), until: i.maybe(() => i.i64()));
void _putEntryAsk(Out o, EntryAsk v) {
  o.text(v.request);
  o.text(v.by);
  o.text(v.name);
  o.text(v.platform);
  o.i64(v.at);
  o.maybe(v.until, (v) => o.i64(v));
}

typedef EntryDevice = ({
  String by,
  String name,
  String platform,
  String hub,
  bool computer,
});
void _putEntryDevice(Out o, EntryDevice v) {
  o.text(v.by);
  o.text(v.name);
  o.text(v.platform);
  o.text(v.hub);
  o.flag(v.computer);
}

/// The order in a batch matters. Ask, stretch and wait are answered before the next batch.
typedef EntryStep = ({
  EntryAct act,
  String name,
  String value,
  String? key,
  String? sealed,
  int? number,
  bool yes,
});
EntryStep _readEntryStep(In i) => (act: EntryAct.values[i.u8()], name: i.text(), value: i.text(), key: i.maybe(() => i.text()), sealed: i.maybe(() => i.text()), number: i.maybe(() => i.i64()), yes: i.flag());

typedef EntryWaiting = ({
  List<EntryAsk> asks,
  List<EntryAnswer> answered,
});
EntryWaiting _readEntryWaiting(In i) => (asks: i.list(() => _readEntryAsk(i)), answered: i.list(() => _readEntryAnswer(i)));
void _putEntryWaiting(Out o, EntryWaiting v) {
  o.list(v.asks, (v) => _putEntryAsk(o, v));
  o.list(v.answered, (v) => _putEntryAnswer(o, v));
}

/// The exits that are open on the device. Ports and passwords stay there.
typedef Exits = ({
  TunnelWay way,
  String relay,
  String hop,
  bool known,
  String? onion,
  bool open,
  bool vpn,
});
void _putExits(Out o, Exits v) {
  o.u8(v.way.index);
  o.text(v.relay);
  o.text(v.hop);
  o.flag(v.known);
  o.maybe(v.onion, (v) => o.text(v));
  o.flag(v.open);
  o.flag(v.vpn);
}

typedef ExportAttachment = ({
  String name,
  String? path,
});
void _putExportAttachment(Out o, ExportAttachment v) {
  o.text(v.name);
  o.maybe(v.path, (v) => o.text(v));
}

typedef ExportMessage = ({
  int time,
  String at,
  String who,
  String text,
  String? replyTo,
  bool edited,
  List<ExportAttachment> files,
});
void _putExportMessage(Out o, ExportMessage v) {
  o.i64(v.time);
  o.text(v.at);
  o.text(v.who);
  o.text(v.text);
  o.maybe(v.replyTo, (v) => o.text(v));
  o.flag(v.edited);
  o.list(v.files, (v) => _putExportAttachment(o, v));
}

typedef ExportPlan = ({
  bool empty,
  bool canSave,
  bool withFiles,
  int most,
  int bytes,
});
ExportPlan _readExportPlan(In i) => (empty: i.flag(), canSave: i.flag(), withFiles: i.flag(), most: i.i64(), bytes: i.i64());

typedef FallbackNow = ({
  OnCircle? on,
});
FallbackNow _readFallbackNow(In i) => (on: i.maybe(() => _readOnCircle(i)));

typedef FeedbackForm = ({
  String kind,
  String title,
  String text,
  String? username,
  String platform,
  String version,
  List<FeedbackImage> shots,
});
void _putFeedbackForm(Out o, FeedbackForm v) {
  o.text(v.kind);
  o.text(v.title);
  o.text(v.text);
  o.maybe(v.username, (v) => o.text(v));
  o.text(v.platform);
  o.text(v.version);
  o.list(v.shots, (v) => _putFeedbackImage(o, v));
}

typedef FeedbackImage = ({
  String name,
  String mime,
  Uint8List bytes,
});
void _putFeedbackImage(Out o, FeedbackImage v) {
  o.text(v.name);
  o.text(v.mime);
  o.bytes(v.bytes);
}

typedef FeedbackNudge = ({
  int count,
  bool due,
  bool keep,
  bool changed,
});
FeedbackNudge _readFeedbackNudge(In i) => (count: i.i64(), due: i.flag(), keep: i.flag(), changed: i.flag());

typedef FeedbackPage = ({
  String? username,
  bool send,
  bool add,
});
FeedbackPage _readFeedbackPage(In i) => (username: i.maybe(() => i.text()), send: i.flag(), add: i.flag());

enum FeedbackProblem { tooManyShots, shotTooLarge, empty, tooLong, tooLarge, noRelay }

typedef FeedbackReply = ({
  String? id,
  String? message,
  bool retry,
});
FeedbackReply _readFeedbackReply(In i) => (id: i.maybe(() => i.text()), message: i.maybe(() => i.text()), retry: i.flag());

typedef FeedbackRequest = ({
  FeedbackProblem? problem,
  Uint8List body,
  String url,
  Uint8List words,
});
FeedbackRequest _readFeedbackRequest(In i) => (problem: i.maybe(() => FeedbackProblem.values[i.u8()]), body: i.bytes(), url: i.text(), words: i.bytes());

typedef FeedbackShot = ({
  bool keep,
  String name,
  int most,
  List<int> resize,
});
FeedbackShot _readFeedbackShot(In i) => (keep: i.flag(), name: i.text(), most: i.i64(), resize: i.i64s());

typedef FileAnswer = ({
  int status,
  Uint8List body,
  int? pause,
});
void _putFileAnswer(Out o, FileAnswer v) {
  o.i64(v.status);
  o.bytes(v.body);
  o.maybe(v.pause, (v) => o.i64(v));
}

typedef FileAuthor = ({
  String folder,
  String by,
});
void _putFileAuthor(Out o, FileAuthor v) {
  o.text(v.folder);
  o.text(v.by);
}

typedef FileBelief = ({
  int trust,
  int? revision,
});
FileBelief _readFileBelief(In i) => (trust: i.u32(), revision: i.maybe(() => i.i64()));

typedef FileChanges = ({
  int after,
  int? part,
  bool more,
  List<String> entries,
  List<FileRow> rows,
  List<String> removed,
  List<String> folders,
  List<String> lost,
  int revision,
  int? strict,
  String? info,
  bool locked,
  FileWrite? keep,
});
FileChanges _readFileChanges(In i) => (after: i.i64(), part: i.maybe(() => i.u32()), more: i.flag(), entries: i.list(() => i.text()), rows: i.list(() => _readFileRow(i)), removed: i.list(() => i.text()), folders: i.list(() => i.text()), lost: i.list(() => i.text()), revision: i.i64(), strict: i.maybe(() => i.i64()), info: i.maybe(() => i.text()), locked: i.flag(), keep: i.maybe(() => _readFileWrite(i)));

enum FileCommand { rename, move, delete, newFolder, moveFolder, renameFolder, removeFolder, deleteFolder }

/// Why something is not done to the list.
enum FileDenial { nothing, role, gone, inside, taken, deep, others }

typedef FileEdit = ({
  String entry,
  String? removed,
});
FileEdit _readFileEdit(In i) => (entry: i.text(), removed: i.maybe(() => i.text()));

typedef FileFailure = ({
  int status,
  String message,
});
FileFailure _readFileFailure(In i) => (status: i.i64(), message: i.text());

typedef FileOpCheck = ({
  String by,
  int seq,
  String entry,
});
void _putFileOpCheck(Out o, FileOpCheck v) {
  o.text(v.by);
  o.i64(v.seq);
  o.text(v.entry);
}

typedef FileOpWords = ({
  String unsigned,
  Uint8List words,
});
FileOpWords _readFileOpWords(In i) => (unsigned: i.text(), words: i.bytes());

typedef FileRange = ({
  String path,
  int wait,
  String? header,
  int skipIfWhole,
  int? length,
});
FileRange _readFileRange(In i) => (path: i.text(), wait: i.i64(), header: i.maybe(() => i.text()), skipIfWhole: i.i64(), length: i.maybe(() => i.i64()));

typedef FileRead = ({
  FileStamp? stamp,
  FileChanges view,
});
FileRead _readFileRead(In i) => (stamp: i.maybe(() => _readFileStamp(i)), view: _readFileChanges(i));

typedef FileRequest = ({
  String method,
  String path,
  Uint8List? body,
  int wait,
  int most,
});
FileRequest _readFileRequest(In i) => (method: i.text(), path: i.text(), body: i.maybe(() => i.bytes()), wait: i.i64(), most: i.i64());

typedef FileRoom = ({
  String seed,
  String owner,
  Uint8List key,
  String? roster,
  String? circle,
  String? roomHash,
  bool own,
});
void _putFileRoom(Out o, FileRoom v) {
  o.text(v.seed);
  o.text(v.owner);
  o.bytes(v.key);
  o.maybe(v.roster, (v) => o.text(v));
  o.maybe(v.circle, (v) => o.text(v));
  o.maybe(v.roomHash, (v) => o.text(v));
  o.flag(v.own);
}

/// What a file is called now. Its contents only cross in the entry that added it.
typedef FileRow = ({
  String id,
  String name,
  String? folder,
  int entry,
});
FileRow _readFileRow(In i) => (id: i.text(), name: i.text(), folder: i.maybe(() => i.text()), entry: i.u32());

typedef FileStamp = ({
  int mark,
  int whole,
  int tail,
});
FileStamp _readFileStamp(In i) => (mark: i.i64(), whole: i.i64(), tail: i.i64());
void _putFileStamp(Out o, FileStamp v) {
  o.i64(v.mark);
  o.i64(v.whole);
  o.i64(v.tail);
}

/// What a file is by its name and type.
typedef FileType = ({
  int kind,
  String mime,
  bool picture,
});
FileType _readFileType(In i) => (kind: i.u32(), mime: i.text(), picture: i.flag());

typedef FileWrite = ({
  int mark,
  String? whole,
  String tail,
});
FileWrite _readFileWrite(In i) => (mark: i.i64(), whole: i.maybe(() => i.text()), tail: i.text());

typedef FiledSpace = ({
  String seed,
  String folder,
});
FiledSpace _readFiledSpace(In i) => (seed: i.text(), folder: i.text());
void _putFiledSpace(Out o, FiledSpace v) {
  o.text(v.seed);
  o.text(v.folder);
}

typedef FilesCacheEntry = ({
  String id,
  bool stream,
  int parts,
  int modified,
  bool busy,
});
void _putFilesCacheEntry(Out o, FilesCacheEntry v) {
  o.text(v.id);
  o.flag(v.stream);
  o.u32(v.parts);
  o.i64(v.modified);
  o.flag(v.busy);
}

typedef FilesDestination = ({
  String id,
  String? circle,
  String name,
  bool allowed,
  bool remote,
});
void _putFilesDestination(Out o, FilesDestination v) {
  o.text(v.id);
  o.maybe(v.circle, (v) => o.text(v));
  o.text(v.name);
  o.flag(v.allowed);
  o.flag(v.remote);
}

typedef FilesDevice = ({
  bool browser,
  bool open,
  bool watch,
  bool reveal,
  bool save,
  bool share,
});
void _putFilesDevice(Out o, FilesDevice v) {
  o.flag(v.browser);
  o.flag(v.open);
  o.flag(v.watch);
  o.flag(v.reveal);
  o.flag(v.save);
  o.flag(v.share);
}

/// Consecutive uploads share a heading, two files at most.
typedef FilesEvent = ({
  String first,
  String? second,
  bool day,
});
FilesEvent _readFilesEvent(In i) => (first: i.text(), second: i.maybe(() => i.text()), day: i.flag());

/// Paths, counts and the folder actions the person may take.
typedef FilesFolder = ({
  String path,
  int files,
  int folders,
  bool create,
  bool change,
  bool contents,
});
FilesFolder _readFilesFolder(In i) => (path: i.text(), files: i.u32(), folders: i.u32(), create: i.flag(), change: i.flag(), contents: i.flag());

/// A read-only page is available before the relay and device signer are.
typedef FilesHeld = ({
  List<String> entries,
  String owner,
  String? id,
  String? roster,
  int? strict,
  String me,
  bool own,
});
void _putFilesHeld(Out o, FilesHeld v) {
  o.list(v.entries, (v) => o.text(v));
  o.text(v.owner);
  o.maybe(v.id, (v) => o.text(v));
  o.maybe(v.roster, (v) => o.text(v));
  o.maybe(v.strict, (v) => o.i64(v));
  o.text(v.me);
  o.flag(v.own);
}

typedef FilesLimits = ({
  int? mib,
  int? days,
});
FilesLimits _readFilesLimits(In i) => (mib: i.maybe(() => i.i64()), days: i.maybe(() => i.i64()));
void _putFilesLimits(Out o, FilesLimits v) {
  o.maybe(v.mib, (v) => o.i64(v));
  o.maybe(v.days, (v) => o.i64(v));
}

typedef FilesLook = ({
  String? folder,
  int? kind,
  String words,
  String view,
  String sort,
  List<Ahead> calendar,
  bool allowed,
  bool transfers,
});
void _putFilesLook(Out o, FilesLook v) {
  o.maybe(v.folder, (v) => o.text(v));
  o.maybe(v.kind, (v) => o.u32(v));
  o.text(v.words);
  o.text(v.view);
  o.text(v.sort);
  o.list(v.calendar, (v) => _putAhead(o, v));
  o.flag(v.allowed);
  o.flag(v.transfers);
}

typedef FilesMenu = ({
  List<String> actions,
  bool top,
  List<String> destinations,
  List<String> share,
  bool contents,
});
FilesMenu _readFilesMenu(In i) => (actions: i.list(() => i.text()), top: i.flag(), destinations: i.list(() => i.text()), share: i.list(() => i.text()), contents: i.flag());

/// The existing list owns every file. Only their ids cross when someone sorts or searches.
typedef FilesPage = ({
  String? here,
  String view,
  List<String> order,
  List<FilesFolder> folders,
  List<String> neighbors,
  List<FilesEvent> activity,
  bool add,
  bool create,
  bool empty,
});
FilesPage _readFilesPage(In i) => (here: i.maybe(() => i.text()), view: i.text(), order: i.list(() => i.text()), folders: i.list(() => _readFilesFolder(i)), neighbors: i.list(() => i.text()), activity: i.list(() => _readFilesEvent(i)), add: i.flag(), create: i.flag(), empty: i.flag());

/// A pick may still be a content URI, in which case the host supplies its name and size.
typedef FilesPick = ({
  String path,
  bool copy,
  String name,
  String mime,
});
FilesPick _readFilesPick(In i) => (path: i.text(), copy: i.flag(), name: i.text(), mime: i.text());

typedef FilesPicks = ({
  List<FilesPick> picks,
  int thumb,
  String? problem,
});
FilesPicks _readFilesPicks(In i) => (picks: i.list(() => _readFilesPick(i)), thumb: i.u32(), problem: i.maybe(() => i.text()));

/// Files on the card a friend sent.
typedef FilesSent = ({
  /// What the space they are kept in is made of: 64 hex digits.
  String seed,
  /// Each of them as the files' own rules read it, a JSON list.
  String files,
});
FilesSent _readFilesSent(In i) => (seed: i.text(), files: i.text());

/// What is still taking room on the relay without a transfer here.
typedef FilesUnfinished = ({
  String id,
  bool mine,
  String? author,
  bool remove,
});
FilesUnfinished _readFilesUnfinished(In i) => (id: i.text(), mine: i.flag(), author: i.maybe(() => i.text()), remove: i.flag());

/// A first message to a stranger that was paid for.
typedef FirstMessage = ({
  String id,
  String from,
  String to,
  int count,
  /// `held` until it is answered (`refunded`) or not wanted (`kept`).
  String state,
  int until,
});
FirstMessage _readFirstMessage(In i) => (id: i.text(), from: i.text(), to: i.text(), count: i.i64(), state: i.text(), until: i.i64());

typedef FirstOpening = ({
  bool open,
  bool skip,
  bool first,
  bool markVersion,
  bool askName,
});
FirstOpening _readFirstOpening(In i) => (open: i.flag(), skip: i.flag(), first: i.flag(), markVersion: i.flag(), askName: i.flag());

typedef FloorGroup = ({
  String id,
  String name,
  FloorPoint at,
  String hue,
  int changed,
  bool gone,
});
FloorGroup _readFloorGroup(In i) => (id: i.text(), name: i.text(), at: _readFloorPoint(i), hue: i.text(), changed: i.i64(), gone: i.flag());
void _putFloorGroup(Out o, FloorGroup v) {
  o.text(v.id);
  o.text(v.name);
  _putFloorPoint(o, v.at);
  o.text(v.hue);
  o.i64(v.changed);
  o.flag(v.gone);
}

typedef FloorGuest = ({
  String id,
  FloorPoint at,
});
void _putFloorGuest(Out o, FloorGuest v) {
  o.text(v.id);
  _putFloorPoint(o, v.at);
}

typedef FloorHearing = ({
  String id,
  String? group,
  double gain,
});
FloorHearing _readFloorHearing(In i) => (id: i.text(), group: i.maybe(() => i.text()), gain: i.f64());

typedef FloorPlace = ({
  FloorPoint at,
  double facing,
  bool walking,
});
FloorPlace _readFloorPlace(In i) => (at: _readFloorPoint(i), facing: i.f64(), walking: i.flag());

typedef FloorPoint = ({
  double x,
  double y,
});
FloorPoint _readFloorPoint(In i) => (x: i.f64(), y: i.f64());
void _putFloorPoint(Out o, FloorPoint v) {
  o.f64(v.x);
  o.f64(v.y);
}

typedef FloorRadius = ({
  String id,
  double radius,
});
FloorRadius _readFloorRadius(In i) => (id: i.text(), radius: i.f64());

typedef FloorRoom = ({
  List<FloorRadius> groups,
  List<FloorHearing> guests,
});
FloorRoom _readFloorRoom(In i) => (groups: i.list(() => _readFloorRadius(i)), guests: i.list(() => _readFloorHearing(i)));

/// What the person decided about the preceding folder pass.
typedef FolderDecision = ({
  List<String> allow,
  List<String> keep,
});
FolderDecision _readFolderDecision(In i) => (allow: i.list(() => i.text()), keep: i.list(() => i.text()));

enum FolderFault { skip, taken, stop }

typedef FolderInput = ({
  String name,
  String root,
  String? record,
  Uint8List? journal,
  List<LocalEntry> here,
  List<DriveEntry> there,
  List<String> blocked,
  bool unreadable,
  bool capped,
  int? largest,
  int? free,
  List<String> allow,
  List<String> keep,
  int most,
  int hold,
});
void _putFolderInput(Out o, FolderInput v) {
  o.text(v.name);
  o.text(v.root);
  o.maybe(v.record, (v) => o.text(v));
  o.maybe(v.journal, (v) => o.bytes(v));
  o.list(v.here, (v) => _putLocalEntry(o, v));
  o.list(v.there, (v) => _putDriveEntry(o, v));
  o.list(v.blocked, (v) => o.text(v));
  o.flag(v.unreadable);
  o.flag(v.capped);
  o.maybe(v.largest, (v) => o.i64(v));
  o.maybe(v.free, (v) => o.i64(v));
  o.list(v.allow, (v) => o.text(v));
  o.list(v.keep, (v) => o.text(v));
  o.u32(v.most);
  o.u32(v.hold);
}

typedef FolderJob = ({
  List<RecordWrite> writes,
  FolderStep step,
  String path,
  String id,
  List<String> to,
  LocalStamp? over,
  int left,
  FolderReport? report,
});
FolderJob _readFolderJob(In i) => (writes: i.list(() => _readRecordWrite(i)), step: FolderStep.values[i.u8()], path: i.text(), id: i.text(), to: i.list(() => i.text()), over: i.maybe(() => _readLocalStamp(i)), left: i.u32(), report: i.maybe(() => _readFolderReport(i)));

typedef FolderReport = ({
  int up,
  int down,
  int both,
  int removedHere,
  int removedThere,
  List<String> heldHere,
  List<String> heldThere,
  List<String> skipped,
  bool capped,
  bool stopped,
});
FolderReport _readFolderReport(In i) => (up: i.u32(), down: i.u32(), both: i.u32(), removedHere: i.u32(), removedThere: i.u32(), heldHere: i.list(() => i.text()), heldThere: i.list(() => i.text()), skipped: i.list(() => i.text()), capped: i.flag(), stopped: i.flag());

typedef FolderResult = ({
  FolderStep step,
  LocalStamp? stamp,
  String? sha,
  DriveEntry? found,
  bool removed,
  FolderFault? fault,
});
void _putFolderResult(Out o, FolderResult v) {
  o.u8(v.step.index);
  o.maybe(v.stamp, (v) => _putLocalStamp(o, v));
  o.maybe(v.sha, (v) => o.text(v));
  o.maybe(v.found, (v) => _putDriveEntry(o, v));
  o.flag(v.removed);
  o.maybe(v.fault, (v) => o.u8(v.index));
}

typedef FolderReview = ({
  List<String> here,
  List<String> there,
  int? wake,
});
FolderReview _readFolderReview(In i) => (here: i.list(() => i.text()), there: i.list(() => i.text()), wake: i.maybe(() => i.i64()));

enum FolderStep { hash, send, bring, remove, aside, over }

typedef FoundContact = ({
  String id,
  String name,
  String? handle,
  String? number,
});
FoundContact _readFoundContact(In i) => (id: i.text(), name: i.text(), handle: i.maybe(() => i.text()), number: i.maybe(() => i.text()));

typedef FriendAddress = ({
  String id,
  String address,
  List<int> chains,
  /// When they wrote it.
  int at,
});
FriendAddress _readFriendAddress(In i) => (id: i.text(), address: i.text(), chains: i.i64s(), at: i.i64());

/// Who changed in the list of friends. All of them are said once, `whole`, and then only those.
typedef FriendList = ({
  bool whole,
  List<FriendRow> friends,
  /// Who is to be taken out of it before those are put in.
  List<String> gone,
});
FriendList _readFriendList(In i) => (whole: i.flag(), friends: i.list(() => _readFriendRow(i)), gone: i.list(() => i.text()));

/// What happened between this account and someone, for the app to sound, count or pay for.
enum FriendNews { asked, askedAgain, asks, saidYes, accepted, blocked, plays }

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
GainPoint _readGainPoint(In i) => (sample: i.i64(), gain: i.f64());
void _putGainPoint(Out o, GainPoint v) {
  o.i64(v.sample);
  o.f64(v.gain);
}

typedef GameList = ({
  String? current,
  List<GameSeen> seen,
});
GameList _readGameList(In i) => (current: i.maybe(() => i.text()), seen: i.list(() => _readGameSeen(i)));

typedef GameNotice = ({
  GamePlaying? mine,
  bool friends,
  bool spaces,
  bool tellFriends,
  bool tellSpaces,
  int? told,
});
GameNotice _readGameNotice(In i) => (mine: i.maybe(() => _readGamePlaying(i)), friends: i.flag(), spaces: i.flag(), tellFriends: i.flag(), tellSpaces: i.flag(), told: i.maybe(() => i.i64()));

typedef GamePlaying = ({
  String name,
  int since,
  bool music,
  String artist,
  int length,
});
GamePlaying _readGamePlaying(In i) => (name: i.text(), since: i.i64(), music: i.flag(), artist: i.text(), length: i.i64());
void _putGamePlaying(Out o, GamePlaying v) {
  o.text(v.name);
  o.i64(v.since);
  o.flag(v.music);
  o.text(v.artist);
  o.i64(v.length);
}

typedef GameScan = ({
  List<String> games,
  List<String> bundles,
});
GameScan _readGameScan(In i) => (games: i.list(() => i.text()), bundles: i.list(() => i.text()));

typedef GameSeen = ({
  String name,
  int at,
});
GameSeen _readGameSeen(In i) => (name: i.text(), at: i.i64());
void _putGameSeen(Out o, GameSeen v) {
  o.text(v.name);
  o.i64(v.at);
}

typedef GatheringDraft = ({
  String topic,
  RoomPoll poll,
});
GatheringDraft _readGatheringDraft(In i) => (topic: i.text(), poll: _readRoomPoll(i));

/// What becomes of what was written, when it did not go: never is it put over anything written since.
enum GiveBack { all, words, offer, nothing }

typedef GmAction = ({
  String? shortcut,
  int posted,
  bool group,
  /// Local identity of the PendingIntent. No Android handle crosses.
  int? reply,
  List<String> tokens,
});
void _putGmAction(Out o, GmAction v) {
  o.maybe(v.shortcut, (v) => o.text(v));
  o.i64(v.posted);
  o.flag(v.group);
  o.maybe(v.reply, (v) => o.i32(v));
  o.list(v.tokens, (v) => o.text(v));
}

typedef GmBusiness = ({
  bool standIn,
  String? id,
  String? key,
  String? name,
});
GmBusiness _readGmBusiness(In i) => (standIn: i.flag(), id: i.maybe(() => i.text()), key: i.maybe(() => i.text()), name: i.maybe(() => i.text()));

typedef GmClaim = ({
  List<int> expired,
  int? take,
});
GmClaim _readGmClaim(In i) => (expired: i.u32s(), take: i.maybe(() => i.u32()));

typedef GmContent = ({
  String text,
  String state,
  bool read,
});
GmContent _readGmContent(In i) => (text: i.text(), state: i.text(), read: i.flag());

typedef GmCopy = ({
  bool outgoing,
  String text,
  int time,
  bool media,
});
void _putGmCopy(Out o, GmCopy v) {
  o.flag(v.outgoing);
  o.text(v.text);
  o.i64(v.time);
  o.flag(v.media);
}

enum GmDelivery { unavailable, helper, reply, text, compose }

typedef GmInsertion = ({
  bool insert,
  int? update,
});
GmInsertion _readGmInsertion(In i) => (insert: i.flag(), update: i.maybe(() => i.u32()));

typedef GmKept = ({
  String? title,
  bool group,
  List<String> addresses,
});
void _putGmKept(Out o, GmKept v) {
  o.maybe(v.title, (v) => o.text(v));
  o.flag(v.group);
  o.list(v.addresses, (v) => o.text(v));
}

typedef GmMatch = ({
  int? provider,
});
GmMatch _readGmMatch(In i) => (provider: i.maybe(() => i.u32()));

typedef GmMedia = ({
  int id,
  String media,
  int? adopt,
  bool localOnly,
  bool claim,
});
GmMedia _readGmMedia(In i) => (id: i.i64(), media: i.text(), adopt: i.maybe(() => i.i64()), localOnly: i.flag(), claim: i.flag());

typedef GmNews = ({
  bool alert,
  bool unarchive,
  bool changed,
});
GmNews _readGmNews(In i) => (alert: i.flag(), unarchive: i.flag(), changed: i.flag());

typedef GmNotice = ({
  String conversation,
  bool group,
  List<String> addresses,
  List<GmNoticeLine> lines,
});
GmNotice _readGmNotice(In i) => (conversation: i.text(), group: i.flag(), addresses: i.list(() => i.text()), lines: i.list(() => _readGmNoticeLine(i)));

typedef GmNoticeLine = ({
  String text,
  int time,
  String? sender,
  String? address,
  bool outgoing,
  String? mime,
  String? uri,
});
GmNoticeLine _readGmNoticeLine(In i) => (text: i.text(), time: i.i64(), sender: i.maybe(() => i.text()), address: i.maybe(() => i.text()), outgoing: i.flag(), mime: i.maybe(() => i.text()), uri: i.maybe(() => i.text()));
void _putGmNoticeLine(Out o, GmNoticeLine v) {
  o.text(v.text);
  o.i64(v.time);
  o.maybe(v.sender, (v) => o.text(v));
  o.maybe(v.address, (v) => o.text(v));
  o.flag(v.outgoing);
  o.maybe(v.mime, (v) => o.text(v));
  o.maybe(v.uri, (v) => o.text(v));
}

enum GmNumber { direct, group, desktop, media, picture, message, cache }

typedef GmReadPlan = ({
  int conversations,
  int messages,
  int newest,
  int watchMs,
  int restartMs,
});
GmReadPlan _readGmReadPlan(In i) => (conversations: i.i32(), messages: i.i32(), newest: i.i32(), watchMs: i.i32(), restartMs: i.i32());

typedef GmReading = ({
  int previous,
  int covered,
  bool answered,
});
GmReading _readGmReading(In i) => (previous: i.i64(), covered: i.i64(), answered: i.flag());
void _putGmReading(Out o, GmReading v) {
  o.i64(v.previous);
  o.i64(v.covered);
  o.flag(v.answered);
}

typedef GmSource = ({
  String conversation,
  bool group,
});
void _putGmSource(Out o, GmSource v) {
  o.text(v.conversation);
  o.flag(v.group);
}

/// A row as far as the helper can update it.
typedef GmStored = ({
  String? status,
  String? media,
  String? reactions,
  bool read,
  String? text,
});
GmStored _readGmStored(In i) => (status: i.maybe(() => i.text()), media: i.maybe(() => i.text()), reactions: i.maybe(() => i.text()), read: i.flag(), text: i.maybe(() => i.text()));
void _putGmStored(Out o, GmStored v) {
  o.maybe(v.status, (v) => o.text(v));
  o.maybe(v.media, (v) => o.text(v));
  o.maybe(v.reactions, (v) => o.text(v));
  o.flag(v.read);
  o.maybe(v.text, (v) => o.text(v));
}

typedef GmTarget = ({
  bool shortcut,
  String id,
});
GmTarget _readGmTarget(In i) => (shortcut: i.flag(), id: i.text());

typedef GmThread = ({
  /// The Android address to ask the provider about, if any.
  List<String> provider,
  String? business,
  bool byTitle,
  int fallback,
});
GmThread _readGmThread(In i) => (provider: i.list(() => i.text()), business: i.maybe(() => i.text()), byTitle: i.flag(), fallback: i.i64());

/// A message on its way, by the step that is to be done. Where there is none it has gone, or did not, and `why` says so.
typedef Going = ({
  SendStep? step,
  NoWay? why,
  /// It goes as a text where its own way does not take it.
  bool orText,
  /// Words go after the files.
  bool caption,
  /// There is a copy that had failed.
  bool old,
});
Going _readGoing(In i) => (step: i.maybe(() => SendStep.values[i.u8()]), why: i.maybe(() => NoWay.values[i.u8()]), orText: i.flag(), caption: i.flag(), old: i.flag());
void _putGoing(Out o, Going v) {
  o.maybe(v.step, (v) => o.u8(v.index));
  o.maybe(v.why, (v) => o.u8(v.index));
  o.flag(v.orText);
  o.flag(v.caption);
  o.flag(v.old);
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

typedef HelpAnswer = ({
  bool connected,
  bool answered,
  int? heard,
  int? took,
  String? held,
  bool phoneIdle,
  List<String> out,
});
HelpAnswer _readHelpAnswer(In i) => (connected: i.flag(), answered: i.flag(), heard: i.maybe(() => i.i64()), took: i.maybe(() => i.i64()), held: i.maybe(() => i.text()), phoneIdle: i.flag(), out: i.list(() => i.text()));
void _putHelpAnswer(Out o, HelpAnswer v) {
  o.flag(v.connected);
  o.flag(v.answered);
  o.maybe(v.heard, (v) => o.i64(v));
  o.maybe(v.took, (v) => o.i64(v));
  o.maybe(v.held, (v) => o.text(v));
  o.flag(v.phoneIdle);
  o.list(v.out, (v) => o.text(v));
}

typedef HelpChoice = ({
  bool wanted,
  bool wasIn,
  String? keep,
});
HelpChoice _readHelpChoice(In i) => (wanted: i.flag(), wasIn: i.flag(), keep: i.maybe(() => i.text()));

typedef HelpCode = ({
  String id,
  String service,
  String code,
  String from,
});
HelpCode _readHelpCode(In i) => (id: i.text(), service: i.text(), code: i.text(), from: i.text());

enum HelpEvent { wake, telegramChanged, telegramSay, telegramRead, telegramHeard, telegramSent, telegramBegun, telegramLink, codeHeard, codeShow, codeRefresh, codeClose, codeEnd, codeSent, follow, signedIn, seen, look, check, said, answered, begun, forget }

typedef HelpJob = ({
  HelpTask task,
  String id,
  String body,
  int number,
  bool manual,
});
HelpJob _readHelpJob(In i) => (task: HelpTask.values[i.u8()], id: i.text(), body: i.text(), number: i.u32(), manual: i.flag());

typedef HelpLink = ({
  String id,
  int standing,
  HelpAnswer? answer,
  int? checked,
  bool checking,
});
HelpLink _readHelpLink(In i) => (id: i.text(), standing: i.u32(), answer: i.maybe(() => _readHelpAnswer(i)), checked: i.maybe(() => i.i64()), checking: i.flag());

typedef HelpScreen = ({
  bool draws,
  String name,
});
void _putHelpScreen(Out o, HelpScreen v) {
  o.flag(v.draws);
  o.text(v.name);
}

typedef HelpStep = ({
  Uint8List memory,
  List<HelpJob> jobs,
  HelpCode? shown,
  String? on,
  bool asking,
  List<HelpLink> links,
  int? wake,
});
HelpStep _readHelpStep(In i) => (memory: i.bytes(), jobs: i.list(() => _readHelpJob(i)), shown: i.maybe(() => _readHelpCode(i)), on: i.maybe(() => i.text()), asking: i.flag(), links: i.list(() => _readHelpLink(i)), wake: i.maybe(() => i.i64()));

enum HelpTask { remember, say, sayLink, switchOn, askLink, approve, display, askComputer, tellComputer, ping, slept, reconnect, update }

typedef HelpTelegram = ({
  bool ready,
  bool signingIn,
  String step,
  bool wanted,
  bool previous,
  String? name,
});
void _putHelpTelegram(Out o, HelpTelegram v) {
  o.flag(v.ready);
  o.flag(v.signingIn);
  o.text(v.step);
  o.flag(v.wanted);
  o.flag(v.previous);
  o.maybe(v.name, (v) => o.text(v));
}

/// Why a helper is not here.
enum HelperFault { unreached, wrongFile }

/// What a helper must be in this build.
typedef HelperFilePin = ({
  /// What its file is called.
  String file,
  /// The version of its source it was built from.
  String version,
  String sha,
  int bytes,
});
HelperFilePin _readHelperFilePin(In i) => (file: i.text(), version: i.text(), sha: i.text(), bytes: i.i64());
void _putHelperFilePin(Out o, HelperFilePin v) {
  o.text(v.file);
  o.text(v.version);
  o.text(v.sha);
  o.i64(v.bytes);
}

typedef HelperRetry = ({
  int ends,
  bool troubled,
  int? waitMs,
});
HelperRetry _readHelperRetry(In i) => (ends: i.u32(), troubled: i.flag(), waitMs: i.maybe(() => i.i64()));

/// One thing to be done with a helper's file.
typedef HelperStep = ({
  String name,
  HelperTask task,
  /// Where the file is kept, in the folder of the helpers, and where it is fetched from, under the address of them:
  /// `<name>/<sha>/<file>`. While it comes in, and until it was checked, it is there with `.part` behind its name.
  String place,
  /// How many bytes it has. No more than that is taken.
  int bytes,
});
HelperStep _readHelperStep(In i) => (name: i.text(), task: HelperTask.values[i.u8()], place: i.text(), bytes: i.i64());

enum HelperTask { fetch, checkPart, check, place, dropPart, drop, dropOthers, clear }

/// File operations, in order, and the outcome once they are done.
typedef HelperWork = ({
  List<HelperStep> steps,
  String? ready,
  HelperFault? fault,
});
HelperWork _readHelperWork(In i) => (steps: i.list(() => _readHelperStep(i)), ready: i.maybe(() => i.text()), fault: i.maybe(() => HelperFault.values[i.u8()]));

/// The wallet in which tips and paid first messages wait, and on what terms.
typedef Hold = ({
  String wallet,
  /// Uplink's share, in hundredths of a percent.
  int fee,
  /// How long a first message may go unanswered.
  int days,
  int leastTip,
  int mostTip,
  /// The bounds of a price for a first message.
  int leastPrice,
  int mostPrice,
});
Hold _readHold(In i) => (wallet: i.text(), fee: i.i64(), days: i.i64(), leastTip: i.i64(), mostTip: i.i64(), leastPrice: i.i64(), mostPrice: i.i64());
void _putHold(Out o, Hold v) {
  o.text(v.wallet);
  o.i64(v.fee);
  o.i64(v.days);
  o.i64(v.leastTip);
  o.i64(v.mostTip);
  o.i64(v.leastPrice);
  o.i64(v.mostPrice);
}

typedef HomeAccess = ({
  String? owner,
  int generation,
  bool locked,
  bool previews,
});
void _putHomeAccess(Out o, HomeAccess v) {
  o.maybe(v.owner, (v) => o.text(v));
  o.i64(v.generation);
  o.flag(v.locked);
  o.flag(v.previews);
}

/// Where an account lives, as it signed it.
typedef HomeIs = ({
  String name,
  Uint8List key,
  List<String> homes,
  int count,
  int at,
  /// As it goes to others, and the host the account is shown at; empty where it has none.
  String json,
  String host,
});
HomeIs _readHomeIs(In i) => (name: i.text(), key: i.bytes(), homes: i.list(() => i.text()), count: i.u32(), at: i.i64(), json: i.text(), host: i.text());

typedef HomeLocal = ({
  int thread,
  bool unread,
  bool archived,
  bool blocked,
});
void _putHomeLocal(Out o, HomeLocal v) {
  o.i64(v.thread);
  o.flag(v.unread);
  o.flag(v.archived);
  o.flag(v.blocked);
}

typedef HomeSheet = ({
  /// Only this field is for the OS.
  String payload,
  /// Private to Uplink. Never pass to the launcher, an intent or the widget cache.
  String destinations,
});
HomeSheet _readHomeSheet(In i) => (payload: i.text(), destinations: i.text());

typedef HomesNow = ({
  /// This account's record; none until one is made.
  HomeIs? mine,
  /// The highest count the account is known to have used.
  int count,
  /// The last record could not be signed.
  bool unsigned,
});
HomesNow _readHomesNow(In i) => (mine: i.maybe(() => _readHomeIs(i)), count: i.i64(), unsigned: i.flag());

/// How long things are given, in milliseconds.
typedef HomesPace = ({
  /// Before a record that the relay was too busy to check is given again.
  int busy,
  /// For the account's relay to say who has a username on another.
  int answer,
  /// For the relay moved to to take the record, where nothing is in between.
  int arrive,
  /// For the relay that is left to take it.
  int leave,
  /// The age at which a record is made anew.
  int renew,
});
void _putHomesPace(Out o, HomesPace v) {
  o.i64(v.busy);
  o.i64(v.answer);
  o.i64(v.arrive);
  o.i64(v.leave);
  o.i64(v.renew);
}

typedef HopChoice = ({
  String address,
  bool plain,
  TunnelNo? no,
});
HopChoice _readHopChoice(In i) => (address: i.text(), plain: i.flag(), no: i.maybe(() => TunnelNo.values[i.u8()]));

enum HostAdjustment { same, traffic, direct, restart }

typedef HostCircleNote = ({
  String room,
  String name,
  int members,
  String owner,
  bool mine,
  List<String> rooms,
});
HostCircleNote _readHostCircleNote(In i) => (room: i.text(), name: i.text(), members: i.i64(), owner: i.text(), mine: i.flag(), rooms: i.list(() => i.text()));
void _putHostCircleNote(Out o, HostCircleNote v) {
  o.text(v.room);
  o.text(v.name);
  o.i64(v.members);
  o.text(v.owner);
  o.flag(v.mine);
  o.list(v.rooms, (v) => o.text(v));
}

typedef HostCounters = ({
  String month,
  bool capped,
  bool low,
});
void _putHostCounters(Out o, HostCounters v) {
  o.text(v.month);
  o.flag(v.capped);
  o.flag(v.low);
}

typedef HostDrive = ({
  String mount,
  String path,
  int total,
  int free,
  bool own,
  int kept,
});
HostDrive _readHostDrive(In i) => (mount: i.text(), path: i.text(), total: i.i64(), free: i.i64(), own: i.flag(), kept: i.i64());
void _putHostDrive(Out o, HostDrive v) {
  o.text(v.mount);
  o.text(v.path);
  o.i64(v.total);
  o.i64(v.free);
  o.flag(v.own);
  o.i64(v.kept);
}

typedef HostEvent = ({
  int at,
  String event,
  String? circle,
});
HostEvent _readHostEvent(In i) => (at: i.i64(), event: i.text(), circle: i.maybe(() => i.text()));
void _putHostEvent(Out o, HostEvent v) {
  o.i64(v.at);
  o.text(v.event);
  o.maybe(v.circle, (v) => o.text(v));
}

typedef HostHop = ({
  String room,
  String relay,
});
HostHop _readHostHop(In i) => (room: i.text(), relay: i.text());

enum HostMove { wait, handOver, sendSettings, takeBack, checkSettings }

typedef HostObservation = ({
  bool configured,
  bool phone,
  bool wifiOnly,
  bool on,
  bool background,
  bool running,
  bool away,
  bool? online,
});
void _putHostObservation(Out o, HostObservation v) {
  o.flag(v.configured);
  o.flag(v.phone);
  o.flag(v.wifiOnly);
  o.flag(v.on);
  o.flag(v.background);
  o.flag(v.running);
  o.flag(v.away);
  o.maybe(v.online, (v) => o.flag(v));
}

enum HostPass { unavailable, require, clear, unchanged }

typedef HostPosition = ({
  bool home,
  bool running,
  bool starting,
  bool away,
  bool holding,
  bool used,
  int at,
  String sent,
});
void _putHostPosition(Out o, HostPosition v) {
  o.flag(v.home);
  o.flag(v.running);
  o.flag(v.starting);
  o.flag(v.away);
  o.flag(v.holding);
  o.flag(v.used);
  o.i64(v.at);
  o.text(v.sent);
}

enum HostPreparation { configured, elsewhere, checkLimits, noSpace, existing, fresh }

typedef HostResponse = ({
  bool ok,
  String body,
  String? error,
});
HostResponse _readHostResponse(In i) => (ok: i.flag(), body: i.text(), error: i.maybe(() => i.text()));

typedef HostRouteGrant = ({
  String relay,
  String? direct,
});
void _putHostRouteGrant(Out o, HostRouteGrant v) {
  o.text(v.relay);
  o.maybe(v.direct, (v) => o.text(v));
}

typedef HostSnapshot = ({
  bool on,
  String state,
  String? problem,
  int? since,
  String via,
  List<HostDrive> drives,
  HostDrive? drive,
});
HostSnapshot _readHostSnapshot(In i) => (on: i.flag(), state: i.text(), problem: i.maybe(() => i.text()), since: i.maybe(() => i.i64()), via: i.text(), drives: i.list(() => _readHostDrive(i)), drive: i.maybe(() => _readHostDrive(i)));

typedef HostTransfer = ({
  bool mine,
  String settings,
  String? pass,
  int at,
});
HostTransfer _readHostTransfer(In i) => (mine: i.flag(), settings: i.text(), pass: i.maybe(() => i.text()), at: i.i64());

typedef HostWeight = ({
  String room,
  int weight,
});
HostWeight _readHostWeight(In i) => (room: i.text(), weight: i.i64());
void _putHostWeight(Out o, HostWeight v) {
  o.text(v.room);
  o.i64(v.weight);
}

/// The address of a relay in someone's app: its name, the device it runs on, and the hub it waits at.
typedef Hosted = ({
  String relay,
  String? node,
  String? via,
});
Hosted _readHosted(In i) => (relay: i.text(), node: i.maybe(() => i.text()), via: i.maybe(() => i.text()));
void _putHosted(Out o, Hosted v) {
  o.text(v.relay);
  o.maybe(v.node, (v) => o.text(v));
  o.maybe(v.via, (v) => o.text(v));
}

typedef HostedPlace = ({
  String city,
  double lat,
  double lon,
});
HostedPlace _readHostedPlace(In i) => (city: i.text(), lat: i.f64(), lon: i.f64());

enum HostingAction { idle, start, pause, pauseLater, stopWatching, checkAddress }

typedef HostingAge = ({
  HostingUnit unit,
  int count,
  int minutes,
});
HostingAge _readHostingAge(In i) => (unit: HostingUnit.values[i.u8()], count: i.i64(), minutes: i.i64());

typedef HostingAmount = ({
  int unit,
  double value,
  int decimals,
});
HostingAmount _readHostingAmount(In i) => (unit: i.u32(), value: i.f64(), decimals: i.u32());

typedef HostingAttempt = ({
  bool accepted,
  String? keep,
});
HostingAttempt _readHostingAttempt(In i) => (accepted: i.flag(), keep: i.maybe(() => i.text()));

typedef HostingBudget = ({
  int history,
  int held,
  int files,
  List<int> shares,
});
HostingBudget _readHostingBudget(In i) => (history: i.i64(), held: i.i64(), files: i.i64(), shares: i.i64s());

typedef HostingChange = ({
  int index,
  bool on,
});
HostingChange _readHostingChange(In i) => (index: i.u32(), on: i.flag());

typedef HostingChart = ({
  int seconds,
  int slots,
  List<double> parts,
});
HostingChart _readHostingChart(In i) => (seconds: i.u32(), slots: i.u32(), parts: i.f64s());

typedef HostingCommand = ({
  String relay,
  String op,
  String body,
  String by,
  String key,
  int at,
  String nonce,
});
void _putHostingCommand(Out o, HostingCommand v) {
  o.text(v.relay);
  o.text(v.op);
  o.text(v.body);
  o.text(v.by);
  o.text(v.key);
  o.i64(v.at);
  o.text(v.nonce);
}

typedef HostingDashboard = ({
  bool local,
  bool counts,
  bool reach,
  bool idle,
  bool up,
  HostingHealth health,
  bool canToggle,
  bool linked,
  bool linking,
  bool reachable,
  bool diskOk,
});
HostingDashboard _readHostingDashboard(In i) => (local: i.flag(), counts: i.flag(), reach: i.flag(), idle: i.flag(), up: i.flag(), health: HostingHealth.values[i.u8()], canToggle: i.flag(), linked: i.flag(), linking: i.flag(), reachable: i.flag(), diskOk: i.flag());

typedef HostingDevice = ({
  String id,
  String key,
  String name,
  int since,
});
HostingDevice _readHostingDevice(In i) => (id: i.text(), key: i.text(), name: i.text(), since: i.i64());
void _putHostingDevice(Out o, HostingDevice v) {
  o.text(v.id);
  o.text(v.key);
  o.text(v.name);
  o.i64(v.since);
}

typedef HostingDivision = ({
  String room,
  int? circle,
  int bytes,
  int position,
  List<int> weights,
});
HostingDivision _readHostingDivision(In i) => (room: i.text(), circle: i.maybe(() => i.u32()), bytes: i.i64(), position: i.u32(), weights: i.i64s());

typedef HostingDriveChoice = ({
  int index,
  String path,
  int disk,
});
HostingDriveChoice _readHostingDriveChoice(In i) => (index: i.u32(), path: i.text(), disk: i.i64());

enum HostingHealth { quiet, connected, diskLow, capped }

typedef HostingLimits = ({
  int disk,
  int up,
  int down,
  int month,
  int resetDay,
  bool wifiOnly,
  String drive,
  bool directWhenDown,
  bool public,
  bool storagePay,
  List<HostWeight> shares,
});
HostingLimits _readHostingLimits(In i) => (disk: i.i64(), up: i.i64(), down: i.i64(), month: i.i64(), resetDay: i.i64(), wifiOnly: i.flag(), drive: i.text(), directWhenDown: i.flag(), public: i.flag(), storagePay: i.flag(), shares: i.list(() => _readHostWeight(i)));
void _putHostingLimits(Out o, HostingLimits v) {
  o.i64(v.disk);
  o.i64(v.up);
  o.i64(v.down);
  o.i64(v.month);
  o.i64(v.resetDay);
  o.flag(v.wifiOnly);
  o.text(v.drive);
  o.flag(v.directWhenDown);
  o.flag(v.public);
  o.flag(v.storagePay);
  o.list(v.shares, (v) => _putHostWeight(o, v));
}

typedef HostingLog = ({
  int shown,
  int total,
  bool more,
});
HostingLog _readHostingLog(In i) => (shown: i.u32(), total: i.u32(), more: i.flag());

typedef HostingMessage = ({
  String unsigned,
  Uint8List words,
});
HostingMessage _readHostingMessage(In i) => (unsigned: i.text(), words: i.bytes());

typedef HostingOptions = ({
  bool quick,
  bool lan,
  bool inUse,
  bool shared,
  bool public,
  bool handedAway,
  bool directWhenDown,
  bool built,
  bool directOn,
  bool routeOn,
});
void _putHostingOptions(Out o, HostingOptions v) {
  o.flag(v.quick);
  o.flag(v.lan);
  o.flag(v.inUse);
  o.flag(v.shared);
  o.flag(v.public);
  o.flag(v.handedAway);
  o.flag(v.directWhenDown);
  o.flag(v.built);
  o.flag(v.directOn);
  o.flag(v.routeOn);
}

enum HostingPage { quick, wizard, dashboard }

typedef HostingPair = ({
  String relay,
  String code,
});
HostingPair _readHostingPair(In i) => (relay: i.text(), code: i.text());

typedef HostingPane = ({
  HostingPage page,
  bool firstSetup,
  bool sync,
});
HostingPane _readHostingPane(In i) => (page: HostingPage.values[i.u8()], firstSetup: i.flag(), sync: i.flag());

typedef HostingReach = ({
  bool show,
  bool place,
  HostingRoute lan,
  HostingRoute direct,
  bool needsHelper,
});
HostingReach _readHostingReach(In i) => (show: i.flag(), place: i.flag(), lan: HostingRoute.values[i.u8()], direct: HostingRoute.values[i.u8()], needsHelper: i.flag());

enum HostingRemote { connecting, retry, manage }

typedef HostingReply = ({
  String relay,
  String op,
  String body,
  bool ok,
  String? error,
  String key,
  int at,
  String nonce,
});
void _putHostingReply(Out o, HostingReply v) {
  o.text(v.relay);
  o.text(v.op);
  o.text(v.body);
  o.flag(v.ok);
  o.maybe(v.error, (v) => o.text(v));
  o.text(v.key);
  o.i64(v.at);
  o.text(v.nonce);
}

enum HostingRoute { missing, disabled, waiting, starting, available }

typedef HostingRoutes = ({
  bool circlesOnly,
  bool direct,
});
HostingRoutes _readHostingRoutes(In i) => (circlesOnly: i.flag(), direct: i.flag());

typedef HostingSelection = ({
  List<int> chosen,
  List<int> served,
  List<int> others,
  List<HostingChange> changes,
});
HostingSelection _readHostingSelection(In i) => (chosen: i.u32s(), served: i.u32s(), others: i.u32s(), changes: i.list(() => _readHostingChange(i)));

typedef HostingSpeed = ({
  int members,
  int time,
  HostingUnit unit,
});
HostingSpeed _readHostingSpeed(In i) => (members: i.i64(), time: i.i64(), unit: HostingUnit.values[i.u8()]);

typedef HostingStorage = ({
  int most,
  List<int> steps,
  int position,
  int circles,
  int history,
  int held,
  int files,
});
HostingStorage _readHostingStorage(In i) => (most: i.i64(), steps: i.i64s(), position: i.u32(), circles: i.i64(), history: i.i64(), held: i.i64(), files: i.i64());

enum HostingSummary { setup, off, paused, state, running }

typedef HostingTraffic = ({
  List<int> up,
  List<int> down,
  List<int> month,
  bool capped,
  int? earlier,
  int? later,
  bool wifi,
  bool fixed,
  HostingSpeed? speed,
});
HostingTraffic _readHostingTraffic(In i) => (up: i.i64s(), down: i.i64s(), month: i.i64s(), capped: i.flag(), earlier: i.maybe(() => i.i64()), later: i.maybe(() => i.i64()), wifi: i.flag(), fixed: i.flag(), speed: i.maybe(() => _readHostingSpeed(i)));

enum HostingTransfer { server, download, move, away, open }

enum HostingUnit { seconds, minutes, hours, days }

typedef HostingUsage = ({
  int disk,
  int month,
  double diskPart,
  double? monthPart,
});
HostingUsage _readHostingUsage(In i) => (disk: i.i64(), month: i.i64(), diskPart: i.f64(), monthPart: i.maybe(() => i.f64()));

typedef HostingWizard = ({
  int step,
  int count,
  int? back,
  int? next,
  bool start,
  bool canFinish,
  bool pass,
  int defaultDisk,
  bool wifiOnly,
});
HostingWizard _readHostingWizard(In i) => (step: i.u32(), count: i.u32(), back: i.maybe(() => i.u32()), next: i.maybe(() => i.u32()), start: i.flag(), canFinish: i.flag(), pass: i.flag(), defaultDisk: i.i64(), wifiOnly: i.flag());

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

typedef IncomingEffects = ({
  bool mute,
  bool read,
});
IncomingEffects _readIncomingEffects(In i) => (mute: i.flag(), read: i.flag());

typedef IncomingRing = ({
  String me,
  String from,
  bool mine,
  int time,
  String packet,
  CallFriend? friend,
  String? group,
});
void _putIncomingRing(Out o, IncomingRing v) {
  o.text(v.me);
  o.text(v.from);
  o.flag(v.mine);
  o.i64(v.time);
  o.text(v.packet);
  o.maybe(v.friend, (v) => _putCallFriend(o, v));
  o.maybe(v.group, (v) => o.text(v));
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

typedef InviteAge = ({
  int? days,
  int left,
  bool lapsed,
});
InviteAge _readInviteAge(In i) => (days: i.maybe(() => i.i64()), left: i.i64(), lapsed: i.flag());

/// What a person does with an invite that waits.
enum InviteAnswer { accept, later, dismiss, seen }

typedef InviteOffered = ({
  String id,
  String invite,
  int? at,
  String? signer,
});
InviteOffered _readInviteOffered(In i) => (id: i.text(), invite: i.text(), at: i.maybe(() => i.i64()), signer: i.maybe(() => i.text()));

typedef InviteOffers = ({
  List<InviteOffered> offer,
  List<String> drop,
});
InviteOffers _readInviteOffers(In i) => (offer: i.list(() => _readInviteOffered(i)), drop: i.list(() => i.text()));

typedef InviteTo = ({
  String number,
  Uint8List? key,
  Uint8List? signature,
});
void _putInviteTo(Out o, InviteTo v) {
  o.text(v.number);
  o.maybe(v.key, (v) => o.bytes(v));
  o.maybe(v.signature, (v) => o.bytes(v));
}

typedef JoinedList = ({
  String here,
  String there,
  String held,
  String removed,
});
JoinedList _readJoinedList(In i) => (here: i.text(), there: i.text(), held: i.text(), removed: i.text());

/// Something kept from one run of the app to the next.
typedef Kept = ({
  String name,
  String value,
});
Kept _readKept(In i) => (name: i.text(), value: i.text());
void _putKept(Out o, Kept v) {
  o.text(v.name);
  o.text(v.value);
}

/// Why something the relay keeps for the account was not read or written.
enum KeptNot { unreadable, newer, gap, refused, full, passing, old, lost, conflict, unread, away, oldRelay, noEdge, noAccount, moved }

typedef KeyPrompt = ({
  Uint8List challenge,
  Uint8List user,
});
KeyPrompt _readKeyPrompt(In i) => (challenge: i.bytes(), user: i.bytes());

/// What a word or a message is found to be.
enum Kind { slur, hate, threat, selfHarm, harassment, sexual, profanity, spam, custom }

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

typedef LanBeacon = ({
  String address,
  Uint8List bytes,
});
LanBeacon _readLanBeacon(In i) => (address: i.text(), bytes: i.bytes());

typedef LanLink = ({
  String peer,
  String address,
});
LanLink _readLanLink(In i) => (peer: i.text(), address: i.text());

typedef LanNow = ({
  LanState state,
  int seen,
  List<LanLink> links,
  List<String> reachable,
  /// A new account was reached. Changes at most every twenty seconds.
  int changed,
  bool others,
});
LanNow _readLanNow(In i) => (state: LanState.values[i.u8()], seen: i.u32(), links: i.list(() => _readLanLink(i)), reachable: i.list(() => i.text()), changed: i.u32(), others: i.flag());

enum LanState { off, connecting, up, unavailable, noNetwork, noBroadcast }

typedef LedgerNow = ({
  List<RelayRecord> relays,
  int checked,
  bool canCheck,
  int refused,
});
LedgerNow _readLedgerNow(In i) => (relays: i.list(() => _readRelayRecord(i)), checked: i.i64(), canCheck: i.flag(), refused: i.u32());

typedef LedgerWrong = ({
  String kind,
  int at,
  String friend,
});
LedgerWrong _readLedgerWrong(In i) => (kind: i.text(), at: i.i64(), friend: i.text());

typedef LinkAbout = ({
  /// One that no link had before.
  int link,
  String url,
  /// Who signs in, and with which key: the account, or another name the app answers to.
  String id,
  Uint8List key,
  /// Which of the account's devices this is; empty where that is not to be said.
  String device,
  /// Whether it is kept how far its rooms were taken in.
  bool keeps,
  LinkPace? pace,
});
void _putLinkAbout(Out o, LinkAbout v) {
  o.u32(v.link);
  o.text(v.url);
  o.text(v.id);
  o.bytes(v.key);
  o.text(v.device);
  o.flag(v.keeps);
  o.maybe(v.pace, (v) => _putLinkPace(o, v));
}

typedef LinkDetails = ({
  String title,
  String from,
  List<String> files,
  bool watermark,
  bool downloads,
});
void _putLinkDetails(Out o, LinkDetails v) {
  o.text(v.title);
  o.text(v.from);
  o.list(v.files, (v) => o.text(v));
  o.flag(v.watermark);
  o.flag(v.downloads);
}

typedef LinkFile = ({
  String name,
  int size,
});
LinkFile _readLinkFile(In i) => (name: i.text(), size: i.i64());

/// What came on a connection: words, or a packet's bytes.
typedef LinkHeard = ({
  bool words,
  Uint8List what,
});
void _putLinkHeard(Out o, LinkHeard v) {
  o.flag(v.words);
  o.bytes(v.what);
}

typedef LinkJoin = ({
  String room,
  String token,
  /// Who may write in it and by whose word, as JSON, for one that is read only.
  String? ro,
  /// The circle it is one of, by a name that says nothing.
  String? circle,
  /// What it hands over is written down here, so it may hand over what it lost once.
  bool recover,
  /// The room this account's devices share.
  bool own,
});
void _putLinkJoin(Out o, LinkJoin v) {
  o.text(v.room);
  o.text(v.token);
  o.maybe(v.ro, (v) => o.text(v));
  o.maybe(v.circle, (v) => o.text(v));
  o.flag(v.recover);
  o.flag(v.own);
}

/// How the person is shown to those who watch them.
enum LinkMode { online, away, busy, invisible }

/// A link as it stands, and what its relay last said of itself.
typedef LinkNow = ({
  int link,
  LinkPhase phase,
  /// Why it is down, and what the relay said where that is for something it refused.
  LinkTrouble? trouble,
  String? said,
  RelayIs? relay,
  /// Where it is reached through Tor, to be checked before it is kept.
  String? onion,
  bool takesReactions,
  bool takesAdminsOnly,
  bool takesToOne,
  /// It runs in someone's app.
  bool hosted,
  bool asksPass,
  /// Where its rooms are: empty for the relay itself, none where it does not say.
  String? rooms,
  /// Addresses that help two devices find a way to each other.
  List<String> helpers,
  /// By the clock here; 0 where that is not known.
  int signedInAt,
  int startedAt,
  /// A server for calls, as JSON.
  String? ice,
});
LinkNow _readLinkNow(In i) => (link: i.u32(), phase: LinkPhase.values[i.u8()], trouble: i.maybe(() => LinkTrouble.values[i.u8()]), said: i.maybe(() => i.text()), relay: i.maybe(() => _readRelayIs(i)), onion: i.maybe(() => i.text()), takesReactions: i.flag(), takesAdminsOnly: i.flag(), takesToOne: i.flag(), hosted: i.flag(), asksPass: i.flag(), rooms: i.maybe(() => i.text()), helpers: i.list(() => i.text()), signedInAt: i.i64(), startedAt: i.i64(), ice: i.maybe(() => i.text()));

/// The waits of a connection to a relay that a test has others of.
typedef LinkPace = ({
  /// Before the next dial. It doubles, to ten times this.
  int retry,
  /// How long an app that was away waits to hear whether its connection still is one.
  int nudge,
  /// How long a mark is waited for before one is left.
  int mark,
});
void _putLinkPace(Out o, LinkPace v) {
  o.i64(v.retry);
  o.i64(v.nudge);
  o.i64(v.mark);
}

/// Someone as a relay has them.
typedef LinkPerson = ({
  int link,
  String id,
  bool here,
  /// With the app put away.
  bool away,
  bool busy,
  /// When they last used the app; 0 where that is not known.
  int seen,
  /// Of the last packet to them: it was passed on to another relay, waits for it, or was not taken.
  bool crossed,
  bool waiting,
  NotSent? refused,
});
LinkPerson _readLinkPerson(In i) => (link: i.u32(), id: i.text(), here: i.flag(), away: i.flag(), busy: i.flag(), seen: i.i64(), crossed: i.flag(), waiting: i.flag(), refused: i.maybe(() => NotSent.values[i.u8()]));

/// How a connection to a relay stands.
enum LinkPhase { off, connecting, up, down }

/// What became of a packet for a name.
typedef LinkSent = ({
  NotSent? why,
  /// The relay handed it to them, or passed it on to their own; with neither it kept it for them.
  bool here,
  bool crossed,
  /// It waits for their relay to be reached.
  bool waiting,
});
LinkSent _readLinkSent(In i) => (why: i.maybe(() => NotSent.values[i.u8()]), here: i.flag(), crossed: i.flag(), waiting: i.flag());

enum LinkTrouble { unreached, lost, wrongRelay, refused, passNeeded, passWrong, passBusy, startedOver }

typedef LinkVisit = ({
  int at,
  String name,
  String email,
  int? file,
  String browser,
});
LinkVisit _readLinkVisit(In i) => (at: i.i64(), name: i.text(), email: i.text(), file: i.maybe(() => i.i64()), browser: i.text());

enum LinkedAdapter { telegram, bluesky, mastodon, signal, whatsApp, matrix, teams, googleChat, messenger, instagram, discord, twitter, slack }

/// What an account's helper says of its service.
typedef LinkedAnswer = ({
  bool connected,
  /// The service answered lately, by any road, and when, and how long it took.
  bool answered,
  int? heard,
  int? took,
  /// Why the service will not have this device for now, in its words.
  String? held,
  /// Its app on the phone has not been opened in a long while, after which it lets this device go.
  bool phoneIdle,
  /// The workspaces that are not connected, by their ids.
  List<String> out,
});
LinkedAnswer _readLinkedAnswer(In i) => (connected: i.flag(), answered: i.flag(), heard: i.maybe(() => i.i64()), took: i.maybe(() => i.i64()), held: i.maybe(() => i.text()), phoneIdle: i.flag(), out: i.list(() => i.text()));

/// Only the first two choices are shared. The last belongs to this device.
typedef LinkedBlocks = ({
  String who,
  String names,
  String seen,
});
LinkedBlocks _readLinkedBlocks(In i) => (who: i.text(), names: i.text(), seen: i.text());
void _putLinkedBlocks(Out o, LinkedBlocks v) {
  o.text(v.who);
  o.text(v.names);
  o.text(v.seen);
}

/// What an app lays out beside a message's words.
typedef LinkedCard = ({
  /// `0xrrggbb`.
  int? color,
  String pretext,
  String author,
  String title,
  String? link,
  String? source,
  List<LinkedPage> images,
  String text,
  List<LinkedField> fields,
  String footer,
  int? at,
  List<LinkedPage> buttons,
});
LinkedCard _readLinkedCard(In i) => (color: i.maybe(() => i.u32()), pretext: i.text(), author: i.text(), title: i.text(), link: i.maybe(() => i.text()), source: i.maybe(() => i.text()), images: i.list(() => _readLinkedPage(i)), text: i.text(), fields: i.list(() => _readLinkedField(i)), footer: i.text(), at: i.maybe(() => i.i64()), buttons: i.list(() => _readLinkedPage(i)));
void _putLinkedCard(Out o, LinkedCard v) {
  o.maybe(v.color, (v) => o.u32(v));
  o.text(v.pretext);
  o.text(v.author);
  o.text(v.title);
  o.maybe(v.link, (v) => o.text(v));
  o.maybe(v.source, (v) => o.text(v));
  o.list(v.images, (v) => _putLinkedPage(o, v));
  o.text(v.text);
  o.list(v.fields, (v) => _putLinkedField(o, v));
  o.text(v.footer);
  o.maybe(v.at, (v) => o.i64(v));
  o.list(v.buttons, (v) => _putLinkedPage(o, v));
}

/// What of a group can be changed from here.
enum LinkedChanges { nothing, leaving, all }

/// A channel, or a thread or a forum's post on Discord, which stands under its `parent`.
typedef LinkedChannel = ({
  String chat,
  /// Without the `#`.
  String name,
  String topic,
  String purpose,
  bool private,
  bool archived,
  /// Whether the account is in it.
  bool member,
  /// How many are in it; nought where that isn't said.
  int members,
  int unread,
  int mentions,
  int? at,
  /// Its category and where that stands: empty and -1 for none.
  String category,
  String categoryId,
  int categoryPosition,
  int position,
  bool canSend,
  bool canStartThread,
  bool canStartPrivateThread,
  bool canBrowseThreads,
  /// How many seconds someone waits between two messages.
  int slowmode,
  bool nsfw,
  bool announce,
  bool muted,
  bool thread,
  /// The chat it is a thread of, and what that is called.
  String parent,
  String parentName,
});
LinkedChannel _readLinkedChannel(In i) => (chat: i.text(), name: i.text(), topic: i.text(), purpose: i.text(), private: i.flag(), archived: i.flag(), member: i.flag(), members: i.u32(), unread: i.u32(), mentions: i.u32(), at: i.maybe(() => i.i64()), category: i.text(), categoryId: i.text(), categoryPosition: i.i64(), position: i.i64(), canSend: i.flag(), canStartThread: i.flag(), canStartPrivateThread: i.flag(), canBrowseThreads: i.flag(), slowmode: i.u32(), nsfw: i.flag(), announce: i.flag(), muted: i.flag(), thread: i.flag(), parent: i.text(), parentName: i.text());
void _putLinkedChannel(Out o, LinkedChannel v) {
  o.text(v.chat);
  o.text(v.name);
  o.text(v.topic);
  o.text(v.purpose);
  o.flag(v.private);
  o.flag(v.archived);
  o.flag(v.member);
  o.u32(v.members);
  o.u32(v.unread);
  o.u32(v.mentions);
  o.maybe(v.at, (v) => o.i64(v));
  o.text(v.category);
  o.text(v.categoryId);
  o.i64(v.categoryPosition);
  o.i64(v.position);
  o.flag(v.canSend);
  o.flag(v.canStartThread);
  o.flag(v.canStartPrivateThread);
  o.flag(v.canBrowseThreads);
  o.u32(v.slowmode);
  o.flag(v.nsfw);
  o.flag(v.announce);
  o.flag(v.muted);
  o.flag(v.thread);
  o.text(v.parent);
  o.text(v.parentName);
}

/// A chat's row in the list.
typedef LinkedChat = ({
  String id,
  /// Empty where nobody in it is known by name.
  String title,
  int at,
  /// Its newest words, or else what its newest message has in place of words.
  String said,
  MediaKind? kind,
  int unread,
  bool group,
  /// The file of its picture.
  String? picture,
  /// Whether the account wrote what is newest.
  bool fromMe,
  bool muted,
  /// Pinned, and put away in the archive, at the network itself.
  bool pinned,
  bool archived,
  /// Whether it is in the network's own list of chats. One that isn't may still be looked at.
  bool listed,
  /// The account was asked into it and has not answered. Writing in it is an answer.
  bool invite,
  /// The network's own account or a bot, and no person.
  bool service,
  /// Someone who isn't one of the account's contacts wrote first, on a network that says so.
  bool stranger,
  /// The network asks what is to become of them: whether they are blocked, or added.
  bool cold,
  /// What the network itself says of who it is with, where it marks them as a scam or a fake.
  String? flag,
});
LinkedChat _readLinkedChat(In i) => (id: i.text(), title: i.text(), at: i.i64(), said: i.text(), kind: i.maybe(() => MediaKind.values[i.u8()]), unread: i.u32(), group: i.flag(), picture: i.maybe(() => i.text()), fromMe: i.flag(), muted: i.flag(), pinned: i.flag(), archived: i.flag(), listed: i.flag(), invite: i.flag(), service: i.flag(), stranger: i.flag(), cold: i.flag(), flag: i.maybe(() => i.text()));

/// What a client of Telegram's library is made with.
typedef LinkedClient = ({
  /// Where the library keeps what is its own.
  String folder,
  int apiId,
  String apiHash,
  String device,
  String system,
  String app,
});
void _putLinkedClient(Out o, LinkedClient v) {
  o.text(v.folder);
  o.i64(v.apiId);
  o.text(v.apiHash);
  o.text(v.device);
  o.text(v.system);
  o.text(v.app);
}

/// How a code reaches the person.
enum LinkedCodeWay { app, text, call, fragment, other }

/// What became of something the person asked for.
typedef LinkedEnd = ({
  /// What was given as it was asked for.
  int ticket,
  LinkedRefusal? refusal,
  /// The helper's own words for why not.
  String words,
  /// The chat it made, opened or found, or in which a file that was sent shows.
  String? chat,
  List<LinkedFound> found,
  List<LinkedPerson> people,
  LinkedGroup? group,
  /// What the page after this one is asked for by; empty after the last.
  String next,
});
LinkedEnd _readLinkedEnd(In i) => (ticket: i.i64(), refusal: i.maybe(() => LinkedRefusal.values[i.u8()]), words: i.text(), chat: i.maybe(() => i.text()), found: i.list(() => _readLinkedFound(i)), people: i.list(() => _readLinkedPerson(i)), group: i.maybe(() => _readLinkedGroup(i)), next: i.text());

/// Someone at the service. Empty for what isn't known.
typedef LinkedFace = ({
  String id,
  String name,
  /// With its `@`.
  String handle,
  /// The file of their picture.
  String picture,
  /// With its `+`.
  String phone,
  /// Whether they are in the account's own list of contacts.
  bool contact,
});
LinkedFace _readLinkedFace(In i) => (id: i.text(), name: i.text(), handle: i.text(), picture: i.text(), phone: i.text(), contact: i.flag());
void _putLinkedFace(Out o, LinkedFace v) {
  o.text(v.id);
  o.text(v.name);
  o.text(v.handle);
  o.text(v.picture);
  o.text(v.phone);
  o.flag(v.contact);
}

typedef LinkedField = ({
  String title,
  String value,
  /// Two of these stand side by side.
  bool short,
});
LinkedField _readLinkedField(In i) => (title: i.text(), value: i.text(), short: i.flag());
void _putLinkedField(Out o, LinkedField v) {
  o.text(v.title);
  o.text(v.value);
  o.flag(v.short);
}

/// A file to be sent.
typedef LinkedFile = ({
  String path,
  /// A copy of it for the chat to show, or the file itself where none could be made.
  String kept,
  String name,
  /// Spoken into the app.
  bool voice,
});
void _putLinkedFile(Out o, LinkedFile v) {
  o.text(v.path);
  o.text(v.kept);
  o.text(v.name);
  o.flag(v.voice);
}

/// A message a search found, with the chat it is in.
typedef LinkedFound = ({
  String chat,
  LinkedMessage message,
});
LinkedFound _readLinkedFound(In i) => (chat: i.text(), message: _readLinkedMessage(i));

/// A group as its network has it, with what the account may do there.
typedef LinkedGroup = ({
  /// Empty where it has none.
  String title,
  String description,
  /// The file of its picture.
  String? picture,
  /// After how many seconds its messages go; nought for never.
  int timer,
  List<LinkedPerson> people,
  /// Those asked in who have not answered, and those who ask to be let in.
  List<LinkedPerson> pending,
  List<LinkedPerson> requesting,
  /// The account's id among them.
  String me,
  bool admin,
  /// Whether only admins change what it is called, add people, and write.
  bool adminsEdit,
  bool adminsAdd,
  bool adminsWrite,
  String? inviteLink,
  /// How much of it can be changed here.
  LinkedChanges changes,
  bool canEdit,
  bool canAdd,
  bool canRemove,
  bool canSetAdmins,
  bool canSetRules,
  /// How many are in it, where the network lists fewer.
  int? members,
});
LinkedGroup _readLinkedGroup(In i) => (title: i.text(), description: i.text(), picture: i.maybe(() => i.text()), timer: i.i64(), people: i.list(() => _readLinkedPerson(i)), pending: i.list(() => _readLinkedPerson(i)), requesting: i.list(() => _readLinkedPerson(i)), me: i.text(), admin: i.flag(), adminsEdit: i.flag(), adminsAdd: i.flag(), adminsWrite: i.flag(), inviteLink: i.maybe(() => i.text()), changes: LinkedChanges.values[i.u8()], canEdit: i.flag(), canAdd: i.flag(), canRemove: i.flag(), canSetAdmins: i.flag(), canSetRules: i.flag(), members: i.maybe(() => i.u32()));

/// What is to be another in a group. None and empty for what stays.
typedef LinkedGroupChange = ({
  String? title,
  String? description,
  /// The path of its new picture; empty to take it away.
  String? picture,
  int? timer,
  List<String> add,
  List<String> remove,
  List<String> admin,
  List<String> unadmin,
  bool? adminsWrite,
  bool? adminsEdit,
  bool? adminsAdd,
  bool leave,
});
void _putLinkedGroupChange(Out o, LinkedGroupChange v) {
  o.maybe(v.title, (v) => o.text(v));
  o.maybe(v.description, (v) => o.text(v));
  o.maybe(v.picture, (v) => o.text(v));
  o.maybe(v.timer, (v) => o.i64(v));
  o.list(v.add, (v) => o.text(v));
  o.list(v.remove, (v) => o.text(v));
  o.list(v.admin, (v) => o.text(v));
  o.list(v.unadmin, (v) => o.text(v));
  o.maybe(v.adminsWrite, (v) => o.flag(v));
  o.maybe(v.adminsEdit, (v) => o.flag(v));
  o.maybe(v.adminsAdd, (v) => o.flag(v));
  o.flag(v.leave);
}

/// What a chat of a workspace is.
enum LinkedKind { channel, private, direct, group }

enum LinkedLaunch { skip, inspect, start, keepOff, keepOn }

/// What changed in the messages of a chat: those that stand in place of the ones between.
typedef LinkedLines = ({
  String chat,
  /// How many before them stay as they are, and how many after.
  int before,
  int after,
  List<LinkedMessage> messages,
});
LinkedLines _readLinkedLines(In i) => (chat: i.text(), before: i.u32(), after: i.u32(), messages: i.list(() => _readLinkedMessage(i)));

/// The channels of a workspace as they were last listed. `whole`: with those the account isn't in.
typedef LinkedListing = ({
  String workspace,
  bool whole,
  List<LinkedChannel> channels,
});
LinkedListing _readLinkedListing(In i) => (workspace: i.text(), whole: i.flag(), channels: i.list(() => _readLinkedChannel(i)));

typedef LinkedMedia = ({
  MediaKind kind,
  /// What it is asked for by, and what its file is named by on this device.
  int file,
  String mime,
  String? name,
  /// Where it is on this device, once it is.
  String? path,
  int size,
  int width,
  int height,
  /// How long it plays.
  int seconds,
  /// The file of a still picture of it, and where that is on this device.
  int? still,
  String? stillPath,
});
LinkedMedia _readLinkedMedia(In i) => (kind: MediaKind.values[i.u8()], file: i.u32(), mime: i.text(), name: i.maybe(() => i.text()), path: i.maybe(() => i.text()), size: i.i64(), width: i.i64(), height: i.i64(), seconds: i.i64(), still: i.maybe(() => i.u32()), stillPath: i.maybe(() => i.text()));

/// Someone named in a message's words, at a place counted in UTF-16 units.
typedef LinkedMention = ({
  int start,
  int length,
  /// Their id, or their username with its `@` where the network says no more.
  String user,
});
LinkedMention _readLinkedMention(In i) => (start: i.u32(), length: i.u32(), user: i.text());
void _putLinkedMention(Out o, LinkedMention v) {
  o.u32(v.start);
  o.u32(v.length);
  o.text(v.user);
}

typedef LinkedMessage = ({
  String id,
  /// What its row is known by, which stays while a message on its way gets the service's id.
  String row,
  String text,
  int at,
  bool mine,
  /// Empty for the account's own, and where the name isn't known.
  String name,
  String from,
  /// On its way to the service.
  bool sending,
  bool failed,
  List<LinkedMedia> media,
  List<LinkedReaction> reactions,
  LinkedQuote? quote,
  bool edited,
  /// Its earlier words, the first of them first, where they are known.
  List<String> versions,
  /// Something that happened in the chat, and nothing anyone said.
  bool event,
  /// Sealed with a key this device doesn't have.
  bool locked,
  bool pinned,
  /// A reply in a thread that was said in the channel too.
  bool broadcast,
  /// A reply in a thread that wasn't read.
  bool unread,
  /// Whether it names the account.
  bool namesMe,
  List<LinkedMention> mentions,
  /// The message its thread hangs from, where the service keeps threads apart from the chat.
  String? thread,
  int replies,
  List<String> repliers,
  int? lastReply,
  List<LinkedCard> cards,
  /// Whether its words are only what the cards say.
  bool cardsOnly,
  /// Whether it stays where it is, as far as is known: nobody set it to go by itself.
  bool stays,
  /// Whether the account can take it back for everyone.
  bool unsends,
});
LinkedMessage _readLinkedMessage(In i) => (id: i.text(), row: i.text(), text: i.text(), at: i.i64(), mine: i.flag(), name: i.text(), from: i.text(), sending: i.flag(), failed: i.flag(), media: i.list(() => _readLinkedMedia(i)), reactions: i.list(() => _readLinkedReaction(i)), quote: i.maybe(() => _readLinkedQuote(i)), edited: i.flag(), versions: i.list(() => i.text()), event: i.flag(), locked: i.flag(), pinned: i.flag(), broadcast: i.flag(), unread: i.flag(), namesMe: i.flag(), mentions: i.list(() => _readLinkedMention(i)), thread: i.maybe(() => i.text()), replies: i.u32(), repliers: i.list(() => i.text()), lastReply: i.maybe(() => i.i64()), cards: i.list(() => _readLinkedCard(i)), cardsOnly: i.flag(), stays: i.flag(), unsends: i.flag());

/// What changed of an account. The first time it is all there is.
typedef LinkedNews = ({
  bool whole,
  LinkedStanding standing,
  /// Its handle with an `@`, or else a name.
  String? name,
  /// The helper's own words for why the last thing failed.
  String? trouble,
  /// Why it is not signed in, or not as it should be. It may have no words of the helper's for that.
  LinkedTrouble? why,
  /// It was signed out of, and no helper was told yet. The app is to say so as it begins the account the next time.
  bool leaving,
  /// A sign-in that is under way.
  LinkedSigning? signing,
  LinkedStage stage,
  /// Its id at the service.
  String? me,
  /// Whether the sign-in was made on this device, and is no other's.
  bool own,
  /// Whether the helper knows mentions and answers said in the channel too, and whether it makes Discord's threads.
  bool knowsMentions,
  bool knowsThreads,
  List<LinkedRow> rows,
  /// The chats that are no more.
  List<String> gone,
  /// Every workspace, in the order they came, and those and the threads that the account lost; where that changed.
  List<LinkedWorkspace>? workspaces,
  List<String>? lost,
  /// Every listing there is, where that changed.
  List<LinkedListing>? listings,
  List<LinkedFace> people,
  List<LinkedPresence> presence,
  /// Those who came or went, on Telegram.
  List<LinkedSeen> seen,
  List<LinkedLines> lines,
});
LinkedNews _readLinkedNews(In i) => (whole: i.flag(), standing: LinkedStanding.values[i.u8()], name: i.maybe(() => i.text()), trouble: i.maybe(() => i.text()), why: i.maybe(() => LinkedTrouble.values[i.u8()]), leaving: i.flag(), signing: i.maybe(() => _readLinkedSigning(i)), stage: _readLinkedStage(i), me: i.maybe(() => i.text()), own: i.flag(), knowsMentions: i.flag(), knowsThreads: i.flag(), rows: i.list(() => _readLinkedRow(i)), gone: i.list(() => i.text()), workspaces: i.maybe(() => i.list(() => _readLinkedWorkspace(i))), lost: i.maybe(() => i.list(() => i.text())), listings: i.maybe(() => i.list(() => _readLinkedListing(i))), people: i.list(() => _readLinkedFace(i)), presence: i.list(() => _readLinkedPresence(i)), seen: i.list(() => _readLinkedSeen(i)), lines: i.list(() => _readLinkedLines(i)));

/// The choices and features of an account helper.
typedef LinkedOffer = ({
  String id,
  String url,
  List<String> needed,
  List<String> optional,
  bool passcode,
  bool byCode,
  bool workspaces,
  bool threads,
  bool presence,
  List<String> features,
});
LinkedOffer _readLinkedOffer(In i) => (id: i.text(), url: i.text(), needed: i.list(() => i.text()), optional: i.list(() => i.text()), passcode: i.flag(), byCode: i.flag(), workspaces: i.flag(), threads: i.flag(), presence: i.flag(), features: i.list(() => i.text()));

/// A page that a card shows or leads to, with the words for it.
typedef LinkedPage = ({
  String url,
  String text,
});
LinkedPage _readLinkedPage(In i) => (url: i.text(), text: i.text());
void _putLinkedPage(Out o, LinkedPage v) {
  o.text(v.url);
  o.text(v.text);
}

/// Someone in a workspace.
typedef LinkedPerson = ({
  String id,
  String name,
  String handle,
  /// The file of their picture.
  String? picture,
  String title,
  String status,
  String statusEmoji,
  String timeZone,
  /// "active", "away", or empty where it is not known.
  String presence,
  bool bot,
  bool admin,
  bool owner,
  String email,
  String phone,
});
LinkedPerson _readLinkedPerson(In i) => (id: i.text(), name: i.text(), handle: i.text(), picture: i.maybe(() => i.text()), title: i.text(), status: i.text(), statusEmoji: i.text(), timeZone: i.text(), presence: i.text(), bot: i.flag(), admin: i.flag(), owner: i.flag(), email: i.text(), phone: i.text());

/// Where a file that was shown may be on this device.
typedef LinkedPlace = ({
  /// Itself, or the copy of one that was sent from here.
  String? local,
  /// What one that was brought here is called in the folder of the account's files.
  String name,
  /// How long it is; nought where that isn't known.
  int size,
});
LinkedPlace _readLinkedPlace(In i) => (local: i.maybe(() => i.text()), name: i.text(), size: i.i64());

typedef LinkedPresence = ({
  String who,
  /// "active", "away", or a word of the service's own.
  String word,
});
LinkedPresence _readLinkedPresence(In i) => (who: i.text(), word: i.text());

/// The message that a message answers.
typedef LinkedQuote = ({
  String id,
  /// Its words, or else what it has in place of words. Neither where nothing is known of it.
  String said,
  MediaKind? kind,
  /// Who wrote it, by name. Empty where that is not known.
  String name,
  bool mine,
  String author,
});
LinkedQuote _readLinkedQuote(In i) => (id: i.text(), said: i.text(), kind: i.maybe(() => MediaKind.values[i.u8()]), name: i.text(), mine: i.flag(), author: i.text());

/// One kind of reaction on a message.
typedef LinkedReaction = ({
  String emoji,
  /// What the service calls it, for asking who gave it.
  String key,
  int count,
  bool mine,
  /// Those who gave it, where the service says who.
  List<String> who,
});
LinkedReaction _readLinkedReaction(In i) => (emoji: i.text(), key: i.text(), count: i.u32(), mine: i.flag(), who: i.list(() => i.text()));

/// How much of a chat the person has read.
enum LinkedReading { chat, line, whole }

/// Why something a person asked for was not done.
enum LinkedRefusal { told, away, chatGone, messageGone, unknown, unfit, already, unsure, late }

/// When someone was there, where Telegram says no more than about when.
enum LinkedRough { recently, week, month }

/// A chat, with what else its screens ask of it.
typedef LinkedRow = ({
  LinkedChat chat,
  /// The workspace it is of.
  String? workspace,
  LinkedKind kind,
  /// What it is as a channel, where it is one.
  LinkedChannel? channel,
  /// The person it is with, where it is with one.
  String? who,
  /// Whether it is surely a talk with people, and none of a channel, an app or a bot.
  bool personal,
  /// Whether something may be written in it.
  bool writes,
  /// Whether there may be messages before the oldest that is held.
  bool older,
  /// Whether something of its own waits, and how far it was read can be told.
  bool waits,
  /// The page it is at on the service, for [`linked_page`]. None where it has none that the person may see.
  String? page,
  /// The messages that were deleted while the app ran, by their ids.
  List<String> deleted,
  /// The message a thread on Discord hangs from, in the channel it is under.
  String? origin,
  /// Who writes in it now, by name; empty for a name that isn't known.
  List<String> typing,
  /// The newest message that was counted as unread.
  LinkedMessage? news,
});
LinkedRow _readLinkedRow(In i) => (chat: _readLinkedChat(i), workspace: i.maybe(() => i.text()), kind: LinkedKind.values[i.u8()], channel: i.maybe(() => _readLinkedChannel(i)), who: i.maybe(() => i.text()), personal: i.flag(), writes: i.flag(), older: i.flag(), waits: i.flag(), page: i.maybe(() => i.text()), deleted: i.list(() => i.text()), origin: i.maybe(() => i.text()), typing: i.list(() => i.text()), news: i.maybe(() => _readLinkedMessage(i)));

/// Whether someone is there, or when they last were.
typedef LinkedSeen = ({
  String who,
  bool online,
  /// Until when they are, unless it is said again; or since when they are not.
  int? at,
  LinkedRough? rough,
});
LinkedSeen _readLinkedSeen(In i) => (who: i.text(), online: i.flag(), at: i.maybe(() => i.i64()), rough: i.maybe(() => LinkedRough.values[i.u8()]));

/// The apps whose accounts are linked through a helper.
enum LinkedService { messenger, instagram, twitter, slack, discord, signal, whatsApp, matrix, telegram }

typedef LinkedSignOut = ({
  String key,
  String value,
});
LinkedSignOut _readLinkedSignOut(In i) => (key: i.text(), value: i.text());

/// Signing in with another device: what is shown of it.
typedef LinkedSigning = ({
  /// What the other device scans; empty until the service has given it.
  String link,
  /// What is typed there in its place.
  String code,
  /// Whether it was scanned, who did where the service says so, and whether they have agreed to it there.
  bool scanned,
  String who,
  bool agreed,
  /// A page they are to go through yet.
  String page,
});
LinkedSigning _readLinkedSigning(In i) => (link: i.text(), code: i.text(), scanned: i.flag(), who: i.text(), agreed: i.flag(), page: i.text());

/// How an account stands in ways that only some networks have.
typedef LinkedStage = ({
  /// What a sign-in waits for on Telegram, how the code reaches the person, and the number a text of it goes to.
  LinkedStep? step,
  LinkedCodeWay? codeBy,
  String codeTo,
  /// What the person wrote to remember their password by.
  String hint,
  /// Something the person gave Telegram to sign in with has not been answered.
  bool waits,
  /// The list of chats is still coming, and much with it.
  bool lists,
  /// Telegram's client has closed. It is to be let go of, and another made where a sign-in is under way.
  bool closed,
  /// The Matrix server a sign-in was about to go to without encryption. The person is asked first.
  String? plainServer,
  /// Whether the person's recovery key has signed this device on Matrix.
  bool verified,
});
LinkedStage _readLinkedStage(In i) => (step: i.maybe(() => LinkedStep.values[i.u8()]), codeBy: i.maybe(() => LinkedCodeWay.values[i.u8()]), codeTo: i.text(), hint: i.text(), waits: i.flag(), lists: i.flag(), closed: i.flag(), plainServer: i.maybe(() => i.text()), verified: i.flag());

/// Whether an account's helper is there, and is signed in.
enum LinkedStanding { away, signedOut, ready }

/// What a sign-in waits for.
enum LinkedStep { phone, code, password, elsewhere }

/// What to write when a person switches a network on or off.
typedef LinkedSwitch = ({
  String key,
  String on,
  String offKey,
  String hand,
});
LinkedSwitch _readLinkedSwitch(In i) => (key: i.text(), on: i.text(), offKey: i.text(), hand: i.text());

/// Why an account is not signed in, or not as it should be. Its helper may have words of its own for it.
enum LinkedTrouble { stillOut, refused, ranOut, noNumber, removed, held, wait, wrongCode, wrongPassword, barred, wrongApp, unready }

/// Words to be sent.
typedef LinkedWords = ({
  String text,
  /// The message they answer. On Slack they go into its thread.
  String? target,
  /// The first message of the thread they go into, on Matrix, which has both.
  String? thread,
  List<LinkedMention> mentions,
  /// Whether who wrote the message is told of the answer, on Discord.
  bool notify,
  /// Whether an answer in a thread is said in the channel too, on Slack.
  bool broadcast,
});
void _putLinkedWords(Out o, LinkedWords v) {
  o.text(v.text);
  o.maybe(v.target, (v) => o.text(v));
  o.maybe(v.thread, (v) => o.text(v));
  o.list(v.mentions, (v) => _putLinkedMention(o, v));
  o.flag(v.notify);
  o.flag(v.broadcast);
}

/// A Slack workspace or a Discord server.
typedef LinkedWorkspace = ({
  String id,
  /// Empty where it gives none.
  String name,
  String domain,
  String url,
  /// The file of its picture.
  String? icon,
  /// The account's id in it, and its name there.
  String me,
  String myName,
  bool connected,
  /// Muted at the service, for a while where that says until when.
  bool muted,
  int? mutedUntil,
});
LinkedWorkspace _readLinkedWorkspace(In i) => (id: i.text(), name: i.text(), domain: i.text(), url: i.text(), icon: i.maybe(() => i.text()), me: i.text(), myName: i.text(), connected: i.flag(), muted: i.flag(), mutedUntil: i.maybe(() => i.i64()));

typedef ListBadge = ({
  String tab,
  int chats,
  int unread,
});
ListBadge _readListBadge(In i) => (tab: i.text(), chats: i.u32(), unread: i.u32());

/// A chat or space supplied by the device, with the sections the plugins allow it to appear in.
/// For a linked account only its key and the device's own choices and labels need be supplied.
typedef ListItem = ({
  String key,
  LinkedService? service,
  String address,
  String title,
  List<String> names,
  List<String> numbers,
  String said,
  bool mine,
  String draft,
  int at,
  int active,
  bool live,
  int unread,
  String? picture,
  bool pinned,
  bool muted,
  bool archived,
  int? snoozed,
  bool held,
  bool workspace,
  List<String> tags,
});
void _putListItem(Out o, ListItem v) {
  o.text(v.key);
  o.maybe(v.service, (v) => o.u8(v.index));
  o.text(v.address);
  o.text(v.title);
  o.list(v.names, (v) => o.text(v));
  o.list(v.numbers, (v) => o.text(v));
  o.text(v.said);
  o.flag(v.mine);
  o.text(v.draft);
  o.i64(v.at);
  o.i64(v.active);
  o.flag(v.live);
  o.u32(v.unread);
  o.maybe(v.picture, (v) => o.text(v));
  o.flag(v.pinned);
  o.flag(v.muted);
  o.flag(v.archived);
  o.maybe(v.snoozed, (v) => o.i64(v));
  o.flag(v.held);
  o.flag(v.workspace);
  o.list(v.tags, (v) => o.text(v));
}

typedef ListKind = ({
  String id,
  bool filter,
  bool shown,
  bool foreign,
});
void _putListKind(Out o, ListKind v) {
  o.text(v.id);
  o.flag(v.filter);
  o.flag(v.shown);
  o.flag(v.foreign);
}

/// One reading of the archive while its page is closed.
typedef ListMark = ({
  String key,
  bool unread,
});
void _putListMark(Out o, ListMark v) {
  o.text(v.key);
  o.flag(v.unread);
}

/// Gestures that affect how long read chats stay among the unread ones.
enum ListMotion { touch, down, up, settle }

/// Result of one batch of writes to the phone, including what an Undo would do.
typedef ListMoves = ({
  List<int> moved,
  int failed,
  bool? undo,
});
ListMoves _readListMoves(In i) => (moved: i.i64s(), failed: i.u32(), undo: i.maybe(() => i.flag()));

typedef ListNews = ({
  bool whole,
  int total,
  int pinnedStart,
  int pinnedEnd,
  List<ListPlace> put,
  List<String> gone,
});
ListNews _readListNews(In i) => (whole: i.flag(), total: i.u32(), pinnedStart: i.u32(), pinnedEnd: i.u32(), put: i.list(() => _readListPlace(i)), gone: i.list(() => i.text()));

/// What the first page gives in full, then only for a row that came, changed, or moved.
typedef ListPlace = ({
  String key,
  int index,
  String? section,
  PersonLine? person,
});
ListPlace _readListPlace(In i) => (key: i.text(), index: i.u32(), section: i.maybe(() => i.text()), person: i.maybe(() => _readPersonLine(i)));

typedef ListTotal = ({
  int read,
  int failed,
});
ListTotal _readListTotal(In i) => (read: i.u32(), failed: i.u32());

enum ListingProblem { noTexts, newerApp }

typedef LiveChatView = ({
  bool connected,
  bool mayInvite,
  bool waiting,
  List<String> eligible,
  List<String> voice,
  List<String> writers,
  List<String> excerpts,
  bool mentioned,
  bool active,
  int latest,
  List<LiveGuest> suggestions,
  List<LiveGathering> gatherings,
  String? featured,
});
LiveChatView _readLiveChatView(In i) => (connected: i.flag(), mayInvite: i.flag(), waiting: i.flag(), eligible: i.list(() => i.text()), voice: i.list(() => i.text()), writers: i.list(() => i.text()), excerpts: i.list(() => i.text()), mentioned: i.flag(), active: i.flag(), latest: i.i64(), suggestions: i.list(() => _readLiveGuest(i)), gatherings: i.list(() => _readLiveGathering(i)), featured: i.maybe(() => i.text()));

typedef LiveGathering = ({
  String id,
  RoomTally tally,
  bool ready,
  bool ended,
  bool mine,
  int until,
});
LiveGathering _readLiveGathering(In i) => (id: i.text(), tally: _readRoomTally(i), ready: i.flag(), ended: i.flag(), mine: i.flag(), until: i.i64());
void _putLiveGathering(Out o, LiveGathering v) {
  o.text(v.id);
  _putRoomTally(o, v.tally);
  o.flag(v.ready);
  o.flag(v.ended);
  o.flag(v.mine);
  o.i64(v.until);
}

typedef LiveGuest = ({
  String id,
  String name,
  String reason,
});
LiveGuest _readLiveGuest(In i) => (id: i.text(), name: i.text(), reason: i.text());
void _putLiveGuest(Out o, LiveGuest v) {
  o.text(v.id);
  o.text(v.name);
  o.text(v.reason);
}

typedef LiveLine = ({
  String id,
  String author,
  String name,
  int at,
  bool thread,
  bool poll,
  bool note,
  bool held,
  bool mentionsMe,
  List<String> mentions,
});
void _putLiveLine(Out o, LiveLine v) {
  o.text(v.id);
  o.text(v.author);
  o.text(v.name);
  o.i64(v.at);
  o.flag(v.thread);
  o.flag(v.poll);
  o.flag(v.note);
  o.flag(v.held);
  o.flag(v.mentionsMe);
  o.list(v.mentions, (v) => o.text(v));
}

/// One row for each id seen here, including older ids and the people who voted.
typedef LivePerson = ({
  String id,
  String movedTo,
  String username,
  bool out,
  bool blocked,
  bool banned,
  bool write,
  bool chat,
  bool voice,
  bool audible,
  bool invite,
  bool mayInvite,
  bool silenced,
  bool guest,
  bool friend,
  bool unavailable,
  String presentName,
  String seenName,
  String friendName,
});
void _putLivePerson(Out o, LivePerson v) {
  o.text(v.id);
  o.text(v.movedTo);
  o.text(v.username);
  o.flag(v.out);
  o.flag(v.blocked);
  o.flag(v.banned);
  o.flag(v.write);
  o.flag(v.chat);
  o.flag(v.voice);
  o.flag(v.audible);
  o.flag(v.invite);
  o.flag(v.mayInvite);
  o.flag(v.silenced);
  o.flag(v.guest);
  o.flag(v.friend);
  o.flag(v.unavailable);
  o.text(v.presentName);
  o.text(v.seenName);
  o.text(v.friendName);
}

typedef LivePoll = ({
  String id,
  String author,
  int at,
  bool held,
  bool thread,
  RoomPoll poll,
  List<RoomVote> votes,
});
void _putLivePoll(Out o, LivePoll v) {
  o.text(v.id);
  o.text(v.author);
  o.i64(v.at);
  o.flag(v.held);
  o.flag(v.thread);
  _putRoomPoll(o, v.poll);
  o.list(v.votes, (v) => _putRoomVote(o, v));
}

typedef LivePreview = ({
  String text,
  List<RoomMention> mentions,
});
LivePreview _readLivePreview(In i) => (text: i.text(), mentions: i.list(() => _readRoomMention(i)));

typedef LiveSpace = ({
  bool joined,
  bool blend,
  bool kindMatches,
  bool odd,
  bool files,
  bool web,
  bool texted,
  bool paid,
  bool readOnly,
  bool putOut,
  bool waitingKey,
  bool archived,
  bool opened,
  bool reached,
  bool history,
  bool voice,
  bool mayWrite,
  int slowSeconds,
  String me,
  String person,
});
void _putLiveSpace(Out o, LiveSpace v) {
  o.flag(v.joined);
  o.flag(v.blend);
  o.flag(v.kindMatches);
  o.flag(v.odd);
  o.flag(v.files);
  o.flag(v.web);
  o.flag(v.texted);
  o.flag(v.paid);
  o.flag(v.readOnly);
  o.flag(v.putOut);
  o.flag(v.waitingKey);
  o.flag(v.archived);
  o.flag(v.opened);
  o.flag(v.reached);
  o.flag(v.history);
  o.flag(v.voice);
  o.flag(v.mayWrite);
  o.i64(v.slowSeconds);
  o.text(v.me);
  o.text(v.person);
}

typedef LocalDownload = ({
  int? percent,
  bool done,
});
LocalDownload _readLocalDownload(In i) => (percent: i.maybe(() => i.u32()), done: i.flag());

typedef LocalEntry = ({
  String path,
  LocalStamp stamp,
});
void _putLocalEntry(Out o, LocalEntry v) {
  o.text(v.path);
  _putLocalStamp(o, v.stamp);
}

typedef LocalStamp = ({
  int size,
  int modified,
});
LocalStamp _readLocalStamp(In i) => (size: i.i64(), modified: i.i64());
void _putLocalStamp(Out o, LocalStamp v) {
  o.i64(v.size);
  o.i64(v.modified);
}

typedef LocalToken = ({
  String text,
  bool done,
});
LocalToken _readLocalToken(In i) => (text: i.text(), done: i.flag());

typedef LocalWord = ({
  String role,
  String content,
});
void _putLocalWord(Out o, LocalWord v) {
  o.text(v.role);
  o.text(v.content);
}

typedef LockKey = ({
  String id,
  String name,
});
LockKey _readLockKey(In i) => (id: i.text(), name: i.text());

/// What is on the lock screen and in its settings. The record itself stays in the key store.
typedef LockState = ({
  bool isSet,
  bool locked,
  bool second,
  int after,
  bool biometric,
  bool hasCode,
  List<LockKey> keys,
  int fails,
  int until,
  String said,
});
LockState _readLockState(In i) => (isSet: i.flag(), locked: i.flag(), second: i.flag(), after: i.i64(), biometric: i.flag(), hasCode: i.flag(), keys: i.list(() => _readLockKey(i)), fails: i.i64(), until: i.i64(), said: i.text());

/// The arguments to argon2id, to run aside from turns.
typedef LockStretch = ({
  int number,
  Uint8List salt,
  int memory,
  int passes,
});
LockStretch _readLockStretch(In i) => (number: i.u32(), salt: i.bytes(), memory: i.u32(), passes: i.u32());

typedef LogArea = ({
  String name,
  List<int> files,
  int failed,
  int passed,
  int skipped,
});
LogArea _readLogArea(In i) => (name: i.text(), files: i.u32s(), failed: i.u32(), passed: i.u32(), skipped: i.u32());

typedef LogCase = ({
  String name,
  String outcome,
  int ms,
  String? error,
});
LogCase _readLogCase(In i) => (name: i.text(), outcome: i.text(), ms: i.i64(), error: i.maybe(() => i.text()));

typedef LogFile = ({
  String path,
  String area,
  List<LogCase> tests,
  int passed,
  int failed,
  int skipped,
});
LogFile _readLogFile(In i) => (path: i.text(), area: i.text(), tests: i.list(() => _readLogCase(i)), passed: i.u32(), failed: i.u32(), skipped: i.u32());

typedef LogSuite = ({
  String id,
  String at,
  String commit,
  String version,
  bool dirty,
  int ms,
  List<LogFile> files,
  List<LogArea> areas,
  int passed,
  int failed,
  int skipped,
});
LogSuite _readLogSuite(In i) => (id: i.text(), at: i.text(), commit: i.text(), version: i.text(), dirty: i.flag(), ms: i.i64(), files: i.list(() => _readLogFile(i)), areas: i.list(() => _readLogArea(i)), passed: i.u32(), failed: i.u32(), skipped: i.u32());

/// What a ledger is told of an envelope: a route handed it to them or kept it for them; it came from them, or they have
/// it; or something of theirs came that this device can't open.
enum Logged { passed, held, came, answered, unopened }

typedef LoginApp = ({
  String id,
  String name,
});
LoginApp _readLoginApp(In i) => (id: i.text(), name: i.text());
void _putLoginApp(Out o, LoginApp v) {
  o.text(v.id);
  o.text(v.name);
}

enum LoginArrival { leave, passcode, stay }

typedef LoginCandidate = ({
  LoginApp app,
  bool available,
  bool ready,
});
void _putLoginCandidate(Out o, LoginCandidate v) {
  _putLoginApp(o, v.app);
  o.flag(v.available);
  o.flag(v.ready);
}

typedef LoginCard = ({
  bool toggle,
  bool show,
  bool footer,
  bool confirm,
  bool publish,
  bool mark,
  bool signedOut,
  LoginStatus display,
  LoginStatus summary,
  LoginNews news,
});
LoginCard _readLoginCard(In i) => (toggle: i.flag(), show: i.flag(), footer: i.flag(), confirm: i.flag(), publish: i.flag(), mark: i.flag(), signedOut: i.flag(), display: LoginStatus.values[i.u8()], summary: LoginStatus.values[i.u8()], news: LoginNews.values[i.u8()]);

typedef LoginChoice = ({
  bool leave,
  bool stop,
  bool begin,
});
LoginChoice _readLoginChoice(In i) => (leave: i.flag(), stop: i.flag(), begin: i.flag());

typedef LoginClock = ({
  bool hours,
  int count,
});
LoginClock _readLoginClock(In i) => (hours: i.flag(), count: i.i64());

typedef LoginCode = ({
  LoginStage stage,
  bool other,
});
LoginCode _readLoginCode(In i) => (stage: LoginStage.values[i.u8()], other: i.flag());

typedef LoginConnect = ({
  bool install,
  bool skip,
  bool unavailable,
});
LoginConnect _readLoginConnect(In i) => (install: i.flag(), skip: i.flag(), unavailable: i.flag());

typedef LoginDetour = ({
  String pattern,
  String take,
  String target,
});
LoginDetour _readLoginDetour(In i) => (pattern: i.text(), take: i.text(), target: i.text());

typedef LoginDevice = ({
  bool phone,
  bool scan,
  String? app,
});
LoginDevice _readLoginDevice(In i) => (phone: i.flag(), scan: i.flag(), app: i.maybe(() => i.text()));

typedef LoginFields = ({
  bool busy,
  bool complete,
  bool got,
  bool pasted,
  bool synced,
  bool ready,
  bool workspaces,
  bool agreed,
  LoginWay method,
  bool alone,
  bool fromComputer,
  bool computer,
  bool extensionAvailable,
});
void _putLoginFields(Out o, LoginFields v) {
  o.flag(v.busy);
  o.flag(v.complete);
  o.flag(v.got);
  o.flag(v.pasted);
  o.flag(v.synced);
  o.flag(v.ready);
  o.flag(v.workspaces);
  o.flag(v.agreed);
  o.u8(v.method.index);
  o.flag(v.alone);
  o.flag(v.fromComputer);
  o.flag(v.computer);
  o.flag(v.extensionAvailable);
}

typedef LoginForm = ({
  bool page,
  bool finish,
  bool paste,
  bool useSynced,
  bool error,
  bool leave,
  bool suggest,
  bool wait,
});
LoginForm _readLoginForm(In i) => (page: i.flag(), finish: i.flag(), paste: i.flag(), useSynced: i.flag(), error: i.flag(), leave: i.flag(), suggest: i.flag(), wait: i.flag());

typedef LoginGroups = ({
  List<int> connected,
  List<int> off,
  List<int> plugins,
  List<int> soon,
  bool checks,
});
LoginGroups _readLoginGroups(In i) => (connected: i.u32s(), off: i.u32s(), plugins: i.u32s(), soon: i.u32s(), checks: i.flag());

typedef LoginHealth = ({
  int online,
  int total,
  String worst,
  int? oldest,
});
LoginHealth _readLoginHealth(In i) => (online: i.u32(), total: i.u32(), worst: i.text(), oldest: i.maybe(() => i.i64()));

typedef LoginLaunch = ({
  List<String> apps,
  String link,
  String clipboard,
});
LoginLaunch _readLoginLaunch(In i) => (apps: i.list(() => i.text()), link: i.text(), clipboard: i.text());

typedef LoginLink = ({
  String state,
  int? checked,
});
void _putLoginLink(Out o, LoginLink v) {
  o.text(v.state);
  o.maybe(v.checked, (v) => o.i64(v));
}

typedef LoginNetwork = ({
  bool official,
  bool soon,
  bool enabled,
  String state,
  bool canPing,
  bool wanting,
  bool fetching,
  bool finish,
  bool troubled,
  bool error,
});
void _putLoginNetwork(Out o, LoginNetwork v) {
  o.flag(v.official);
  o.flag(v.soon);
  o.flag(v.enabled);
  o.text(v.state);
  o.flag(v.canPing);
  o.flag(v.wanting);
  o.flag(v.fetching);
  o.flag(v.finish);
  o.flag(v.troubled);
  o.flag(v.error);
}

enum LoginNews { hide, account, summary }

typedef LoginOffer = ({
  bool computer,
  bool code,
  bool page,
  bool extensionAvailable,
  bool fromComputer,
  bool waits,
  LoginWay method,
  LoginWay warning,
  bool addWorkspace,
  String? passcodePattern,
});
LoginOffer _readLoginOffer(In i) => (computer: i.flag(), code: i.flag(), page: i.flag(), extensionAvailable: i.flag(), fromComputer: i.flag(), waits: i.flag(), method: LoginWay.values[i.u8()], warning: LoginWay.values[i.u8()], addWorkspace: i.flag(), passcodePattern: i.maybe(() => i.text()));

typedef LoginPage = ({
  String url,
  String site,
  List<String> hosts,
  String? done,
  List<String> kept,
  String? from,
  bool teams,
  LoginDetour? detour,
});
LoginPage _readLoginPage(In i) => (url: i.text(), site: i.text(), hosts: i.list(() => i.text()), done: i.maybe(() => i.text()), kept: i.list(() => i.text()), from: i.maybe(() => i.text()), teams: i.flag(), detour: i.maybe(() => _readLoginDetour(i)));

typedef LoginPairing = ({
  bool begin,
  bool draw,
  bool share,
  bool codeFirst,
  bool phone,
});
LoginPairing _readLoginPairing(In i) => (begin: i.flag(), draw: i.flag(), share: i.flag(), codeFirst: i.flag(), phone: i.flag());

typedef LoginShare = ({
  bool refresh,
  bool computer,
  bool share,
  bool done,
});
LoginShare _readLoginShare(In i) => (refresh: i.flag(), computer: i.flag(), share: i.flag(), done: i.flag());

enum LoginStage { error, check, approved, who, app, scan }

enum LoginStatus { soon, download, ready, signing, passcode, signedOut, setup, unavailable }

typedef LoginTelegram = ({
  String step,
  String field,
  bool first,
  bool phone,
  bool scan,
  bool request,
  bool restart,
  bool update,
  bool leave,
});
LoginTelegram _readLoginTelegram(In i) => (step: i.text(), field: i.text(), first: i.flag(), phone: i.flag(), scan: i.flag(), request: i.flag(), restart: i.flag(), update: i.flag(), leave: i.flag());

enum LoginWay { code, page, browser }

typedef LoginWindow = ({
  bool leave,
  bool cancel,
  bool waiting,
  bool unavailable,
});
LoginWindow _readLoginWindow(In i) => (leave: i.flag(), cancel: i.flag(), waiting: i.flag(), unavailable: i.flag());

typedef LookChange = ({
  String key,
  String value,
  bool quiet,
});
LookChange _readLookChange(In i) => (key: i.text(), value: i.text(), quiet: i.flag());

typedef LookChoice = ({
  String builtIn,
  String defaultLook,
  String custom,
  String bubble,
  String before,
});
void _putLookChoice(Out o, LookChoice v) {
  o.text(v.builtIn);
  o.text(v.defaultLook);
  o.text(v.custom);
  o.text(v.bubble);
  o.text(v.before);
}

typedef LookColours = ({
  String name,
  bool dark,
  int paper,
  int surface,
  int ink,
  int accent,
  String? font,
});
LookColours _readLookColours(In i) => (name: i.text(), dark: i.flag(), paper: i.u32(), surface: i.u32(), ink: i.u32(), accent: i.u32(), font: i.maybe(() => i.text()));
void _putLookColours(Out o, LookColours v) {
  o.text(v.name);
  o.flag(v.dark);
  o.u32(v.paper);
  o.u32(v.surface);
  o.u32(v.ink);
  o.u32(v.accent);
  o.maybe(v.font, (v) => o.text(v));
}

typedef LookCss = ({
  List<LookCssIssue> issues,
  List<LookCssEntry> entries,
});
LookCss _readLookCss(In i) => (issues: i.list(() => _readLookCssIssue(i)), entries: i.list(() => _readLookCssEntry(i)));

typedef LookCssEntry = ({
  String selector,
  String name,
  String value,
});
LookCssEntry _readLookCssEntry(In i) => (selector: i.text(), name: i.text(), value: i.text());

typedef LookCssIssue = ({
  String kind,
  String text,
});
LookCssIssue _readLookCssIssue(In i) => (kind: i.text(), text: i.text());

typedef LookImport = ({
  LookColours? colours,
  String? problem,
  String? css,
  bool unknownFont,
  bool clipped,
});
LookImport _readLookImport(In i) => (colours: i.maybe(() => _readLookColours(i)), problem: i.maybe(() => i.text()), css: i.maybe(() => i.text()), unknownFont: i.flag(), clipped: i.flag());

typedef LookPreset = ({
  String name,
  String family,
  String keyboard,
  String? forced,
  bool direct,
});
LookPreset _readLookPreset(In i) => (name: i.text(), family: i.text(), keyboard: i.text(), forced: i.maybe(() => i.text()), direct: i.flag());

typedef MarketFailure = ({
  String code,
  String words,
  String issues,
});
MarketFailure _readMarketFailure(In i) => (code: i.text(), words: i.text(), issues: i.text());

typedef MarketHeader = ({
  String key,
  String value,
});
MarketHeader _readMarketHeader(In i) => (key: i.text(), value: i.text());

typedef MarketHeard = ({
  String kept,
  List<MarketNews> news,
});
MarketHeard _readMarketHeard(In i) => (kept: i.text(), news: i.list(() => _readMarketNews(i)));

typedef MarketListing = ({
  String id,
  String sha256,
  String version,
  bool newer,
});
MarketListing _readMarketListing(In i) => (id: i.text(), sha256: i.text(), version: i.text(), newer: i.flag());

typedef MarketNews = ({
  String what,
  String plugin,
  String name,
  String version,
});
MarketNews _readMarketNews(In i) => (what: i.text(), plugin: i.text(), name: i.text(), version: i.text());

typedef MarketOmitted = ({
  String id,
  String reason,
});
MarketOmitted _readMarketOmitted(In i) => (id: i.text(), reason: i.text());

/// An operation on the marketplace. The core owns its route, signature and limits.
enum MarketOp { info, catalog, revoked, package, shot, report, reportPerson, submit, check, code, mine, submission, submissionPackage, submissionShot, withdraw, queue, review, decide, list, revoke, reports, settle, block, peopleReports, settlePerson }

typedef MarketPlan = ({
  List<String> hashes,
  List<MarketOmitted> omitted,
  List<String> verified,
  int checked,
  String? problem,
});
MarketPlan _readMarketPlan(In i) => (hashes: i.list(() => i.text()), omitted: i.list(() => _readMarketOmitted(i)), verified: i.list(() => i.text()), checked: i.u32(), problem: i.maybe(() => i.text()));

typedef MarketRequest = ({
  String method,
  String url,
  List<MarketHeader> headers,
  String? sign,
  int most,
  int wait,
});
MarketRequest _readMarketRequest(In i) => (method: i.text(), url: i.text(), headers: i.list(() => _readMarketHeader(i)), sign: i.maybe(() => i.text()), most: i.u32(), wait: i.i64());

/// The device that will sign the request, the instant, and the wallet proof for a review.
typedef MarketSigner = ({
  Uint8List key,
  int time,
  String? proof,
});
void _putMarketSigner(Out o, MarketSigner v) {
  o.bytes(v.key);
  o.i64(v.time);
  o.maybe(v.proof, (v) => o.text(v));
}

/// Which rows are found, and in what order.
enum Matching { ranked, every, phrase, words, menu, choices, exact, chats }

/// Whether the app may move to another relay by itself.
typedef MayMove = ({
  /// The person leaves the choice of a relay to the app.
  bool picks,
  /// A move would break off a call.
  bool inCall,
});
void _putMayMove(Out o, MayMove v) {
  o.flag(v.picks);
  o.flag(v.inCall);
}

/// What a file in a message is shown as.
enum MediaKind { photo, sticker, video, audio, file, locked }

/// Either the next piece wanted or what is in the file.
typedef MediaRead = ({
  int offset,
  int length,
  int? found,
});
MediaRead _readMediaRead(In i) => (offset: i.i64(), length: i.u32(), found: i.maybe(() => i.u32()));

enum MediaStep { start, stop, enter, exit, check, missing, mute, unmute, deafen, undeafen, camera, noCamera, stopSharing }

/// What becomes of someone in a circle: out for good, out until they come in again, or let back in.
enum MemberStep { ban, kick, letBack }

typedef MemoryReading = ({
  int tier,
  int low,
  int veryLow,
  int good,
  int? tightened,
  int? pressure,
  int? changed,
  int? delay,
});
MemoryReading _readMemoryReading(In i) => (tier: i.u32(), low: i.u32(), veryLow: i.u32(), good: i.u32(), tightened: i.maybe(() => i.i64()), pressure: i.maybe(() => i.i64()), changed: i.maybe(() => i.i64()), delay: i.maybe(() => i.i64()));
void _putMemoryReading(Out o, MemoryReading v) {
  o.u32(v.tier);
  o.u32(v.low);
  o.u32(v.veryLow);
  o.u32(v.good);
  o.maybe(v.tightened, (v) => o.i64(v));
  o.maybe(v.pressure, (v) => o.i64(v));
  o.maybe(v.changed, (v) => o.i64(v));
  o.maybe(v.delay, (v) => o.i64(v));
}

typedef MemoryRules = ({
  int saving,
  int critical,
  int leaveSaving,
  int leaveCritical,
  int tighten,
  int urgent,
  int recover,
  int hold,
  int pressure,
  int fallback,
  bool forced,
});
void _putMemoryRules(Out o, MemoryRules v) {
  o.i64(v.saving);
  o.i64(v.critical);
  o.i64(v.leaveSaving);
  o.i64(v.leaveCritical);
  o.u32(v.tighten);
  o.u32(v.urgent);
  o.u32(v.recover);
  o.i64(v.hold);
  o.i64(v.pressure);
  o.i64(v.fallback);
  o.flag(v.forced);
}

typedef MentionLine = ({
  String author,
  String name,
  int at,
  String text,
  String summary,
  bool mentionsMe,
});
void _putMentionLine(Out o, MentionLine v) {
  o.text(v.author);
  o.text(v.name);
  o.i64(v.at);
  o.text(v.text);
  o.text(v.summary);
  o.flag(v.mentionsMe);
}

typedef MessageOffers = ({
  String? code,
  ParcelLink? tracking,
  MessageTime? event,
  String? address,
  String? number,
  List<QuickOffer> buttons,
  bool asks,
  SuggestedReplies replies,
  int? remind,
  bool later,
});
MessageOffers _readMessageOffers(In i) => (code: i.maybe(() => i.text()), tracking: i.maybe(() => _readParcelLink(i)), event: i.maybe(() => _readMessageTime(i)), address: i.maybe(() => i.text()), number: i.maybe(() => i.text()), buttons: i.list(() => QuickOffer.values[i.u8()]), asks: i.flag(), replies: SuggestedReplies.values[i.u8()], remind: i.maybe(() => i.i64()), later: i.flag());

typedef MessageTime = ({
  int at,
  bool allDay,
});
MessageTime _readMessageTime(In i) => (at: i.i64(), allDay: i.flag());

typedef MmsFetch = ({
  String address,
  String host,
  bool askWithId,
  bool gone,
});
MmsFetch _readMmsFetch(In i) => (address: i.text(), host: i.text(), askWithId: i.flag(), gone: i.flag());

/// A notification, a downloaded picture message or a report from the carrier.
typedef MmsMessage = ({
  int kind,
  String? transaction,
  String? location,
  String? messageId,
  String? from,
  List<String> to,
  List<String> cc,
  String? subject,
  /// Seconds since 1970, as in the phone's store.
  int? date,
  String? contentType,
  int? status,
  List<MmsPart> parts,
  int? readStatus,
  int? responseStatus,
  String? responseText,
});
MmsMessage _readMmsMessage(In i) => (kind: i.u8(), transaction: i.maybe(() => i.text()), location: i.maybe(() => i.text()), messageId: i.maybe(() => i.text()), from: i.maybe(() => i.text()), to: i.list(() => i.text()), cc: i.list(() => i.text()), subject: i.maybe(() => i.text()), date: i.maybe(() => i.i64()), contentType: i.maybe(() => i.text()), status: i.maybe(() => i.u8()), parts: i.list(() => _readMmsPart(i)), readStatus: i.maybe(() => i.u8()), responseStatus: i.maybe(() => i.u8()), responseText: i.maybe(() => i.text()));

typedef MmsOutcome = ({
  bool sent,
  String reason,
  /// Only a positive delay asks the phone to set an alarm.
  int retryAfter,
  bool smaller,
});
MmsOutcome _readMmsOutcome(In i) => (sent: i.flag(), reason: i.text(), retryAfter: i.i64(), smaller: i.flag());

/// One part of a picture message, with its IANA charset number.
typedef MmsPart = ({
  String contentType,
  Uint8List data,
  int charset,
  String? name,
  String? location,
  String? contentId,
});
MmsPart _readMmsPart(In i) => (contentType: i.text(), data: i.bytes(), charset: i.i32(), name: i.maybe(() => i.text()), location: i.maybe(() => i.text()), contentId: i.maybe(() => i.text()));
void _putMmsPart(Out o, MmsPart v) {
  o.text(v.contentType);
  o.bytes(v.data);
  o.i32(v.charset);
  o.maybe(v.name, (v) => o.text(v));
  o.maybe(v.location, (v) => o.text(v));
  o.maybe(v.contentId, (v) => o.text(v));
}

typedef MmsQueue = ({
  List<String> keep,
  List<MmsWaiting> due,
});
MmsQueue _readMmsQueue(In i) => (keep: i.list(() => i.text()), due: i.list(() => _readMmsWaiting(i)));

typedef MmsWaiting = ({
  String location,
  String transaction,
  int subscription,
  int since,
  int tries,
  int asked,
});
MmsWaiting _readMmsWaiting(In i) => (location: i.text(), transaction: i.text(), subscription: i.i32(), since: i.i64(), tries: i.i32(), asked: i.i64());

typedef ModelChange = ({
  String action,
  String? write,
  bool summaries,
  ModelSelection next,
});
ModelChange _readModelChange(In i) => (action: i.text(), write: i.maybe(() => i.text()), summaries: i.flag(), next: _readModelSelection(i));

typedef ModelError = ({
  String reason,
  int? retryAt,
  bool hold,
});
ModelError _readModelError(In i) => (reason: i.text(), retryAt: i.maybe(() => i.i64()), hold: i.flag());

typedef ModelJob = ({
  String model,
  bool ollama,
  bool unload,
  bool paced,
  int threads,
  int tokens,
  double temp,
  int contextSize,
  int batch,
  int microBatch,
  double? penalty,
});
ModelJob _readModelJob(In i) => (model: i.text(), ollama: i.flag(), unload: i.flag(), paced: i.flag(), threads: i.i64(), tokens: i.i64(), temp: i.f64(), contextSize: i.i64(), batch: i.i64(), microBatch: i.i64(), penalty: i.maybe(() => i.f64()));

typedef ModelLine = ({
  bool mine,
  String who,
  String text,
});
void _putModelLine(Out o, ModelLine v) {
  o.flag(v.mine);
  o.text(v.who);
  o.text(v.text);
}

typedef ModelManagement = ({
  String name,
  String action,
  bool installed,
  bool inference,
  bool supported,
  bool busy,
  ModelSelection selected,
  bool ollamaHere,
});
void _putModelManagement(Out o, ModelManagement v) {
  o.text(v.name);
  o.text(v.action);
  o.flag(v.installed);
  o.flag(v.inference);
  o.flag(v.supported);
  o.flag(v.busy);
  _putModelSelection(o, v.selected);
  o.flag(v.ollamaHere);
}

typedef ModelRun = ({
  ModelSelection selected,
  bool summary,
  bool failed,
  bool cooling,
  bool wanted,
  bool paced,
  String? loaded,
  bool loadedPaced,
  int processors,
  bool recap,
  bool brief,
  bool json,
});
void _putModelRun(Out o, ModelRun v) {
  _putModelSelection(o, v.selected);
  o.flag(v.summary);
  o.flag(v.failed);
  o.flag(v.cooling);
  o.flag(v.wanted);
  o.flag(v.paced);
  o.maybe(v.loaded, (v) => o.text(v));
  o.flag(v.loadedPaced);
  o.i64(v.processors);
  o.flag(v.recap);
  o.flag(v.brief);
  o.flag(v.json);
}

typedef ModelSelection = ({
  String? general,
  String? summaries,
  bool ollama,
});
ModelSelection _readModelSelection(In i) => (general: i.maybe(() => i.text()), summaries: i.maybe(() => i.text()), ollama: i.flag());
void _putModelSelection(Out o, ModelSelection v) {
  o.maybe(v.general, (v) => o.text(v));
  o.maybe(v.summaries, (v) => o.text(v));
  o.flag(v.ollama);
}

typedef ModelSettings = ({
  int threads,
  int contextSize,
  int batch,
  int microBatch,
});
ModelSettings _readModelSettings(In i) => (threads: i.i64(), contextSize: i.i64(), batch: i.i64(), microBatch: i.i64());

typedef ModelSwitch = ({
  bool cancel,
  bool unload,
  bool providerChanged,
});
ModelSwitch _readModelSwitch(In i) => (cancel: i.flag(), unload: i.flag(), providerChanged: i.flag());

typedef ModelTable = ({
  List<DeviceModel> models,
  bool inference,
  bool manage,
  String ollama,
  int retryMs,
  int idleMs,
});
ModelTable _readModelTable(In i) => (models: i.list(() => _readDeviceModel(i)), inference: i.flag(), manage: i.flag(), ollama: i.text(), retryMs: i.i64(), idleMs: i.i64());

typedef ModelTransfer = ({
  String action,
  int offset,
  int? whole,
  String? range,
});
ModelTransfer _readModelTransfer(In i) => (action: i.text(), offset: i.i64(), whole: i.maybe(() => i.i64()), range: i.maybe(() => i.text()));

/// Why something about money didn't happen, or not as it was to. `said` beside it is empty where nothing else is told.
enum MoneyNo { silent, refused, stardust, declined, unsure, tooMuch, noFee, noAmount, notAnAmount, notAnAddress, ownAddress, theContract, notItsCoin, busy, noWallet, noAccount, reconnect, noAnswer, ended, turnedAway, unwritten, underway, owned, changed }

/// The relay that keeps an account's Stardust, and whom it knows the account by.
typedef MoneyRelay = ({
  String hub,
  /// Empty with no account.
  String id,
  Uint8List key,
});
void _putMoneyRelay(Out o, MoneyRelay v) {
  o.text(v.hub);
  o.text(v.id);
  o.bytes(v.key);
}

/// That an account goes on under another key, as both keys signed it.
typedef MoveIs = ({
  String old,
  Uint8List oldKey,
  String to,
  Uint8List toKey,
  int at,
  /// The device it was made on, if the account lists it.
  String device,
  String json,
});
MoveIs _readMoveIs(In i) => (old: i.text(), oldKey: i.bytes(), to: i.text(), toKey: i.bytes(), at: i.i64(), device: i.text(), json: i.text());

/// What came of a move that was heard.
enum MoveTook { first, repeat, contested, refused }

typedef MusicDistribution = ({
  List<MusicListener> listeners,
  int cap,
  int? capAt,
  int? checked,
  double bits,
  int having,
  List<MusicInstruction> instructions,
});
MusicDistribution _readMusicDistribution(In i) => (listeners: i.list(() => _readMusicListener(i)), cap: i.u32(), capAt: i.maybe(() => i.i64()), checked: i.maybe(() => i.i64()), bits: i.f64(), having: i.u32(), instructions: i.list(() => _readMusicInstruction(i)));
void _putMusicDistribution(Out o, MusicDistribution v) {
  o.list(v.listeners, (v) => _putMusicListener(o, v));
  o.u32(v.cap);
  o.maybe(v.capAt, (v) => o.i64(v));
  o.maybe(v.checked, (v) => o.i64(v));
  o.f64(v.bits);
  o.u32(v.having);
  o.list(v.instructions, (v) => _putMusicInstruction(o, v));
}

typedef MusicDrop = ({
  int at,
  int count,
});
MusicDrop _readMusicDrop(In i) => (at: i.i64(), count: i.i64());
void _putMusicDrop(Out o, MusicDrop v) {
  o.i64(v.at);
  o.i64(v.count);
}

typedef MusicHeader = ({
  int at,
  int frames,
  bool flac,
});
MusicHeader _readMusicHeader(In i) => (at: i.i64(), frames: i.u32(), flac: i.flag());

typedef MusicInstruction = ({
  String id,
  String action,
  String? why,
});
MusicInstruction _readMusicInstruction(In i) => (id: i.text(), action: i.text(), why: i.maybe(() => i.text()));
void _putMusicInstruction(Out o, MusicInstruction v) {
  o.text(v.id);
  o.text(v.action);
  o.maybe(v.why, (v) => o.text(v));
}

typedef MusicListener = ({
  String id,
  bool wants,
  bool room,
  bool sent,
  bool open,
  bool full,
  bool relayed,
  int bytes,
  int dropped,
  int breaks,
  List<MusicDrop> drops,
  int since,
  int? until,
  int? relaySince,
});
MusicListener _readMusicListener(In i) => (id: i.text(), wants: i.flag(), room: i.flag(), sent: i.flag(), open: i.flag(), full: i.flag(), relayed: i.flag(), bytes: i.i64(), dropped: i.i64(), breaks: i.u32(), drops: i.list(() => _readMusicDrop(i)), since: i.i64(), until: i.maybe(() => i.i64()), relaySince: i.maybe(() => i.i64()));
void _putMusicListener(Out o, MusicListener v) {
  o.text(v.id);
  o.flag(v.wants);
  o.flag(v.room);
  o.flag(v.sent);
  o.flag(v.open);
  o.flag(v.full);
  o.flag(v.relayed);
  o.i64(v.bytes);
  o.i64(v.dropped);
  o.u32(v.breaks);
  o.list(v.drops, (v) => _putMusicDrop(o, v));
  o.i64(v.since);
  o.maybe(v.until, (v) => o.i64(v));
  o.maybe(v.relaySince, (v) => o.i64(v));
}

typedef MusicReport = ({
  String id,
  bool open,
  int bytes,
  int dropped,
  bool? relay,
});
void _putMusicReport(Out o, MusicReport v) {
  o.text(v.id);
  o.flag(v.open);
  o.i64(v.bytes);
  o.i64(v.dropped);
  o.maybe(v.relay, (v) => o.flag(v));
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

typedef NameHolder = ({
  String id,
  Uint8List key,
  /// In seconds.
  int? since,
});
NameHolder _readNameHolder(In i) => (id: i.text(), key: i.bytes(), since: i.maybe(() => i.i64()));

/// Why a name is not as it was.
enum NameKind { friend, none, changed, old, contradicts, told }

/// How the relay's word on a name stands beside the chain's.
enum NameStands { same, notThere, moving, differs, unknown }

/// What an identity's key is to sign about a name, and when that runs out, in seconds.
typedef NameWords = ({
  Uint8List words,
  int until,
});
NameWords _readNameWords(In i) => (words: i.bytes(), until: i.i64());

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

/// An envelope that came, and the way it did.
typedef NetCame = ({
  String from,
  String route,
  /// Which of the sender's devices it is from, where the relay says.
  String? device,
  /// Where it is from on a route that has addresses of its own, as a phone number.
  String? address,
  /// The connection of the route's it came on, by the number `route_came` gave; 0 where it said none.
  int line,
  /// As JSON.
  Uint8List envelope,
});
NetCame _readNetCame(In i) => (from: i.text(), route: i.text(), device: i.maybe(() => i.text()), address: i.maybe(() => i.text()), line: i.u32(), envelope: i.bytes());

/// Another device of the account's, which offered a key to seal with.
typedef NetDevice = ({
  String device,
  /// When it made the key.
  int made,
  /// Whether it is set to use post-quantum packets.
  bool wantsPq,
});
NetDevice _readNetDevice(In i) => (device: i.text(), made: i.i64(), wantsPq: i.flag());

/// What is sealed with for someone; none where no key of theirs is held any more.
typedef NetKey = ({
  String who,
  Uint8List? key,
});
void _putNetKey(Out o, NetKey v) {
  o.text(v.who);
  o.maybe(v.key, (v) => o.bytes(v));
}

/// An envelope that is to go to someone.
typedef NetSend = ({
  /// What `net_sent` says it became is said under this number; under 0 nothing is.
  int number,
  String to,
  /// What it is sealed with, where that is known.
  Uint8List? key,
  /// As JSON.
  Uint8List envelope,
  bool sealed,
  /// Whether it may go by a route that costs something.
  bool metered,
  /// It goes on by the next route even where one keeps it for them.
  bool urgent,
  /// Only by these routes.
  List<String>? only,
  /// By a route of connections only where one is open: nothing is dialled.
  bool linksOnly,
  /// Nobody wrote it, though its kind doesn't say so.
  bool quiet,
  /// The route, and which of its connections, that brought what it answers. It goes back by that.
  String? answers,
  int line,
});
void _putNetSend(Out o, NetSend v) {
  o.u32(v.number);
  o.text(v.to);
  o.maybe(v.key, (v) => o.bytes(v));
  o.bytes(v.envelope);
  o.flag(v.sealed);
  o.flag(v.metered);
  o.flag(v.urgent);
  o.maybe(v.only, (v) => o.list(v, (v) => o.text(v)));
  o.flag(v.linksOnly);
  o.flag(v.quiet);
  o.maybe(v.answers, (v) => o.text(v));
  o.u32(v.line);
}

typedef NetTry = ({
  /// Empty where it came to no route.
  String route,
  /// Why the route did not take it; none where it did.
  NotSent? why,
  /// The route's own words for that, with `Failed`.
  String said,
});
NetTry _readNetTry(In i) => (route: i.text(), why: i.maybe(() => NotSent.values[i.u8()]), said: i.text());

/// What became of an envelope.
typedef NetWent = ({
  /// The route that took it first; none where none did.
  String? via,
  /// It is kept for them there, and was not handed to them.
  bool held,
  bool acked,
  List<NetTry> tried,
});
NetWent _readNetWent(In i) => (via: i.maybe(() => i.text()), held: i.flag(), acked: i.flag(), tried: i.list(() => _readNetTry(i)));

typedef NetworkChoices = ({
  bool on,
  String hub,
  List<String> off,
  bool direct,
  bool lan,
  bool pq,
  bool helpersOnly,
});
NetworkChoices _readNetworkChoices(In i) => (on: i.flag(), hub: i.text(), off: i.list(() => i.text()), direct: i.flag(), lan: i.flag(), pq: i.flag(), helpersOnly: i.flag());

typedef NetworkHere = ({
  String id,
  NetworkState state,
  bool on,
  NetworkOff off,
  /// Whether this build has it, or can fetch what it runs on.
  bool canConnect,
  /// Whether it asks for a passcode besides its cookies.
  bool passcode,
  /// The sign-in it holds, a JSON object.
  String? held,
});
void _putNetworkHere(Out o, NetworkHere v) {
  o.text(v.id);
  o.u8(v.state.index);
  o.flag(v.on);
  o.u8(v.off.index);
  o.flag(v.canConnect);
  o.flag(v.passcode);
  o.maybe(v.held, (v) => o.text(v));
}

/// Whether a network is switched off on this device.
enum NetworkOff { no, settled, byHand }

enum NetworkState { unavailable, signedOut, signingIn, ready }

/// How the networks stand on this device.
typedef NetworksHere = ({
  /// Whether this is a phone, which signs in by itself.
  bool phone,
  /// Whether this is a computer that follows a phone.
  bool follows,
  String name,
  bool told,
  List<NetworkHere> networks,
});
void _putNetworksHere(Out o, NetworksHere v) {
  o.flag(v.phone);
  o.flag(v.follows);
  o.text(v.name);
  o.flag(v.told);
  o.list(v.networks, (v) => _putNetworkHere(o, v));
}

typedef NewCircle = ({
  String name,
  /// One of the circles' colours; none for one by its seed.
  String? hue,
  String icon,
  String? picture,
  /// None for those every circle begins with.
  List<NewCircleSpace>? spaces,
  /// All else its record is to say, as a JSON object.
  String rest,
});
void _putNewCircle(Out o, NewCircle v) {
  o.text(v.name);
  o.maybe(v.hue, (v) => o.text(v));
  o.text(v.icon);
  o.maybe(v.picture, (v) => o.text(v));
  o.maybe(v.spaces, (v) => o.list(v, (v) => _putNewCircleSpace(o, v)));
  o.text(v.rest);
}

typedef NewCircleRole = ({
  String id,
  String name,
  String hue,
  /// Bits, each by its place in `CircleRight`.
  int rights,
});
void _putNewCircleRole(Out o, NewCircleRole v) {
  o.text(v.id);
  o.text(v.name);
  o.text(v.hue);
  o.u32(v.rights);
}

typedef NewCircleSpace = ({
  /// None for a fresh one.
  String? seed,
  String name,
  SpaceKind kind,
  String? grouping,
  /// All else that is said of it, as a JSON object.
  String rest,
});
void _putNewCircleSpace(Out o, NewCircleSpace v) {
  o.maybe(v.seed, (v) => o.text(v));
  o.text(v.name);
  o.u8(v.kind.index);
  o.maybe(v.grouping, (v) => o.text(v));
  o.text(v.rest);
}

/// So many new devices of a friend's were heard from at about the same time.
typedef NewDevices = ({
  int at,
  int count,
});
NewDevices _readNewDevices(In i) => (at: i.i64(), count: i.i64());

/// Why something a person did was not done.
enum No { chooseName, notAnAddress, unlinked, nobody, elsewhere, notPassedOn, oldVersion, otherKey, you, notTheirs, unknown, busy, cannotCheck, trouble, notHere, onlyFriends, notSigned, gone, question, settings }

/// Why a friend can't be called.
enum NoCall { unreachable, otherRelay }

/// Why a message does not go, or did not.
enum NoWay { empty, nobody, unverified, closed, fromPhone, filesFromPhone, noFiles, notAFriend, noRoute, refused, captionLeft }

/// Why something did not go.
enum NotSent { noRoute, directOff, directLong, directDenied, directUnknown, directUnreached, directClosed, startedOver, ownStartedOver, noKey, notConnected, silent, lost, full, far, refused, noHome, busy, notTaken, failed, notThere, noOwnRoom, notKept }

typedef NoteDelivery = ({
  NoteOutbox outbox,
  NoteWaiting? send,
  int? retry,
});
NoteDelivery _readNoteDelivery(In i) => (outbox: _readNoteOutbox(i), send: i.maybe(() => _readNoteWaiting(i)), retry: i.maybe(() => i.i64()));

typedef NoteEdit = ({
  NoteView note,
  String? tell,
  String? answer,
  bool ask,
});
NoteEdit _readNoteEdit(In i) => (note: _readNoteView(i), tell: i.maybe(() => i.text()), answer: i.maybe(() => i.text()), ask: i.flag());

typedef NoteGreeting = ({
  String device,
  String? head,
  int at,
});
NoteGreeting _readNoteGreeting(In i) => (device: i.text(), head: i.maybe(() => i.text()), at: i.i64());
void _putNoteGreeting(Out o, NoteGreeting v) {
  o.text(v.device);
  o.maybe(v.head, (v) => o.text(v));
  o.i64(v.at);
}

typedef NoteImport = ({
  String? text,
  String? id,
  int? folded,
});
NoteImport _readNoteImport(In i) => (text: i.maybe(() => i.text()), id: i.maybe(() => i.text()), folded: i.maybe(() => i.i64()));

typedef NoteMessage = ({
  String body,
  int at,
});
void _putNoteMessage(Out o, NoteMessage v) {
  o.text(v.body);
  o.i64(v.at);
}

typedef NoteOpened = ({
  NoteView note,
  int? folded,
  NoteOutbox outbox,
});
NoteOpened _readNoteOpened(In i) => (note: _readNoteView(i), folded: i.maybe(() => i.i64()), outbox: _readNoteOutbox(i));

typedef NoteOutbox = ({
  List<NoteWaiting> waiting,
  int next,
  int? sending,
  int failed,
});
NoteOutbox _readNoteOutbox(In i) => (waiting: i.list(() => _readNoteWaiting(i)), next: i.i64(), sending: i.maybe(() => i.i64()), failed: i.u32());
void _putNoteOutbox(Out o, NoteOutbox v) {
  o.list(v.waiting, (v) => _putNoteWaiting(o, v));
  o.i64(v.next);
  o.maybe(v.sending, (v) => o.i64(v));
  o.u32(v.failed);
}

typedef NoteRequest = ({
  NoteRequests requests,
  String? send,
  int? after,
});
NoteRequest _readNoteRequest(In i) => (requests: _readNoteRequests(i), send: i.maybe(() => i.text()), after: i.maybe(() => i.i64()));

typedef NoteRequests = ({
  int? asked,
  int failed,
  List<NoteGreeting> greeted,
  bool waiting,
});
NoteRequests _readNoteRequests(In i) => (asked: i.maybe(() => i.i64()), failed: i.u32(), greeted: i.list(() => _readNoteGreeting(i)), waiting: i.flag());
void _putNoteRequests(Out o, NoteRequests v) {
  o.maybe(v.asked, (v) => o.i64(v));
  o.u32(v.failed);
  o.list(v.greeted, (v) => _putNoteGreeting(o, v));
  o.flag(v.waiting);
}

typedef NoteView = ({
  String? head,
  String text,
  String history,
});
NoteView _readNoteView(In i) => (head: i.maybe(() => i.text()), text: i.text(), history: i.text());

typedef NoteWaiting = ({
  int number,
  String body,
});
NoteWaiting _readNoteWaiting(In i) => (number: i.i64(), body: i.text());
void _putNoteWaiting(Out o, NoteWaiting v) {
  o.i64(v.number);
  o.text(v.body);
}

typedef NumberPeer = ({
  String? id,
  String state,
  String friend,
});
void _putNumberPeer(Out o, NumberPeer v) {
  o.maybe(v.id, (v) => o.text(v));
  o.text(v.state);
  o.text(v.friend);
}

/// One of Uplink's own relays, as a face shows it. The first is the one that keeps the rooms, the files and the names of
/// them all.
typedef OfficialIs = ({
  /// The airport's.
  String code,
  String city,
  /// By its two letters.
  String country,
  double lat,
  double lon,
  String hub,
  /// Where it says how it stands with the others.
  String mesh,
});
OfficialIs _readOfficialIs(In i) => (code: i.text(), city: i.text(), country: i.text(), lat: i.f64(), lon: i.f64(), hub: i.text(), mesh: i.text());

/// What the relay says of the account's Stardust on the chain, where the chain alone says who has what.
typedef OnChain = ({
  int chain,
  String token,
  /// The account's wallet, in small letters.
  String? wallet,
  int balance,
  /// On its way to the wallet, and on its way out of it.
  int coming,
  int spending,
  /// Kept by the relay until there is a wallet.
  int locked,
  /// What was earned and comes later.
  List<Earned> held,
});
OnChain _readOnChain(In i) => (chain: i.i64(), token: i.text(), wallet: i.maybe(() => i.text()), balance: i.i64(), coming: i.i64(), spending: i.i64(), locked: i.i64(), held: i.list(() => _readEarned(i)));
void _putOnChain(Out o, OnChain v) {
  o.i64(v.chain);
  o.text(v.token);
  o.maybe(v.wallet, (v) => o.text(v));
  o.i64(v.balance);
  o.i64(v.coming);
  o.i64(v.spending);
  o.i64(v.locked);
  o.list(v.held, (v) => _putEarned(o, v));
}

/// Where the app is while it is on a circle's relays.
typedef OnCircle = ({
  String circle,
  String name,
  /// The relay of Uplink's it left, the one it is on, and the one that is reached over; that is empty where none is.
  String from,
  String to,
  String via,
});
OnCircle _readOnCircle(In i) => (circle: i.text(), name: i.text(), from: i.text(), to: i.text(), via: i.text());

typedef OnionName = ({
  String host,
  String address,
});
OnionName _readOnionName(In i) => (host: i.text(), address: i.text());

/// What an open chat shows.
typedef OpenNews = ({
  /// Whether this is all of it, and not only what changed.
  bool whole,
  /// There are older messages than these.
  bool older,
  /// The newest first.
  List<OpenRow> rows,
  /// The rows that are gone. One that is in `rows` too is there again.
  List<String> gone,
  /// The messages that are no longer on their way: they were sent, or nothing was heard of them.
  List<String> settled,
  /// The row that just came, whose bubble comes with its effect.
  String? fresh,
  List<Playing> play,
});
OpenNews _readOpenNews(In i) => (whole: i.flag(), older: i.flag(), rows: i.list(() => _readOpenRow(i)), gone: i.list(() => i.text()), settled: i.list(() => i.text()), fresh: i.maybe(() => i.text()), play: i.list(() => _readPlaying(i)));

/// A row of an open chat.
typedef OpenRow = ({
  /// How many are newer.
  int index,
  /// What the row is known by: it stays that of the message on its way when that was sent.
  String key,
  /// The message in it, and all of it where the core has it.
  String message,
  ChatRow? own,
  RowLook look,
});
OpenRow _readOpenRow(In i) => (index: i.u32(), key: i.text(), message: i.text(), own: i.maybe(() => _readChatRow(i)), look: _readRowLook(i));

/// What a model makes of a held message.
enum Opinion { fine, breaks, unsure }

/// What can be seen of a packet without opening it.
typedef Outside = ({
  /// The key made for it, which no other packet has.
  Uint8List once,
  bool postQuantum,
  List<Entry> entries,
});
Outside _readOutside(In i) => (once: i.bytes(), postQuantum: i.flag(), entries: i.list(() => _readEntry(i)));

/// Another device of the account, by the name its relay knows it by, and when it was last heard in the room.
typedef OwnDevice = ({
  String device,
  int at,
});
OwnDevice _readOwnDevice(In i) => (device: i.text(), at: i.i64());

/// Whom the room has something for.
enum OwnHow { kept, live }

/// How long things are given, in milliseconds.
typedef OwnPace = ({
  /// For the room to say that it keeps something, and for the relay to answer the join on a new connection.
  int kept,
  int join,
  /// Between two times this device says that it is here, and before it says so again to a device it had not heard of or
  /// where the room did not keep it.
  int hello,
  int again,
});
void _putOwnPace(Out o, OwnPace v) {
  o.i64(v.kept);
  o.i64(v.join);
  o.i64(v.hello);
  o.i64(v.again);
}

/// A relay the person runs.
typedef OwnRelay = ({
  String relay,
  /// The address of the hub it is reached by.
  String hub,
  String? direct,
  int disk,
  int up,
  int down,
});
void _putOwnRelay(Out o, OwnRelay v) {
  o.text(v.relay);
  o.text(v.hub);
  o.maybe(v.direct, (v) => o.text(v));
  o.i64(v.disk);
  o.i64(v.up);
  o.i64(v.down);
}

typedef OwnRoomNow = ({
  /// The room's name; empty where there is none.
  String room,
  bool joined,
  /// The room is still handing over what it kept for this device, or that is not taken in yet.
  bool handing,
  /// The one heard last comes last.
  List<OwnDevice> heard,
});
OwnRoomNow _readOwnRoomNow(In i) => (room: i.text(), joined: i.flag(), handing: i.flag(), heard: i.list(() => _readOwnDevice(i)));

/// An envelope for the account's other devices.
typedef OwnSend = ({
  /// `net_sent` says under this number what became of it.
  int number,
  /// What the account's devices share.
  Uint8List key,
  /// As JSON.
  Uint8List envelope,
  /// By the relay, and not straight to a device there is a connection to.
  bool relayOnly,
  /// By the room too; none where the relay is enough.
  OwnHow? room,
  /// By the room alone: it is for devices on other relays, or answers one that is there.
  bool roomOnly,
});
void _putOwnSend(Out o, OwnSend v) {
  o.u32(v.number);
  o.bytes(v.key);
  o.bytes(v.envelope);
  o.flag(v.relayOnly);
  o.maybe(v.room, (v) => o.u8(v.index));
  o.flag(v.roomOnly);
}

/// When the person last changed the words of their profile that are kept with the account: 0 for never.
typedef OwnWordsAt = ({
  int words,
  int callSign,
});
void _putOwnWordsAt(Out o, OwnWordsAt v) {
  o.i64(v.words);
  o.i64(v.callSign);
}

typedef PackCopy = ({
  String id,
  String version,
  Uint8List? package,
  String approval,
  String listing,
  int changed,
});
void _putPackCopy(Out o, PackCopy v) {
  o.text(v.id);
  o.text(v.version);
  o.maybe(v.package, (v) => o.bytes(v));
  o.text(v.approval);
  o.text(v.listing);
  o.i64(v.changed);
}

/// A pack's recent cost, in microseconds.
typedef PackCost = ({
  int? second,
  int spent,
  int texts,
  bool struck,
  List<int> strikes,
  bool again,
  bool pause,
});
PackCost _readPackCost(In i) => (second: i.maybe(() => i.i64()), spent: i.i64(), texts: i.i64(), struck: i.flag(), strikes: i.i64s(), again: i.flag(), pause: i.flag());
void _putPackCost(Out o, PackCost v) {
  o.maybe(v.second, (v) => o.i64(v));
  o.i64(v.spent);
  o.i64(v.texts);
  o.flag(v.struck);
  o.i64s(v.strikes);
  o.flag(v.again);
  o.flag(v.pause);
}

typedef PackDraft = ({
  String id,
  String source,
  int since,
  String? sha256,
  String? runs,
  List<String>? agreed,
  bool consent,
  bool running,
  bool paused,
  String? problem,
});
PackDraft _readPackDraft(In i) => (id: i.text(), source: i.text(), since: i.i64(), sha256: i.maybe(() => i.text()), runs: i.maybe(() => i.text()), agreed: i.maybe(() => i.list(() => i.text())), consent: i.flag(), running: i.flag(), paused: i.flag(), problem: i.maybe(() => i.text()));

typedef PackField = ({
  String name,
  String value,
});
PackField _readPackField(In i) => (name: i.text(), value: i.text());
void _putPackField(Out o, PackField v) {
  o.text(v.name);
  o.text(v.value);
}

typedef PackFile = ({
  String path,
  Uint8List bytes,
});
PackFile _readPackFile(In i) => (path: i.text(), bytes: i.bytes());

typedef PackLook = ({
  String section,
  String? value,
  String? caption,
  String? face,
  int? color,
  PackOffer? end,
  PackOffer? word,
  PackOffer? tap,
});
PackLook _readPackLook(In i) => (section: i.text(), value: i.maybe(() => i.text()), caption: i.maybe(() => i.text()), face: i.maybe(() => i.text()), color: i.maybe(() => i.u32()), end: i.maybe(() => _readPackOffer(i)), word: i.maybe(() => _readPackOffer(i)), tap: i.maybe(() => _readPackOffer(i)));

typedef PackOffer = ({
  String action,
  String? copies,
});
PackOffer _readPackOffer(In i) => (action: i.text(), copies: i.maybe(() => i.text()));
void _putPackOffer(Out o, PackOffer v) {
  o.text(v.action);
  o.maybe(v.copies, (v) => o.text(v));
}

typedef PackPage = ({
  List<PackField> kept,
  List<PackField> lines,
  List<String> previews,
  String? copy,
});
PackPage _readPackPage(In i) => (kept: i.list(() => _readPackField(i)), lines: i.list(() => _readPackField(i)), previews: i.list(() => i.text()), copy: i.maybe(() => i.text()));

/// An already classified text, for a particular menu or row.
typedef PackPlace = ({
  List<PackTag> tags,
  String? menu,
  String? place,
});
void _putPackPlace(Out o, PackPlace v) {
  o.list(v.tags, (v) => _putPackTag(o, v));
  o.maybe(v.menu, (v) => o.text(v));
  o.maybe(v.place, (v) => o.text(v));
}

typedef PackPlayer = ({
  String title,
  String artist,
  bool playing,
  bool live,
  int waiting,
});
void _putPackPlayer(Out o, PackPlayer v) {
  o.text(v.title);
  o.text(v.artist);
  o.flag(v.playing);
  o.flag(v.live);
  o.i64(v.waiting);
}

typedef PackPress = ({
  PackVerb verb,
  String value,
  String? say,
});
PackPress _readPackPress(In i) => (verb: PackVerb.values[i.u8()], value: i.text(), say: i.maybe(() => i.text()));

typedef PackRecent = ({
  int? said,
  List<int> copied,
});
PackRecent _readPackRecent(In i) => (said: i.maybe(() => i.i64()), copied: i.i64s());
void _putPackRecent(Out o, PackRecent v) {
  o.maybe(v.said, (v) => o.i64(v));
  o.i64s(v.copied);
}

typedef PackResult = ({
  bool seen,
  List<PackTag> tags,
  List<String> sections,
  String? card,
  List<PackOffer> offers,
  List<PackLook> rows,
  bool read,
  bool mute,
});
PackResult _readPackResult(In i) => (seen: i.flag(), tags: i.list(() => _readPackTag(i)), sections: i.list(() => i.text()), card: i.maybe(() => i.text()), offers: i.list(() => _readPackOffer(i)), rows: i.list(() => _readPackLook(i)), read: i.flag(), mute: i.flag());

typedef PackSource = ({
  String id,
  Uint8List package,
  String source,
  int changed,
  List<String>? shown,
});
void _putPackSource(Out o, PackSource v) {
  o.text(v.id);
  o.bytes(v.package);
  o.text(v.source);
  o.i64(v.changed);
  o.maybe(v.shown, (v) => o.list(v, (v) => o.text(v)));
}

typedef PackStart = ({
  String app,
  bool phone,
  bool store,
  bool drafts,
  bool services,
  bool developer,
  List<String> keys,
  List<String> team,
  String revoked,
  String unverified,
  String floor,
  String paused,
  List<PackCopy> copies,
  List<PackSource> sources,
});
void _putPackStart(Out o, PackStart v) {
  o.text(v.app);
  o.flag(v.phone);
  o.flag(v.store);
  o.flag(v.drafts);
  o.flag(v.services);
  o.flag(v.developer);
  o.list(v.keys, (v) => o.text(v));
  o.list(v.team, (v) => o.text(v));
  o.text(v.revoked);
  o.text(v.unverified);
  o.text(v.floor);
  o.text(v.paused);
  o.list(v.copies, (v) => _putPackCopy(o, v));
  o.list(v.sources, (v) => _putPackSource(o, v));
}

typedef PackStored = ({
  String id,
  String version,
  String sha256,
  int since,
  String? approval,
  String listing,
  String? developer,
  bool readable,
  bool running,
  bool paused,
  String? problem,
});
PackStored _readPackStored(In i) => (id: i.text(), version: i.text(), sha256: i.text(), since: i.i64(), approval: i.maybe(() => i.text()), listing: i.text(), developer: i.maybe(() => i.text()), readable: i.flag(), running: i.flag(), paused: i.flag(), problem: i.maybe(() => i.text()));

typedef PackTag = ({
  String name,
  String? detail,
});
PackTag _readPackTag(In i) => (name: i.text(), detail: i.maybe(() => i.text()));
void _putPackTag(Out o, PackTag v) {
  o.text(v.name);
  o.maybe(v.detail, (v) => o.text(v));
}

typedef PackText = ({
  int thread,
  List<String> senders,
  String text,
  bool contact,
  bool contacts,
  bool? own,
  bool group,
  bool encrypted,
  String? network,
  bool waiting,
});
void _putPackText(Out o, PackText v) {
  o.i64(v.thread);
  o.list(v.senders, (v) => o.text(v));
  o.text(v.text);
  o.flag(v.contact);
  o.flag(v.contacts);
  o.maybe(v.own, (v) => o.flag(v));
  o.flag(v.group);
  o.flag(v.encrypted);
  o.maybe(v.network, (v) => o.text(v));
  o.flag(v.waiting);
}

enum PackVerb { say, copy, write, read, move, link }

typedef PackWanted = ({
  Uint8List package,
  String approval,
  int? listedAt,
  bool on,
  String? agreed,
  String? replaces,
  String floor,
});
void _putPackWanted(Out o, PackWanted v) {
  o.bytes(v.package);
  o.text(v.approval);
  o.maybe(v.listedAt, (v) => o.i64(v));
  o.flag(v.on);
  o.maybe(v.agreed, (v) => o.text(v));
  o.maybe(v.replaces, (v) => o.text(v));
  o.text(v.floor);
}

typedef PackWrite = ({
  String? problem,
  List<PackFile> files,
  String? undo,
});
PackWrite _readPackWrite(In i) => (problem: i.maybe(() => i.text()), files: i.list(() => _readPackFile(i)), undo: i.maybe(() => i.text()));

typedef PacksShown = ({
  bool reset,
  List<PackStored> store,
  List<PackDraft> drafts,
  List<String> revoked,
  List<String> retired,
  int signatures,
  List<String> updates,
  List<String> changed,
});
PacksShown _readPacksShown(In i) => (reset: i.flag(), store: i.list(() => _readPackStored(i)), drafts: i.list(() => _readPackDraft(i)), revoked: i.list(() => i.text()), retired: i.list(() => i.text()), signatures: i.u32(), updates: i.list(() => i.text()), changed: i.list(() => i.text()));

/// A tip that the relay says was paid.
typedef Paid = ({
  String id,
  String from,
  String to,
  int count,
  /// The hash of what it is for.
  String? of,
});
Paid _readPaid(In i) => (id: i.text(), from: i.text(), to: i.text(), count: i.i64(), of: i.maybe(() => i.text()));

/// Conversations by id. Use the dates for ordering, and drop rows in gone.
typedef PairList = ({
  List<String> rows,
  List<int> gone,
});
PairList _readPairList(In i) => (rows: i.list(() => i.text()), gone: i.i64s());

/// Which messages to ask for and whether to wait before showing what is here.
typedef PairRead = ({
  int limit,
  bool wait,
  bool window,
  int want,
});
PairRead _readPairRead(In i) => (limit: i.u32(), wait: i.flag(), window: i.flag(), want: i.u32());

/// Which part of the key store has to change before this line may continue.
enum PairSave { none, paired, hold, promote, link, forget }

typedef PairSlots = ({
  bool replacing,
  bool alternate,
  String account,
  String link,
  String oldAccount,
  String oldLink,
});
PairSlots _readPairSlots(In i) => (replacing: i.flag(), alternate: i.flag(), account: i.text(), link: i.text(), oldAccount: i.text(), oldLink: i.text());

/// The state of a single connection. The code is shown only while both sides are comparing it.
typedef PairState = ({
  String id,
  bool live,
  bool pairing,
  String code,
  String name,
  String mode,
  bool mine,
  bool theirs,
  PairSave save,
});
PairState _readPairState(In i) => (id: i.text(), live: i.flag(), pairing: i.flag(), code: i.text(), name: i.text(), mode: i.text(), mine: i.flag(), theirs: i.flag(), save: PairSave.values[i.u8()]);

/// Send the frames in order. A nonempty message is a ready, event, answer or request for the device.
typedef PairStep = ({
  List<Uint8List> frames,
  String? message,
  PairState? state,
  bool refused,
  List<int> timedOut,
  int? wake,
});
PairStep _readPairStep(In i) => (frames: i.list(() => i.bytes()), message: i.maybe(() => i.text()), state: i.maybe(() => _readPairState(i)), refused: i.flag(), timedOut: i.i64s(), wake: i.maybe(() => i.i64()));

typedef ParcelLink = ({
  String carrier,
  String url,
});
ParcelLink _readParcelLink(In i) => (carrier: i.text(), url: i.text());

/// What someone put in to post with, from one wallet.
typedef PassAccount = ({
  String pass,
  String id,
  String wallet,
  String deposited,
  String collected,
  /// When what is left may be taken back, in seconds; 0 until it was asked for.
  int leavingAt,
  int epoch,
  /// What is left to post with, by what this device knows was signed for.
  String left,
});
PassAccount _readPassAccount(In i) => (pass: i.text(), id: i.text(), wallet: i.text(), deposited: i.text(), collected: i.text(), leavingAt: i.i64(), epoch: i.i64(), left: i.text());
void _putPassAccount(Out o, PassAccount v) {
  o.text(v.pass);
  o.text(v.id);
  o.text(v.wallet);
  o.text(v.deposited);
  o.text(v.collected);
  o.i64(v.leavingAt);
  o.i64(v.epoch);
  o.text(v.left);
}

/// What of a deposit can be had back.
typedef PassBack = ({
  /// It wasn't asked for yet; or it is there now. Otherwise it comes in `days`.
  bool open,
  bool ready,
  String rest,
  int days,
});
PassBack _readPassBack(In i) => (open: i.flag(), ready: i.flag(), rest: i.text(), days: i.i64());

typedef PassNews = ({
  List<PassUntil> until,
  List<PassAccount> accounts,
  List<PassOnChain> terms,
  /// Whole for each circle in it.
  List<PassReceipts> receipts,
});
PassNews _readPassNews(In i) => (until: i.list(() => _readPassUntil(i)), accounts: i.list(() => _readPassAccount(i)), terms: i.list(() => _readPassOnChain(i)), receipts: i.list(() => _readPassReceipts(i)));

/// The terms on the chain, by which payments go.
typedef PassOnChain = ({
  String pass,
  String payee,
  String price,
  int days,
  String postPrice,
});
PassOnChain _readPassOnChain(In i) => (pass: i.text(), payee: i.text(), price: i.text(), days: i.i64(), postPrice: i.text());

/// The newest receipt of someone who posts, which the circle's payee may collect.
typedef PassReceipt = ({
  String id,
  String wallet,
  String total,
});
PassReceipt _readPassReceipt(In i) => (id: i.text(), wallet: i.text(), total: i.text());

typedef PassReceipts = ({
  String tag,
  List<PassReceipt> receipts,
});
PassReceipts _readPassReceipts(In i) => (tag: i.text(), receipts: i.list(() => _readPassReceipt(i)));

/// What a circle asks, as its owner signed it.
typedef PassTerms = ({
  /// By this it is known in [`PassNews`].
  String pass,
  String owner,
  String tag,
  int chain,
  String contract,
  /// For a time of so many days, or for good with none; as digits, `0` where being in it is free.
  String price,
  int days,
  String postPrice,
  /// This version can pay there.
  bool here,
});
PassTerms _readPassTerms(In i) => (pass: i.text(), owner: i.text(), tag: i.text(), chain: i.i64(), contract: i.text(), price: i.text(), days: i.i64(), postPrice: i.text(), here: i.flag());

/// Until when someone has paid, in seconds: 0 where they never did, -1 where it is for good.
typedef PassUntil = ({
  String pass,
  String id,
  int until,
});
PassUntil _readPassUntil(In i) => (pass: i.text(), id: i.text(), until: i.i64());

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

/// What the person is asked before the built-in wallet signs, read out of the very bytes that it signs.
typedef PaymentAsked = ({
  String coin,
  String to,
  String amount,
  /// As things are now, and at most.
  String fee,
  String mostFee,
  /// What the wallet has of the chain's own coin.
  String held,
  /// What a call to a contract does; empty for a plain transfer.
  String what,
});
PaymentAsked _readPaymentAsked(In i) => (coin: i.text(), to: i.text(), amount: i.text(), fee: i.text(), mostFee: i.text(), held: i.text(), what: i.text());

/// A payment as the person asks for it.
typedef PaymentOrder = ({
  String coin,
  String to,
  String amount,
  /// The chat that its card goes in; empty for none.
  String chat,
  String note,
  /// The request that it pays.
  String? request,
});
void _putPaymentOrder(Out o, PaymentOrder v) {
  o.text(v.coin);
  o.text(v.to);
  o.text(v.amount);
  o.text(v.chat);
  o.text(v.note);
  o.maybe(v.request, (v) => o.text(v));
}

/// What a chain says of a payment.
enum PaymentStands { unknown, awaited, there, confirmed, failed, unmatched, missing, replaced }

enum PeerStep { direct, relay, offer, answer, take, candidate, close }

typedef PendingSpaceLink = ({
  bool markChecked,
  bool checkClipboard,
  String? link,
});
PendingSpaceLink _readPendingSpaceLink(In i) => (markChecked: i.flag(), checkClipboard: i.flag(), link: i.maybe(() => i.text()));

typedef PersonLine = ({
  String id,
  String title,
  String said,
  bool mine,
  int at,
  int unread,
  String? picture,
  bool pinned,
  bool muted,
});
PersonLine _readPersonLine(In i) => (id: i.text(), title: i.text(), said: i.text(), mine: i.flag(), at: i.i64(), unread: i.u32(), picture: i.maybe(() => i.text()), pinned: i.flag(), muted: i.flag());
void _putPersonLine(Out o, PersonLine v) {
  o.text(v.id);
  o.text(v.title);
  o.text(v.said);
  o.flag(v.mine);
  o.i64(v.at);
  o.u32(v.unread);
  o.maybe(v.picture, (v) => o.text(v));
  o.flag(v.pinned);
  o.flag(v.muted);
}

typedef PersonalSpaces = ({
  List<CallChannel> own,
  List<String> gone,
  List<SpaceTime> came,
  List<SpaceTime> left,
  List<String> archived,
  List<String> silenced,
  List<SpaceVolume> volumes,
  List<SpaceTime> seen,
  List<SpaceTime> read,
  List<String> unread,
});
PersonalSpaces _readPersonalSpaces(In i) => (own: i.list(() => _readCallChannel(i)), gone: i.list(() => i.text()), came: i.list(() => _readSpaceTime(i)), left: i.list(() => _readSpaceTime(i)), archived: i.list(() => i.text()), silenced: i.list(() => i.text()), volumes: i.list(() => _readSpaceVolume(i)), seen: i.list(() => _readSpaceTime(i)), read: i.list(() => _readSpaceTime(i)), unread: i.list(() => i.text()));

/// Enough of a conversation to know its place in the phone's own list.
typedef PhoneLine = ({
  int id,
  int at,
  bool pinned,
});
void _putPhoneLine(Out o, PhoneLine v) {
  o.i64(v.id);
  o.i64(v.at);
  o.flag(v.pinned);
}

/// Insert these rows, in order, after removing both them and the rows that went away.
typedef PhonePage = ({
  List<int> gone,
  List<PhonePlace> put,
  int? floor,
});
PhonePage _readPhonePage(In i) => (gone: i.i64s(), put: i.list(() => _readPhonePlace(i)), floor: i.maybe(() => i.i64()));

typedef PhonePlace = ({
  int index,
  int from,
});
PhonePlace _readPhonePlace(In i) => (index: i.u32(), from: i.u32());

typedef PhoneReading = ({
  int first,
  int lot,
  int mostAlone,
  int soon,
  int afterRead,
  int latest,
  int slow,
});
PhoneReading _readPhoneReading(In i) => (first: i.u32(), lot: i.u32(), mostAlone: i.u32(), soon: i.u32(), afterRead: i.u32(), latest: i.u32(), slow: i.u32());

enum PictureAction { post, notify, tool, wait, fetch, show, ready, failed }

enum PictureKind { reaction, image, sticker }

/// Why there is no picture. The app has words for each.
enum PictureProblem { auth, access, limit, missing, invalid, refused, timeout, network }

typedef PictureReview = ({
  String? provider,
  String id,
  String version,
  String digest,
  bool icon,
  bool reviewed,
  bool paused,
  String? approvedId,
  String? approvedVersion,
  String? approvedDigest,
});
void _putPictureReview(Out o, PictureReview v) {
  o.maybe(v.provider, (v) => o.text(v));
  o.text(v.id);
  o.text(v.version);
  o.text(v.digest);
  o.flag(v.icon);
  o.flag(v.reviewed);
  o.flag(v.paused);
  o.maybe(v.approvedId, (v) => o.text(v));
  o.maybe(v.approvedVersion, (v) => o.text(v));
  o.maybe(v.approvedDigest, (v) => o.text(v));
}

/// What a checked plugin says of its service.
typedef PictureService = ({
  String name,
  String? developer,
  String title,
  String endpoint,
  /// Where its pictures may be fetched from: this place, and those under it.
  String domain,
  String issuer,
  String codexClient,
  String clientId,
  String tool,
  List<String> statusTools,
});
void _putPictureService(Out o, PictureService v) {
  o.text(v.name);
  o.maybe(v.developer, (v) => o.text(v));
  o.text(v.title);
  o.text(v.endpoint);
  o.text(v.domain);
  o.text(v.issuer);
  o.text(v.codexClient);
  o.text(v.clientId);
  o.text(v.tool);
  o.list(v.statusTools, (v) => o.text(v));
}

typedef PictureStep = ({
  PictureAction action,
  PictureProblem? problem,
  /// For HTTP, the headers and the request. For Codex, the tool and arguments.
  List<String> headers,
  String text,
  int delay,
  Uint8List bytes,
});
PictureStep _readPictureStep(In i) => (action: PictureAction.values[i.u8()], problem: i.maybe(() => PictureProblem.values[i.u8()]), headers: i.list(() => i.text()), text: i.text(), delay: i.i64(), bytes: i.bytes());

typedef PinnedHelper = ({
  String name,
  HelperFilePin pin,
});
PinnedHelper _readPinnedHelper(In i) => (name: i.text(), pin: _readHelperFilePin(i));

/// A channel where the service has it.
typedef PlacedChannel = ({
  String id,
  String group,
  String groupName,
  int groupPosition,
  /// Among those of its group, with voice channels numbered apart from the rest.
  int position,
  String name,
  bool voice,
});
void _putPlacedChannel(Out o, PlacedChannel v) {
  o.text(v.id);
  o.text(v.group);
  o.text(v.groupName);
  o.i64(v.groupPosition);
  o.i64(v.position);
  o.text(v.name);
  o.flag(v.voice);
}

/// An effect to play over a chat, with the words it plays on.
typedef Playing = ({
  ScreenEffect effect,
  String words,
});
Playing _readPlaying(In i) => (effect: ScreenEffect.values[i.u8()], words: i.text());

typedef PluginAccess = ({
  String key,
  bool on,
  bool personal,
  bool granted,
  bool denied,
  bool added,
  PluginWrite enable,
  PluginWrite disable,
});
PluginAccess _readPluginAccess(In i) => (key: i.text(), on: i.flag(), personal: i.flag(), granted: i.flag(), denied: i.flag(), added: i.flag(), enable: PluginWrite.values[i.u8()], disable: PluginWrite.values[i.u8()]);

enum PluginArea { messages, safety, notifications, calls, presence, wallet, storage, developer, connections, optional }

enum PluginChange { builtIn, install, replace, remove }

/// A plugin that wants to be registered. A legacy entry has no SDK version.
typedef PluginEntry = ({
  String id,
  int? sdk,
  bool hasScope,
  bool server,
  List<String> sections,
});
void _putPluginEntry(Out o, PluginEntry v) {
  o.text(v.id);
  o.maybe(v.sdk, (v) => o.i32(v));
  o.flag(v.hasScope);
  o.flag(v.server);
  o.list(v.sections, (v) => o.text(v));
}

typedef PluginFiling = ({
  int thread,
  String section,
});
PluginFiling _readPluginFiling(In i) => (thread: i.i64(), section: i.text());

enum PluginGroup { organise, safety, messages, tools, networks }

typedef PluginHere = ({
  String id,
  bool on,
  /// A network that is signed in to.
  bool signedIn,
  /// A pack's.
  String? version,
  /// The person switched it by hand, or it is a pack or a network that is on.
  bool chosen,
});
void _putPluginHere(Out o, PluginHere v) {
  o.text(v.id);
  o.flag(v.on);
  o.flag(v.signedIn);
  o.maybe(v.version, (v) => o.text(v));
  o.flag(v.chosen);
}

typedef PluginPageRule = ({
  bool listed,
  bool shown,
});
PluginPageRule _readPluginPageRule(In i) => (listed: i.flag(), shown: i.flag());

/// The last thing the person said of a plugin, here or on another device.
typedef PluginSaid = ({
  String id,
  bool on,
  int at,
});
PluginSaid _readPluginSaid(In i) => (id: i.text(), on: i.flag(), at: i.i64());

typedef PluginShelves = ({
  List<int> every,
  List<int> added,
  List<int> stopped,
  List<int> store,
  List<int> dev,
  List<int> circles,
  List<int> featured,
  List<PluginGroup> groups,
  String? selected,
  List<int> found,
  List<int> personal,
  List<int> forCircles,
  List<int> submitted,
  List<int> picks,
  List<int> mine,
  List<int> discover,
});
PluginShelves _readPluginShelves(In i) => (every: i.u32s(), added: i.u32s(), stopped: i.u32s(), store: i.u32s(), dev: i.u32s(), circles: i.u32s(), featured: i.u32s(), groups: i.list(() => PluginGroup.values[i.u8()]), selected: i.maybe(() => i.text()), found: i.u32s(), personal: i.u32s(), forCircles: i.u32s(), submitted: i.u32s(), picks: i.u32s(), mine: i.u32s(), discover: i.u32s());

/// The device's current choices. An external switch, such as a network's, supplies its own state.
typedef PluginSwitch = ({
  String id,
  PluginArea area,
  bool device,
  bool circle,
  bool defaultOn,
  String? choice,
  bool? ownSwitch,
  bool effects,
  bool approved,
  bool callTool,
  bool music,
});
void _putPluginSwitch(Out o, PluginSwitch v) {
  o.text(v.id);
  o.u8(v.area.index);
  o.flag(v.device);
  o.flag(v.circle);
  o.flag(v.defaultOn);
  o.maybe(v.choice, (v) => o.text(v));
  o.maybe(v.ownSwitch, (v) => o.flag(v));
  o.flag(v.effects);
  o.flag(v.approved);
  o.flag(v.callTool);
  o.flag(v.music);
}

typedef PluginTextChoices = ({
  String id,
  bool on,
  List<Kept> own,
});
void _putPluginTextChoices(Out o, PluginTextChoices v) {
  o.text(v.id);
  o.flag(v.on);
  o.list(v.own, (v) => _putKept(o, v));
}

enum PluginWrite { refuse, preference, network }

typedef ProfileArrival = ({
  bool finished,
  bool received,
  String method,
  String? host,
  int? port,
  String path,
  List<String> states,
  List<String>? codes,
  bool refused,
});
void _putProfileArrival(Out o, ProfileArrival v) {
  o.flag(v.finished);
  o.flag(v.received);
  o.text(v.method);
  o.maybe(v.host, (v) => o.text(v));
  o.maybe(v.port, (v) => o.i64(v));
  o.text(v.path);
  o.list(v.states, (v) => o.text(v));
  o.maybe(v.codes, (v) => o.list(v, (v) => o.text(v)));
  o.flag(v.refused);
}

typedef ProfileAttempt = ({
  String state,
  String verifier,
  String query,
});
ProfileAttempt _readProfileAttempt(In i) => (state: i.text(), verifier: i.text(), query: i.text());

typedef ProfileBeat = ({
  int lag,
  bool stall,
  bool sample,
});
ProfileBeat _readProfileBeat(In i) => (lag: i.i64(), stall: i.flag(), sample: i.flag());

typedef ProfileInterval = ({
  int now,
  int accounted,
  bool active,
  int? cpu,
  int? before,
  int? during,
});
void _putProfileInterval(Out o, ProfileInterval v) {
  o.i64(v.now);
  o.i64(v.accounted);
  o.flag(v.active);
  o.maybe(v.cpu, (v) => o.i64(v));
  o.maybe(v.before, (v) => o.i64(v));
  o.maybe(v.during, (v) => o.i64(v));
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

typedef ProfileSummary = ({
  int elapsed,
  int? during,
});
ProfileSummary _readProfileSummary(In i) => (elapsed: i.i64(), during: i.maybe(() => i.i64()));

typedef ProfileWork = ({
  int ms,
  bool load,
  bool observed,
  bool switched,
  bool trial,
});
ProfileWork _readProfileWork(In i) => (ms: i.i64(), load: i.flag(), observed: i.flag(), switched: i.flag(), trial: i.flag());

/// A chat, or a message of one, that is put away or back, by its key: `text:` and the thread, or `space:` and the room, and
/// for a message `#` and its id behind that.
typedef PutAway = ({
  String key,
  /// Until when, or since when it is back.
  int at,
  /// The words of a message.
  String words,
});
PutAway _readPutAway(In i) => (key: i.text(), at: i.i64(), words: i.text());
void _putPutAway(Out o, PutAway v) {
  o.text(v.key);
  o.i64(v.at);
  o.text(v.words);
}

enum QuickOffer { code, track, event, map, call }

typedef RadioNode = ({
  String peer,
  int node,
});
RadioNode _readRadioNode(In i) => (peer: i.text(), node: i.u32());

typedef RadioNow = ({
  RadioState state,
  int? mine,
  List<RadioNode> heard,
});
RadioNow _readRadioNow(In i) => (state: RadioState.values[i.u8()], mine: i.maybe(() => i.u32()), heard: i.list(() => _readRadioNode(i)));

enum RadioPlug { ignore, attach, start, ready }

enum RadioState { off, connecting, up, unreachable, silent, restarted, lost, writeFailed }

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

/// A reaction on a message.
typedef Reaction = ({
  String emoji,
  /// Empty for the person's own, and `?` where nobody says whose it is.
  String by,
  int at,
  int count,
});
Reaction _readReaction(In i) => (emoji: i.text(), by: i.text(), at: i.i64(), count: i.u32());
void _putReaction(Out o, Reaction v) {
  o.text(v.emoji);
  o.text(v.by);
  o.i64(v.at);
  o.u32(v.count);
}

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

/// One thing found in a message.
typedef Reason = ({
  Kind kind,
  /// 0 to 4.
  int severity,
  /// The word with its middle letters hidden, or the phrase as it was read.
  String shown,
});
Reason _readReason(In i) => (kind: Kind.values[i.u8()], severity: i.u8(), shown: i.text());
void _putReason(Out o, Reason v) {
  o.u8(v.kind.index);
  o.u8(v.severity);
  o.text(v.shown);
}

typedef RecapBatch = ({
  int first,
  int last,
  /// How much of a message to show where it spans several requests, in UTF-16.
  int letters,
  String text,
  bool worth,
});
RecapBatch _readRecapBatch(In i) => (first: i.u32(), last: i.u32(), letters: i.u32(), text: i.text(), worth: i.flag());

typedef RecapCall = ({
  String id,
  String name,
  int at,
  int seconds,
  int? mark,
  List<RecapSpeech> lines,
});
void _putRecapCall(Out o, RecapCall v) {
  o.text(v.id);
  o.text(v.name);
  o.i64(v.at);
  o.i64(v.seconds);
  o.maybe(v.mark, (v) => o.i64(v));
  o.list(v.lines, (v) => _putRecapSpeech(o, v));
}

typedef RecapCard = ({
  String source,
  String network,
  String kind,
  String title,
  String place,
  bool known,
  bool pinned,
  String? photo,
  int at,
  String snippet,
  int unread,
  bool mentioned,
  int count,
  List<RecapEvent> lines,
  String opens,
  String? summary,
});
void _putRecapCard(Out o, RecapCard v) {
  o.text(v.source);
  o.text(v.network);
  o.text(v.kind);
  o.text(v.title);
  o.text(v.place);
  o.flag(v.known);
  o.flag(v.pinned);
  o.maybe(v.photo, (v) => o.text(v));
  o.i64(v.at);
  o.text(v.snippet);
  o.u32(v.unread);
  o.flag(v.mentioned);
  o.u32(v.count);
  o.list(v.lines, (v) => _putRecapEvent(o, v));
  o.text(v.opens);
  o.maybe(v.summary, (v) => o.text(v));
}

typedef RecapChanged = ({
  String topic,
  String version,
  String firstChat,
  String firstId,
  String lastChat,
  String lastId,
});
void _putRecapChanged(Out o, RecapChanged v) {
  o.text(v.topic);
  o.text(v.version);
  o.text(v.firstChat);
  o.text(v.firstId);
  o.text(v.lastChat);
  o.text(v.lastId);
}

typedef RecapChunk = ({
  int section,
  String text,
  bool worth,
});
RecapChunk _readRecapChunk(In i) => (section: i.u32(), text: i.text(), worth: i.flag());

/// Only what the device needs to set the next timer. Transcripts stay in the current page.
typedef RecapClock = ({
  int first,
  int last,
  int? wake,
  List<String> changed,
  List<String> due,
});
RecapClock _readRecapClock(In i) => (first: i.i64(), last: i.i64(), wake: i.maybe(() => i.i64()), changed: i.list(() => i.text()), due: i.list(() => i.text()));
void _putRecapClock(Out o, RecapClock v) {
  o.i64(v.first);
  o.i64(v.last);
  o.maybe(v.wake, (v) => o.i64(v));
  o.list(v.changed, (v) => o.text(v));
  o.list(v.due, (v) => o.text(v));
}

typedef RecapConfig = ({
  bool summaries,
  bool maps,
  bool shared,
  bool rests,
  String code,
  String language,
  String model,
  bool front,
});
void _putRecapConfig(Out o, RecapConfig v) {
  o.flag(v.summaries);
  o.flag(v.maps);
  o.flag(v.shared);
  o.flag(v.rests);
  o.text(v.code);
  o.text(v.language);
  o.text(v.model);
  o.flag(v.front);
}

typedef RecapDraft = ({
  String source,
  String? space,
  String text,
  String? chat,
  String? id,
});
void _putRecapDraft(Out o, RecapDraft v) {
  o.text(v.source);
  o.maybe(v.space, (v) => o.text(v));
  o.text(v.text);
  o.maybe(v.chat, (v) => o.text(v));
  o.maybe(v.id, (v) => o.text(v));
}

typedef RecapEvent = ({
  String? id,
  int at,
  bool mine,
  String who,
  String text,
  bool bare,
  bool tagged,
  String? reply,
  String? thread,
  List<RecapFile> files,
  String? room,
  String space,
});
void _putRecapEvent(Out o, RecapEvent v) {
  o.maybe(v.id, (v) => o.text(v));
  o.i64(v.at);
  o.flag(v.mine);
  o.text(v.who);
  o.text(v.text);
  o.flag(v.bare);
  o.flag(v.tagged);
  o.maybe(v.reply, (v) => o.text(v));
  o.maybe(v.thread, (v) => o.text(v));
  o.list(v.files, (v) => _putRecapFile(o, v));
  o.maybe(v.room, (v) => o.text(v));
  o.text(v.space);
}

typedef RecapExcerpt = ({
  int? first,
  int? last,
  int? reply,
});
RecapExcerpt _readRecapExcerpt(In i) => (first: i.maybe(() => i.u32()), last: i.maybe(() => i.u32()), reply: i.maybe(() => i.u32()));

typedef RecapFile = ({
  String kind,
  String name,
  bool drawn,
});
void _putRecapFile(Out o, RecapFile v) {
  o.text(v.kind);
  o.text(v.name);
  o.flag(v.drawn);
}

typedef RecapJob = ({
  int session,
  int ticket,
  String name,
  String kind,
  String text,
  String? instructions,
  String language,
  bool pressed,
});
RecapJob _readRecapJob(In i) => (session: i.u32(), ticket: i.i64(), name: i.text(), kind: i.text(), text: i.text(), instructions: i.maybe(() => i.text()), language: i.text(), pressed: i.flag());

typedef RecapLater = ({
  String id,
  String who,
  String text,
  int at,
});
void _putRecapLater(Out o, RecapLater v) {
  o.text(v.id);
  o.text(v.who);
  o.text(v.text);
  o.i64(v.at);
}

/// A message to put in a summary's words, and how many bytes there are for it after the name it is said under.
typedef RecapLine = ({
  String text,
  int room,
});
void _putRecapLine(Out o, RecapLine v) {
  o.text(v.text);
  o.u32(v.room);
}

typedef RecapMark = ({
  String id,
  int at,
  int day,
  String who,
  String name,
  bool mine,
  String text,
  bool event,
  bool hidden,
});
void _putRecapMark(Out o, RecapMark v) {
  o.text(v.id);
  o.i64(v.at);
  o.i32(v.day);
  o.text(v.who);
  o.text(v.name);
  o.flag(v.mine);
  o.text(v.text);
  o.flag(v.event);
  o.flag(v.hidden);
}

typedef RecapNetwork = ({
  String id,
  String name,
});
void _putRecapNetwork(Out o, RecapNetwork v) {
  o.text(v.id);
  o.text(v.name);
}

typedef RecapPerson = ({
  String address,
  String name,
});
void _putRecapPerson(Out o, RecapPerson v) {
  o.text(v.address);
  o.text(v.name);
}

/// A piece of one message: as many of its letters (UTF-16's, as Dart counts them), and how they read there, with
/// one space for every gap and none at its ends.
typedef RecapPiece = ({
  int letters,
  String text,
});
RecapPiece _readRecapPiece(In i) => (letters: i.u32(), text: i.text());

typedef RecapRange = ({
  int first,
  int end,
  int count,
  int group,
});
RecapRange _readRecapRange(In i) => (first: i.u32(), end: i.u32(), count: i.u32(), group: i.u32());
void _putRecapRange(Out o, RecapRange v) {
  o.u32(v.first);
  o.u32(v.end);
  o.u32(v.count);
  o.u32(v.group);
}

typedef RecapReminder = ({
  String chat,
  String message,
  int at,
});
void _putRecapReminder(Out o, RecapReminder v) {
  o.text(v.chat);
  o.text(v.message);
  o.i64(v.at);
}

typedef RecapRoom = ({
  String id,
  String name,
  List<String> people,
});
void _putRecapRoom(Out o, RecapRoom v) {
  o.text(v.id);
  o.text(v.name);
  o.list(v.people, (v) => o.text(v));
}

typedef RecapRow = ({
  String name,
  String kind,
  String? answer,
  bool received,
});
RecapRow _readRecapRow(In i) => (name: i.text(), kind: i.text(), answer: i.maybe(() => i.text()), received: i.flag());

typedef RecapRows = ({
  int session,
  bool reset,
  List<RecapRow> rows,
  String? working,
  int queued,
});
RecapRows _readRecapRows(In i) => (session: i.u32(), reset: i.flag(), rows: i.list(() => _readRecapRow(i)), working: i.maybe(() => i.text()), queued: i.u32());

typedef RecapSection = ({
  String text,
  bool worth,
});
RecapSection _readRecapSection(In i) => (text: i.text(), worth: i.flag());

typedef RecapSheet = ({
  String data,
  String actions,
});
RecapSheet _readRecapSheet(In i) => (data: i.text(), actions: i.text());

typedef RecapSource = ({
  String who,
  bool mine,
  String text,
});
void _putRecapSource(Out o, RecapSource v) {
  o.text(v.who);
  o.flag(v.mine);
  o.text(v.text);
}

typedef RecapSpace = ({
  String room,
  String name,
  int unread,
  String source,
  String place,
});
void _putRecapSpace(Out o, RecapSpace v) {
  o.text(v.room);
  o.text(v.name);
  o.u32(v.unread);
  o.text(v.source);
  o.text(v.place);
}

typedef RecapSpeech = ({
  int start,
  int end,
  String who,
  String text,
});
void _putRecapSpeech(Out o, RecapSpeech v) {
  o.i64(v.start);
  o.i64(v.end);
  o.text(v.who);
  o.text(v.text);
}

typedef RecapTask = ({
  int session,
  int id,
  String kind,
  String text,
  String why,
  bool refresh,
});
void _putRecapTask(Out o, RecapTask v) {
  o.u32(v.session);
  o.u32(v.id);
  o.text(v.kind);
  o.text(v.text);
  o.text(v.why);
  o.flag(v.refresh);
}

typedef ReceivedText = ({
  int at,
  String body,
  bool outgoing,
});
void _putReceivedText(Out o, ReceivedText v) {
  o.i64(v.at);
  o.text(v.body);
  o.flag(v.outgoing);
}

typedef RecentGroup = ({
  bool gone,
  List<String> members,
});
void _putRecentGroup(Out o, RecentGroup v) {
  o.flag(v.gone);
  o.list(v.members, (v) => o.text(v));
}

typedef RecentRoute = ({
  bool group,
  int index,
  String last,
  int at,
});
RecentRoute _readRecentRoute(In i) => (group: i.flag(), index: i.u32(), last: i.text(), at: i.i64());

typedef RecentRoutes = ({
  List<RecentRoute> rows,
  bool more,
});
RecentRoutes _readRecentRoutes(In i) => (rows: i.list(() => _readRecentRoute(i)), more: i.flag());

/// The parts of a record that the app keeps itself, as they are now.
typedef RecordHere = ({
  /// Which look at them this is.
  int look,
  /// The account signed in to; empty for none.
  String account,
  /// The one that was signed in to after another one was here.
  String after,
  /// Whether what was to be put there was.
  bool put,
  List<RecordPart> parts,
});
void _putRecordHere(Out o, RecordHere v) {
  o.u32(v.look);
  o.text(v.account);
  o.text(v.after);
  o.flag(v.put);
  o.list(v.parts, (v) => _putRecordPart(o, v));
}

/// All the lines a part is to have; one that is null was taken away.
typedef RecordLines = ({
  String id,
  String lines,
});
RecordLines _readRecordLines(In i) => (id: i.text(), lines: i.text());

typedef RecordPart = ({
  String id,
  bool ready,
  bool damaged,
  List<String> covers,
  /// A JSON object.
  String lines,
  /// Those of its lines that another device has, and not the person here.
  List<String> others,
});
void _putRecordPart(Out o, RecordPart v) {
  o.text(v.id);
  o.flag(v.ready);
  o.flag(v.damaged);
  o.list(v.covers, (v) => o.text(v));
  o.text(v.lines);
  o.list(v.others, (v) => o.text(v));
}

enum RecordStep { record, journal, more }

typedef RecordWrite = ({
  RecordStep step,
  String text,
});
RecordWrite _readRecordWrite(In i) => (step: RecordStep.values[i.u8()], text: i.text());

typedef RecordingControls = ({
  List<RecordingVoice> voices,
  int revision,
});
RecordingControls _readRecordingControls(In i) => (voices: i.list(() => _readRecordingVoice(i)), revision: i.i64());
void _putRecordingControls(Out o, RecordingControls v) {
  o.list(v.voices, (v) => _putRecordingVoice(o, v));
  o.i64(v.revision);
}

/// A mixer snapshot is owned by its recording. Independent previews never share state.
typedef RecordingVoice = ({
  String key,
  double fader,
  bool muted,
  bool solo,
  double gain,
  List<GainPoint> points,
});
RecordingVoice _readRecordingVoice(In i) => (key: i.text(), fader: i.f64(), muted: i.flag(), solo: i.flag(), gain: i.f64(), points: i.list(() => _readGainPoint(i)));
void _putRecordingVoice(Out o, RecordingVoice v) {
  o.text(v.key);
  o.f64(v.fader);
  o.flag(v.muted);
  o.flag(v.solo);
  o.f64(v.gain);
  o.list(v.points, (v) => _putGainPoint(o, v));
}

typedef RecoveredList = ({
  String live,
  String dead,
});
RecoveredList _readRecoveredList(In i) => (live: i.text(), dead: i.text());

typedef RecoveryCopied = ({
  String kept,
  bool done,
});
RecoveryCopied _readRecoveryCopied(In i) => (kept: i.text(), done: i.flag());

typedef RecoveryDrive = ({
  List<RecoveryFile> files,
  List<String> folders,
});
void _putRecoveryDrive(Out o, RecoveryDrive v) {
  o.list(v.files, (v) => _putRecoveryFile(o, v));
  o.list(v.folders, (v) => o.text(v));
}

typedef RecoveryFile = ({
  String id,
  String name,
  String? folder,
  int size,
});
void _putRecoveryFile(Out o, RecoveryFile v) {
  o.text(v.id);
  o.text(v.name);
  o.maybe(v.folder, (v) => o.text(v));
  o.i64(v.size);
}

typedef RecoveryFiles = ({
  List<String> folders,
  List<String> copy,
  List<String> delete,
});
RecoveryFiles _readRecoveryFiles(In i) => (folders: i.list(() => i.text()), copy: i.list(() => i.text()), delete: i.list(() => i.text()));

typedef RecoveryHere = ({
  String address,
  String device,
  String id,
});
void _putRecoveryHere(Out o, RecoveryHere v) {
  o.text(v.address);
  o.text(v.device);
  o.text(v.id);
}

typedef RecoveryTold = ({
  List<String> names,
  int told,
  int total,
});
void _putRecoveryTold(Out o, RecoveryTold v) {
  o.list(v.names, (v) => o.text(v));
  o.i64(v.told);
  o.i64(v.total);
}

/// Where a relay says it is.
typedef RelayAt = ({
  String city,
  double lat,
  double lon,
});
RelayAt _readRelayAt(In i) => (city: i.text(), lat: i.f64(), lon: i.f64());

/// The relay in use, by the address it was dialled at and what it says of itself.
typedef RelayInUse = ({
  String url,
  String? id,
  /// Its hub's own address, and the relay it waits at where it has none.
  String? own,
  String? via,
});
void _putRelayInUse(Out o, RelayInUse v) {
  o.text(v.url);
  o.maybe(v.id, (v) => o.text(v));
  o.maybe(v.own, (v) => o.text(v));
  o.maybe(v.via, (v) => o.text(v));
}

/// Who a relay is, as it says itself.
typedef RelayIs = ({
  /// Made from the key, as every name is.
  String id,
  Uint8List key,
  /// Its hub as other relays know it, and the one it stays linked to where it has no address of its own.
  String? url,
  String? via,
  /// It passes packets on to other relays, and asks them who someone is.
  bool talks,
});
RelayIs _readRelayIs(In i) => (id: i.text(), key: i.bytes(), url: i.maybe(() => i.text()), via: i.maybe(() => i.text()), talks: i.flag());

typedef RelayLinkIs = ({
  /// The code of the relay it is to.
  String to,
  bool up,
  int? ms,
});
RelayLinkIs _readRelayLinkIs(In i) => (to: i.text(), up: i.flag(), ms: i.maybe(() => i.i64()));

enum RelayMeasure { took, silent, unknown }

/// How one of Uplink's own relays took being measured.
typedef RelayMeasured = ({
  String hub,
  RelayMeasure how,
  /// How long it took, in milliseconds, and what it says at `/mesh`.
  int ms,
  String mesh,
});
void _putRelayMeasured(Out o, RelayMeasured v) {
  o.text(v.hub);
  o.u8(v.how.index);
  o.i64(v.ms);
  o.text(v.mesh);
}

/// What a relay said of itself when it was asked, or why it could not be.
typedef RelayMet = ({
  /// How long it took, in milliseconds.
  int took,
  RelayWhy? why,
  /// Why it was not reached, in the words of the way there.
  String? said,
  RelayIs? relay,
  RelayAt? place,
  /// It runs in someone's app.
  bool hosted,
  bool asksPass,
});
RelayMet _readRelayMet(In i) => (took: i.i64(), why: i.maybe(() => RelayWhy.values[i.u8()]), said: i.maybe(() => i.text()), relay: i.maybe(() => _readRelayIs(i)), place: i.maybe(() => _readRelayAt(i)), hosted: i.flag(), asksPass: i.flag());

enum RelayNotAdded { noAddress, official, tooMany, noAnswer }

typedef RelayOfCircle = ({
  /// Its key, which is its name.
  String name,
  /// `ghost-relay://<name>?via=…`: its `via` is one of Uplink's.
  String address,
  /// The account of whoever keeps it.
  String host,
  /// Their device on the direct network, where they let the circle reach them straight; empty otherwise.
  String direct,
});
void _putRelayOfCircle(Out o, RelayOfCircle v) {
  o.text(v.name);
  o.text(v.address);
  o.text(v.host);
  o.text(v.direct);
}

typedef RelayPeer = ({
  String relay,
  String label,
  String via,
});
RelayPeer _readRelayPeer(In i) => (relay: i.text(), label: i.text(), via: i.text());

/// What checking this relay over direct links showed.
typedef RelayRecord = ({
  String url,
  int checked,
  int devices,
  int matched,
  int madeUp,
  int restarts,
  List<LedgerWrong> wrong,
});
RelayRecord _readRelayRecord(In i) => (url: i.text(), checked: i.i64(), devices: i.u32(), matched: i.i64(), madeUp: i.i64(), restarts: i.i64(), wrong: i.list(() => _readLedgerWrong(i)));

/// How a relay stands, as it was last asked.
typedef RelayStands = ({
  /// Its hub's address.
  String hub,
  /// Whether it is known; what follows says nothing otherwise.
  bool known,
  bool up,
  int? ms,
  /// For Uplink's own, its links to the others.
  List<RelayLinkIs> links,
  /// For one that was added: whether it passes packets on to other relays, and where it says it is.
  bool talks,
  RelayAt? place,
});
RelayStands _readRelayStands(In i) => (hub: i.text(), known: i.flag(), up: i.flag(), ms: i.maybe(() => i.i64()), links: i.list(() => _readRelayLinkIs(i)), talks: i.flag(), place: i.maybe(() => _readRelayAt(i)));

/// Why the app moves to another relay by itself.
enum RelayUse { nearer, overHop, straight, back }

/// Why a talk with a relay came to nothing.
enum RelayWhy { unreached, noRelay, wrongRelay, full, refused, closed, silent, unknown }

/// What the relay said: a JSON object, or none and why not.
typedef RelayWords = ({
  String? said,
  /// The relay's own word for why.
  String code,
});
void _putRelayWords(Out o, RelayWords v) {
  o.maybe(v.said, (v) => o.text(v));
  o.text(v.code);
}

typedef RelaysNow = ({
  /// Those that changed.
  List<RelayStands> relays,
  /// All that the person added, by their hubs; none where that did not change.
  List<String>? added,
});
RelaysNow _readRelaysNow(In i) => (relays: i.list(() => _readRelayStands(i)), added: i.maybe(() => i.list(() => i.text())));

/// A circle with relays that its members keep for it.
typedef RelaysOfCircle = ({
  /// Its seed, and its name.
  String circle,
  String name,
  /// By grants that are signed and hold now.
  List<RelayOfCircle> relays,
});
void _putRelaysOfCircle(Out o, RelaysOfCircle v) {
  o.text(v.circle);
  o.text(v.name);
  o.list(v.relays, (v) => _putRelayOfCircle(o, v));
}

typedef RemoteCalls = ({
  List<RemoteDevice> devices,
  String? shown,
});
RemoteCalls _readRemoteCalls(In i) => (devices: i.list(() => _readRemoteDevice(i)), shown: i.maybe(() => i.text()));

/// What a device in a call can be asked to do.
enum RemoteCommand { mute, deafen, volume, leave }

typedef RemoteDevice = ({
  String device,
  String name,
  RemoteVoice call,
  int heard,
});
RemoteDevice _readRemoteDevice(In i) => (device: i.text(), name: i.text(), call: _readRemoteVoice(i), heard: i.i64());

typedef RemoteVoice = ({
  CallChannel channel,
  bool muted,
  bool deafened,
  bool locked,
  int volume,
});
RemoteVoice _readRemoteVoice(In i) => (channel: _readCallChannel(i), muted: i.flag(), deafened: i.flag(), locked: i.flag(), volume: i.i64());
void _putRemoteVoice(Out o, RemoteVoice v) {
  _putCallChannel(o, v.channel);
  o.flag(v.muted);
  o.flag(v.deafened);
  o.flag(v.locked);
  o.i64(v.volume);
}

typedef ReplyLine = ({
  bool mine,
  String who,
  String text,
});
void _putReplyLine(Out o, ReplyLine v) {
  o.flag(v.mine);
  o.text(v.who);
  o.text(v.text);
}

typedef ReplyQuestion = ({
  List<int> indices,
  String key,
  String transcript,
});
ReplyQuestion _readReplyQuestion(In i) => (indices: i.u32s(), key: i.text(), transcript: i.text());

typedef ReplySummary = ({
  String text,
  bool message,
  int count,
});
ReplySummary _readReplySummary(In i) => (text: i.text(), message: i.flag(), count: i.u32());

typedef ReportLine = ({
  String from,
  String name,
  int at,
  String text,
  bool reported,
  bool mine,
});
ReportLine _readReportLine(In i) => (from: i.text(), name: i.text(), at: i.i64(), text: i.text(), reported: i.flag(), mine: i.flag());
void _putReportLine(Out o, ReportLine v) {
  o.text(v.from);
  o.text(v.name);
  o.i64(v.at);
  o.text(v.text);
  o.flag(v.reported);
  o.flag(v.mine);
}

typedef ReportMade = ({
  String id,
  String kind,
  String reason,
  String who,
  String place,
  int at,
  bool blocked,
});
ReportMade _readReportMade(In i) => (id: i.text(), kind: i.text(), reason: i.text(), who: i.text(), place: i.text(), at: i.i64(), blocked: i.flag());
void _putReportMade(Out o, ReportMade v) {
  o.text(v.id);
  o.text(v.kind);
  o.text(v.reason);
  o.text(v.who);
  o.text(v.place);
  o.i64(v.at);
  o.flag(v.blocked);
}

typedef ReportRead = ({
  String text,
  Uint8List key,
  bool verified,
});
ReportRead _readReportRead(In i) => (text: i.text(), key: i.bytes(), verified: i.flag());

/// A model's answer.
typedef Review = ({
  Opinion opinion,
  /// In a sentence.
  String why,
});
Review _readReview(In i) => (opinion: Opinion.values[i.u8()], why: i.text());
void _putReview(Out o, Review v) {
  o.u8(v.opinion.index);
  o.text(v.why);
}

typedef ReviewAccess = ({
  bool identity,
  bool trusted,
  bool wrong,
  bool failed,
  int received,
  bool unreadable,
});
void _putReviewAccess(Out o, ReviewAccess v) {
  o.flag(v.identity);
  o.flag(v.trusted);
  o.flag(v.wrong);
  o.flag(v.failed);
  o.u32(v.received);
  o.flag(v.unreadable);
}

typedef ReviewAudit = ({
  String sha256,
  bool canonical,
  bool valid,
  bool mismatch,
  bool open,
  String? previousSha,
  int expectedShots,
});
ReviewAudit _readReviewAudit(In i) => (sha256: i.text(), canonical: i.flag(), valid: i.flag(), mismatch: i.flag(), open: i.flag(), previousSha: i.maybe(() => i.text()), expectedShots: i.u32());
void _putReviewAudit(Out o, ReviewAudit v) {
  o.text(v.sha256);
  o.flag(v.canonical);
  o.flag(v.valid);
  o.flag(v.mismatch);
  o.flag(v.open);
  o.maybe(v.previousSha, (v) => o.text(v));
  o.u32(v.expectedShots);
}

typedef ReviewCurrent = ({
  String plugin,
  String version,
});
ReviewCurrent _readReviewCurrent(In i) => (plugin: i.text(), version: i.text());

typedef ReviewEntry = ({
  String sid,
  String name,
  String plugin,
  String? developer,
  String version,
  String status,
  bool current,
});
void _putReviewEntry(Out o, ReviewEntry v) {
  o.text(v.sid);
  o.text(v.name);
  o.text(v.plugin);
  o.maybe(v.developer, (v) => o.text(v));
  o.text(v.version);
  o.text(v.status);
  o.flag(v.current);
}

typedef ReviewList = ({
  List<String> waiting,
  List<String> reviewing,
  List<String> requested,
  List<String> recent,
  List<ReviewCurrent> versions,
});
ReviewList _readReviewList(In i) => (waiting: i.list(() => i.text()), reviewing: i.list(() => i.text()), requested: i.list(() => i.text()), recent: i.list(() => i.text()), versions: i.list(() => _readReviewCurrent(i)));

typedef ReviewListing = ({
  String plugin,
  String version,
  String sha256,
  String? developer,
  List<String> shots,
  String status,
});
void _putReviewListing(Out o, ReviewListing v) {
  o.text(v.plugin);
  o.text(v.version);
  o.text(v.sha256);
  o.maybe(v.developer, (v) => o.text(v));
  o.list(v.shots, (v) => o.text(v));
  o.text(v.status);
}

typedef RewardClaim = ({
  Uint8List body,
  int time,
  Uint8List words,
});
RewardClaim _readRewardClaim(In i) => (body: i.bytes(), time: i.i64(), words: i.bytes());

enum RewardFailure { missing, status, refused }

typedef RewardList = ({
  RewardRules rules,
  List<RewardedRelay> relays,
  String relay,
  String host,
  RewardFailure? failed,
  String? problem,
});
RewardList _readRewardList(In i) => (rules: _readRewardRules(i), relays: i.list(() => _readRewardedRelay(i)), relay: i.text(), host: i.text(), failed: i.maybe(() => RewardFailure.values[i.u8()]), problem: i.maybe(() => i.text()));

typedef RewardRules = ({
  int daily,
  int perStep,
  int step,
  int most,
  double up,
  int every,
  bool proofs,
  int? quorum,
});
RewardRules _readRewardRules(In i) => (daily: i.i64(), perStep: i.i64(), step: i.i64(), most: i.i64(), up: i.f64(), every: i.i64(), proofs: i.flag(), quorum: i.maybe(() => i.i64()));

typedef RewardedRelay = ({
  String relay,
  String host,
  bool linked,
  int probes,
  int up,
  int bytes,
  int paid,
  int last,
  int? seen,
  double? uptime,
});
RewardedRelay _readRewardedRelay(In i) => (relay: i.text(), host: i.text(), linked: i.flag(), probes: i.i64(), up: i.i64(), bytes: i.i64(), paid: i.i64(), last: i.i64(), seen: i.maybe(() => i.i64()), uptime: i.maybe(() => i.f64()));

typedef RingSend = ({
  String to,
  String body,
});
RingSend _readRingSend(In i) => (to: i.text(), body: i.text());

typedef RingStart = ({
  CallChannel? channel,
  NoCall? why,
});
RingStart _readRingStart(In i) => (channel: i.maybe(() => _readCallChannel(i)), why: i.maybe(() => NoCall.values[i.u8()]));

/// One step with a role in the short menu beside a name.
enum RoleStep { add, remove, promote, demote }

typedef RoomAnswer = ({
  /// Who chose it, the first to do so first.
  List<String> people,
});
RoomAnswer _readRoomAnswer(In i) => (people: i.list(() => i.text()));
void _putRoomAnswer(Out o, RoomAnswer v) {
  o.list(v.people, (v) => o.text(v));
}

typedef RoomButton = ({
  String label,
  String? link,
  String? id,
});
RoomButton _readRoomButton(In i) => (label: i.text(), link: i.maybe(() => i.text()), id: i.maybe(() => i.text()));

/// What an app put under a message's words.
typedef RoomCard = ({
  String kind,
  String title,
  String words,
  String? link,
  String? color,
  List<RoomFact> facts,
  List<RoomButton> buttons,
  String footer,
  /// The app's own data, in JSON.
  String? data,
});
RoomCard _readRoomCard(In i) => (kind: i.text(), title: i.text(), words: i.text(), link: i.maybe(() => i.text()), color: i.maybe(() => i.text()), facts: i.list(() => _readRoomFact(i)), buttons: i.list(() => _readRoomButton(i)), footer: i.text(), data: i.maybe(() => i.text()));

/// A circle of a blend, and who runs it.
typedef RoomCircle = ({
  String id,
  List<String> moderators,
});
void _putRoomCircle(Out o, RoomCircle v) {
  o.text(v.id);
  o.list(v.moderators, (v) => o.text(v));
}

/// A name, which may be empty, and what goes by it.
typedef RoomFact = ({
  String name,
  String value,
});
RoomFact _readRoomFact(In i) => (name: i.text(), value: i.text());

/// What the circles know of a space.
typedef RoomFacts = ({
  /// Whether people may write there, and those of whom the opposite holds.
  bool open,
  List<String> but,
  /// Those the circle put out.
  List<String> removed,
  /// Those who may change the circle, its owner among them, and the others the owner signed for.
  List<String> admins,
  List<String> moderators,
  /// Who last changed the circle's list.
  String changedBy,
  /// The circle's rules for the automod, in JSON; none where the space has its own.
  String? automod,
  /// Whether posts there are paid for, and whether this person can pay for another.
  bool paid,
  bool canPay,
  /// The circles of a blend, the host's first, the id of its owner, and the one this person is there from.
  List<RoomCircle> circles,
  String host,
  RoomTag? tag,
  /// Whether that one was taken out of the blend.
  bool outOfBlend,
});
void _putRoomFacts(Out o, RoomFacts v) {
  o.flag(v.open);
  o.list(v.but, (v) => o.text(v));
  o.list(v.removed, (v) => o.text(v));
  o.list(v.admins, (v) => o.text(v));
  o.list(v.moderators, (v) => o.text(v));
  o.text(v.changedBy);
  o.maybe(v.automod, (v) => o.text(v));
  o.flag(v.paid);
  o.flag(v.canPay);
  o.list(v.circles, (v) => _putRoomCircle(o, v));
  o.text(v.host);
  o.maybe(v.tag, (v) => _putRoomTag(o, v));
  o.flag(v.outOfBlend);
}

/// A file of a message, and what it is found and opened by.
typedef RoomFile = ({
  /// Its name on the relay.
  String id,
  String name,
  int size,
  String mime,
  /// The SHA-256 of what is in it, in hex; empty where nobody said.
  String sha,
  Uint8List key,
  /// What each chunk's nonce begins with, and how much a chunk holds.
  Uint8List prefix,
  int chunk,
  String? folder,
  /// A small picture of it, and its sides in pixels, 0 where nobody said.
  Uint8List? thumb,
  int width,
  int height,
});
RoomFile _readRoomFile(In i) => (id: i.text(), name: i.text(), size: i.i64(), mime: i.text(), sha: i.text(), key: i.bytes(), prefix: i.bytes(), chunk: i.i64(), folder: i.maybe(() => i.text()), thumb: i.maybe(() => i.bytes()), width: i.i64(), height: i.i64());

/// Who in a room a packet is for, and what becomes of it.
enum RoomHow { now, kept, reaction, toOne }

/// The key a packet is sealed with.
enum RoomKey { space, page, inside, seed }

/// An "@Name" in a message's words, by its place and length in UTF-16 units, and whom it means.
typedef RoomMention = ({
  int start,
  int length,
  String id,
});
RoomMention _readRoomMention(In i) => (start: i.i64(), length: i.i64(), id: i.text());

typedef RoomMessage = ({
  String id,
  String from,
  /// Its writer's name, as they said it with the message.
  String name,
  String text,
  int at,
  int? edited,
  /// The message in a line, for a list.
  String summary,
  /// Whether its words may be changed at all.
  bool editable,
  List<RoomFile> files,
  String? sticker,
  bool voice,
  /// How long a voice message is and how loud as it goes.
  String? shape,
  List<RoomMention> mentions,
  RoomPoll? poll,
  RoomNote? note,
  RoomReply? reply,
  /// The message whose thread it is in.
  String? thread,
  RoomTag? circle,
  /// The receipt of a post that is paid for, in JSON.
  String? paid,
  List<RoomCard> cards,
  /// Who wrote it for somebody else, with that person's word for it, in JSON.
  String? agent,
  /// In a space open to websites, whether it is the circle's alone, and whether its writer is known to be in it.
  bool inside,
  bool member,
  /// Whether it waits for a moderator, and whether this device's person is one who may let it through.
  bool held,
  bool reviewable,
  /// Whether it is this person's own and waits for a moderator on every other device.
  bool heldElsewhere,
});
RoomMessage _readRoomMessage(In i) => (id: i.text(), from: i.text(), name: i.text(), text: i.text(), at: i.i64(), edited: i.maybe(() => i.i64()), summary: i.text(), editable: i.flag(), files: i.list(() => _readRoomFile(i)), sticker: i.maybe(() => i.text()), voice: i.flag(), shape: i.maybe(() => i.text()), mentions: i.list(() => _readRoomMention(i)), poll: i.maybe(() => _readRoomPoll(i)), note: i.maybe(() => _readRoomNote(i)), reply: i.maybe(() => _readRoomReply(i)), thread: i.maybe(() => i.text()), circle: i.maybe(() => _readRoomTag(i)), paid: i.maybe(() => i.text()), cards: i.list(() => _readRoomCard(i)), agent: i.maybe(() => i.text()), inside: i.flag(), member: i.flag(), held: i.flag(), reviewable: i.flag(), heldElsewhere: i.flag());

typedef RoomNews = ({
  RoomWord what,
  /// Who is there, with `Joined`; who it is, with `Came` and `Went`.
  List<String> who,
  RoomNo? why,
  /// With `CaughtUp`, for `link_room_kept`.
  int tag,
  /// With `Joined`: whether the relay says of a packet that the room keeps it.
  bool answers,
  /// Whether it is joined on every connection to come.
  bool stays,
});
RoomNews _readRoomNews(In i) => (what: RoomWord.values[i.u8()], who: i.list(() => i.text()), why: i.maybe(() => RoomNo.values[i.u8()]), tag: i.u32(), answers: i.flag(), stays: i.flag());

/// Why a room did not let someone in.
enum RoomNo { full, adminsOnly, other }

/// What a plugin says in a chat, for it to draw as a card.
typedef RoomNote = ({
  String plugin,
  String kind,
  List<RoomFact> details,
});
RoomNote _readRoomNote(In i) => (plugin: i.text(), kind: i.text(), details: i.list(() => _readRoomFact(i)));

/// Why this device's person is not in the space any more.
enum RoomOut { banned, removed }

/// A packet as it was opened.
typedef RoomPacket = ({
  String from,
  /// In JSON.
  String said,
  RoomKey key,
  /// Whether it came as a reaction does.
  bool reaction,
  /// Whether what a message for pages has with it shows that its writer is in the circle.
  bool member,
});
void _putRoomPacket(Out o, RoomPacket v) {
  o.text(v.from);
  o.text(v.said);
  o.u8(v.key.index);
  o.flag(v.reaction);
  o.flag(v.member);
}

/// Someone the room knows of.
typedef RoomPerson = ({
  String id,
  /// Whether they are there now, and whether they said who they are since they came.
  bool here,
  bool heard,
  /// Whether they are this device's own person, on another device or by an id from before.
  bool me,
  /// What they last said of themselves; the username and what their profile wears are kept.
  String name,
  String? username,
  bool inCall,
  bool guest,
  /// The song they play to the call.
  String music,
  bool camera,
  bool screen,
  String status,
  /// A mark of their picture.
  String picture,
  /// What they play, and what their profile wears, in JSON.
  String? game,
  String? worn,
  RoomTag? circle,
  /// Whether they may speak in the call; whether they were muted for everyone; whether they are a stage's audience.
  bool speaks,
  bool muted,
  bool listens,
  /// Whether this device's person may mute them for everyone, put them out of the space, and take away what they wrote.
  bool mutable,
  bool removable,
  bool deletable,
});
RoomPerson _readRoomPerson(In i) => (id: i.text(), here: i.flag(), heard: i.flag(), me: i.flag(), name: i.text(), username: i.maybe(() => i.text()), inCall: i.flag(), guest: i.flag(), music: i.text(), camera: i.flag(), screen: i.flag(), status: i.text(), picture: i.text(), game: i.maybe(() => i.text()), worn: i.maybe(() => i.text()), circle: i.maybe(() => _readRoomTag(i)), speaks: i.flag(), muted: i.flag(), listens: i.flag(), mutable: i.flag(), removable: i.flag(), deletable: i.flag());

typedef RoomPoll = ({
  List<String> options,
  bool multi,
  bool shown,
  /// How many people a gathering waits for, and until when.
  int? needed,
  int? until,
});
RoomPoll _readRoomPoll(In i) => (options: i.list(() => i.text()), multi: i.flag(), shown: i.flag(), needed: i.maybe(() => i.i64()), until: i.maybe(() => i.i64()));
void _putRoomPoll(Out o, RoomPoll v) {
  o.list(v.options, (v) => o.text(v));
  o.flag(v.multi);
  o.flag(v.shown);
  o.maybe(v.needed, (v) => o.i64(v));
  o.maybe(v.until, (v) => o.i64(v));
}

/// An emoji on a message, and who put it there.
typedef RoomReaction = ({
  String emoji,
  bool mine,
  List<String> who,
});
RoomReaction _readRoomReaction(In i) => (emoji: i.text(), mine: i.flag(), who: i.list(() => i.text()));

/// The message another one answers, as it was then.
typedef RoomReply = ({
  String id,
  String from,
  String name,
  String text,
});
RoomReply _readRoomReply(In i) => (id: i.text(), from: i.text(), name: i.text(), text: i.text());

/// What the space goes by: its roles, who has which, and its automod.
typedef RoomRoles = ({
  /// The roster in force, in JSON. It has no signature before somebody changed it.
  String roster,
  /// What holds of everyone the room knows nothing of.
  RoomPerson stranger,
  /// The automod's rules in force, in JSON.
  String automod,
});
RoomRoles _readRoomRoles(In i) => (roster: i.text(), stranger: _readRoomPerson(i), automod: i.text());

/// All that was said on a message.
typedef RoomSaid = ({
  String message,
  List<RoomReaction> reactions,
  List<RoomVote> votes,
  List<RoomTip> tips,
});
RoomSaid _readRoomSaid(In i) => (message: i.text(), reactions: i.list(() => _readRoomReaction(i)), votes: i.list(() => _readRoomVote(i)), tips: i.list(() => _readRoomTip(i)));

/// Whose room it is.
typedef RoomSeat = ({
  /// The id of the person who is there from this device, and the public key they sign by; an empty one signs nothing.
  String me,
  Uint8List key,
  /// Whether it keeps what it hears: one room of a space does, the person's own. Those of agents do not.
  bool keeps,
});
void _putRoomSeat(Out o, RoomSeat v) {
  o.text(v.me);
  o.bytes(v.key);
  o.flag(v.keeps);
}

/// What became of a packet.
enum RoomSent { gone, locked, away }

/// What changed in a room.
typedef RoomShows = ({
  /// Whether this is all there is, and not only what changed.
  bool whole,
  RoomState? state,
  /// Where these changed, `people` are all that something is known of: whoever is not among them is a stranger now.
  RoomRoles? roles,
  List<RoomPerson> people,
  /// By when they were written, the oldest first. One that is there already is in its place now.
  List<RoomMessage> messages,
  /// Messages that are there no longer, by id, and what was said on them with them.
  List<String> gone,
  List<RoomSaid> said,
});
RoomShows _readRoomShows(In i) => (whole: i.flag(), state: i.maybe(() => _readRoomState(i)), roles: i.maybe(() => _readRoomRoles(i)), people: i.list(() => _readRoomPerson(i)), messages: i.list(() => _readRoomMessage(i)), gone: i.list(() => i.text()), said: i.list(() => _readRoomSaid(i)));

/// The space a room is of.
typedef RoomSpace = ({
  /// The name its messages are kept and signed under.
  String room,
  /// The public key of its owner in hex; empty where it has none.
  String owner,
  /// Whether it is one for files.
  bool files,
  /// Whether it is shared by several circles.
  bool blend,
  RoomWeb web,
});
void _putRoomSpace(Out o, RoomSpace v) {
  o.text(v.room);
  o.text(v.owner);
  o.flag(v.files);
  o.flag(v.blend);
  o.u8(v.web.index);
}

/// How the room is, and what this device's person may do there.
typedef RoomState = ({
  bool opened,
  /// Whether this device is in the room on the relay now, and whether it is not and that is known.
  bool reached,
  bool dropped,
  /// Whether its messages are still coming in, with those that are here not shown yet.
  bool receiving,
  /// Whether what is there can't be read or what is said can't go before a key comes.
  bool waiting,
  RoomOut? out,
  /// What this device's person's votes are counted under.
  String person,
  /// Whether they may write in the chat, write in threads and vote, and put emoji on messages.
  bool writes,
  bool comments,
  bool reacts,
  /// Whether they are a moderator, whose words the automod leaves alone; whether they may look through what waits for
  /// one, and change the space.
  bool moderates,
  bool reviews,
  bool manages,
  /// Whether only some speak there and the rest listen.
  bool stage,
  String? about,
  /// The id of the message on top.
  String? pinned,
});
RoomState _readRoomState(In i) => (opened: i.flag(), reached: i.flag(), dropped: i.flag(), receiving: i.flag(), waiting: i.flag(), out: i.maybe(() => RoomOut.values[i.u8()]), person: i.text(), writes: i.flag(), comments: i.flag(), reacts: i.flag(), moderates: i.flag(), reviews: i.flag(), manages: i.flag(), stage: i.flag(), about: i.maybe(() => i.text()), pinned: i.maybe(() => i.text()));

/// The circle someone writes from in a blend.
typedef RoomTag = ({
  String id,
  String name,
  String hue,
});
RoomTag _readRoomTag(In i) => (id: i.text(), name: i.text(), hue: i.text());
void _putRoomTag(Out o, RoomTag v) {
  o.text(v.id);
  o.text(v.name);
  o.text(v.hue);
}

/// The votes of a poll, counted.
typedef RoomTally = ({
  /// By the answers' places.
  List<RoomAnswer> answers,
  int voters,
  /// What this device's person chose.
  List<int> mine,
});
RoomTally _readRoomTally(In i) => (answers: i.list(() => _readRoomAnswer(i)), voters: i.u32(), mine: i.i64s());
void _putRoomTally(Out o, RoomTally v) {
  o.list(v.answers, (v) => _putRoomAnswer(o, v));
  o.u32(v.voters);
  o.i64s(v.mine);
}

/// A tip somebody said they gave.
typedef RoomTip = ({
  String id,
  String by,
  int amount,
});
RoomTip _readRoomTip(In i) => (id: i.text(), by: i.text(), amount: i.i64());

/// What somebody chose in a poll, by the answers' places.
typedef RoomVote = ({
  /// The id it was given under, and what all votes of its person are counted under.
  String voter,
  String person,
  List<int> choices,
  int at,
});
RoomVote _readRoomVote(In i) => (voter: i.text(), person: i.text(), choices: i.i64s(), at: i.i64());
void _putRoomVote(Out o, RoomVote v) {
  o.text(v.voter);
  o.text(v.person);
  o.i64s(v.choices);
  o.i64(v.at);
}

/// How the relay is to take a packet.
enum RoomWay { kept, passing, reaction }

/// Whether a circle's space is open to websites.
enum RoomWeb { never, shut, open }

/// What this device's person says of themself.
typedef RoomWho = ({
  String name,
  String? username,
  bool inCall,
  /// The song they play to the call, and what they show it.
  String music,
  bool camera,
  bool screen,
  String status,
  /// A mark of their picture.
  String picture,
  /// What they play, and what their profile wears, in JSON.
  String? game,
  String? worn,
});
void _putRoomWho(Out o, RoomWho v) {
  o.text(v.name);
  o.maybe(v.username, (v) => o.text(v));
  o.flag(v.inCall);
  o.text(v.music);
  o.flag(v.camera);
  o.flag(v.screen);
  o.text(v.status);
  o.text(v.picture);
  o.maybe(v.game, (v) => o.text(v));
  o.maybe(v.worn, (v) => o.text(v));
}

enum RoomWord { joined, refused, unanswered, came, went, caughtUp, out, gone, replaced }

typedef RosterAsk = ({
  String op,
  String? team,
  List<String> teams,
  int? wait,
});
RosterAsk _readRosterAsk(In i) => (op: i.text(), team: i.maybe(() => i.text()), teams: i.list(() => i.text()), wait: i.maybe(() => i.u32()));

typedef RosterDevice = ({
  String id,
  String name,
  String platform,
  String since,
  String seen,
  String hub,
  bool here,
});
RosterDevice _readRosterDevice(In i) => (id: i.text(), name: i.text(), platform: i.text(), since: i.text(), seen: i.text(), hub: i.text(), here: i.flag());

typedef RosterReply = ({
  RosterState state,
  String value,
});
RosterReply _readRosterReply(In i) => (state: RosterState.values[i.u8()], value: i.text());

enum RosterRequest { list, add, remove, wasNotMe, delete, leave, seed }

enum RosterState { listed, listAgain, askAgain, moved, removed, off, unknown }

typedef RosterTeam = ({
  String id,
  String? me,
});
void _putRosterTeam(Out o, RosterTeam v) {
  o.text(v.id);
  o.maybe(v.me, (v) => o.text(v));
}

/// How a route is to carry something.
enum RouteBy { any, quiet, linked, line }

/// A packet that a route brought.
typedef RouteCame = ({
  String route,
  /// Who sent it, where the route vouches for that.
  String? from,
  /// Which of the sender's devices it is from, where that is known.
  String? device,
  /// Where it is from on a route that has addresses of its own, as a phone number.
  String? address,
  /// Which of the route's connections it came on, by a number of the host's own; 0 where that says nothing.
  int line,
  Uint8List packet,
});
void _putRouteCame(Out o, RouteCame v) {
  o.text(v.route);
  o.maybe(v.from, (v) => o.text(v));
  o.maybe(v.device, (v) => o.text(v));
  o.maybe(v.address, (v) => o.text(v));
  o.u32(v.line);
  o.bytes(v.packet);
}

enum RouteHow { passed, held, notLinked, failed }

/// A way to other devices.
typedef RouteIs = ({
  String id,
  /// The link it goes by, for a relay's. Any other is asked to carry something with `route_send`.
  int? link,
  /// Whether it carries anything now. Of a relay's its link says that.
  bool up,
  /// The most bytes it takes in one, and in how many pieces it takes a packet that is longer.
  int maxPacket,
  int maxParts,
  /// It costs the person something each time.
  bool metered,
  /// An answer comes back by it within moments, and is waited for so many milliseconds.
  bool live,
  int answerWithin,
  /// It carries by connections to single devices, of which there may be none.
  bool links,
  /// It wakes an app that is closed.
  bool wakes,
  /// It carries only what is sent by its name.
  bool named,
});
void _putRouteIs(Out o, RouteIs v) {
  o.text(v.id);
  o.maybe(v.link, (v) => o.u32(v));
  o.flag(v.up);
  o.u32(v.maxPacket);
  o.u32(v.maxParts);
  o.flag(v.metered);
  o.flag(v.live);
  o.i64(v.answerWithin);
  o.flag(v.links);
  o.flag(v.wakes);
  o.flag(v.named);
}

enum RouteMarkState { off, ready, coming, trouble, waiting }

typedef RoutePlan = ({
  List<String> start,
  List<String> stop,
  List<String> watch,
});
RoutePlan _readRoutePlan(In i) => (start: i.list(() => i.text()), stop: i.list(() => i.text()), watch: i.list(() => i.text()));

typedef RouteStatus = ({
  String id,
  bool off,
  bool up,
  bool connecting,
  bool failed,
});
void _putRouteStatus(Out o, RouteStatus v) {
  o.text(v.id);
  o.flag(v.off);
  o.flag(v.up);
  o.flag(v.connecting);
  o.flag(v.failed);
}

typedef RouteSummary = ({
  String id,
  RouteMarkState state,
});
RouteSummary _readRouteSummary(In i) => (id: i.text(), state: RouteMarkState.values[i.u8()]);

/// A route that reaches someone, and whether a connection of its to one of their devices is open now.
typedef RouteTo = ({
  String id,
  bool linked,
});
void _putRouteTo(Out o, RouteTo v) {
  o.text(v.id);
  o.flag(v.linked);
}

/// What became of what a route was asked to carry.
typedef RouteTook = ({
  RouteHow how,
  /// Why it failed, in words to show.
  String why,
});
void _putRouteTook(Out o, RouteTook v) {
  o.u8(v.how.index);
  o.text(v.why);
}

/// What someone last went by, and what last came from them; 0 where nothing did.
typedef RouteUsed = ({
  String who,
  String sentBy,
  int sentAt,
  String cameBy,
  int cameAt,
});
RouteUsed _readRouteUsed(In i) => (who: i.text(), sentBy: i.text(), sentAt: i.i64(), cameBy: i.text(), cameAt: i.i64());
void _putRouteUsed(Out o, RouteUsed v) {
  o.text(v.who);
  o.text(v.sentBy);
  o.i64(v.sentAt);
  o.text(v.cameBy);
  o.i64(v.cameAt);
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

typedef RoutesUsed = ({
  /// Whether this is all there is, and not only what changed.
  bool whole,
  List<RouteUsed> used,
});
RoutesUsed _readRoutesUsed(In i) => (whole: i.flag(), used: i.list(() => _readRouteUsed(i)));

/// What a row has by the others round it and by what was put on it.
typedef RowLook = ({
  /// The first of its day.
  bool day,
  /// The first and the last that one person said in one go.
  bool first,
  bool last,
  /// The new messages begin with it.
  bool newFrom,
  /// What stands under it: when it was written, how far it is beside that, that it waits for the phone, or that it was
  /// not sent.
  RowStatus? status,
  /// A correction was sent after it was edited.
  bool corrected,
  List<Reaction> reactions,
  List<Tip> tips,
});
RowLook _readRowLook(In i) => (day: i.flag(), first: i.flag(), last: i.flag(), newFrom: i.flag(), status: i.maybe(() => RowStatus.values[i.u8()]), corrected: i.flag(), reactions: i.list(() => _readReaction(i)), tips: i.list(() => _readTip(i)));

enum RowStatus { time, stage, waiting, failed }

/// A message, of any chat, or a line about something that is none.
typedef Said = ({
  /// What it is known by, in this chat.
  String key,
  int at,
  String who,
  /// Which of the chats it came by, where more than one is shown together.
  String via,
  /// Drawn as a line under a name, and not in a bubble.
  bool flat,
  Stage stage,
  String words,
  bool files,
  /// It is no message: a call, a key, a change to the group.
  bool line,
  bool read,
  bool edited,
  /// The reactions that are kept with it, and not sent as texts.
  List<Reaction> reactions,
});
void _putSaid(Out o, Said v) {
  o.text(v.key);
  o.i64(v.at);
  o.text(v.who);
  o.text(v.via);
  o.flag(v.flat);
  o.u8(v.stage.index);
  o.text(v.words);
  o.flag(v.files);
  o.flag(v.line);
  o.flag(v.read);
  o.flag(v.edited);
  o.list(v.reactions, (v) => _putReaction(o, v));
}

/// A search that was saved.
typedef SavedSearch = ({
  String name,
  SearchSpec spec,
  /// Whether the place it looks in is not there now.
  bool isLost,
  SearchTrigger trigger,
  SearchEffect? effect,
  /// Whether it runs on its own.
  bool isOn,
});
SavedSearch _readSavedSearch(In i) => (name: i.text(), spec: _readSearchSpec(i), isLost: i.flag(), trigger: SearchTrigger.values[i.u8()], effect: i.maybe(() => SearchEffect.values[i.u8()]), isOn: i.flag());

/// A sign that a chat with a stranger is a scam, those of the name first. What each is in words is the screens' to
/// say (lib/inbox/scams.dart).
enum ScamSign { telegram, hearts, dressed, romance, flirt, emoji, invest, support, money, job }

/// What the code on the other's screen is.
enum Scanned { same, other, notOne }

/// A message that was written to go later.
typedef ScheduledMessage = ({
  String id,
  /// Where it goes, as whoever sends it reads that: a kind of chat, and which.
  String kind,
  String target,
  String text,
  /// When it goes, in milliseconds since 1970.
  int at,
  /// Who or where that is, as the chat was called when it was written.
  String who,
  /// It failed as often as it is tried by itself, and waits for the person.
  bool stuck,
  /// Why it did not go when it was last tried.
  String? problem,
});
ScheduledMessage _readScheduledMessage(In i) => (id: i.text(), kind: i.text(), target: i.text(), text: i.text(), at: i.i64(), who: i.text(), stuck: i.flag(), problem: i.maybe(() => i.text()));

typedef ScreenCandidate = ({
  String id,
  bool me,
  bool screen,
  bool muted,
  int order,
  double level,
});
void _putScreenCandidate(Out o, ScreenCandidate v) {
  o.text(v.id);
  o.flag(v.me);
  o.flag(v.screen);
  o.flag(v.muted);
  o.i64(v.order);
  o.f64(v.level);
}

/// What a message sets off over the whole chat.
enum ScreenEffect { confetti, balloons, fireworks, celebration, hearts, kisses, snow, lasers, ghosts, wow, thanks, goodNight, goodMorning, getWell, bye, hungry, sorry, party, echo, spotlight }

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

typedef SearchAnswer = ({
  /// The number of the question.
  int ask,
  /// What was typed, without the filters in it, and those.
  String text,
  List<SearchFilter> filters,
  /// The field whose values are given: one is being picked, or typed.
  SearchField? picking,
  /// The best that were found: a row of the question by its place there, and after those the `hits`.
  List<int> places,
  List<SearchHit> hits,
  /// How many there are, with those left out. Of a saved search that is tried, how many it would do anything to, and
  /// how many others it finds.
  int total,
  int others,
  List<SearchValue> values,
  List<SearchUnsure> unsure,
  /// Whether everything was here to be looked through, and whether something could not be read.
  bool whole,
  bool failed,
});
SearchAnswer _readSearchAnswer(In i) => (ask: i.u32(), text: i.text(), filters: i.list(() => _readSearchFilter(i)), picking: i.maybe(() => SearchField.values[i.u8()]), places: i.u32s(), hits: i.list(() => _readSearchHit(i)), total: i.u32(), others: i.u32(), values: i.list(() => _readSearchValue(i)), unsure: i.list(() => _readSearchUnsure(i)), whole: i.flag(), failed: i.flag());

/// What is asked for as someone types.
typedef SearchAsk = ({
  SearchSpec spec,
  /// Only what was given a reminder, or is in the digest.
  SearchEffect? only,
  /// The field whose values are asked for instead, and what was typed to find one.
  SearchField? picking,
  String needle,
  /// The saved search that is asked for instead, to see what it would do.
  String? trying,
  /// Whether it is asked again for what is new, and what was found stays until all of that is here.
  bool again,
  /// All else that may be found, each in the group of its [`SearchKind`]. They count where a search is not narrowed.
  List<SearchRow> rows,
});
void _putSearchAsk(Out o, SearchAsk v) {
  _putSearchSpec(o, v.spec);
  o.maybe(v.only, (v) => o.u8(v.index));
  o.maybe(v.picking, (v) => o.u8(v.index));
  o.text(v.needle);
  o.maybe(v.trying, (v) => o.text(v));
  o.flag(v.again);
  o.list(v.rows, (v) => _putSearchRow(o, v));
}

/// Those who are blocked on a network, by their addresses there.
typedef SearchBlocked = ({
  String network,
  List<String> who,
});
void _putSearchBlocked(Out o, SearchBlocked v) {
  o.text(v.network);
  o.list(v.who, (v) => o.text(v));
}

/// Someone in the contacts of a network.
typedef SearchContact = ({
  String network,
  String id,
  String name,
  String? number,
  String? handle,
  String? photo,
});
void _putSearchContact(Out o, SearchContact v) {
  o.text(v.network);
  o.text(v.id);
  o.text(v.name);
  o.maybe(v.number, (v) => o.text(v));
  o.maybe(v.handle, (v) => o.text(v));
  o.maybe(v.photo, (v) => o.text(v));
}

/// What the app has of a place: its last messages, or all of them, or its files.
typedef SearchContent = ({
  String place,
  List<SearchMessage> messages,
});
void _putSearchContent(Out o, SearchContent v) {
  o.text(v.place);
  o.list(v.messages, (v) => _putSearchMessage(o, v));
}

/// What is done with each message it finds.
enum SearchEffect { review, remind, digest }

/// What a search can be narrowed by.
enum SearchField { from, place, tag, has, when, network, status }

/// One value of a field, and what a person reads for it, and may type.
typedef SearchFilter = ({
  SearchField field,
  String id,
  String label,
});
SearchFilter _readSearchFilter(In i) => (field: SearchField.values[i.u8()], id: i.text(), label: i.text());
void _putSearchFilter(Out o, SearchFilter v) {
  o.u8(v.field.index);
  o.text(v.id);
  o.text(v.label);
}

typedef SearchFound = ({
  /// How many there are, with those left out.
  int total,
  /// The places of those found, among the rows asked about.
  List<int> places,
  /// Those a menu has only for what is said about them.
  List<int> about,
});
SearchFound _readSearchFound(In i) => (total: i.u32(), places: i.u32s(), about: i.u32s());

/// A message or a file that was found.
typedef SearchHit = ({
  /// Its place, by the app's name, and what that knows it by.
  String place,
  String key,
  int at,
  String who,
  String name,
  String words,
  bool isFile,
  /// All of the file, where it was sent with a message that the core has.
  RoomFile? file,
  bool isDraft,
  /// Whether it can be tagged and be reminded of.
  bool canKeep,
  /// The person's own tags on it.
  List<String> tags,
  /// When to remind of it, or when that was, below zero.
  int? reminder,
  bool inDigest,
});
SearchHit _readSearchHit(In i) => (place: i.text(), key: i.text(), at: i.i64(), who: i.text(), name: i.text(), words: i.text(), isFile: i.flag(), file: i.maybe(() => _readRoomFile(i)), isDraft: i.flag(), canKeep: i.flag(), tags: i.list(() => i.text()), reminder: i.maybe(() => i.i64()), inDigest: i.flag());

/// What a search finds. Of rows that answer alike, one of an earlier kind comes first.
enum SearchKind { all, people, spaces, messages, files, plugins, actions }

/// All that is kept of a person's searches.
typedef SearchLibrary = ({
  /// Whether it made sense. Where it did not nothing is saved over it.
  bool readable,
  List<SavedSearch> searches,
  /// Every tag of their own.
  List<String> tags,
  int reminders,
  int digest,
  bool canUndo,
  /// Whether any search runs on its own: the core is to be told then when anything that is searched changes.
  bool runs,
});
SearchLibrary _readSearchLibrary(In i) => (readable: i.flag(), searches: i.list(() => _readSavedSearch(i)), tags: i.list(() => i.text()), reminders: i.u32(), digest: i.u32(), canUndo: i.flag(), runs: i.flag());

typedef SearchLinked = ({
  String place,
  LinkedService network,
  String chat,
  int unread,
  bool deep,
  /// Messages deleted on this device alone.
  List<String> deleted,
  /// The preview while there is no history.
  SearchMessage? latest,
});
void _putSearchLinked(Out o, SearchLinked v) {
  o.text(v.place);
  o.u8(v.network.index);
  o.text(v.chat);
  o.u32(v.unread);
  o.flag(v.deep);
  o.list(v.deleted, (v) => o.text(v));
  o.maybe(v.latest, (v) => _putSearchMessage(o, v));
}

/// A mention that was put into the words, from its `@` to its end.
typedef SearchMade = ({
  int from,
  int to,
});
void _putSearchMade(Out o, SearchMade v) {
  o.u32(v.from);
  o.u32(v.to);
}

/// Someone who can be mentioned in a chat.
typedef SearchMember = ({
  String id,
  String name,
  String username,
  bool isHere,
  /// When they last wrote in it, or 0.
  int last,
});
void _putSearchMember(Out o, SearchMember v) {
  o.text(v.id);
  o.text(v.name);
  o.text(v.username);
  o.flag(v.isHere);
  o.i64(v.last);
}

typedef SearchMessage = ({
  /// What its place knows it by; `latest` for the last one, where the app has no more of them, and `draft` for one not
  /// sent. Of a file `file:`, what its space is made from, `:` and its id.
  String key,
  int at,
  /// The address of who wrote it, `self` for the person, empty where that is not known. And their name.
  String who,
  String name,
  /// What it says, as a list shows it. Of a file its name.
  String text,
  /// The names of its files. Of a file what else it is found by.
  List<String> files,
  bool hasImage,
  bool unread,
  /// Whether it is none that a saved search may take: one that was not sent, or tells of someone who joined.
  bool isApart,
  bool isFile,
});
void _putSearchMessage(Out o, SearchMessage v) {
  o.text(v.key);
  o.i64(v.at);
  o.text(v.who);
  o.text(v.name);
  o.text(v.text);
  o.list(v.files, (v) => o.text(v));
  o.flag(v.hasImage);
  o.flag(v.unread);
  o.flag(v.isApart);
  o.flag(v.isFile);
}

/// What became of a search that was to be saved under a name.
enum SearchNamed { saved, empty, long, taken }

/// Someone in a conversation, by their address there and what they are called.
typedef SearchPerson = ({
  String address,
  String name,
});
void _putSearchPerson(Out o, SearchPerson v) {
  o.text(v.address);
  o.text(v.name);
}

/// Someone in the phone's contacts, or a friend, whose address may be an `@username`.
typedef SearchPhoned = ({
  String address,
  String? name,
  String? photo,
  /// What the phone calls the number, as Mobile.
  String? label,
  bool isFriend,
});
void _putSearchPhoned(Out o, SearchPhoned v) {
  o.text(v.address);
  o.maybe(v.name, (v) => o.text(v));
  o.maybe(v.photo, (v) => o.text(v));
  o.maybe(v.label, (v) => o.text(v));
  o.flag(v.isFriend);
}

/// Somewhere messages and files are looked for: a conversation, a chat of another network, a space, or with no name the
/// person's own files.
typedef SearchPlace = ({
  /// What the app knows it by, and calls it.
  String name,
  String title,
  /// The conversation it is, where the core has that, and the room of a space.
  int? chat,
  String? room,
  /// Who the person is in that room.
  String me,
  /// What the space is made from that its files are in.
  String seed,
  String network,
  String networkName,
  /// Which account there, where the network has any.
  String account,
  /// Whether it is a conversation, of two or of a group, whose messages have no names of their own.
  bool isConversation,
  bool isGroup,
  String? group,
  /// Who else is in it: of a network's chats only in one of two.
  List<SearchPerson> people,
  /// The part of the chat list that it is in.
  SearchFilter? tag,
  /// When the last message that was read was written, and whether the last of all is unread.
  int readTo,
  bool unread,
  /// Whether nothing in it is for a saved search, as where someone is blocked.
  bool isApart,
  /// Whether it is looked through only where a search is narrowed to it, as one that was put away.
  bool isAside,
});
void _putSearchPlace(Out o, SearchPlace v) {
  o.text(v.name);
  o.text(v.title);
  o.maybe(v.chat, (v) => o.i64(v));
  o.maybe(v.room, (v) => o.text(v));
  o.text(v.me);
  o.text(v.seed);
  o.text(v.network);
  o.text(v.networkName);
  o.text(v.account);
  o.flag(v.isConversation);
  o.flag(v.isGroup);
  o.maybe(v.group, (v) => o.text(v));
  o.list(v.people, (v) => _putSearchPerson(o, v));
  o.maybe(v.tag, (v) => _putSearchFilter(o, v));
  o.i64(v.readTo);
  o.flag(v.unread);
  o.flag(v.isApart);
  o.flag(v.isAside);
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

/// A section of the settings, or a setting on its page.
typedef SearchSetting = ({
  String name,
  /// All it is found by, its name too.
  String text,
  /// Whether it has the name of the page it is on, which that name finds instead.
  bool isNamedAsPage,
});
void _putSearchSetting(Out o, SearchSetting v) {
  o.text(v.name);
  o.text(v.text);
  o.flag(v.isNamedAsPage);
}

/// One person, however many ways there are to write to them.
typedef SearchSomeone = ({
  String name,
  /// What is shown under the name: a number, or an `@username`.
  String? number,
  String? photo,
  String? label,
  bool isFriend,
  /// Whether they are in the phone's contacts, and whether a text can go to their number.
  bool isPhoned,
  bool isTexted,
  /// Who they are on the networks, by the places of those contacts.
  List<int> contacts,
});
SearchSomeone _readSearchSomeone(In i) => (name: i.text(), number: i.maybe(() => i.text()), photo: i.maybe(() => i.text()), label: i.maybe(() => i.text()), isFriend: i.flag(), isPhoned: i.flag(), isTexted: i.flag(), contacts: i.u32s());

/// A search as it was typed.
typedef SearchSpec = ({
  String text,
  /// What it finds has any of the values of a field, and of every field.
  List<SearchFilter> filters,
  SearchKind kind,
  /// Whether it goes through more of the chats that the core does not have.
  bool deep,
  /// The one place it looks in.
  String? scope,
});
SearchSpec _readSearchSpec(In i) => (text: i.text(), filters: i.list(() => _readSearchFilter(i)), kind: SearchKind.values[i.u8()], deep: i.flag(), scope: i.maybe(() => i.text()));
void _putSearchSpec(Out o, SearchSpec v) {
  o.text(v.text);
  o.list(v.filters, (v) => _putSearchFilter(o, v));
  o.u8(v.kind.index);
  o.flag(v.deep);
  o.maybe(v.scope, (v) => o.text(v));
}

/// What a saved search runs on.
enum SearchTrigger { manual, arrival, weekday }

/// Someone who may have written the last message of a chat. That is known once all of it is read.
typedef SearchUnsure = ({
  String place,
  SearchFilter filter,
});
SearchUnsure _readSearchUnsure(In i) => (place: i.text(), filter: _readSearchFilter(i));

/// A value that a search can be narrowed to, and how much it would find then.
typedef SearchValue = ({
  SearchFilter filter,
  int count,
  /// A place where it is found.
  String place,
  /// The newest of what it would find.
  List<SearchHit> newest,
});
SearchValue _readSearchValue(In i) => (filter: _readSearchFilter(i), count: i.u32(), place: i.text(), newest: i.list(() => _readSearchHit(i)));

typedef SeenPerson = ({
  String id,
  String name,
});
void _putSeenPerson(Out o, SeenPerson v) {
  o.text(v.id);
  o.text(v.name);
}

enum SendStep { friend, files, text, resend, googleGroup, friendGroup, deleteOld }

/// What this device is: one that sends by itself, one that is paired with a phone, which sends for it, and one that has
/// an account of its own besides.
enum Sender { own, paired, pairedWithAccount }

/// A message without the "(sent with Lasers)" that an iPhone writes after one it sent with an effect, and that effect. One
/// that is not known here is left as it was written.
typedef SentWith = ({
  String text,
  ScreenEffect? screen,
  BubbleEffect? bubble,
});
SentWith _readSentWith(In i) => (text: i.text(), screen: i.maybe(() => ScreenEffect.values[i.u8()]), bubble: i.maybe(() => BubbleEffect.values[i.u8()]));

/// What sets an effect off: the reaction that is it, words in a message, and emoji in one of nothing else.
typedef SetsOff = ({
  String reaction,
  List<String> words,
  List<String> emoji,
});
SetsOff _readSetsOff(In i) => (reaction: i.text(), words: i.list(() => i.text()), emoji: i.list(() => i.text()));

typedef SharedLink = ({
  String id,
  Uint8List key,
  int created,
  int? expires,
  int? last,
  int views,
  bool revoked,
  String? gone,
  String title,
  List<LinkFile> files,
  bool watermark,
  bool downloads,
});
SharedLink _readSharedLink(In i) => (id: i.text(), key: i.bytes(), created: i.i64(), expires: i.maybe(() => i.i64()), last: i.maybe(() => i.i64()), views: i.i64(), revoked: i.flag(), gone: i.maybe(() => i.text()), title: i.text(), files: i.list(() => _readLinkFile(i)), watermark: i.flag(), downloads: i.flag());

enum ShelfAction { none, chooseCircle, open, enable, connect, install, agreeDev, remove, disable, disconnect }

/// What may be done from the plugin's page or its card.
typedef ShelfActions = ({
  ShelfAction add,
  ShelfAction remove,
  bool report,
  bool added,
});
ShelfActions _readShelfActions(In i) => (add: ShelfAction.values[i.u8()], remove: ShelfAction.values[i.u8()], report: i.flag(), added: i.flag());

typedef ShelfConsent = ({
  List<int> reaches,
  List<int> adds,
  bool ask,
});
ShelfConsent _readShelfConsent(In i) => (reaches: i.u32s(), adds: i.u32s(), ask: i.flag());

/// A store copy or a checked listing. Version and developer are those of the checked package where available.
typedef ShelfCopy = ({
  String id,
  String? developer,
  String version,
  bool newerApp,
});
void _putShelfCopy(Out o, ShelfCopy v) {
  o.text(v.id);
  o.maybe(v.developer, (v) => o.text(v));
  o.text(v.version);
  o.flag(v.newerApp);
}

typedef ShelfItem = ({
  String id,
  ShelfSource source,
  PluginGroup group,
  PluginArea area,
  bool circle,
  bool device,
  bool on,
});
void _putShelfItem(Out o, ShelfItem v) {
  o.text(v.id);
  o.u8(v.source.index);
  o.u8(v.group.index);
  o.u8(v.area.index);
  o.flag(v.circle);
  o.flag(v.device);
  o.flag(v.on);
}

typedef ShelfLink = ({
  String id,
  bool listing,
  String name,
  String? page,
  List<String> settings,
});
void _putShelfLink(Out o, ShelfLink v) {
  o.text(v.id);
  o.flag(v.listing);
  o.text(v.name);
  o.maybe(v.page, (v) => o.text(v));
  o.list(v.settings, (v) => o.text(v));
}

typedef ShelfOffers = ({
  List<ShelfUpdate> updates,
  List<int> changed,
  List<int> offered,
});
ShelfOffers _readShelfOffers(In i) => (updates: i.list(() => _readShelfUpdate(i)), changed: i.u32s(), offered: i.u32s());

enum ShelfSource { builtIn, store, dev, stuck, listing }

typedef ShelfUpdate = ({
  int installed,
  int listing,
});
ShelfUpdate _readShelfUpdate(In i) => (installed: i.u32(), listing: i.u32());

typedef ShortcutDevice = ({
  bool calls,
  bool mini,
  bool browser,
});
void _putShortcutDevice(Out o, ShortcutDevice v) {
  o.flag(v.calls);
  o.flag(v.mini);
  o.flag(v.browser);
}

typedef ShortcutKey = ({
  int key,
  bool primary,
  bool shift,
  bool alt,
  bool control,
});
ShortcutKey _readShortcutKey(In i) => (key: i.i64(), primary: i.flag(), shift: i.flag(), alt: i.flag(), control: i.flag());
void _putShortcutKey(Out o, ShortcutKey v) {
  o.i64(v.key);
  o.flag(v.primary);
  o.flag(v.shift);
  o.flag(v.alt);
  o.flag(v.control);
}

typedef ShortcutList = ({
  List<ShortcutRow> rows,
  String kept,
});
ShortcutList _readShortcutList(In i) => (rows: i.list(() => _readShortcutRow(i)), kept: i.text());

typedef ShortcutRow = ({
  String name,
  ShortcutKey usual,
  ShortcutKey? bound,
  bool changed,
  bool offered,
  bool typing,
  String? marker,
});
ShortcutRow _readShortcutRow(In i) => (name: i.text(), usual: _readShortcutKey(i), bound: i.maybe(() => _readShortcutKey(i)), changed: i.flag(), offered: i.flag(), typing: i.flag(), marker: i.maybe(() => i.text()));

/// Which relays someone is looking at, on the screen.
enum Shown { none, inUse, all }

typedef ShownChange = ({
  String id,
  bool forget,
  bool stale,
  bool flipped,
});
ShownChange _readShownChange(In i) => (id: i.text(), forget: i.flag(), stale: i.flag(), flipped: i.flag());

typedef ShownRequest = ({
  int ticket,
  bool keep,
});
ShownRequest _readShownRequest(In i) => (ticket: i.u32(), keep: i.flag());

typedef SiblingHeard = ({
  String hub,
  int made,
});
void _putSiblingHeard(Out o, SiblingHeard v) {
  o.text(v.hub);
  o.i64(v.made);
}

typedef SiblingsSeen = ({
  String kept,
  String? linked,
  List<String> warned,
  List<String> warnings,
  bool wantsList,
});
SiblingsSeen _readSiblingsSeen(In i) => (kept: i.text(), linked: i.maybe(() => i.text()), warned: i.list(() => i.text()), warnings: i.list(() => i.text()), wantsList: i.flag());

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

typedef SmsAccepted = ({
  String address,
  Uint8List publicKey,
});
void _putSmsAccepted(Out o, SmsAccepted v) {
  o.text(v.address);
  o.bytes(v.publicKey);
}

typedef SmsAddress = ({
  String id,
  String address,
});
SmsAddress _readSmsAddress(In i) => (id: i.text(), address: i.text());
void _putSmsAddress(Out o, SmsAddress v) {
  o.text(v.id);
  o.text(v.address);
}

enum SmsChange { offer, receive, verify, unverify, friend, arrived, dismiss }

typedef SmsChat = ({
  int? provider,
  /// The bridge supplies the snippet only if it is newer than the provider row.
  int? bridge,
  bool unread,
});
SmsChat _readSmsChat(In i) => (provider: i.maybe(() => i.u32()), bridge: i.maybe(() => i.u32()), unread: i.flag());

typedef SmsContact = ({
  String main,
  String? lookup,
});
SmsContact _readSmsContact(In i) => (main: i.text(), lookup: i.maybe(() => i.text()));

typedef SmsDestination = ({
  List<String> people,
  SmsWay way,
});
SmsDestination _readSmsDestination(In i) => (people: i.list(() => i.text()), way: SmsWay.values[i.u8()]);

/// Preserve the first words before an edit. Roll back only a copy made for this edit.
typedef SmsEdit = ({
  String name,
  bool keepFirst,
});
SmsEdit _readSmsEdit(In i) => (name: i.text(), keepFirst: i.flag());

/// One row from the provider or the Google bridge, newest first.
typedef SmsHead = ({
  int thread,
  int date,
  bool unread,
});
void _putSmsHead(Out o, SmsHead v) {
  o.i64(v.thread);
  o.i64(v.date);
  o.flag(v.unread);
}

/// The two preferences that follow deletions on this phone.
typedef SmsHidden = ({
  String threads,
  List<String> messages,
  bool changed,
});
SmsHidden _readSmsHidden(In i) => (threads: i.text(), messages: i.list(() => i.text()), changed: i.flag());

/// A provider lookup for an original that belongs to a text or picture message.
typedef SmsLookup = ({
  String name,
  String kind,
  int id,
});
SmsLookup _readSmsLookup(In i) => (name: i.text(), kind: i.text(), id: i.i64());

/// Remove the old entry. If a destination is present, write there first, or do neither if it cannot be opened.
typedef SmsMove = ({
  String name,
  String? destination,
  bool sealed,
});
SmsMove _readSmsMove(In i) => (name: i.text(), destination: i.maybe(() => i.text()), sealed: i.flag());

/// A successful read with no owner means the message is gone.
typedef SmsOwner = ({
  String name,
  bool available,
  int? thread,
});
void _putSmsOwner(Out o, SmsOwner v) {
  o.text(v.name);
  o.flag(v.available);
  o.maybe(v.thread, (v) => o.i64(v));
}

typedef SmsPacket = ({
  String address,
  Uint8List bytes,
  int at,
});
SmsPacket _readSmsPacket(In i) => (address: i.text(), bytes: i.bytes(), at: i.i64());

typedef SmsPage = ({
  List<SmsPosition> positions,
  int unread,
});
SmsPage _readSmsPage(In i) => (positions: i.list(() => _readSmsPosition(i)), unread: i.i32());

/// What replaces a number's peer record, and whether the first plain text just arrived.
typedef SmsPeer = ({
  String record,
  bool on,
  bool warn,
  int unseen,
});
SmsPeer _readSmsPeer(In i) => (record: i.text(), on: i.flag(), warn: i.flag(), unseen: i.i32());

typedef SmsPosition = ({
  int row,
  int? original,
});
SmsPosition _readSmsPosition(In i) => (row: i.u32(), original: i.maybe(() => i.u32()));

typedef SmsPrevious = ({
  String? package,
  String? label,
  bool remember,
  bool sideloaded,
  int since,
});
SmsPrevious _readSmsPrevious(In i) => (package: i.maybe(() => i.text()), label: i.maybe(() => i.text()), remember: i.flag(), sideloaded: i.flag(), since: i.i64());

typedef SmsReading = ({
  String words,
  String? kind,
  String preview,
});
SmsReading _readSmsReading(In i) => (words: i.text(), kind: i.maybe(() => i.text()), preview: i.text());

typedef SmsRow = ({
  String kind,
  int id,
  int date,
  bool outgoing,
  bool read,
});
void _putSmsRow(Out o, SmsRow v) {
  o.text(v.kind);
  o.i64(v.id);
  o.i64(v.date);
  o.flag(v.outgoing);
  o.flag(v.read);
}

typedef SmsTime = ({
  int thread,
  int at,
});
void _putSmsTime(Out o, SmsTime v) {
  o.i64(v.thread);
  o.i64(v.at);
}

enum SmsWay { empty, group, username, beside, text, picture }

enum SongButton { play, pause, resume }

/// A song in the queue: its own number there, never used twice, and who added it.
typedef SongEntry = ({
  int id,
  SongInfo song,
  String by,
});
SongEntry _readSongEntry(In i) => (id: i.i64(), song: _readSongInfo(i), by: i.text());
void _putSongEntry(Out o, SongEntry v) {
  o.i64(v.id);
  _putSongInfo(o, v.song);
  o.text(v.by);
}

/// What Spotify on this computer says it is doing.
typedef SongHeard = ({
  bool playing,
  bool stopped,
  /// What is loaded, as Spotify names it. Windows' says no name, only a title, an artist and mostly a length.
  String uri,
  String title,
  String artist,
  String cover,
  int length,
  int position,
});
SongHeard _readSongHeard(In i) => (playing: i.flag(), stopped: i.flag(), uri: i.text(), title: i.text(), artist: i.text(), cover: i.text(), length: i.i64(), position: i.i64());
void _putSongHeard(Out o, SongHeard v) {
  o.flag(v.playing);
  o.flag(v.stopped);
  o.text(v.uri);
  o.text(v.title);
  o.text(v.artist);
  o.text(v.cover);
  o.i64(v.length);
  o.i64(v.position);
}

/// A song, and what Spotify says of it as far as that is known.
typedef SongInfo = ({
  /// Empty for one that was chosen by hand on a computer whose Spotify names none.
  String track,
  String title,
  String artist,
  /// The number of its picture.
  String cover,
  int length,
});
SongInfo _readSongInfo(In i) => (track: i.text(), title: i.text(), artist: i.text(), cover: i.text(), length: i.i64());
void _putSongInfo(Out o, SongInfo v) {
  o.text(v.track);
  o.text(v.title);
  o.text(v.artist);
  o.text(v.cover);
  o.i64(v.length);
}

/// Why a song was not added.
enum SongRefusal { notASong, full, theirShare }

/// What plays and what waits, as it is told to the call: all of it, every time.
typedef SongState = ({
  SongEntry? now,
  /// Where it was, and whether it played, `at` this moment of this device's clock.
  int position,
  bool playing,
  int at,
  List<SongEntry> next,
  SongTrouble? trouble,
});
SongState _readSongState(In i) => (now: i.maybe(() => _readSongEntry(i)), position: i.i64(), playing: i.flag(), at: i.i64(), next: i.list(() => _readSongEntry(i)), trouble: i.maybe(() => SongTrouble.values[i.u8()]));
void _putSongState(Out o, SongState v) {
  o.maybe(v.now, (v) => _putSongEntry(o, v));
  o.i64(v.position);
  o.flag(v.playing);
  o.i64(v.at);
  o.list(v.next, (v) => _putSongEntry(o, v));
  o.maybe(v.trouble, (v) => o.u8(v.index));
}

/// What is wrong where the music comes from.
enum SongTrouble { closed, denied, silent, failed, song, sound, unstarted, system, absent }

typedef SoundPlan = ({
  String motion,
  int quiet,
  bool loud,
  double volume,
  bool play,
  bool preview,
  bool stopPreview,
  bool stopLoop,
  bool startLoop,
});
SoundPlan _readSoundPlan(In i) => (motion: i.text(), quiet: i.i64(), loud: i.flag(), volume: i.f64(), play: i.flag(), preview: i.flag(), stopPreview: i.flag(), stopLoop: i.flag(), startLoop: i.flag());

typedef SpaceAlert = ({
  String key,
  String place,
  String title,
  String body,
});
SpaceAlert _readSpaceAlert(In i) => (key: i.text(), place: i.text(), title: i.text(), body: i.text());

typedef SpaceAlerts = ({
  String? seen,
  List<SpaceAlert> alerts,
});
SpaceAlerts _readSpaceAlerts(In i) => (seen: i.maybe(() => i.text()), alerts: i.list(() => _readSpaceAlert(i)));

typedef SpaceCounts = ({
  int unread,
  int mentions,
  int latest,
  String? last,
  List<SpaceThread> threads,
});
SpaceCounts _readSpaceCounts(In i) => (unread: i.u32(), mentions: i.u32(), latest: i.i64(), last: i.maybe(() => i.text()), threads: i.list(() => _readSpaceThread(i)));

typedef SpaceFolder = ({
  String id,
  String name,
});
SpaceFolder _readSpaceFolder(In i) => (id: i.text(), name: i.text());
void _putSpaceFolder(Out o, SpaceFolder v) {
  o.text(v.id);
  o.text(v.name);
}

typedef SpaceFolders = ({
  List<SpaceFolder> groups,
  List<FiledSpace> filed,
  List<String> folded,
  String kept,
  String? created,
  bool unread,
});
SpaceFolders _readSpaceFolders(In i) => (groups: i.list(() => _readSpaceFolder(i)), filed: i.list(() => _readFiledSpace(i)), folded: i.list(() => i.text()), kept: i.text(), created: i.maybe(() => i.text()), unread: i.flag());

typedef SpaceHeld = ({
  CallChannel space,
  int at,
});
void _putSpaceHeld(Out o, SpaceHeld v) {
  _putCallChannel(o, v.space);
  o.i64(v.at);
}

enum SpaceInvitation { none, blend, share }

/// What a space is for. In an open one people walk about and hear who is near.
enum SpaceKind { voice, text, files, open }

typedef SpaceLine = ({
  String id,
  String author,
  int at,
  String? thread,
  bool mentionsMe,
});
void _putSpaceLine(Out o, SpaceLine v) {
  o.text(v.id);
  o.text(v.author);
  o.i64(v.at);
  o.maybe(v.thread, (v) => o.text(v));
  o.flag(v.mentionsMe);
}

/// How far a space has been read.
typedef SpaceRead = ({
  String seed,
  int at,
});
void _putSpaceRead(Out o, SpaceRead v) {
  o.text(v.seed);
  o.i64(v.at);
}

typedef SpaceRights = ({
  String id,
  String role,
  List<String> perms,
  bool owner,
  bool manages,
  bool outranked,
});
SpaceRights _readSpaceRights(In i) => (id: i.text(), role: i.text(), perms: i.list(() => i.text()), owner: i.flag(), manages: i.flag(), outranked: i.flag());

typedef SpaceThread = ({
  String root,
  int count,
  int lastAt,
});
SpaceThread _readSpaceThread(In i) => (root: i.text(), count: i.u32(), lastAt: i.i64());

typedef SpaceTime = ({
  String seed,
  int at,
});
SpaceTime _readSpaceTime(In i) => (seed: i.text(), at: i.i64());
void _putSpaceTime(Out o, SpaceTime v) {
  o.text(v.seed);
  o.i64(v.at);
}

typedef SpaceVolume = ({
  String id,
  double volume,
});
SpaceVolume _readSpaceVolume(In i) => (id: i.text(), volume: i.f64());

/// Who writes in a space: people alone, agents too, or agents alone.
enum SpaceWriters { people, both, agents }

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

typedef SpamSenders = ({
  String keep,
  String dropFrom,
});
SpamSenders _readSpamSenders(In i) => (keep: i.text(), dropFrom: i.text());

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

typedef SpokenLine = ({
  String who,
  int start,
  int end,
  String text,
});
SpokenLine _readSpokenLine(In i) => (who: i.text(), start: i.i64(), end: i.i64(), text: i.text());
void _putSpokenLine(Out o, SpokenLine v) {
  o.text(v.who);
  o.i64(v.start);
  o.i64(v.end);
  o.text(v.text);
}

/// How far a message is. `Came` is somebody else's.
enum Stage { came, sending, waiting, sent, delivered, read, failed }

typedef StageCounts = ({
  int listening,
  int hands,
});
StageCounts _readStageCounts(In i) => (listening: i.u32(), hands: i.u32());

typedef StageMember = ({
  bool listening,
  bool hand,
});
void _putStageMember(Out o, StageMember v) {
  o.flag(v.listening);
  o.flag(v.hand);
}

/// How the account stands where the relay itself counts its Stardust.
typedef StandingSeen = ({
  String? wallet,
  /// What may leave the app now.
  int free,
  /// What left it and wasn't claimed yet.
  List<VoucherSeen> open,
});
StandingSeen _readStandingSeen(In i) => (wallet: i.maybe(() => i.text()), free: i.i64(), open: i.list(() => _readVoucherSeen(i)));

/// How far two people are with being friends, as this device has it.
enum Stands { nothing, want, asked, invited, yes }

/// Something that Stardust is to be spent on. Each kind has what it needs of this, and the rest empty.
typedef StardustFor = ({
  StardustOn on,
  /// The piece, such as `frame:galaxy`; for the others 32 hex digits made up for it, under which it is paid once.
  String id,
  /// The account it goes to, and the wallet that they said is theirs, where they did.
  String to,
  String? wallet,
  /// The hash of the message that is tipped.
  String of,
  int gigabytes,
});
void _putStardustFor(Out o, StardustFor v) {
  o.u8(v.on.index);
  o.text(v.id);
  o.text(v.to);
  o.maybe(v.wallet, (v) => o.text(v));
  o.text(v.of);
  o.i64(v.gigabytes);
}

typedef StardustNow = ({
  /// The wallet of this device is the account's, so that Stardust can be spent here; or the account has another.
  bool linkedHere,
  bool linkedElsewhere,
  bool linking,
  /// On what terms the relay takes tips and paid first messages; none until it said so, and where it takes none.
  Hold? hold,
  StandingSeen? standing,
  /// What this account asks for a first message; none until that is known.
  int? price,
  List<AskerPaid> paid,
});
StardustNow _readStardustNow(In i) => (linkedHere: i.flag(), linkedElsewhere: i.flag(), linking: i.flag(), hold: i.maybe(() => _readHold(i)), standing: i.maybe(() => _readStandingSeen(i)), price: i.maybe(() => i.i64()), paid: i.list(() => _readAskerPaid(i)));

/// What Stardust goes on.
enum StardustOn { piece, data, gift, tip, firstMessage }

/// An account that moved.
typedef StartedOver = ({
  String old,
  /// The first move, and then those to others in the order they were heard.
  List<MoveIs> claims,
  /// When the first was heard, and the last that contests it; 0 where none does, or where that is not known.
  int heardAt,
  int contestedAt,
  /// Where it went; none while it is contested.
  String? next,
  /// Who it is now, at the end of all its moves; none where one of them is contested. And with which key.
  String? now,
  Uint8List? key,
});
StartedOver _readStartedOver(In i) => (old: i.text(), claims: i.list(() => _readMoveIs(i)), heardAt: i.i64(), contestedAt: i.i64(), next: i.maybe(() => i.text()), now: i.maybe(() => i.text()), key: i.maybe(() => i.bytes()));

typedef StayUp = ({
  List<String> names,
  bool calls,
  bool tell,
});
StayUp _readStayUp(In i) => (names: i.list(() => i.text()), calls: i.flag(), tell: i.flag());

/// What a stranger likely is.
enum StrangerGuess { spam, business, person }

typedef StreamFetch = ({
  int number,
  int first,
  int last,
  int start,
  int end,
});
StreamFetch _readStreamFetch(In i) => (number: i.i64(), first: i.i64(), last: i.i64(), start: i.i64(), end: i.i64());

typedef StreamOpened = ({
  bool valid,
  List<StreamSlot> slots,
  StreamProgress view,
});
StreamOpened _readStreamOpened(In i) => (valid: i.flag(), slots: i.list(() => _readStreamSlot(i)), view: _readStreamProgress(i));

typedef StreamProgress = ({
  int bytes,
  bool complete,
  bool ordered,
  List<StreamSpan> held,
});
StreamProgress _readStreamProgress(In i) => (bytes: i.i64(), complete: i.flag(), ordered: i.flag(), held: i.list(() => _readStreamSpan(i)));

typedef StreamRequest = ({
  int? wait,
  StreamFetch? fetch,
});
StreamRequest _readStreamRequest(In i) => (wait: i.maybe(() => i.i64()), fetch: i.maybe(() => _readStreamFetch(i)));

typedef StreamSlot = ({
  int chunk,
  int slot,
});
StreamSlot _readStreamSlot(In i) => (chunk: i.u32(), slot: i.i32());

typedef StreamSpan = ({
  int first,
  int last,
});
StreamSpan _readStreamSpan(In i) => (first: i.i64(), last: i.i64());

typedef StreamWrite = ({
  int first,
  int slot,
  int offset,
  int from,
  int length,
  Uint8List words,
});
StreamWrite _readStreamWrite(In i) => (first: i.i64(), slot: i.i32(), offset: i.i64(), from: i.i64(), length: i.i64(), words: i.bytes());

enum SuggestedReplies { thanks, how, where, call, love, birthday, sorry, yesNo, plan, question, date, other }

/// How the plugins stand on this device.
typedef SwitchesHere = ({
  /// The account signed in to; empty for none.
  String account,
  /// Whether the relay tells when the account's record has changed.
  bool told,
  /// All but those in development, which are this device's own.
  List<PluginHere> plugins,
});
void _putSwitchesHere(Out o, SwitchesHere v) {
  o.text(v.account);
  o.flag(v.told);
  o.list(v.plugins, (v) => _putPluginHere(o, v));
}

enum SyncNeed { connection, spaces, ready, wait }

typedef TaskArrangement = ({
  String layout,
  String filter,
  int? featured,
  List<int> order,
  List<List<int>> lanes,
  List<int> updated,
  bool showFilters,
});
TaskArrangement _readTaskArrangement(In i) => (layout: i.text(), filter: i.text(), featured: i.maybe(() => i.u32()), order: i.u32s(), lanes: i.list(() => i.u32s()), updated: i.i64s(), showFilters: i.flag());

typedef TaskEdit = ({
  String content,
  String? picture,
  bool failed,
});
TaskEdit _readTaskEdit(In i) => (content: i.text(), picture: i.maybe(() => i.text()), failed: i.flag());

enum TaskEnd { said, stopped, atBudget, atSteps, declined, noKey, wrongKey, keyRefused, noCredit, unreached, unreadable, refused }

typedef TaskFile = ({
  String? path,
  String? shown,
});
void _putTaskFile(Out o, TaskFile v) {
  o.maybe(v.path, (v) => o.text(v));
  o.maybe(v.shown, (v) => o.text(v));
}

typedef TaskHistory = ({
  Uint8List turns,
  String? system,
  String? tools,
  String folder,
  String notes,
  bool browser,
  bool canSend,
});
void _putTaskHistory(Out o, TaskHistory v) {
  o.bytes(v.turns);
  o.maybe(v.system, (v) => o.text(v));
  o.maybe(v.tools, (v) => o.text(v));
  o.text(v.folder);
  o.text(v.notes);
  o.flag(v.browser);
  o.flag(v.canSend);
}

/// One conversation outside the device's own chats, such as a circle's fix.
typedef TaskInput = ({
  String settings,
  Uint8List turns,
  String model,
  String effort,
  String system,
  String tools,
  String folder,
  bool canSend,
  int rounds,
  int tries,
});
void _putTaskInput(Out o, TaskInput v) {
  o.text(v.settings);
  o.bytes(v.turns);
  o.text(v.model);
  o.text(v.effort);
  o.text(v.system);
  o.text(v.tools);
  o.text(v.folder);
  o.flag(v.canSend);
  o.u32(v.rounds);
  o.u32(v.tries);
}

typedef TaskJob = ({
  TaskStepId id,
  TaskStep step,
  /// The words or name of the step, and its arguments or file names.
  String words,
  List<String> args,
  /// A request or the conversation to keep, in UTF-8.
  Uint8List body,
  TaskEnd? end,
  int status,
  double cost,
});
TaskJob _readTaskJob(In i) => (id: _readTaskStepId(i), step: TaskStep.values[i.u8()], words: i.text(), args: i.list(() => i.text()), body: i.bytes(), end: i.maybe(() => TaskEnd.values[i.u8()]), status: i.u32(), cost: i.f64());

typedef TaskState = ({
  TaskStatus status,
  int at,
  String runner,
  String session,
  double cost,
  String doing,
  int heard,
  int? seen,
});
TaskState _readTaskState(In i) => (status: TaskStatus.values[i.u8()], at: i.i64(), runner: i.text(), session: i.text(), cost: i.f64(), doing: i.text(), heard: i.i64(), seen: i.maybe(() => i.i64()));

/// Where a task stands: no computer has it yet, one is at work on it, the person is asked something, or it is over.
enum TaskStatus { waiting, running, asking, done, failed, stopped }

enum TaskStep { begin, bring, keep, close, ask, letGo, save, command, restart, interrupt, edit, browse, sendFiles, over, doing, said, hear }

typedef TaskStepId = ({
  Assistant who,
  String task,
  int number,
});
TaskStepId _readTaskStepId(In i) => (who: Assistant.values[i.u8()], task: i.text(), number: i.u32());
void _putTaskStepId(Out o, TaskStepId v) {
  o.u8(v.who.index);
  o.text(v.task);
  o.u32(v.number);
}

/// Which tasks are shown. Those put away are in a view of their own, and in no other.
enum TaskView { all, you, working, done, archived }

/// How something goes to the account's other devices.
enum TaskWay { kept, now, room, line }

typedef TestSummary = ({
  int failed,
  int passed,
  bool ran,
});
TestSummary _readTestSummary(In i) => (failed: i.i64(), passed: i.i64(), ran: i.flag());

typedef TestTime = ({
  TestTimeUnit units,
  String value,
});
TestTime _readTestTime(In i) => (units: TestTimeUnit.values[i.u8()], value: i.text());

enum TestTimeUnit { milliseconds, seconds, minutes }

typedef TextActions = ({
  List<TextRecipients> texts,
  List<String> posts,
  List<String> signals,
});
TextActions _readTextActions(In i) => (texts: i.list(() => _readTextRecipients(i)), posts: i.list(() => i.text()), signals: i.list(() => i.text()));

typedef TextFiling = ({
  int thread,
  String section,
});
void _putTextFiling(Out o, TextFiling v) {
  o.i64(v.thread);
  o.text(v.section);
}

/// What a text from a stranger is about, in the order they are asked.
enum TextKind { debt, political, sales, scams, reminders, food, deliveries, appointments, notices }

typedef TextLine = ({
  String author,
  int at,
  String name,
  String text,
  bool sticker,
  List<String> files,
  bool voice,
});
void _putTextLine(Out o, TextLine v) {
  o.text(v.author);
  o.i64(v.at);
  o.text(v.name);
  o.text(v.text);
  o.flag(v.sticker);
  o.list(v.files, (v) => o.text(v));
  o.flag(v.voice);
}

typedef TextMember = ({
  String number,
  String name,
  int seen,
  String? member,
});
TextMember _readTextMember(In i) => (number: i.text(), name: i.text(), seen: i.i64(), member: i.maybe(() => i.text()));
void _putTextMember(Out o, TextMember v) {
  o.text(v.number);
  o.text(v.name);
  o.i64(v.seen);
  o.maybe(v.member, (v) => o.text(v));
}

typedef TextRecipients = ({
  List<String> numbers,
  String body,
});
TextRecipients _readTextRecipients(In i) => (numbers: i.list(() => i.text()), body: i.text());

typedef TextRoster = ({
  List<TextMember> people,
  List<String> stopped,
});
TextRoster _readTextRoster(In i) => (people: i.list(() => _readTextMember(i)), stopped: i.list(() => i.text()));
void _putTextRoster(Out o, TextRoster v) {
  o.list(v.people, (v) => _putTextMember(o, v));
  o.list(v.stopped, (v) => o.text(v));
}

typedef TextSection = ({
  String id,
  bool filter,
  bool hidden,
});
void _putTextSection(Out o, TextSection v) {
  o.text(v.id);
  o.flag(v.filter);
  o.flag(v.hidden);
}

typedef TextSpace = ({
  String seed,
  String name,
  String? circle,
  String me,
  String? texter,
});
void _putTextSpace(Out o, TextSpace v) {
  o.text(v.seed);
  o.text(v.name);
  o.maybe(v.circle, (v) => o.text(v));
  o.text(v.me);
  o.maybe(v.texter, (v) => o.text(v));
}

typedef ThemeChoice = ({
  String? used,
  String? before,
  String? bubble,
});
ThemeChoice _readThemeChoice(In i) => (used: i.maybe(() => i.text()), before: i.maybe(() => i.text()), bubble: i.maybe(() => i.text()));

typedef ThemeColours = ({
  String name,
  bool dark,
  int paper,
  int surface,
  int ink,
  int accent,
  String? font,
});
ThemeColours _readThemeColours(In i) => (name: i.text(), dark: i.flag(), paper: i.u32(), surface: i.u32(), ink: i.u32(), accent: i.u32(), font: i.maybe(() => i.text()));
void _putThemeColours(Out o, ThemeColours v) {
  o.text(v.name);
  o.flag(v.dark);
  o.u32(v.paper);
  o.u32(v.surface);
  o.u32(v.ink);
  o.u32(v.accent);
  o.maybe(v.font, (v) => o.text(v));
}

typedef ThemeDetails = ({
  String code,
  String? problem,
  int onAccent,
});
ThemeDetails _readThemeDetails(In i) => (code: i.text(), problem: i.maybe(() => i.text()), onAccent: i.u32());

typedef ThingsTurned = ({
  /// Whether another account was here before.
  bool other,
  List<ToKeep> to,
});
ThingsTurned _readThingsTurned(In i) => (other: i.flag(), to: i.list(() => _readToKeep(i)));

typedef ThreadReading = ({
  String name,
  int micros,
});
ThreadReading _readThreadReading(In i) => (name: i.text(), micros: i.i64());
void _putThreadReading(Out o, ThreadReading v) {
  o.text(v.name);
  o.i64(v.micros);
}

typedef ThreadShare = ({
  String name,
  double percent,
});
ThreadShare _readThreadShare(In i) => (name: i.text(), percent: i.f64());

/// What came of making a small picture.
typedef Thumbnail = ({
  /// Only this device's own codec may open it (HEIC, or too large to open whole).
  bool codec,
  SmallPicture? made,
});
Thumbnail _readThumbnail(In i) => (codec: i.flag(), made: i.maybe(() => _readSmallPicture(i)));

/// A tip a chat says was given. Whether it was paid is the relay's to say.
typedef Tip = ({
  String id,
  /// Empty for the person's own.
  String by,
  int amount,
});
Tip _readTip(In i) => (id: i.text(), by: i.text(), amount: i.u32());

/// Something the app keeps, as it is to be from now on.
typedef ToKeep = ({
  String name,
  String value,
});
ToKeep _readToKeep(In i) => (name: i.text(), value: i.text());
void _putToKeep(Out o, ToKeep v) {
  o.text(v.name);
  o.text(v.value);
}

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

typedef TranslationDecision = ({
  bool request,
  TranslationMenu menu,
});
TranslationDecision _readTranslationDecision(In i) => (request: i.flag(), menu: TranslationMenu.values[i.u8()]);

typedef TranslationLanguage = ({
  String tag,
  String english,
  String nativeName,
});
TranslationLanguage _readTranslationLanguage(In i) => (tag: i.text(), english: i.text(), nativeName: i.text());

enum TranslationMenu { none, ask, showOriginal, showTranslation }

enum TranslationNote { done, fetching, wifi, same, unknown, unsupported, unavailable, needsModel, offline, failed, retry }

typedef TranslationView = ({
  TranslationNote note,
  String words,
  int? again,
});
TranslationView _readTranslationView(In i) => (note: TranslationNote.values[i.u8()], words: i.text(), again: i.maybe(() => i.i64()));

typedef TunnelChoices = ({
  TunnelWay way,
  String hop,
  bool twoHops,
  List<OnionName> onions,
});
TunnelChoices _readTunnelChoices(In i) => (way: TunnelWay.values[i.u8()], hop: i.text(), twoHops: i.flag(), onions: i.list(() => _readOnionName(i)));

enum TunnelNo { address, sameRelay, noHop, noRoute, noTor }

enum TunnelWay { off, hop, tor }

/// What was typed as an amount or an address: read, or why it is none.
typedef Typed = ({
  String? it,
  MoneyNo? no,
  String said,
});
Typed _readTyped(In i) => (it: i.maybe(() => i.text()), no: i.maybe(() => MoneyNo.values[i.u8()]), said: i.text());

enum UpdateAction { wait, read, readMinimum, current, download, manual, ready, restart, restarting, failed, permission, install }

typedef UpdateDecision = ({
  UpdateAction action,
  bool prune,
  String? problem,
});
UpdateDecision _readUpdateDecision(In i) => (action: UpdateAction.values[i.u8()], prune: i.flag(), problem: i.maybe(() => i.text()));

typedef UpdateFile = ({
  String url,
  int bytes,
  String sha256,
});
UpdateFile _readUpdateFile(In i) => (url: i.text(), bytes: i.i64(), sha256: i.text());
void _putUpdateFile(Out o, UpdateFile v) {
  o.text(v.url);
  o.i64(v.bytes);
  o.text(v.sha256);
}

enum UpdateLook { background, page, focus, manual }

typedef UpdateMapInfo = ({
  int fileSize,
  String fileSha256,
  List<UpdatePiece> chunks,
});
UpdateMapInfo _readUpdateMapInfo(In i) => (fileSize: i.i64(), fileSha256: i.text(), chunks: i.list(() => _readUpdatePiece(i)));

enum UpdateNoticeKind { hidden, available, getting, ready, installing }

typedef UpdateOrigin = ({
  String scheme,
  String host,
  int port,
});
void _putUpdateOrigin(Out o, UpdateOrigin v) {
  o.text(v.scheme);
  o.text(v.host);
  o.i64(v.port);
}

typedef UpdatePiece = ({
  int offset,
  int length,
});
UpdatePiece _readUpdatePiece(In i) => (offset: i.i64(), length: i.u32());

typedef UpdatePlan = ({
  List<UpdateRange> ranges,
  int reused,
  int workers,
  bool incremental,
});
UpdatePlan _readUpdatePlan(In i) => (ranges: i.list(() => _readUpdateRange(i)), reused: i.i64(), workers: i.u32(), incremental: i.flag());

typedef UpdateRange = ({
  int start,
  int end,
});
UpdateRange _readUpdateRange(In i) => (start: i.i64(), end: i.i64());
void _putUpdateRange(Out o, UpdateRange v) {
  o.i64(v.start);
  o.i64(v.end);
}

typedef UpdateRelease = ({
  String version,
  int build,
  String? minimum,
  UpdateFile file,
  String? signature,
  UpdateFile? chunks,
});
UpdateRelease _readUpdateRelease(In i) => (version: i.text(), build: i.i64(), minimum: i.maybe(() => i.text()), file: _readUpdateFile(i), signature: i.maybe(() => i.text()), chunks: i.maybe(() => _readUpdateFile(i)));
void _putUpdateRelease(Out o, UpdateRelease v) {
  o.text(v.version);
  o.i64(v.build);
  o.maybe(v.minimum, (v) => o.text(v));
  _putUpdateFile(o, v.file);
  o.maybe(v.signature, (v) => o.text(v));
  o.maybe(v.chunks, (v) => _putUpdateFile(o, v));
}

enum UpdateResponse { accept, useResponse, retryTail, startOver, fail }

typedef UpdateStatus = ({
  String phase,
  int installed,
  bool busy,
  bool stopped,
  bool required,
  bool restart,
  bool password,
});
void _putUpdateStatus(Out o, UpdateStatus v) {
  o.text(v.phase);
  o.i64(v.installed);
  o.flag(v.busy);
  o.flag(v.stopped);
  o.flag(v.required);
  o.flag(v.restart);
  o.flag(v.password);
}

typedef UploadInput = ({
  int handle,
  int space,
  UploadRecord record,
  bool chat,
  String author,
});
void _putUploadInput(Out o, UploadInput v) {
  o.u32(v.handle);
  o.u32(v.space);
  _putUploadRecord(o, v.record);
  o.flag(v.chat);
  o.text(v.author);
}

typedef UploadPiece = ({
  int number,
  int handle,
  int first,
  int count,
  int skip,
  String blob,
  Uint8List key,
  Uint8List prefix,
  int size,
});
UploadPiece _readUploadPiece(In i) => (number: i.i64(), handle: i.u32(), first: i.i64(), count: i.i64(), skip: i.i64(), blob: i.text(), key: i.bytes(), prefix: i.bytes(), size: i.i64());

typedef UploadRecord = ({
  String channel,
  String? path,
  String name,
  int size,
  String mime,
  String? folder,
  bool owned,
  String? sha,
  Uint8List? key,
  Uint8List? prefix,
  String? blob,
  int? modified,
  Uint8List? thumb,
  int width,
  int height,
  String? error,
  bool retryable,
  String? other,
});
UploadRecord _readUploadRecord(In i) => (channel: i.text(), path: i.maybe(() => i.text()), name: i.text(), size: i.i64(), mime: i.text(), folder: i.maybe(() => i.text()), owned: i.flag(), sha: i.maybe(() => i.text()), key: i.maybe(() => i.bytes()), prefix: i.maybe(() => i.bytes()), blob: i.maybe(() => i.text()), modified: i.maybe(() => i.i64()), thumb: i.maybe(() => i.bytes()), width: i.i64(), height: i.i64(), error: i.maybe(() => i.text()), retryable: i.flag(), other: i.maybe(() => i.text()));
void _putUploadRecord(Out o, UploadRecord v) {
  o.text(v.channel);
  o.maybe(v.path, (v) => o.text(v));
  o.text(v.name);
  o.i64(v.size);
  o.text(v.mime);
  o.maybe(v.folder, (v) => o.text(v));
  o.flag(v.owned);
  o.maybe(v.sha, (v) => o.text(v));
  o.maybe(v.key, (v) => o.bytes(v));
  o.maybe(v.prefix, (v) => o.bytes(v));
  o.maybe(v.blob, (v) => o.text(v));
  o.maybe(v.modified, (v) => o.i64(v));
  o.maybe(v.thumb, (v) => o.bytes(v));
  o.i64(v.width);
  o.i64(v.height);
  o.maybe(v.error, (v) => o.text(v));
  o.flag(v.retryable);
  o.maybe(v.other, (v) => o.text(v));
}

enum UploadState { queued, running, waiting, failed, done }

typedef UploadView = ({
  int handle,
  UploadState state,
  bool retryable,
  String? error,
  int done,
  String? blob,
  int tries,
});
UploadView _readUploadView(In i) => (handle: i.u32(), state: UploadState.values[i.u8()], retryable: i.flag(), error: i.maybe(() => i.text()), done: i.i64(), blob: i.maybe(() => i.text()), tries: i.u32());

typedef UsageAdded = ({
  UsageClock clock,
  UsageRow row,
  int? remove,
  bool flush,
});
UsageAdded _readUsageAdded(In i) => (clock: _readUsageClock(i), row: _readUsageRow(i), remove: i.maybe(() => i.u32()), flush: i.flag());

typedef UsageClock = ({
  int? last,
  String session,
  int limit,
  int failures,
  int? due,
  int generation,
  bool sending,
});
UsageClock _readUsageClock(In i) => (last: i.maybe(() => i.i64()), session: i.text(), limit: i.u32(), failures: i.u32(), due: i.maybe(() => i.i64()), generation: i.i64(), sending: i.flag());
void _putUsageClock(Out o, UsageClock v) {
  o.maybe(v.last, (v) => o.i64(v));
  o.text(v.session);
  o.u32(v.limit);
  o.u32(v.failures);
  o.maybe(v.due, (v) => o.i64(v));
  o.i64(v.generation);
  o.flag(v.sending);
}

typedef UsageFlight = ({
  int turns,
  List<String> items,
});
UsageFlight _readUsageFlight(In i) => (turns: i.u32(), items: i.list(() => i.text()));
void _putUsageFlight(Out o, UsageFlight v) {
  o.u32(v.turns);
  o.list(v.items, (v) => o.text(v));
}

typedef UsageInterval = ({
  int at,
  int elapsed,
  bool gap,
  bool seen,
  int? summaryAt,
  int? used,
  int? previous,
  int? since,
  double total,
  int count,
});
void _putUsageInterval(Out o, UsageInterval v) {
  o.i64(v.at);
  o.i64(v.elapsed);
  o.flag(v.gap);
  o.flag(v.seen);
  o.maybe(v.summaryAt, (v) => o.i64(v));
  o.maybe(v.used, (v) => o.i64(v));
  o.maybe(v.previous, (v) => o.i64(v));
  o.maybe(v.since, (v) => o.i64(v));
  o.f64(v.total);
  o.i64(v.count);
}

typedef UsageReading = ({
  double? cpu,
  bool sleep,
  bool stall,
  int late,
  bool summary,
  int? since,
  double total,
  int count,
  bool spike,
  int lasted,
  double? mean,
});
UsageReading _readUsageReading(In i) => (cpu: i.maybe(() => i.f64()), sleep: i.flag(), stall: i.flag(), late: i.i64(), summary: i.flag(), since: i.maybe(() => i.i64()), total: i.f64(), count: i.i64(), spike: i.flag(), lasted: i.i64(), mean: i.maybe(() => i.f64()));

typedef UsageReply = ({
  UsageClock clock,
  UsageFlight? flight,
  List<UsageRow> waiting,
  String acknowledgements,
});
UsageReply _readUsageReply(In i) => (clock: _readUsageClock(i), flight: i.maybe(() => _readUsageFlight(i)), waiting: i.list(() => _readUsageRow(i)), acknowledgements: i.text());

typedef UsageRow = ({
  String event,
  String body,
  bool urgent,
});
UsageRow _readUsageRow(In i) => (event: i.text(), body: i.text(), urgent: i.flag());

/// A username as it is typed, and the relay it is on, where one is typed after it.
typedef Username = ({
  String name,
  String? relay,
});
Username _readUsername(In i) => (name: i.text(), relay: i.maybe(() => i.text()));

typedef VaultCard = ({
  String id,
  bool once,
  int expires,
});
VaultCard _readVaultCard(In i) => (id: i.text(), once: i.flag(), expires: i.i64());

/// What becomes of a message, and why.
typedef Verdict = ({
  Action action,
  /// The worst found.
  int severity,
  /// The worst first.
  List<Reason> reasons,
});
Verdict _readVerdict(In i) => (action: Action.values[i.u8()], severity: i.u8(), reasons: i.list(() => _readReason(i)));
void _putVerdict(Out o, Verdict v) {
  o.u8(v.action.index);
  o.u8(v.severity);
  o.list(v.reasons, (v) => _putReason(o, v));
}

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

typedef VoucherSeen = ({
  String id,
  int count,
  /// In seconds.
  int until,
});
VoucherSeen _readVoucherSeen(In i) => (id: i.text(), count: i.i64(), until: i.i64());

typedef VpnNode = ({
  String code,
  String city,
  String endpoint,
  String server,
  String api,
  bool full,
  double? lat,
  double? lon,
});
VpnNode _readVpnNode(In i) => (code: i.text(), city: i.text(), endpoint: i.text(), server: i.text(), api: i.text(), full: i.flag(), lat: i.maybe(() => i.f64()), lon: i.maybe(() => i.f64()));

typedef VpnNow = ({
  VpnPhase phase,
  bool wanted,
  String? chosen,
  String? node,
  bool nodesAsked,
  List<VpnNode> nodes,
  VpnUsage? usage,
  VpnProblem? problem,
  String? lease,
  bool buying,
  VpnProblem? buyProblem,
  int perGb,
  List<VpnPack> packs,
});
VpnNow _readVpnNow(In i) => (phase: VpnPhase.values[i.u8()], wanted: i.flag(), chosen: i.maybe(() => i.text()), node: i.maybe(() => i.text()), nodesAsked: i.flag(), nodes: i.list(() => _readVpnNode(i)), usage: i.maybe(() => _readVpnUsage(i)), problem: i.maybe(() => _readVpnProblem(i)), lease: i.maybe(() => i.text()), buying: i.flag(), buyProblem: i.maybe(() => _readVpnProblem(i)), perGb: i.i64(), packs: i.list(() => _readVpnPack(i)));

typedef VpnPack = ({
  int gb,
  int price,
});
VpnPack _readVpnPack(In i) => (gb: i.i64(), price: i.i64());

enum VpnPhase { off, connecting, signing, on }

typedef VpnProblem = ({
  String code,
  String? message,
  bool reconnect,
});
VpnProblem _readVpnProblem(In i) => (code: i.text(), message: i.maybe(() => i.text()), reconnect: i.flag());
void _putVpnProblem(Out o, VpnProblem v) {
  o.text(v.code);
  o.maybe(v.message, (v) => o.text(v));
  o.flag(v.reconnect);
}

typedef VpnResponse = ({
  int status,
  Uint8List body,
});
void _putVpnResponse(Out o, VpnResponse v) {
  o.u32(v.status);
  o.bytes(v.body);
}

typedef VpnSigned = ({
  String value,
  VpnProblem? problem,
});
void _putVpnSigned(Out o, VpnSigned v) {
  o.text(v.value);
  o.maybe(v.problem, (v) => _putVpnProblem(o, v));
}

typedef VpnUsage = ({
  int used,
  int free,
  int extra,
  int limit,
  int resetsAt,
  int mbit,
  String? wallet,
  String? lease,
  int usedFree,
  int usedBought,
  int left,
  bool spent,
});
VpnUsage _readVpnUsage(In i) => (used: i.i64(), free: i.i64(), extra: i.i64(), limit: i.i64(), resetsAt: i.i64(), mbit: i.i64(), wallet: i.maybe(() => i.text()), lease: i.maybe(() => i.text()), usedFree: i.i64(), usedBought: i.i64(), left: i.i64(), spent: i.flag());

enum WaitFor { space, microphone, relay, back, people, discord, discordAudio }

enum WaitLink { connecting, reconnecting, connected, poor, failed }

typedef WaitingOn = ({
  String id,
  WaitLink? way,
});
void _putWaitingOn(Out o, WaitingOn v) {
  o.text(v.id);
  o.maybe(v.way, (v) => o.u8(v.index));
}

/// How payment cards stand, and which address each friend shared.
typedef WalletNews = ({
  List<CardStands> cards,
  List<FriendAddress> friends,
});
WalletNews _readWalletNews(In i) => (cards: i.list(() => _readCardStands(i)), friends: i.list(() => _readFriendAddress(i)));

typedef WalletNow = ({
  bool begun,
  /// The app's own number at WalletConnect is there, without which no wallet is connected.
  bool setUp,
  /// The built-in wallet pays, and not the connected one.
  bool usesOwn,
  WalletPeer? peer,
  /// The chain that the wallet in use is on, and its address there.
  int? chain,
  String? address,
  /// The link that a wallet connects by, while one is awaited.
  String? link,
  /// Why the last try to connect one came to nothing, and the wallet's words for it.
  MoneyNo? problem,
  String problemSaid,
  /// The number of what the connected wallet is asked.
  int? asking,
  /// The link that brings the connected wallet's app to the front, with that.
  String? opens,
  /// The built-in wallet is sending something.
  bool sending,
});
WalletNow _readWalletNow(In i) => (begun: i.flag(), setUp: i.flag(), usesOwn: i.flag(), peer: i.maybe(() => _readWalletPeer(i)), chain: i.maybe(() => i.i64()), address: i.maybe(() => i.text()), link: i.maybe(() => i.text()), problem: i.maybe(() => MoneyNo.values[i.u8()]), problemSaid: i.text(), asking: i.maybe(() => i.i64()), opens: i.maybe(() => i.text()), sending: i.flag());

typedef WalletPeer = ({
  String topic,
  String name,
  String url,
  String about,
  String icon,
  /// Its app can be opened from here by a link.
  bool opens,
});
WalletPeer _readWalletPeer(In i) => (topic: i.text(), name: i.text(), url: i.text(), about: i.text(), icon: i.text(), opens: i.flag());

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

enum WayOut { direct, hop, tor, vpn, hopClosed, torClosed, tlsOnly }

typedef WebHeader = ({
  String name,
  String value,
});
WebHeader _readWebHeader(In i) => (name: i.text(), value: i.text());

/// What a server on the web answered.
typedef WebSaid = ({
  int status,
  Uint8List body,
  /// Its header `x-relay-pass`, by which a relay says that it handed the question on.
  String? passed,
});
void _putWebSaid(Out o, WebSaid v) {
  o.u32(v.status);
  o.bytes(v.body);
  o.maybe(v.passed, (v) => o.text(v));
}

enum WhisperAction { press, hold, release, cancel, toggle, interrupt, resume }

/// Who the microphone is open to, in the order the native gate counts them.
enum WhisperGate { room, closed, aside }

typedef WhisperState = ({
  String? to,
  String? from,
  bool handsFree,
  bool talking,
  bool failed,
  bool blocked,
  bool interrupted,
  bool returned,
});
WhisperState _readWhisperState(In i) => (to: i.maybe(() => i.text()), from: i.maybe(() => i.text()), handsFree: i.flag(), talking: i.flag(), failed: i.flag(), blocked: i.flag(), interrupted: i.flag(), returned: i.flag());

/// What the directory of this account's own relay answered: whose the name is, or in words why it could not be asked.
typedef WhoHere = ({
  AccountKey? who,
  String trouble,
});
void _putWhoHere(Out o, WhoHere v) {
  o.maybe(v.who, (v) => _putAccountKey(o, v));
  o.text(v.trouble);
}

/// Why a word can't be had.
enum WordProblem { shape, reserved }

typedef WorkAddress = ({
  String service,
  String kind,
  String id,
  String url,
  String key,
  String place,
  String part,
  bool unsure,
});
WorkAddress _readWorkAddress(In i) => (service: i.text(), kind: i.text(), id: i.text(), url: i.text(), key: i.text(), place: i.text(), part: i.text(), unsure: i.flag());

typedef WorkBoard = ({
  String title,
  List<WorkLane> lanes,
  int count,
  bool more,
  String? edited,
});
WorkBoard _readWorkBoard(In i) => (title: i.text(), lanes: i.list(() => _readWorkLane(i)), count: i.u32(), more: i.flag(), edited: i.maybe(() => i.text()));

typedef WorkBuild = ({
  String name,
  String tone,
  bool needs,
  bool moving,
  bool waiting,
  bool install,
  bool redeploy,
  bool visit,
});
WorkBuild _readWorkBuild(In i) => (name: i.text(), tone: i.text(), needs: i.flag(), moving: i.flag(), waiting: i.flag(), install: i.flag(), redeploy: i.flag(), visit: i.flag());

typedef WorkCardCandidate = ({
  String url,
  String service,
  String key,
  bool supplied,
  bool embed,
});
void _putWorkCardCandidate(Out o, WorkCardCandidate v) {
  o.text(v.url);
  o.text(v.service);
  o.text(v.key);
  o.flag(v.supplied);
  o.flag(v.embed);
}

typedef WorkCardOrder = ({
  List<int> work,
  List<int> plain,
  int place,
});
WorkCardOrder _readWorkCardOrder(In i) => (work: i.u32s(), plain: i.u32s(), place: i.u32());

typedef WorkCardRow = ({
  int index,
  String kind,
});
WorkCardRow _readWorkCardRow(In i) => (index: i.u32(), kind: i.text());

typedef WorkChange = ({
  String body,
  String? team,
});
WorkChange _readWorkChange(In i) => (body: i.text(), team: i.maybe(() => i.text()));

typedef WorkChoice = ({
  String id,
  String name,
  String tone,
  String colour,
});
WorkChoice _readWorkChoice(In i) => (id: i.text(), name: i.text(), tone: i.text(), colour: i.text());

typedef WorkContext = ({
  bool mine,
  bool event,
  int cards,
  bool media,
  bool reactions,
  int replies,
  bool thread,
  bool reply,
  bool mentioned,
  bool pinned,
  bool edited,
  bool versions,
});
void _putWorkContext(Out o, WorkContext v) {
  o.flag(v.mine);
  o.flag(v.event);
  o.u32(v.cards);
  o.flag(v.media);
  o.flag(v.reactions);
  o.i64(v.replies);
  o.flag(v.thread);
  o.flag(v.reply);
  o.flag(v.mentioned);
  o.flag(v.pinned);
  o.flag(v.edited);
  o.flag(v.versions);
}

typedef WorkDeployment = ({
  String title,
  bool live,
  String branch,
  String url,
  String user,
  String words,
  String error,
  String? action,
  WorkBuild status,
});
WorkDeployment _readWorkDeployment(In i) => (title: i.text(), live: i.flag(), branch: i.text(), url: i.text(), user: i.text(), words: i.text(), error: i.text(), action: i.maybe(() => i.text()), status: _readWorkBuild(i));

typedef WorkDetail = ({
  String name,
  String value,
  String? tone,
});
WorkDetail _readWorkDetail(In i) => (name: i.text(), value: i.text(), tone: i.maybe(() => i.text()));

typedef WorkGitAccount = ({
  int id,
  String login,
  String token,
  String? refreshToken,
});
WorkGitAccount _readWorkGitAccount(In i) => (id: i.i64(), login: i.text(), token: i.text(), refreshToken: i.maybe(() => i.text()));
void _putWorkGitAccount(Out o, WorkGitAccount v) {
  o.i64(v.id);
  o.text(v.login);
  o.text(v.token);
  o.maybe(v.refreshToken, (v) => o.text(v));
}

typedef WorkGitCode = ({
  String code,
  String user,
  int expires,
  int interval,
});
WorkGitCode _readWorkGitCode(In i) => (code: i.text(), user: i.text(), expires: i.i64(), interval: i.i64());

typedef WorkGitNext = ({
  int interval,
  String? token,
  String? refreshToken,
  String? problem,
});
WorkGitNext _readWorkGitNext(In i) => (interval: i.i64(), token: i.maybe(() => i.text()), refreshToken: i.maybe(() => i.text()), problem: i.maybe(() => i.text()));

typedef WorkGitPreview = ({
  String title,
  String summary,
  List<String> facts,
  String visibility,
  String state,
});
WorkGitPreview _readWorkGitPreview(In i) => (title: i.text(), summary: i.text(), facts: i.list(() => i.text()), visibility: i.text(), state: i.text());

typedef WorkGitVault = ({
  List<WorkGitAccount> accounts,
  String data,
});
WorkGitVault _readWorkGitVault(In i) => (accounts: i.list(() => _readWorkGitAccount(i)), data: i.text());

typedef WorkIdentity = ({
  String id,
  String name,
  int more,
  String who,
  String whoId,
  String places,
});
WorkIdentity _readWorkIdentity(In i) => (id: i.text(), name: i.text(), more: i.u32(), who: i.text(), whoId: i.text(), places: i.text());

typedef WorkImage = ({
  String url,
  bool own,
  String name,
});
WorkImage _readWorkImage(In i) => (url: i.text(), own: i.flag(), name: i.text());

typedef WorkInsertion = ({
  int start,
  int end,
});
WorkInsertion _readWorkInsertion(In i) => (start: i.u32(), end: i.u32());

typedef WorkIssue = ({
  String name,
  String tone,
  bool needs,
  bool open,
  bool assign,
  List<int> bars,
});
WorkIssue _readWorkIssue(In i) => (name: i.text(), tone: i.text(), needs: i.flag(), open: i.flag(), assign: i.flag(), bars: i.i64s());

typedef WorkLane = ({
  WorkChoice? choice,
  String name,
  List<String> rows,
  int count,
});
WorkLane _readWorkLane(In i) => (choice: i.maybe(() => _readWorkChoice(i)), name: i.text(), rows: i.list(() => i.text()), count: i.u32());

typedef WorkNotionCard = ({
  WorkNotionRow page,
  String excerpt,
  List<WorkNotionFact> facts,
  List<WorkNotionColumn>? columns,
  String? by,
  bool more,
});
WorkNotionCard _readWorkNotionCard(In i) => (page: _readWorkNotionRow(i), excerpt: i.text(), facts: i.list(() => _readWorkNotionFact(i)), columns: i.maybe(() => i.list(() => _readWorkNotionColumn(i))), by: i.maybe(() => i.text()), more: i.flag());

typedef WorkNotionColumn = ({
  String name,
  String? colour,
  List<WorkNotionRow> rows,
});
WorkNotionColumn _readWorkNotionColumn(In i) => (name: i.text(), colour: i.maybe(() => i.text()), rows: i.list(() => _readWorkNotionRow(i)));

typedef WorkNotionFact = ({
  String name,
  String value,
  String? colour,
});
WorkNotionFact _readWorkNotionFact(In i) => (name: i.text(), value: i.text(), colour: i.maybe(() => i.text()));

typedef WorkNotionRow = ({
  String title,
  String url,
  String? icon,
});
WorkNotionRow _readWorkNotionRow(In i) => (title: i.text(), url: i.text(), icon: i.maybe(() => i.text()));

typedef WorkOfferRow = ({
  String service,
  String host,
  bool unsure,
  bool still,
  bool copy,
  bool supplied,
  bool reads,
  bool open,
  bool skipped,
  bool plain,
});
void _putWorkOfferRow(Out o, WorkOfferRow v) {
  o.text(v.service);
  o.text(v.host);
  o.flag(v.unsure);
  o.flag(v.still);
  o.flag(v.copy);
  o.flag(v.supplied);
  o.flag(v.reads);
  o.flag(v.open);
  o.flag(v.skipped);
  o.flag(v.plain);
}

typedef WorkPage = ({
  String title,
  String url,
  String note,
  String source,
  String words,
  List<WorkProperty> fields,
  List<WorkImage> pictures,
  WorkChoice? state,
  String? owner,
  String ownerId,
  bool ownable,
  String? assign,
  bool needs,
});
WorkPage _readWorkPage(In i) => (title: i.text(), url: i.text(), note: i.text(), source: i.text(), words: i.text(), fields: i.list(() => _readWorkProperty(i)), pictures: i.list(() => _readWorkImage(i)), state: i.maybe(() => _readWorkChoice(i)), owner: i.maybe(() => i.text()), ownerId: i.text(), ownable: i.flag(), assign: i.maybe(() => i.text()), needs: i.flag());

typedef WorkPagePrefs = ({
  String look,
  String skipped,
  bool skips,
});
WorkPagePrefs _readWorkPagePrefs(In i) => (look: i.text(), skipped: i.text(), skips: i.flag());

typedef WorkPost = ({
  WorkAddress link,
  String title,
  String words,
  String place,
  String? owner,
  bool ownable,
  bool needs,
  int edits,
  List<WorkDetail> fields,
  String? state,
  String? tone,
  bool translated,
  String? picture,
  int? at,
});
WorkPost _readWorkPost(In i) => (link: _readWorkAddress(i), title: i.text(), words: i.text(), place: i.text(), owner: i.maybe(() => i.text()), ownable: i.flag(), needs: i.flag(), edits: i.u32(), fields: i.list(() => _readWorkDetail(i)), state: i.maybe(() => i.text()), tone: i.maybe(() => i.text()), translated: i.flag(), picture: i.maybe(() => i.text()), at: i.maybe(() => i.i64()));

typedef WorkPostRun = ({
  int oldest,
  int newest,
});
WorkPostRun _readWorkPostRun(In i) => (oldest: i.u32(), newest: i.u32());

typedef WorkProperty = ({
  String name,
  String value,
  String key,
  WorkChoice? state,
  List<WorkChoice> choices,
});
WorkProperty _readWorkProperty(In i) => (name: i.text(), value: i.text(), key: i.text(), state: i.maybe(() => _readWorkChoice(i)), choices: i.list(() => _readWorkChoice(i)));

typedef WorkRead = ({
  int ticket,
  int version,
  bool reuse,
  String? evicted,
  List<int> order,
  String? error,
  int? shown,
});
WorkRead _readWorkRead(In i) => (ticket: i.u32(), version: i.i64(), reuse: i.flag(), evicted: i.maybe(() => i.text()), order: i.u32s(), error: i.maybe(() => i.text()), shown: i.maybe(() => i.u32()));

typedef WorkReply = ({
  String? error,
  int? wait,
  String? body,
});
WorkReply _readWorkReply(In i) => (error: i.maybe(() => i.text()), wait: i.maybe(() => i.i64()), body: i.maybe(() => i.text()));

typedef WorkRepo = ({
  String repo,
  String path,
  String base,
  String kind,
  String reference,
});
WorkRepo _readWorkRepo(In i) => (repo: i.text(), path: i.text(), base: i.text(), kind: i.text(), reference: i.text());
void _putWorkRepo(Out o, WorkRepo v) {
  o.text(v.repo);
  o.text(v.path);
  o.text(v.base);
  o.text(v.kind);
  o.text(v.reference);
}

typedef WorkRunInput = ({
  int day,
  bool post,
  bool boundary,
});
void _putWorkRunInput(Out o, WorkRunInput v) {
  o.i64(v.day);
  o.flag(v.post);
  o.flag(v.boundary);
}

typedef WorkTranslation = ({
  bool canFlip,
  bool swapped,
  String bubble,
  String? heading,
  String word,
});
WorkTranslation _readWorkTranslation(In i) => (canFlip: i.flag(), swapped: i.flag(), bubble: i.text(), heading: i.maybe(() => i.text()), word: i.text());

typedef WorkVault = ({
  int version,
  String kept,
  List<String> expired,
});
WorkVault _readWorkVault(In i) => (version: i.i64(), kept: i.text(), expired: i.list(() => i.text()));

typedef WorkWatchPlan = ({
  String next,
  bool waiting,
  bool clear,
});
WorkWatchPlan _readWorkWatchPlan(In i) => (next: i.text(), waiting: i.flag(), clear: i.flag());

/// Membership and availability are checked again whenever a reference is used.
typedef WorkspaceAccess = ({
  String provider,
  String account,
  String team,
  String chat,
  String parent,
  bool synced,
  bool hidden,
  bool ready,
  bool connected,
  bool member,
  bool thread,
  bool threads,
  bool muted,
  bool channelMuted,
  bool archived,
  bool canSend,
  int slowmode,
});
void _putWorkspaceAccess(Out o, WorkspaceAccess v) {
  o.text(v.provider);
  o.text(v.account);
  o.text(v.team);
  o.text(v.chat);
  o.text(v.parent);
  o.flag(v.synced);
  o.flag(v.hidden);
  o.flag(v.ready);
  o.flag(v.connected);
  o.flag(v.member);
  o.flag(v.thread);
  o.flag(v.threads);
  o.flag(v.muted);
  o.flag(v.channelMuted);
  o.flag(v.archived);
  o.flag(v.canSend);
  o.u32(v.slowmode);
}

/// The seven strings kept in the provider's cache, in order.
typedef WorkspaceAddress = ({
  String provider,
  String account,
  String team,
  String chat,
  String parent,
  String root,
  String message,
});
WorkspaceAddress _readWorkspaceAddress(In i) => (provider: i.text(), account: i.text(), team: i.text(), chat: i.text(), parent: i.text(), root: i.text(), message: i.text());
void _putWorkspaceAddress(Out o, WorkspaceAddress v) {
  o.text(v.provider);
  o.text(v.account);
  o.text(v.team);
  o.text(v.chat);
  o.text(v.parent);
  o.text(v.root);
  o.text(v.message);
}

enum WorkspaceChange { saved, following, edited, reaction, reply, deleted, gap }

typedef WorkspaceChildren = ({
  String parent,
  List<String> threads,
});
WorkspaceChildren _readWorkspaceChildren(In i) => (parent: i.text(), threads: i.list(() => i.text()));

typedef WorkspaceCollection = ({
  String name,
  int colour,
  String icon,
  bool quiet,
  List<String> channels,
  List<String> pins,
  List<String> notes,
  List<WorkspaceTask> tasks,
});
WorkspaceCollection _readWorkspaceCollection(In i) => (name: i.text(), colour: i.i64(), icon: i.text(), quiet: i.flag(), channels: i.list(() => i.text()), pins: i.list(() => i.text()), notes: i.list(() => i.text()), tasks: i.list(() => _readWorkspaceTask(i)));
void _putWorkspaceCollection(Out o, WorkspaceCollection v) {
  o.text(v.name);
  o.i64(v.colour);
  o.text(v.icon);
  o.flag(v.quiet);
  o.list(v.channels, (v) => o.text(v));
  o.list(v.pins, (v) => o.text(v));
  o.list(v.notes, (v) => o.text(v));
  o.list(v.tasks, (v) => _putWorkspaceTask(o, v));
}

typedef WorkspaceEdit = ({
  WorkspaceEditKind action,
  int space,
  int row,
  String value,
});
void _putWorkspaceEdit(Out o, WorkspaceEdit v) {
  o.u8(v.action.index);
  o.u32(v.space);
  o.u32(v.row);
  o.text(v.value);
}

enum WorkspaceEditKind { create, rename, remove, earlier, colour, icon, quiet, channel, pin, unpin, note, removeNote, task, removeTask, toggleTask }

enum WorkspaceEffect { openSource, save, follow, draft }

typedef WorkspaceMemberRow = ({
  String id,
  bool me,
  bool owner,
  bool admin,
  String? phone,
});
void _putWorkspaceMemberRow(Out o, WorkspaceMemberRow v) {
  o.text(v.id);
  o.flag(v.me);
  o.flag(v.owner);
  o.flag(v.admin);
  o.maybe(v.phone, (v) => o.text(v));
}

typedef WorkspaceMention = ({
  String id,
  bool mine,
  bool event,
  bool blocked,
  String? thread,
  String? reply,
  String? author,
  bool mentioned,
  bool unread,
});
void _putWorkspaceMention(Out o, WorkspaceMention v) {
  o.text(v.id);
  o.flag(v.mine);
  o.flag(v.event);
  o.flag(v.blocked);
  o.maybe(v.thread, (v) => o.text(v));
  o.maybe(v.reply, (v) => o.text(v));
  o.maybe(v.author, (v) => o.text(v));
  o.flag(v.mentioned);
  o.flag(v.unread);
}

/// Facts about the requested ids. No message text crosses for these checks.
typedef WorkspaceMessageState = ({
  bool rootPresent,
  String? messageRoot,
  bool sending,
  int? latestMine,
});
void _putWorkspaceMessageState(Out o, WorkspaceMessageState v) {
  o.flag(v.rootPresent);
  o.maybe(v.messageRoot, (v) => o.text(v));
  o.flag(v.sending);
  o.maybe(v.latestMine, (v) => o.i64(v));
}

enum WorkspaceOutcome { completed, denied, stale, unavailable, full, cancelled }

typedef WorkspacePage = ({
  List<ChannelGroup> groups,
  List<WorkspaceChildren> children,
  List<String> direct,
});
WorkspacePage _readWorkspacePage(In i) => (groups: i.list(() => _readChannelGroup(i)), children: i.list(() => _readWorkspaceChildren(i)), direct: i.list(() => i.text()));

typedef WorkspacePerson = ({
  String id,
  String role,
  List<String> actions,
});
WorkspacePerson _readWorkspacePerson(In i) => (id: i.text(), role: i.text(), actions: i.list(() => i.text()));

typedef WorkspaceProjection = ({
  String kept,
  List<WorkspaceSource> items,
  WorkspaceOutcome result,
});
WorkspaceProjection _readWorkspaceProjection(In i) => (kept: i.text(), items: i.list(() => _readWorkspaceSource(i)), result: WorkspaceOutcome.values[i.u8()]);

/// Chats come first. A joined channel known only to the directory has no chat yet.
typedef WorkspaceRow = ({
  String id,
  String name,
  LinkedKind kind,
  int at,
  bool directory,
  bool revoked,
  LinkedChannel? channel,
});
void _putWorkspaceRow(Out o, WorkspaceRow v) {
  o.text(v.id);
  o.text(v.name);
  o.u8(v.kind.index);
  o.i64(v.at);
  o.flag(v.directory);
  o.flag(v.revoked);
  o.maybe(v.channel, (v) => _putLinkedChannel(o, v));
}

typedef WorkspaceSource = ({
  String plugin,
  WorkspaceAddress address,
  String handle,
  String label,
  int expires,
  WorkspaceChange change,
});
WorkspaceSource _readWorkspaceSource(In i) => (plugin: i.text(), address: _readWorkspaceAddress(i), handle: i.text(), label: i.text(), expires: i.i64(), change: WorkspaceChange.values[i.u8()]);

typedef WorkspaceTask = ({
  String title,
  bool done,
});
WorkspaceTask _readWorkspaceTask(In i) => (title: i.text(), done: i.flag());
void _putWorkspaceTask(Out o, WorkspaceTask v) {
  o.text(v.title);
  o.flag(v.done);
}

typedef WorkspaceTexted = ({
  String id,
  String? number,
  bool texter,
  bool me,
});
WorkspaceTexted _readWorkspaceTexted(In i) => (id: i.text(), number: i.maybe(() => i.text()), texter: i.flag(), me: i.flag());

enum WorkspaceUpdate { restore, list, save, purge, observe, gap }

typedef WorkspaceVoice = ({
  String id,
  String name,
  String category,
  String categoryId,
  int categoryPosition,
  int position,
});
void _putWorkspaceVoice(Out o, WorkspaceVoice v) {
  o.text(v.id);
  o.text(v.name);
  o.text(v.category);
  o.text(v.categoryId);
  o.i64(v.categoryPosition);
  o.i64(v.position);
}

/// A secret for the holder of a key, and what tells them of it.
typedef Wrapped = ({
  /// What goes to them: 1,088 bytes.
  Uint8List sent,
  /// The secret, 32 bytes, which both have then.
  Uint8List secret,
});
Wrapped _readWrapped(In i) => (sent: i.bytes(), secret: i.bytes());

bool workToken(String service, String value) => _door.call(0, (o) {
      o.text(service);
      o.text(value);
    }, (i) => i.flag());

String workWords(String value, int most) => _door.call(1, (o) {
      o.text(value);
      o.u32(most);
    }, (i) => i.text());

String workUrl(String value) => _door.call(2, (o) => o.text(value), (i) => i.text());

WorkAddress? workLink(String url) => _door.call(3, (o) => o.text(url), (i) => i.maybe(() => _readWorkAddress(i)));

List<WorkAddress> workLinks(String text, int most) => _door.call(4, (o) {
      o.text(text);
      o.i64(most);
    }, (i) => i.list(() => _readWorkAddress(i)));

List<WorkAddress> workNotionLinks(String text, int most) => _door.call(5, (o) {
      o.text(text);
      o.i64(most);
    }, (i) => i.list(() => _readWorkAddress(i)));

WorkRepo? workGithub(String url) => _door.call(6, (o) => o.text(url), (i) => i.maybe(() => _readWorkRepo(i)));

WorkAddress? workSubject(LinkedCard card) => _door.call(7, (o) => _putLinkedCard(o, card), (i) => i.maybe(() => _readWorkAddress(i)));

String workTone(String words) => _door.call(8, (o) => o.text(words), (i) => i.text());

WorkPost? workPost({LinkedCard? card, required String said, int? at, WorkContext? context}) => _door.call(9, (o) {
      o.maybe(card, (v) => _putLinkedCard(o, v));
      o.text(said);
      o.maybe(at, (v) => o.i64(v));
      o.maybe(context, (v) => _putWorkContext(o, v));
    }, (i) => i.maybe(() => _readWorkPost(i)));

String workVaultKey(String user) => _door.call(10, (o) => o.text(user), (i) => i.text());

WorkReply workHttp({required String method, required int status, required String body, int? delay, required bool retried}) => _door.call(11, (o) {
      o.text(method);
      o.i64(status);
      o.text(body);
      o.maybe(delay, (v) => o.i64(v));
      o.flag(retried);
    }, (i) => _readWorkReply(i));

WorkReply workGraph(String words, String body) => _door.call(12, (o) {
      o.text(words);
      o.text(body);
    }, (i) => _readWorkReply(i));

String? workAccount(String body) => _door.call(13, (o) => o.text(body), (i) => i.maybe(() => i.text()));

int workTurns(String service) => _door.call(14, (o) => o.text(service), (i) => i.u32());

String workGitKey(String address) => _door.call(24, (o) => o.text(address), (i) => i.text());

List<WorkGitAccount>? workGitLoad(String data) => _door.call(25, (o) => o.text(data), (i) => i.maybe(() => i.list(() => _readWorkGitAccount(i))));

WorkGitVault workGitChange({required List<WorkGitAccount> previous, required int id, WorkGitAccount? account, required bool rotating}) => _door.call(26, (o) {
      o.list(previous, (v) => _putWorkGitAccount(o, v));
      o.i64(id);
      o.maybe(account, (v) => _putWorkGitAccount(o, v));
      o.flag(rotating);
    }, (i) => _readWorkGitVault(i));

WorkGitCode? workGitStart(String body, int now) => _door.call(27, (o) {
      o.text(body);
      o.i64(now);
    }, (i) => i.maybe(() => _readWorkGitCode(i)));

int workGitWait(int interval) => _door.call(28, (o) => o.i64(interval), (i) => i.i64());

WorkGitNext workGitNext(String body, int interval) => _door.call(29, (o) {
      o.text(body);
      o.i64(interval);
    }, (i) => _readWorkGitNext(i));

String workGitStep({required int status, required bool account, bool? private}) => _door.call(30, (o) {
      o.i64(status);
      o.flag(account);
      o.maybe(private, (v) => o.flag(v));
    }, (i) => i.text());

WorkGitPreview? workGitPreview({required WorkRepo link, required String repo, required String item, String? date}) => _door.call(31, (o) {
      _putWorkRepo(o, link);
      o.text(repo);
      o.text(item);
      o.maybe(date, (v) => o.text(v));
    }, (i) => i.maybe(() => _readWorkGitPreview(i)));

String? workNotionError(int status) => _door.call(32, (o) => o.i64(status), (i) => i.maybe(() => i.text()));

String workNotionColour(String value) => _door.call(33, (o) => o.text(value), (i) => i.text());

bool workFieldIs(String name, String what) => _door.call(34, (o) {
      o.text(name);
      o.text(what);
    }, (i) => i.flag());

String workPriority(String value) => _door.call(35, (o) => o.text(value), (i) => i.text());

WorkNotionCard workNotionCard({required String url, required bool database, required String record, required String children}) => _door.call(36, (o) {
      o.text(url);
      o.flag(database);
      o.text(record);
      o.text(children);
    }, (i) => _readWorkNotionCard(i));

WorkPage workPersonalPage({required String row, required String source, required String blocks, required String who}) => _door.call(37, (o) {
      o.text(row);
      o.text(source);
      o.text(blocks);
      o.text(who);
    }, (i) => _readWorkPage(i));

WorkBoard workPersonalBoard({required String db, required String source, required String rows}) => _door.call(38, (o) {
      o.text(db);
      o.text(source);
      o.text(rows);
    }, (i) => _readWorkBoard(i));

String? workNotionChange({required String key, required String id, required String name}) => _door.call(39, (o) {
      o.text(key);
      o.text(id);
      o.text(name);
    }, (i) => i.maybe(() => i.text()));

String? workNotionAssign({required String body, required String action, required String who}) => _door.call(40, (o) {
      o.text(body);
      o.text(action);
      o.text(who);
    }, (i) => i.maybe(() => i.text()));

String workNotionComment(String page, String words) => _door.call(41, (o) {
      o.text(page);
      o.text(words);
    }, (i) => i.text());

WorkDeployment workDeploy(String body, String team) => _door.call(42, (o) {
      o.text(body);
      o.text(team);
    }, (i) => _readWorkDeployment(i));

WorkChange? workRedeploy(String action, String title) => _door.call(43, (o) {
      o.text(action);
      o.text(title);
    }, (i) => i.maybe(() => _readWorkChange(i)));

String? workIssueChange(String action, String who) => _door.call(44, (o) {
      o.text(action);
      o.text(who);
    }, (i) => i.maybe(() => i.text()));

List<WorkChoice> workPriorities() => _door.call(45, (o) {}, (i) => i.list(() => _readWorkChoice(i)));

String? workLinearChange({required String key, required String id, required String name}) => _door.call(46, (o) {
      o.text(key);
      o.text(id);
      o.text(name);
    }, (i) => i.maybe(() => i.text()));

String workVersion(String body) => _door.call(47, (o) => o.text(body), (i) => i.text());

List<String> workPlatforms(List<String> values) => _door.call(48, (o) => o.list(values, (v) => o.text(v)), (i) => i.list(() => i.text()));

WorkIdentity? workIdentity({required String service, required String person, required String places}) => _door.call(49, (o) {
      o.text(service);
      o.text(person);
      o.text(places);
    }, (i) => i.maybe(() => _readWorkIdentity(i)));

List<String> workScopes({required String places, required String place, required String host}) => _door.call(50, (o) {
      o.text(places);
      o.text(place);
      o.text(host);
    }, (i) => i.list(() => i.text()));

bool workDeployment(String id) => _door.call(51, (o) => o.text(id), (i) => i.flag());

WorkBuild workBuild(String kind, String body) => _door.call(52, (o) {
      o.text(kind);
      o.text(body);
    }, (i) => _readWorkBuild(i));

WorkIssue workIssue(String body, String who) => _door.call(53, (o) {
      o.text(body);
      o.text(who);
    }, (i) => _readWorkIssue(i));

String workLinearTone(String kind) => _door.call(54, (o) => o.text(kind), (i) => i.text());

List<WorkChoice> workLinearStates(String body) => _door.call(55, (o) => o.text(body), (i) => i.list(() => _readWorkChoice(i)));

bool workLinearNeeds({required String state, required bool owner, required int priority}) => _door.call(56, (o) {
      o.text(state);
      o.flag(owner);
      o.i64(priority);
    }, (i) => i.flag());

bool workSource(String id) => _door.call(57, (o) => o.text(id), (i) => i.flag());

WorkImage? workImage(String body, String? frame) => _door.call(58, (o) {
      o.text(body);
      o.maybe(frame, (v) => o.text(v));
    }, (i) => i.maybe(() => _readWorkImage(i)));

/// The two saved preferences. Unknown apps and duplicate names go away on the next change.
WorkPagePrefs workPagePreferences({required String look, required String skipped, required String service, bool? skip}) => _door.call(59, (o) {
      o.text(look);
      o.text(skipped);
      o.text(service);
      o.maybe(skip, (v) => o.flag(v));
    }, (i) => _readWorkPagePrefs(i));

/// A pasted GitHub link deserves a suggestion, typing one character at a time does not.
WorkInsertion? workGithubInsertion({required bool focus, required bool collapsed, required int start, required int end, required int length}) => _door.call(60, (o) {
      o.flag(focus);
      o.flag(collapsed);
      o.i64(start);
      o.i64(end);
      o.i64(length);
    }, (i) => i.maybe(() => _readWorkInsertion(i)));

bool workGithubOffer(bool dismissed, bool decided) => _door.call(61, (o) {
      o.flag(dismissed);
      o.flag(decided);
    }, (i) => i.flag());

/// Cheap rejection before unpacking every URL in an ordinary message.
bool workMayLink(String text) => _door.call(62, (o) => o.text(text), (i) => i.flag());

/// One renderer per distinct destination. All work links occupy one place, even when mixed with ordinary cards.
WorkCardOrder workCardOrder({required List<WorkCardCandidate> links, required bool web, required bool github, bool? others}) => _door.call(63, (o) {
      o.list(links, (v) => _putWorkCardCandidate(o, v));
      o.flag(web);
      o.flag(github);
      o.maybe(others, (v) => o.flag(v));
    }, (i) => _readWorkCardOrder(i));

/// A supplied account or a bot's copy needs no offer. The host may have no widget for a plain result.
List<WorkCardRow> workCardRows({required List<WorkOfferRow> entries, required bool offer, required bool web, required bool loaded}) => _door.call(64, (o) {
      o.list(entries, (v) => _putWorkOfferRow(o, v));
      o.flag(offer);
      o.flag(web);
      o.flag(loaded);
    }, (i) => i.list(() => _readWorkCardRow(i)));

/// Fall back to a plain preview only when the link can be public and no supplied reader owns it.
bool workCardFallback({required String service, required String host, required bool unsure, required bool supplied, required bool item, required String trouble}) => _door.call(65, (o) {
      o.text(service);
      o.text(host);
      o.flag(unsure);
      o.flag(supplied);
      o.flag(item);
      o.text(trouble);
    }, (i) => i.flag());

/// Whose accounts to use, and whether a connected one is needed.
String workPageSource({required String service, required bool web, required bool github}) => _door.call(66, (o) {
      o.text(service);
      o.flag(web);
      o.flag(github);
    }, (i) => i.text());

/// A cancelled request must never start another read under the circle's account.
String workCircleSource(bool mine, String? trouble) => _door.call(67, (o) {
      o.flag(mine);
      o.maybe(trouble, (v) => o.text(v));
    }, (i) => i.text());

/// Start a read without showing data belonging to the previous account.
WorkWatchPlan workWatchPlan({required bool source, required bool ready, required bool reads, required bool kept, required bool error}) => _door.call(68, (o) {
      o.flag(source);
      o.flag(ready);
      o.flag(reads);
      o.flag(kept);
      o.flag(error);
    }, (i) => _readWorkWatchPlan(i));

/// Oldest first, by inclusive index in the newest-first input. Only runs of at least two are grouped.
List<WorkPostRun> workPostRuns(List<WorkRunInput> rows) => _door.call(69, (o) => o.list(rows, (v) => _putWorkRunInput(o, v)), (i) => i.list(() => _readWorkPostRun(i)));

/// The words preceding a bot's post, without the separator added by the bot.
String workPostSaid(String text) => _door.call(70, (o) => o.text(text), (i) => i.text());

/// Visible wording and the action for swapping it back.
WorkTranslation workTranslation({required String text, String? original, required bool busy, required bool flipped, String? note, String? flipNote, required String showShown, required String showOriginal}) => _door.call(71, (o) {
      o.text(text);
      o.maybe(original, (v) => o.text(v));
      o.flag(busy);
      o.flag(flipped);
      o.maybe(note, (v) => o.text(v));
      o.maybe(flipNote, (v) => o.text(v));
      o.text(showShown);
      o.text(showOriginal);
    }, (i) => _readWorkTranslation(i));

/// Totals and channels to mention in the report. Closed channels have a line of their own.
CopyReportSummary copyReportSummary({required List<CopyChannelResult> channels, required List<String> unpicked, required List<String> hidden}) => _door.call(72, (o) {
      o.list(channels, (v) => _putCopyChannelResult(o, v));
      o.list(unpicked, (v) => o.text(v));
      o.list(hidden, (v) => o.text(v));
    }, (i) => _readCopyReportSummary(i));

String copyReportNames(List<String> names) => _door.call(73, (o) => o.list(names, (v) => o.text(v)), (i) => i.text());

/// Strict ISO day. Parsing dates on the device alone accepts the 31st of April.
String? copyCalendarDay(String input) => _door.call(74, (o) => o.text(input), (i) => i.maybe(() => i.text()));

/// A missing endpoint never turns a bounded copy into a request for all messages.
CopySelection copySelection(CopyPage page) => _door.call(75, (o) => _putCopyPage(o, page), (i) => _readCopySelection(i));

/// A new server can be selected while the last layout is still being read.
bool copyLayoutCurrent({required bool mounted, required int asked, required int current}) => _door.call(76, (o) {
      o.flag(mounted);
      o.i64(asked);
      o.i64(current);
    }, (i) => i.flag());

/// What to report for a channel and which controls remain.
CopyPageProgress copyPageProgress({required bool over, required bool cancelled, required bool plan, required bool failed, required bool waiting}) => _door.call(77, (o) {
      o.flag(over);
      o.flag(cancelled);
      o.flag(plan);
      o.flag(failed);
      o.flag(waiting);
    }, (i) => _readCopyPageProgress(i));

bool copyArchiveMore({required bool index, required int pages, required int chunks}) => _door.call(78, (o) {
      o.flag(index);
      o.u32(pages);
      o.u32(chunks);
    }, (i) => i.flag());

/// The host retains the actual messages. Most pages append without sorting the archive again.
ArchiveAddition copyArchiveAdd(int? last, List<ArchivePageEntry> entries) => _door.call(79, (o) {
      o.maybe(last, (v) => o.i64(v));
      o.list(entries, (v) => _putArchivePageEntry(o, v));
    }, (i) => _readArchiveAddition(i));

List<int> copyArchiveOrder(List<int> times) => _door.call(80, (o) => o.i64s(times), (i) => i.u32s());

/// Handle a token entered in settings. The host performs the request and writes the vault.
String workLoginAction({required String service, required bool browser, required String input, required bool busy, required bool active}) => _door.call(81, (o) {
      o.text(service);
      o.flag(browser);
      o.text(input);
      o.flag(busy);
      o.flag(active);
    }, (i) => i.text());

/// A change may be applied only while it still names the same integration.
bool workCircleCurrent({required bool editing, required bool sameOwner, required bool sameToken, bool? before, bool? now}) => _door.call(82, (o) {
      o.flag(editing);
      o.flag(sameOwner);
      o.flag(sameToken);
      o.maybe(before, (v) => o.flag(v));
      o.maybe(now, (v) => o.flag(v));
    }, (i) => i.flag());

/// Whether a space has a usable Notion reader.
bool workCircleReader({required bool web, required bool enabled, required bool token}) => _door.call(83, (o) {
      o.flag(web);
      o.flag(enabled);
      o.flag(token);
    }, (i) => i.flag());

/// Nothing done on the old account should open a browser after a switch.
bool workLoginCurrent({required bool mounted, required int attempt, required int current, required bool signedIn, required bool active}) => _door.call(84, (o) {
      o.flag(mounted);
      o.i64(attempt);
      o.i64(current);
      o.flag(signedIn);
      o.flag(active);
    }, (i) => i.flag());

/// Finds `query` in rows whose texts are folded as it is, `words` being its words. No more than `limit`; 0 for
/// all.
SearchFound searchRows({required List<SearchRow> rows, required Matching matching, required String query, required List<String> words, required int limit}) => _door.call(85, (o) {
      o.list(rows, (v) => _putSearchRow(o, v));
      o.u8(matching.index);
      o.text(query);
      o.list(words, (v) => o.text(v));
      o.u32(limit);
    }, (i) => _readSearchFound(i));

/// The contacts as their page lists them, each person once and friends first. `friends` are those by username, who
/// are added where nobody listed has theirs. `on_phone` are the numbers the phone itself found for what was typed.
/// `whom` is `all`, `phone`, `friends` or a network.
List<SearchSomeone> searchPeople({required List<SearchPhoned> phone, required List<SearchContact> contacts, required List<SearchPhoned> friends, required String whom, required String typed, required List<String> onPhone}) => _door.call(86, (o) {
      o.list(phone, (v) => _putSearchPhoned(o, v));
      o.list(contacts, (v) => _putSearchContact(o, v));
      o.list(friends, (v) => _putSearchPhoned(o, v));
      o.text(whom);
      o.text(typed);
      o.list(onPhone, (v) => o.text(v));
    }, (i) => i.list(() => _readSearchSomeone(i)));

/// What two ways to write a number agree in. Empty for what is no number.
String searchNumber(String number) => _door.call(87, (o) => o.text(number), (i) => i.text());

/// The places of the `most` of these who are best offered for what is written after an `@`.
List<int> searchMembers({required List<SearchMember> among, required String written, required int most}) => _door.call(88, (o) {
      o.list(among, (v) => _putSearchMember(o, v));
      o.text(written);
      o.u32(most);
    }, (i) => i.u32s());

/// The places of the `most` settings that answer best.
List<int> searchSettings({required List<SearchSetting> all, required String typed, required int most}) => _door.call(89, (o) {
      o.list(all, (v) => _putSearchSetting(o, v));
      o.text(typed);
      o.u32(most);
    }, (i) => i.u32s());

/// The places of the texts in which every word that was typed begins a word.
List<int> searchWords(List<String> texts, String typed) => _door.call(90, (o) {
      o.list(texts, (v) => o.text(v));
      o.text(typed);
    }, (i) => i.u32s());

/// Where the `@` is of a name that is being written at the cursor, outside the mentions already `made`.
int? searchNameAt({required String words, required int cursor, required List<SearchMade> made}) => _door.call(91, (o) {
      o.text(words);
      o.u32(cursor);
      o.list(made, (v) => _putSearchMade(o, v));
    }, (i) => i.maybe(() => i.u32()));

/// Where the `:` is of an emoji's code that is being written at the cursor.
int? searchCodeAt(String words, int cursor) => _door.call(92, (o) {
      o.text(words);
      o.u32(cursor);
    }, (i) => i.maybe(() => i.u32()));

/// Takes the app's list of emoji, and gives those that are drawn everywhere.
List<EmojiShown> emojiRead(String list) => _door.call(93, (o) => o.text(list), (i) => i.list(() => _readEmojiShown(i)));

/// The places of the `most` that answer best.
List<int> emojiFind(String typed, int most) => _door.call(94, (o) {
      o.text(typed);
      o.u32(most);
    }, (i) => i.u32s());

/// The `most` to offer for the start of a code. Those used `lately` come before others that fit as well.
List<EmojiOffered> emojiOffered({required String written, required List<String> lately, required int most}) => _door.call(95, (o) {
      o.text(written);
      o.list(lately, (v) => o.text(v));
      o.u32(most);
    }, (i) => i.list(() => _readEmojiOffered(i)));

/// The emoji a code is for.
String? emojiNamed(String code) => _door.call(96, (o) => o.text(code), (i) => i.maybe(() => i.text()));

/// Known senders and the domains their icons belong to.
List<CodeCompany> codeCompanies() => _door.call(115, (o) {}, (i) => i.list(() => _readCodeCompany(i)));

/// The first known sender named, by its position in code_companies.
int? codeCompany(String text) => _door.call(116, (o) => o.text(text), (i) => i.maybe(() => i.u32()));

/// A display name only. No domain is inferred for an unknown sender.
String? codeSender(String text) => _door.call(117, (o) => o.text(text), (i) => i.maybe(() => i.text()));

/// Message actions, suggested replies and the time to follow up on a promise. Local wall time in milliseconds.
MessageOffers messageOffers(String text, int now) => _door.call(118, (o) {
      o.text(text);
      o.i64(now);
    }, (i) => _readMessageOffers(i));

/// An hour from now, this evening or the next, and tomorrow morning.
List<int> messageReminders(int now) => _door.call(119, (o) => o.i64(now), (i) => i.i64s());

/// What to read to catch up, after the person's last reply.
ReplySummary? replySummary(List<ReplyLine> recent) => _door.call(120, (o) => o.list(recent, (v) => _putReplyLine(o, v)), (i) => i.maybe(() => _readReplySummary(i)));

/// The models available on a phone, in display order.
List<TranslationLanguage> translationLanguages() => _door.call(121, (o) {}, (i) => i.list(() => _readTranslationLanguage(i)));

/// A model's tag, from a language code or a name that was typed.
String? translationTag(String said, bool names) => _door.call(122, (o) {
      o.text(said);
      o.flag(names);
    }, (i) => i.maybe(() => i.text()));

/// The chosen model with the device's own language as fallback.
String translationTarget(String? chosen, String? language) => _door.call(123, (o) {
      o.maybe(chosen, (v) => o.text(v));
      o.maybe(language, (v) => o.text(v));
    }, (i) => i.text());

/// Whether there are enough words to identify their language.
bool translationWorth(String text) => _door.call(124, (o) => o.text(text), (i) => i.flag());

/// Whether to translate automatically and which action to put in the message menu.
TranslationDecision translationDecision({required String text, bool? outgoing, required bool hasId, required bool canTranslate, required bool auto, required bool asked, required bool held, required bool translated, required bool flipped}) => _door.call(125, (o) {
      o.text(text);
      o.maybe(outgoing, (v) => o.flag(v));
      o.flag(hasId);
      o.flag(canTranslate);
      o.flag(auto);
      o.flag(asked);
      o.flag(held);
      o.flag(translated);
      o.flag(flipped);
    }, (i) => _readTranslationDecision(i));

/// A device translation, a progress note, or another try after a wait in milliseconds.
TranslationView? translationView({required String original, required String state, String? text, required bool asked}) => _door.call(126, (o) {
      o.text(original);
      o.text(state);
      o.maybe(text, (v) => o.text(v));
      o.flag(asked);
    }, (i) => i.maybe(() => _readTranslationView(i)));

/// Cuts a chat, given oldest first, into sections. `words` are those of its newest messages, the last of them
/// the newest's: as many as `reach`, and five more to look back on.
List<TopicSection> topicSections({required TopicRules rules, required List<TopicMark> marks, required List<List<int>> words}) => _door.call(133, (o) {
      _putTopicRules(o, rules);
      o.list(marks, (v) => _putTopicMark(o, v));
      o.list(words, (v) => o.u32s(v));
    }, (i) => i.list(() => _readTopicSection(i)));

/// Cuts each message into as few pieces as fit its room. One that fits, or says nothing, is one piece.
List<List<RecapPiece>> recapPieces(List<RecapLine> lines) => _door.call(134, (o) => o.list(lines, (v) => _putRecapLine(o, v)), (i) => i.list(() => i.list(() => _readRecapPiece(i))));

/// A key anywhere in a text, in its compressed form.
Uint8List? smsKeyIn(String body) => _door.call(135, (o) => o.text(body), (i) => i.maybe(() => i.bytes()));

/// The phone's public key as it goes by SMS.
String smsKeyText(Uint8List key, bool note) => _door.call(136, (o) {
      o.bytes(key);
      o.flag(note);
    }, (i) => i.text());

/// Updates the public record, preserving any fields the phone has added. For Receive, value is a public key in base64.
SmsPeer? smsChange({required String record, required String address, required SmsChange change, required String value}) => _door.call(137, (o) {
      o.text(record);
      o.text(address);
      o.u8(change.index);
      o.text(value);
    }, (i) => i.maybe(() => _readSmsPeer(i)));

/// A public key's short name.
String smsFingerprint(Uint8List key) => _door.call(138, (o) => o.bytes(key), (i) => i.text());

/// The thirty digits both phones show for a conversation by number.
String smsSafety(Uint8List a, Uint8List b) => _door.call(139, (o) {
      o.bytes(a);
      o.bytes(b);
    }, (i) => i.text());

/// Words under an established conversation key. The carrier's alphabet has no padding requirement.
String? smsSeal(Uint8List pair, String words) => _door.call(140, (o) {
      o.bytes(pair);
      o.text(words);
    }, (i) => i.maybe(() => i.text()));

/// Opens a sealed text. Never substitutes the wire text on failure.
String? smsOpen(Uint8List pair, String body) => _door.call(141, (o) {
      o.bytes(pair);
      o.text(body);
    }, (i) => i.maybe(() => i.text()));

/// What the message and the list show for the same provider row.
SmsReading smsRead(Uint8List? pair, String body) => _door.call(142, (o) {
      o.maybe(pair, (v) => o.bytes(v));
      o.text(body);
    }, (i) => _readSmsReading(i));

/// A text carrying the invisible hello. The phone must also compare its segment count before sending.
String? smsHello({required String body, required bool detect, required bool declined, required String state, required int marked, required int now}) => _door.call(143, (o) {
      o.text(body);
      o.flag(detect);
      o.flag(declined);
      o.text(state);
      o.i64(marked);
      o.i64(now);
    }, (i) => i.maybe(() => i.text()));

/// Whether this text tells the receiving phone that the sender has Uplink.
bool smsKnown(String body) => _door.call(144, (o) => o.text(body), (i) => i.flag());

/// The background this text names.
String? smsBackgroundIn(String body) => _door.call(145, (o) => o.text(body), (i) => i.maybe(() => i.text()));

/// Writes a shared background where the value can travel in a message.
String? smsBackground(String value, bool bare) => _door.call(146, (o) {
      o.text(value);
      o.flag(bare);
    }, (i) => i.maybe(() => i.text()));

/// Whether this conversation takes the background it was sent.
bool smsWear({required int thread, required String value, required bool accept, required bool picture}) => _door.call(147, (o) {
      o.i64(thread);
      o.text(value);
      o.flag(accept);
      o.flag(picture);
    }, (i) => i.flag());

/// A send result, including the carrier's own answer where Android reports success.
MmsOutcome mmsOutcome({required int code, required int http, int? status, required String said, required int tries}) => _door.call(148, (o) {
      o.i32(code);
      o.i32(http);
      o.maybe(status, (v) => o.u8(v));
      o.text(said);
      o.i32(tries);
    }, (i) => _readMmsOutcome(i));

/// A retry alarm can act only on a message still in the outbox.
int? mmsNextTry(bool inOutbox, int tries) => _door.call(149, (o) {
      o.flag(inOutbox);
      o.i32(tries);
    }, (i) => i.maybe(() => i.i32()));

/// What goes beside a failed message and in the phone's record of the last send or fetch.
String mmsReason({required int code, required int http, required bool download}) => _door.call(150, (o) {
      o.i32(code);
      o.i32(http);
      o.flag(download);
    }, (i) => i.text());

/// The message service's reply, where it did not accept a message.
String? mmsRefusal(int? status, String said) => _door.call(151, (o) {
      o.maybe(status, (v) => o.u8(v));
      o.text(said);
    }, (i) => i.maybe(() => i.text()));

/// Some carriers want the transaction id after a final equals sign. A 404 gets one more try with it.
MmsFetch mmsFetch({required String location, required String transaction, required bool append, required int http}) => _door.call(152, (o) {
      o.text(location);
      o.text(transaction);
      o.flag(append);
      o.i32(http);
    }, (i) => _readMmsFetch(i));

/// Updates the phone's waiting set. A location without a subscription is removed.
MmsQueue mmsWaiting({required List<String> lines, String? location, required String transaction, int? subscription, required int now}) => _door.call(153, (o) {
      o.list(lines, (v) => o.text(v));
      o.maybe(location, (v) => o.text(v));
      o.text(transaction);
      o.maybe(subscription, (v) => o.i32(v));
      o.i64(now);
    }, (i) => _readMmsQueue(i));

/// How long to keep trying to read an already fetched message.
bool mmsKept(int modified, int now) => _door.call(154, (o) {
      o.i64(modified);
      o.i64(now);
    }, (i) => i.flag());

/// What each photo can take, after the words, ready parts and wrapping.
int mmsBudget({required int maximum, required int words, required int ready, required int photos, required bool smaller}) => _door.call(155, (o) {
      o.i32(maximum);
      o.i32(words);
      o.i32(ready);
      o.i32(photos);
      o.flag(smaller);
    }, (i) => i.i32());

/// The sender and the other recipients, once each. Android has already compared each number with the SIMs.
List<String> mmsPeople({required String sender, required int recipients, required List<String> others}) => _door.call(156, (o) {
      o.text(sender);
      o.i32(recipients);
      o.list(others, (v) => o.text(v));
    }, (i) => i.list(() => i.text()));

/// Reads the carrier's bytes. None for an unreadable message, which the phone puts aside.
MmsMessage? pduRead(Uint8List bytes) => _door.call(157, (o) => o.bytes(bytes), (i) => i.maybe(() => _readMmsMessage(i)));

/// Acknowledges that the picture message of this transaction was retrieved.
Uint8List pduAck(String transaction) => _door.call(158, (o) => o.text(transaction), (i) => i.bytes());

/// A send request with a SMIL slide, and the reports to ask for.
Uint8List pduSend({required List<String> recipients, required List<MmsPart> parts, String? subject, required bool delivery, required bool read, required int now}) => _door.call(159, (o) {
      o.list(recipients, (v) => o.text(v));
      o.list(parts, (v) => _putMmsPart(o, v));
      o.maybe(subject, (v) => o.text(v));
      o.flag(delivery);
      o.flag(read);
      o.i64(now);
    }, (i) => i.bytes());

/// A number as the phone's records name it. The bridge's placeholders are kept whole.
String smsNumber(String address) => _door.call(160, (o) => o.text(address), (i) => i.text());

/// The number without an extension and where to look in the contacts. Android still compares candidates.
SmsContact smsContact(String number) => _door.call(161, (o) => o.text(number), (i) => _readSmsContact(i));

/// Resolves the recipients once, before the phone asks for a thread or writes an outbox row.
SmsDestination smsDestination({required List<String> addresses, required bool group, required bool defaultApp, required bool attachments}) => _door.call(162, (o) {
      o.list(addresses, (v) => o.text(v));
      o.flag(group);
      o.flag(defaultApp);
      o.flag(attachments);
    }, (i) => _readSmsDestination(i));

/// A group's provider address, or the stand-in of a member.
String smsStandin(String id, bool member) => _door.call(163, (o) {
      o.text(id);
      o.flag(member);
    }, (i) => i.text());

/// A group's id, or the name of a member without a contact.
String? smsStandinName(String address, bool member) => _door.call(164, (o) {
      o.text(address);
      o.flag(member);
    }, (i) => i.maybe(() => i.text()));

/// The address to show, or the address to use for a route when no member id is given.
String smsListed({String? member, required String written, String? known, required List<String> held}) => _door.call(165, (o) {
      o.maybe(member, (v) => o.text(v));
      o.text(written);
      o.maybe(known, (v) => o.text(v));
      o.list(held, (v) => o.text(v));
    }, (i) => i.text());

/// The bounded queue for Android's data-text receiver, kept in arrival order.
String smsHold({required String kept, required String address, required Uint8List bytes, required int now}) => _door.call(166, (o) {
      o.text(kept);
      o.text(address);
      o.bytes(bytes);
      o.i64(now);
    }, (i) => i.text());

/// Reads the last day's data texts. The phone removes the preference after this call.
List<SmsPacket> smsDrain(String kept, int now) => _door.call(167, (o) {
      o.text(kept);
      o.i64(now);
    }, (i) => i.list(() => _readSmsPacket(i)));

/// A whole wake envelope in a data text.
bool smsWake(Uint8List bytes) => _door.call(168, (o) => o.bytes(bytes), (i) => i.flag());

/// Which texting app the person is leaving, and what the setup screen can say about it.
SmsPrevious smsPrevious({String? current, required String own, String? kept, required List<String> installed, String? installer, required int now}) => _door.call(169, (o) {
      o.maybe(current, (v) => o.text(v));
      o.text(own);
      o.maybe(kept, (v) => o.text(v));
      o.list(installed, (v) => o.text(v));
      o.maybe(installer, (v) => o.text(v));
      o.i64(now);
    }, (i) => _readSmsPrevious(i));

/// A web address that the phone can open from a message.
bool smsWebAddress(String url) => _door.call(170, (o) => o.text(url), (i) => i.flag());

/// Whether to ask for the rest of a draft attachment to draw it.
bool smsPicture(Uint8List head) => _door.call(171, (o) => o.bytes(head), (i) => i.flag());

/// Whether the first answer to a phone-link probe came from a relay.
bool smsRelayAnswer(int status, String first) => _door.call(172, (o) {
      o.i32(status);
      o.text(first);
    }, (i) => i.flag());

/// The provider rows to fetch in addition to this page for conversations that have moved up.
List<String> smsMissing({required List<SmsTime> bridged, required List<String> have, int? lower, int? upper}) => _door.call(173, (o) {
      o.list(bridged, (v) => _putSmsTime(o, v));
      o.list(have, (v) => o.text(v));
      o.maybe(lower, (v) => o.i64(v));
      o.maybe(upper, (v) => o.i64(v));
    }, (i) => i.list(() => i.text()));

/// Combines the two sources by thread. Read and deletion times belong to the phone alone.
List<SmsChat> smsChats({required List<SmsHead> provider, required List<SmsHead> bridged, required List<SmsTime> hidden, required List<SmsTime> read, int? lower, int? upper, List<String>? only}) => _door.call(174, (o) {
      o.list(provider, (v) => _putSmsHead(o, v));
      o.list(bridged, (v) => _putSmsHead(o, v));
      o.list(hidden, (v) => _putSmsTime(o, v));
      o.list(read, (v) => _putSmsTime(o, v));
      o.maybe(lower, (v) => o.i64(v));
      o.maybe(upper, (v) => o.i64(v));
      o.maybe(only, (v) => o.list(v, (v) => o.text(v)));
    }, (i) => i.list(() => _readSmsChat(i)));

/// The page to show and the count from the same rows. Equal dates retain source order.
SmsPage smsPage({required List<SmsRow> rows, required List<String> hidden, required List<String> originals, required int limit}) => _door.call(175, (o) {
      o.list(rows, (v) => _putSmsRow(o, v));
      o.list(hidden, (v) => o.text(v));
      o.list(originals, (v) => o.text(v));
      o.i32(limit);
    }, (i) => _readSmsPage(i));

/// How the provider box, delivery status and the phone's own receipt appear together.
String smsRowState({required bool picture, required int boxId, required int status, required int kind, String? receipt}) => _door.call(176, (o) {
      o.flag(picture);
      o.i32(boxId);
      o.i32(status);
      o.i32(kind);
      o.maybe(receipt, (v) => o.text(v));
    }, (i) => i.text());

/// An incoming report can advance the delivery state but never undo a read.
String? smsReceipt({required int kind, int? status, int? readStatus, String? current}) => _door.call(177, (o) {
      o.i32(kind);
      o.maybe(status, (v) => o.u8(v));
      o.maybe(readStatus, (v) => o.u8(v));
      o.maybe(current, (v) => o.text(v));
    }, (i) => i.maybe(() => i.text()));

/// Incorporates this phone's own hidden rows from a copy of the account.
SmsHidden smsHide({required String kept, required List<String> messages, required List<SmsTime> threads, required List<String> more}) => _door.call(178, (o) {
      o.text(kept);
      o.list(messages, (v) => o.text(v));
      o.list(threads, (v) => _putSmsTime(o, v));
      o.list(more, (v) => o.text(v));
    }, (i) => _readSmsHidden(i));

/// A name for a conversation, or none to go back to its people.
String? smsName(String value) => _door.call(179, (o) => o.text(value), (i) => i.maybe(() => i.text()));

/// What is remembered of rows sent over the app's routes, including the one just written.
String smsMarkRow(String kept, int id) => _door.call(180, (o) {
      o.text(kept);
      o.i64(id);
    }, (i) => i.text());

/// Public peer state for the screen. A missing identity never creates one just for this view.
String smsPeer({required String address, required String record, Uint8List? own, required bool known, required bool declined}) => _door.call(181, (o) {
      o.text(address);
      o.text(record);
      o.maybe(own, (v) => o.bytes(v));
      o.flag(known);
      o.flag(declined);
    }, (i) => i.text());

/// Accepted usernames by installation. A verified local phone address takes precedence over a username.
List<SmsAddress> smsGroupKnown(String buddies, List<SmsAddress> phones) => _door.call(182, (o) {
      o.text(buddies);
      o.list(phones, (v) => _putSmsAddress(o, v));
    }, (i) => i.list(() => _readSmsAddress(i)));

/// The same group always keeps its own provider thread. Ask the phone for one only if no thread is known yet.
String? smsGroupSave({required String state, String? previous, int? created}) => _door.call(183, (o) {
      o.text(state);
      o.maybe(previous, (v) => o.text(v));
      o.maybe(created, (v) => o.i64(v));
    }, (i) => i.maybe(() => i.text()));

/// Contact lookups by shown address can be added to the result by the host. Preserve the original address for group edits.
String? smsGroupView({required String record, required String mine, required List<SmsAddress> known, required List<String> held}) => _door.call(184, (o) {
      o.text(record);
      o.text(mine);
      o.list(known, (v) => _putSmsAddress(o, v));
      o.list(held, (v) => o.text(v));
    }, (i) => i.maybe(() => i.text()));

/// The phone's own key comes first. No draft if any selected person has no accepted key here.
String? smsGroupDraft({required String id, required String name, required Uint8List own, required List<String> addresses, required List<SmsAccepted> accepted}) => _door.call(185, (o) {
      o.text(id);
      o.text(name);
      o.bytes(own);
      o.list(addresses, (v) => o.text(v));
      o.list(accepted, (v) => _putSmsAccepted(o, v));
    }, (i) => i.maybe(() => i.text()));

/// Which rows to ask Android about before moving originals. Reconcile also checks for orphans.
List<SmsLookup> smsLookups(List<String> names, bool reconcile) => _door.call(186, (o) {
      o.list(names, (v) => o.text(v));
      o.flag(reconcile);
    }, (i) => i.list(() => _readSmsLookup(i)));

/// Moves legacy edits to their thread. A denied read leaves the copy protected until a later lookup.
List<SmsMove> smsMoveEdits(List<String> names, List<SmsOwner> owners) => _door.call(187, (o) {
      o.list(names, (v) => o.text(v));
      o.list(owners, (v) => _putSmsOwner(o, v));
    }, (i) => i.list(() => _readSmsMove(i)));

/// Moves old drafts in place. A newer sealed draft has priority.
List<SmsMove> smsMoveDrafts(List<String> names) => _door.call(188, (o) => o.list(names, (v) => o.text(v)), (i) => i.list(() => _readSmsMove(i)));

/// What has to be durable before the phone changes the provider row.
SmsEdit smsEdit({required int thread, required String row, required List<String> held}) => _door.call(189, (o) {
      o.i64(thread);
      o.text(row);
      o.list(held, (v) => o.text(v));
    }, (i) => _readSmsEdit(i));

/// The originals to forget after a confirmed delete of a conversation or one message.
List<String> smsForget({required List<String> held, int? thread, String? row, required bool confirmed}) => _door.call(190, (o) {
      o.list(held, (v) => o.text(v));
      o.maybe(thread, (v) => o.i64(v));
      o.maybe(row, (v) => o.text(v));
      o.flag(confirmed);
    }, (i) => i.list(() => i.text()));

/// The sign-in code in a text, its digits alone: 4 to 8 of them, or 123-456, in 400 letters at most that speak of
/// a code. What the Codes section, Android's "Copy 482913" and Ghost Keyboard all go by.
String? signInCode(String text) => _door.call(191, (o) => o.text(text), (i) => i.maybe(() => i.text()));

/// What a text from a stranger is about: the first of the kinds that are on to find itself in it.
TextKind? textKind({required String text, required List<String> senders, required KindChoices choices}) => _door.call(192, (o) {
      o.text(text);
      o.list(senders, (v) => o.text(v));
      _putKindChoices(o, choices);
    }, (i) => i.maybe(() => TextKind.values[i.u8()]));

/// Whether a text from a stranger is spam, and why.
SpamVerdict judgeSpam({required String text, required List<String> senders, required SpamChoices choices}) => _door.call(193, (o) {
      o.text(text);
      o.list(senders, (v) => o.text(v));
      _putSpamChoices(o, choices);
    }, (i) => _readSpamVerdict(i));

/// What a stranger likely is, by their number and their last words.
StrangerGuess strangerGuess(String sender, String text) => _door.call(194, (o) {
      o.text(sender);
      o.text(text);
    }, (i) => StrangerGuess.values[i.u8()]);

/// The signs of a scam in a chat's name and what a stranger last wrote in it.
List<ScamSign> scamSigns(String name, String text) => _door.call(195, (o) {
      o.text(name);
      o.text(text);
    }, (i) => i.list(() => ScamSign.values[i.u8()]));

/// Whether Android makes no notification for a text, because the list hides it. `choices` is what
/// lib/plugins/notify_hush.dart wrote; with none written, or none that can be read, every text is told of.
bool hushesText({required String choices, required int thread, required List<String> senders, required bool group, required bool stranger, required String text}) => _door.call(196, (o) {
      o.text(choices);
      o.i64(thread);
      o.list(senders, (v) => o.text(v));
      o.flag(group);
      o.flag(stranger);
      o.text(text);
    }, (i) => i.flag());

/// Gets the rules ready before the first text is asked about, so that a list about to be drawn doesn't wait.
Future<void> readyTextRules() => _door.ask(197, (o) {}, (i) {});

/// A local capability is spent synchronously with the final composer or plugin callback.
bool workspacePermit({required String plugin, required WorkspaceAddress address, required WorkspaceEffect effect, required int issued, required String caller, required WorkspaceAddress destination, required WorkspaceEffect operation, required int now, required bool active}) => _door.call(198, (o) {
      o.text(plugin);
      _putWorkspaceAddress(o, address);
      o.u8(effect.index);
      o.i64(issued);
      o.text(caller);
      _putWorkspaceAddress(o, destination);
      o.u8(operation.index);
      o.i64(now);
      o.flag(active);
    }, (i) => i.flag());

/// A helper's local cache is updated in the same call as the message that changed it.
/// The cache is already open. Only a restore marks existing subscriptions as interrupted.
WorkspaceProjection workspaceProjection({required String provider, required String saved, required int now, required WorkspaceUpdate update, String? plugin, String? account, String? team, String? chat, String? message, String? handle, WorkspaceAddress? address, String? label, required bool follow, required bool allowed, WorkspaceChange? change, String? revision}) => _door.call(199, (o) {
      o.text(provider);
      o.text(saved);
      o.i64(now);
      o.u8(update.index);
      o.maybe(plugin, (v) => o.text(v));
      o.maybe(account, (v) => o.text(v));
      o.maybe(team, (v) => o.text(v));
      o.maybe(chat, (v) => o.text(v));
      o.maybe(message, (v) => o.text(v));
      o.maybe(handle, (v) => o.text(v));
      o.maybe(address, (v) => _putWorkspaceAddress(o, v));
      o.maybe(label, (v) => o.text(v));
      o.flag(follow);
      o.flag(allowed);
      o.maybe(change, (v) => o.u8(v.index));
      o.maybe(revision, (v) => o.text(v));
    }, (i) => _readWorkspaceProjection(i));

/// Capture only a current channel, with the same network as its workspace.
WorkspaceAddress? workspaceCapture({required WorkspaceAccess state, required String network, required String chat, required String root, required String message, required bool sending}) => _door.call(200, (o) {
      _putWorkspaceAccess(o, state);
      o.text(network);
      o.text(chat);
      o.text(root);
      o.text(message);
      o.flag(sending);
    }, (i) => i.maybe(() => _readWorkspaceAddress(i)));

/// Only this opaque handle goes to the tool.
String workspaceHandle(WorkspaceAddress address) => _door.call(201, (o) => _putWorkspaceAddress(o, address), (i) => i.text());

WorkspaceOutcome workspaceCheck({required WorkspaceAddress address, required WorkspaceEffect effect, required WorkspaceAccess state, required WorkspaceMessageState found, required int now}) => _door.call(202, (o) {
      _putWorkspaceAddress(o, address);
      o.u8(effect.index);
      _putWorkspaceAccess(o, state);
      _putWorkspaceMessageState(o, found);
      o.i64(now);
    }, (i) => WorkspaceOutcome.values[i.u8()]);

bool workspaceDraft(String text, bool composer) => _door.call(203, (o) {
      o.text(text);
      o.flag(composer);
    }, (i) => i.flag());

/// A collection belongs to one installation of a tool.
String workspaceLocalKey(String source, String plugin) => _door.call(214, (o) {
      o.text(source);
      o.text(plugin);
    }, (i) => i.text());

List<WorkspaceCollection> workspaceCollections(String text) => _door.call(215, (o) => o.text(text), (i) => i.list(() => _readWorkspaceCollection(i)));

String workspaceSerialize(List<WorkspaceCollection> items) => _door.call(216, (o) => o.list(items, (v) => _putWorkspaceCollection(o, v)), (i) => i.text());

/// Only choices from enabled, authorized tools offering quiet are supplied.
List<String> workspaceQuiet(List<String> choices) => _door.call(217, (o) => o.list(choices, (v) => o.text(v)), (i) => i.list(() => i.text()));

/// A changed choice has to be drawn again before it can be edited.
String? workspaceEdit({required String previous, required String current, required bool active, required List<String> features, required WorkspaceEdit change}) => _door.call(218, (o) {
      o.text(previous);
      o.text(current);
      o.flag(active);
      o.list(features, (v) => o.text(v));
      _putWorkspaceEdit(o, change);
    }, (i) => i.maybe(() => i.text()));

/// A Slack channel's name is limited in UTF-16 units.
String workspaceChannelName(String words) => _door.call(219, (o) => o.text(words), (i) => i.text());

bool workspaceWrite(LinkedChannel? channel) => _door.call(220, (o) => o.maybe(channel, (v) => _putLinkedChannel(o, v)), (i) => i.flag());

/// Service support and membership must both allow an operation.
List<String> workspaceMenu({required String network, required List<String> features, required LinkedChannel channel, required bool threads, required bool connected}) => _door.call(221, (o) {
      o.text(network);
      o.list(features, (v) => o.text(v));
      _putLinkedChannel(o, channel);
      o.flag(threads);
      o.flag(connected);
    }, (i) => i.list(() => i.text()));

/// Tapping an established call opens it. A second tap while joining does nothing.
String workspaceVoice({required bool here, required bool joining, required bool connect, required bool full, required bool speak}) => _door.call(222, (o) {
      o.flag(here);
      o.flag(joining);
      o.flag(connect);
      o.flag(full);
      o.flag(speak);
    }, (i) => i.text());

/// An owner also marked admin appears only once. Preserve service order inside each section.
List<WorkspacePerson> workspacePeople({required List<WorkspaceMemberRow> people, required List<String> features, required bool canAdmin, required bool canRemove, required bool drawer}) => _door.call(223, (o) {
      o.list(people, (v) => _putWorkspaceMemberRow(o, v));
      o.list(features, (v) => o.text(v));
      o.flag(canAdmin);
      o.flag(canRemove);
      o.flag(drawer);
    }, (i) => i.list(() => _readWorkspacePerson(i)));

List<String> workspaceInvite({required List<String> contacts, required List<String> members, required List<String> pending}) => _door.call(224, (o) {
      o.list(contacts, (v) => o.text(v));
      o.list(members, (v) => o.text(v));
      o.list(pending, (v) => o.text(v));
    }, (i) => i.list(() => i.text()));

/// Only the device sending the texts knows the other members' numbers.
List<WorkspaceTexted> workspaceTexted({required List<WorkspaceMemberRow> people, String? sender, required String mine, required String number}) => _door.call(225, (o) {
      o.list(people, (v) => _putWorkspaceMemberRow(o, v));
      o.maybe(sender, (v) => o.text(v));
      o.text(mine);
      o.text(number);
    }, (i) => i.list(() => _readWorkspaceTexted(i)));

/// The enabled choices, in the same order as the settings.
List<String> workspaceGuarded(bool on, List<String> choices) => _door.call(226, (o) {
      o.flag(on);
      o.list(choices, (v) => o.text(v));
    }, (i) => i.list(() => i.text()));

Future<WorkspacePage> workspacePage({required String layout, required List<WorkspaceRow> rows, required List<WorkspaceVoice> voice}) => _door.ask(227, (o) {
      o.text(layout);
      o.list(rows, (v) => _putWorkspaceRow(o, v));
      o.list(voice, (v) => _putWorkspaceVoice(o, v));
    }, (i) => _readWorkspacePage(i));

/// Channel browser results, with the largest memberships first.
Future<List<String>> workspaceBrowse({required List<LinkedChannel> channels, required String query, required bool archived}) => _door.ask(228, (o) {
      o.list(channels, (v) => _putLinkedChannel(o, v));
      o.text(query);
      o.flag(archived);
    }, (i) => i.list(() => i.text()));

/// One row per thread. An unread reply takes precedence over a later, already read one.
Future<List<String>> workspaceMentions({required List<WorkspaceMention> messages, required String me, required List<String> followed, required bool mineAtOrigin, required bool watchOrigin, required int filter}) => _door.ask(229, (o) {
      o.list(messages, (v) => _putWorkspaceMention(o, v));
      o.text(me);
      o.list(followed, (v) => o.text(v));
      o.flag(mineAtOrigin);
      o.flag(watchOrigin);
      o.u32(filter);
    }, (i) => i.list(() => i.text()));

/// Personal conversations alone never offer a bulk clean-up.
bool cleanerOffered({required List<String> groups, required bool inSection, required bool canDelete}) => _door.call(230, (o) {
      o.list(groups, (v) => o.text(v));
      o.flag(inSection);
      o.flag(canDelete);
    }, (i) => i.flag());

/// The selection to confirm, in the order shown, with one entry per conversation.
List<CleanThread> cleanerSelection(List<CleanGroup> groups, List<String> selected) => _door.call(231, (o) {
      o.list(groups, (v) => _putCleanGroup(o, v));
      o.list(selected, (v) => o.text(v));
    }, (i) => i.list(() => _readCleanThread(i)));

/// Tags in input order. The first batch can be shown before the list is drawn.
List<ClassifiedText> classifyTexts(ClassificationRules rules, List<ClassifyText> texts) => _door.call(235, (o) {
      _putClassificationRules(o, rules);
      o.list(texts, (v) => _putClassifyText(o, v));
    }, (i) => i.list(() => _readClassifiedText(i)));

/// Android's notify_hush preference, including the chats moved by hand.
String notificationChoices({required ClassificationRules rules, required List<TextSection> sections, required List<TextFiling> filed}) => _door.call(236, (o) {
      _putClassificationRules(o, rules);
      o.list(sections, (v) => _putTextSection(o, v));
      o.list(filed, (v) => _putTextFiling(o, v));
    }, (i) => i.text());

/// What the Spam and Quiet hours plugins do on arrival, after filing.
IncomingEffects incomingEffects({String? section, required bool muteSpam, required bool readSpam, required bool quiet}) => _door.call(237, (o) {
      o.maybe(section, (v) => o.text(v));
      o.flag(muteSpam);
      o.flag(readSpam);
      o.flag(quiet);
    }, (i) => _readIncomingEffects(i));

/// The two lists after teaching the filter about a sender.
SpamSenders spamSenders({required List<String> keep, required List<String> dropFrom, required List<String> senders}) => _door.call(238, (o) {
      o.list(keep, (v) => o.text(v));
      o.list(dropFrom, (v) => o.text(v));
      o.list(senders, (v) => o.text(v));
    }, (i) => _readSpamSenders(i));

/// A PNG of `picture`, no more than 160 pixels either way and `most` bytes.
Future<Thumbnail> thumbnail(Uint8List picture, int most) => _door.ask(239, (o) {
      o.bytes(picture);
      o.u32(most);
    }, (i) => _readThumbnail(i));

/// The same of the picture in the file at `path`.
Future<Thumbnail> fileThumbnail(String path, int most) => _door.ask(240, (o) {
      o.text(path);
      o.u32(most);
    }, (i) => _readThumbnail(i));

/// A profile picture of a square of pixels (RGBA), `side` each way. None where not even the sharp one fits.
Future<ProfileSizes?> profileSizes(Uint8List rgba, int side) => _door.ask(241, (o) {
      o.bytes(rgba);
      o.u32(side);
    }, (i) => i.maybe(() => _readProfileSizes(i)));

/// Pixels (RGBA) as a JPEG of the first of `qualities` that takes no more than `most` bytes. None where none
/// does.
Future<Uint8List?> jpegWithin({required Uint8List rgba, required int width, required int height, required Uint8List qualities, required int most}) => _door.ask(242, (o) {
      o.bytes(rgba);
      o.u32(width);
      o.u32(height);
      o.bytes(qualities);
      o.u32(most);
    }, (i) => i.maybe(() => i.bytes()));

/// Pixels (RGBA) as a JPEG with every pixel's colour kept.
Future<Uint8List?> jpegWhole({required Uint8List rgba, required int width, required int height, required int quality}) => _door.ask(243, (o) {
      o.bytes(rgba);
      o.u32(width);
      o.u32(height);
      o.u8(quality);
    }, (i) => i.maybe(() => i.bytes()));

/// Cuts a drawing (RGBA pixels) out of its plain or checkered ground and gives it a white rim, as a PNG. None
/// where it has no such ground: it can be seen through already, or its edges are part of it.
Future<Uint8List?> stickerCutout({required Uint8List rgba, required int width, required int height}) => _door.ask(244, (o) {
      o.bytes(rgba);
      o.u32(width);
      o.u32(height);
    }, (i) => i.maybe(() => i.bytes()));

/// The picture at `path` as Claude takes one: as it is where that fits, else smaller, or a JPEG. None where it
/// is no picture that can be opened here.
Future<ReadyPicture?> assistantPicture(String path) => _door.ask(245, (o) => o.text(path), (i) => i.maybe(() => _readReadyPicture(i)));

/// Mixes voices into one, at `out`. Their files begin with `header` bytes that are no sound; what is written has
/// none.
Future<void> mixVoices({required List<VoiceTrack> voices, required int header, required String out}) => _door.ask(246, (o) {
      o.list(voices, (v) => _putVoiceTrack(o, v));
      o.u32(header);
      o.text(out);
    }, (i) {});

/// The waveform of the sound at `path`, past a `header` of so many bytes: the loudest of each `step` samples.
Future<Waveform> waveform({required String path, required int header, required int step}) => _door.ask(247, (o) {
      o.text(path);
      o.u32(header);
      o.u32(step);
    }, (i) => _readWaveform(i));

/// Makes a voice of the sound a device decoded to `raw` (`rate` samples a second for each of its `channels`, side
/// by side): a WAV at `wav`, for a player, there only once all of it is on the disk. Until then it is
/// `.part.wav`. Its waveform has a reading for each tenth of a second.
Future<Waveform> voiceWav({required String raw, required int rate, required int channels, required String wav}) => _door.ask(248, (o) {
      o.text(raw);
      o.u32(rate);
      o.u32(channels);
      o.text(wav);
    }, (i) => _readWaveform(i));

/// The presets in picker order, including each family's textures.
List<LookPreset> lookPresets() => _door.call(249, (o) {}, (i) => i.list(() => _readLookPreset(i)));

/// Changes in the order in which the keyboard and the screens should see them.
List<LookChange> lookChoose({required LookChoice state, required String action, required String value}) => _door.call(250, (o) {
      _putLookChoice(o, state);
      o.text(action);
      o.text(value);
    }, (i) => i.list(() => _readLookChange(i)));

/// Read a .uplinklook or an older .ghostlook. Colours still pass through the theme's contrast check.
LookImport lookImport(String text) => _door.call(251, (o) => o.text(text), (i) => _readLookImport(i));

/// The fields in file order, for the host's indented JSON writer.
String lookExport(LookColours theme, String? css) => _door.call(252, (o) {
      _putLookColours(o, theme);
      o.maybe(css, (v) => o.text(v));
    }, (i) => i.text());

/// A suggested file name, without directories or control characters.
String lookFilename(String name) => _door.call(253, (o) => o.text(name), (i) => i.text());

/// The files a set of names may be kept in. An empty name for the snapshot alone.
List<String> deskFiles(List<String> keys) => _door.call(254, (o) => o.list(keys, (v) => o.text(v)), (i) => i.list(() => i.text()));

/// A deletion, a setting or an older cursor requires a whole snapshot. Marks always go before activity.
List<DeskPatch>? deskBeside({required String revision, required bool removed, required List<DeskChange> changes}) => _door.call(255, (o) {
      o.text(revision);
      o.flag(removed);
      o.list(changes, (v) => _putDeskChange(o, v));
    }, (i) => i.maybe(() => i.list(() => _readDeskPatch(i))));

/// A missing or stale overlay says nothing. A malformed paired activity file must stop the read.
String? deskOverlay({required String text, required String revision, required String name, required bool strict}) => _door.call(256, (o) {
      o.text(text);
      o.text(revision);
      o.text(name);
      o.flag(strict);
    }, (i) => i.maybe(() => i.text()));

/// Whether the next write must fold the marks into the snapshot.
bool deskFold({required int marks, required int record, required bool quitting, required bool marked, required bool torn}) => _door.call(257, (o) {
      o.i64(marks);
      o.i64(record);
      o.flag(quitting);
      o.flag(marked);
      o.flag(torn);
    }, (i) => i.flag());

/// The deadline of the first pending change, in milliseconds.
int deskDelay(bool mac, String? key) => _door.call(258, (o) {
      o.flag(mac);
      o.maybe(key, (v) => o.text(v));
    }, (i) => i.i64());

/// The profile and cache roots. An explicit profile never shares the default cache.
DeskPaths deskPaths({String? folder, required bool mac, required bool windows, required bool review, required bool local, String? appData, String? home, required String fallback}) => _door.call(259, (o) {
      o.maybe(folder, (v) => o.text(v));
      o.flag(mac);
      o.flag(windows);
      o.flag(review);
      o.flag(local);
      o.maybe(appData, (v) => o.text(v));
      o.maybe(home, (v) => o.text(v));
      o.text(fallback);
    }, (i) => _readDeskPaths(i));

/// Stage a change in the unused slots. Only after the rename may the host discard the old pair.
PairSlots deskSlots({required bool prior, required bool inline, required bool linked, required bool alternate}) => _door.call(260, (o) {
      o.flag(prior);
      o.flag(inline);
      o.flag(linked);
      o.flag(alternate);
    }, (i) => _readPairSlots(i));

/// Keep file order for the source list. The displayed areas and their files have failures first.
List<LogSuite>? developerResults(String text) => _door.call(261, (o) => o.text(text), (i) => i.maybe(() => i.list(() => _readLogSuite(i))));

/// Elapsed times are milliseconds, process times are microseconds.
int? profileCpu({int? after, int? before, required int ms}) => _door.call(262, (o) {
      o.maybe(after, (v) => o.i64(v));
      o.maybe(before, (v) => o.i64(v));
      o.i64(ms);
    }, (i) => i.maybe(() => i.i64()));

/// Keep the area, never the path a person opened.
String profileArea(String screen) => _door.call(263, (o) => o.text(screen), (i) => i.text());

/// A shorter final interval is still counted.
ProfileBeat profileBeat({required int now, required int beat, required int sample, required bool last}) => _door.call(264, (o) {
      o.i64(now);
      o.i64(beat);
      o.i64(sample);
      o.flag(last);
    }, (i) => _readProfileBeat(i));

/// Split app CPU at summary boundaries. A missing counter invalidates a partial total.
ProfileSummary profileSummary(ProfileInterval interval) => _door.call(265, (o) => _putProfileInterval(o, interval), (i) => _readProfileSummary(i));

/// Failed loads do not change which engine is in use.
ProfileWork profileWork({required String task, required int start, required int end, required bool empty, String? model, String? prior}) => _door.call(266, (o) {
      o.text(task);
      o.i64(start);
      o.i64(end);
      o.flag(empty);
      o.maybe(model, (v) => o.text(v));
      o.maybe(prior, (v) => o.text(v));
    }, (i) => _readProfileWork(i));

/// Nearest-rank percentiles and maximum, in milliseconds to one decimal place.
List<double> profileDistribution(List<int> mutTimes) => _door.call(267, (o) => o.i64s(mutTimes), (i) => i.f64s());

/// Assign slow frames to the first interval ending at or after their finish.
List<int> profileSlow(List<int> frames, List<int> ends) => _door.call(268, (o) {
      o.i64s(frames);
      o.i64s(ends);
    }, (i) => i.u32s());

/// Keep the most informative samples within a ticket's limit, then put them back in time order.
String? profileReport({required String fields, required String samples, required int limit}) => _door.call(269, (o) {
      o.text(fields);
      o.text(samples);
      o.u32(limit);
    }, (i) => i.maybe(() => i.text()));

/// Pressure is immediate. Samples and the fallback timer can each restore one level at a time.
MemoryReading memoryReading({required MemoryRules rules, MemoryReading? prior, required int now, int? available, required bool pressure, required bool wake}) => _door.call(270, (o) {
      _putMemoryRules(o, rules);
      o.maybe(prior, (v) => _putMemoryReading(o, v));
      o.i64(now);
      o.maybe(available, (v) => o.i64(v));
      o.flag(pressure);
      o.flag(wake);
    }, (i) => _readMemoryReading(i));

/// A sample after sleep starts a fresh minute. A run of high readings counts as one spike.
UsageReading usageReading(UsageInterval sample) => _door.call(271, (o) => _putUsageInterval(o, sample), (i) => _readUsageReading(i));

/// Linux task names may contain spaces and closing parentheses.
ThreadReading? usageThread(String line) => _door.call(272, (o) => o.text(line), (i) => i.maybe(() => _readThreadReading(i)));

/// The busiest six threads over a minute.
List<ThreadShare> usageThreads(List<ThreadReading> threads, int wall) => _door.call(273, (o) {
      o.list(threads, (v) => _putThreadReading(o, v));
      o.i64(wall);
    }, (i) => i.list(() => _readThreadShare(i)));

/// Plain words for the developer log, without control or direction-changing marks.
String? logWords(String text, int limit) => _door.call(274, (o) {
      o.text(text);
      o.u32(limit);
    }, (i) => i.maybe(() => i.text()));

/// No heartbeat for an unopened install or an idle background process.
ActivityBeat activityBeat({required int now, int? since, int? input, required bool away, required bool call, required bool enabled, required bool opened}) => _door.call(275, (o) {
      o.i64(now);
      o.maybe(since, (v) => o.i64(v));
      o.maybe(input, (v) => o.i64(v));
      o.flag(away);
      o.flag(call);
      o.flag(enabled);
      o.flag(opened);
    }, (i) => _readActivityBeat(i));

/// Count a loss once, after the connection was up. Turning it off forgets that interval.
ActivityConnection activityConnection({required String state, required bool enabled, required bool up, int? lost, required int now}) => _door.call(276, (o) {
      o.text(state);
      o.flag(enabled);
      o.flag(up);
      o.maybe(lost, (v) => o.i64(v));
      o.i64(now);
    }, (i) => _readActivityConnection(i));

/// The app covers a pane, a pane covers a list, a page covers the layer's floor.
ActivityFront activityFront(List<ActivityLayer> layers) => _door.call(277, (o) => o.list(layers, (v) => _putActivityLayer(o, v)), (i) => _readActivityFront(i));

/// A duplicate notification from the navigator doesn't restart the screen timer.
ActivityScreen activityScreen({required String name, required String prior, int? since, required int now}) => _door.call(278, (o) {
      o.text(name);
      o.text(prior);
      o.maybe(since, (v) => o.i64(v));
      o.i64(now);
    }, (i) => _readActivityScreen(i));

/// A page name made from one of the app's own translated labels.
String activityName({required String kind, String? own, required bool bare}) => _door.call(279, (o) {
      o.text(kind);
      o.maybe(own, (v) => o.text(v));
      o.flag(bare);
    }, (i) => i.text());

/// Only static UI keys can name a control. Do not add dynamic widget keys to this list.
List<String> activityControls() => _door.call(280, (o) {}, (i) => i.list(() => i.text()));

/// As much CSS as the editor saves, measured in UTF-16.
String lookCssText(String text) => _door.call(281, (o) => o.text(text), (i) => i.text());

/// Declarations in order, including the expansion of selector lists.
LookCss lookCss(String text) => _door.call(282, (o) => o.text(text), (i) => _readLookCss(i));

/// A table for the keyboard. An empty name only reads it. Resetting an empty name removes all overrides.
ShortcutList shortcutList({required String kept, required ShortcutDevice device, required String name, ShortcutKey? binding, required bool reset}) => _door.call(283, (o) {
      o.text(kept);
      _putShortcutDevice(o, device);
      o.text(name);
      o.maybe(binding, (v) => _putShortcutKey(o, v));
      o.flag(reset);
    }, (i) => _readShortcutList(i));

/// What the system already does on these keys.
String? shortcutReserved(ShortcutKey binding, bool mac) => _door.call(284, (o) {
      _putShortcutKey(o, binding);
      o.flag(mac);
    }, (i) => i.maybe(() => i.text()));

/// The conversation on either side, including when none has been opened yet.
int shortcutStep({required int length, required int at, required int by}) => _door.call(285, (o) {
      o.i64(length);
      o.i64(at);
      o.i64(by);
    }, (i) => i.i64());

/// A preview can play a disabled sound, but cannot talk over a ring.
SoundPlan soundPlan({required String sound, required String motion, required String quiet, required bool on, required bool enabled, String? previewing, String? looping, required String action}) => _door.call(286, (o) {
      o.text(sound);
      o.text(motion);
      o.text(quiet);
      o.flag(on);
      o.flag(enabled);
      o.maybe(previewing, (v) => o.text(v));
      o.maybe(looping, (v) => o.text(v));
      o.text(action);
    }, (i) => _readSoundPlan(i));

/// Reasons for the Android service. A different order alone does not restart it.
StayUp stayRunning({required List<String> networks, String? signing, required bool calls, List<String>? before, required bool rang}) => _door.call(287, (o) {
      o.list(networks, (v) => o.text(v));
      o.maybe(signing, (v) => o.text(v));
      o.flag(calls);
      o.maybe(before, (v) => o.list(v, (v) => o.text(v)));
      o.flag(rang);
    }, (i) => _readStayUp(i));

/// A phone part way through setting up texts must return to that setup.
FirstOpening firstOpening({required bool usable, required bool skipped, required bool setup, required bool onboarded, required bool seen, required bool due, required bool named}) => _door.call(288, (o) {
      o.flag(usable);
      o.flag(skipped);
      o.flag(setup);
      o.flag(onboarded);
      o.flag(seen);
      o.flag(due);
      o.flag(named);
    }, (i) => _readFirstOpening(i));

/// Goes on from `after` with `bytes`, of a file that comes a piece at a time; its last piece ends it.
Checksum checksumOf({Checksum? after, required Uint8List bytes, required bool last}) => _door.call(289, (o) {
      o.maybe(after, (v) => _putChecksum(o, v));
      o.bytes(bytes);
      o.flag(last);
    }, (i) => _readChecksum(i));

/// Bytes made smaller, as gzip has them.
Uint8List gzip(Uint8List bytes) => _door.call(290, (o) => o.bytes(bytes), (i) => i.bytes());

/// What `gzip` packed; none for what is not that, whole.
Uint8List? gunzip(Uint8List packed) => _door.call(291, (o) => o.bytes(packed), (i) => i.maybe(() => i.bytes()));

/// Seals `count` chunks of the file at `path`, from `first` on, or as many as there are. None where it has
/// become shorter than it was said to be.
Future<SealedPiece?> sealPiece({required SealedFile file, required String path, required int first, required int count}) => _door.ask(292, (o) {
      _putSealedFile(o, file);
      o.text(path);
      o.u32(first);
      o.u32(count);
    }, (i) => i.maybe(() => _readSealedPiece(i)));

/// Seals the chunks in `plain`, which begins with the `first` and ends where one does.
Future<Uint8List> sealChunks({required SealedFile file, required int first, required Uint8List plain}) => _door.ask(293, (o) {
      _putSealedFile(o, file);
      o.u32(first);
      o.bytes(plain);
    }, (i) => i.bytes());

/// Opens the sealed chunks in `sealed`, which begins with the `first`. None where one was changed, moved, cut
/// short or sealed with another key.
Future<Uint8List?> openChunks({required SealedFile file, required int first, required Uint8List sealed}) => _door.ask(294, (o) {
      _putSealedFile(o, file);
      o.u32(first);
      o.bytes(sealed);
    }, (i) => i.maybe(() => i.bytes()));

/// Reads at most `most` bytes more of the file at `path` into its checksum, from where `after` left off (none
/// at its start). A large file is asked for in parts, so that it can be told how far it is and never keeps a
/// thread from the rest for long.
Future<Checksum> checksum({required String path, Checksum? after, required int most}) => _door.ask(295, (o) {
      o.text(path);
      o.maybe(after, (v) => _putChecksum(o, v));
      o.i64(most);
    }, (i) => _readChecksum(i));

/// Apply an editor action. The two distances are grid units, or x is the reorder step. Only write, when present, goes to preferences.
DashboardEditor dashboardEdit({required DashboardScope scope, required String kept, DashboardEditor? previous, required DashboardAction action, required String key, required int x, required int y, required int narrowest, required String options}) => _door.call(296, (o) {
      _putDashboardScope(o, scope);
      o.text(kept);
      o.maybe(previous, (v) => _putDashboardEditor(o, v));
      o.u8(action.index);
      o.text(key);
      o.i32(x);
      o.i32(y);
      o.i32(narrowest);
      o.text(options);
    }, (i) => _readDashboardEditor(i));

/// Week filters leave the source picker complete.
DashboardWeek dashboardWeek({required List<DashboardWeekRow> chats, String? source, bool? direct}) => _door.call(297, (o) {
      o.list(chats, (v) => _putDashboardWeekRow(o, v));
      o.maybe(source, (v) => o.text(v));
      o.maybe(direct, (v) => o.flag(v));
    }, (i) => _readDashboardWeek(i));

/// The strip shows three names. The topic screen shows them all. Quotes never go into the strip.
List<DashboardBadge> dashboardTopics(List<DashboardTopic> topics, bool strip) => _door.call(298, (o) {
      o.list(topics, (v) => _putDashboardTopic(o, v));
      o.flag(strip);
    }, (i) => i.list(() => _readDashboardBadge(i)));

/// Recheck the generation and access after collection, immediately before publishing or following a tap.
bool homeCurrent(HomeAccess start, HomeAccess now) => _door.call(299, (o) {
      _putHomeAccess(o, start);
      _putHomeAccess(o, now);
    }, (i) => i.flag());

/// Reject an old, future, unreadable or oversized cached snapshot before it is handed to the OS.
bool homeValid({required String payload, required int now, required bool permitted, required bool installed}) => _door.call(300, (o) {
      o.text(payload);
      o.i64(now);
      o.flag(permitted);
      o.flag(installed);
    }, (i) => i.flag());

/// An OS refresh while the app is stopped. Only the phone's local unread counts may be updated.
String? homeRefresh({required String payload, required int now, required bool permitted, required List<HomeLocal> live}) => _door.call(301, (o) {
      o.text(payload);
      o.i64(now);
      o.flag(permitted);
      o.list(live, (v) => _putHomeLocal(o, v));
    }, (i) => i.maybe(() => i.text()));

/// Select a saved destination by its identity, never by its former position.
String homeRows({required String payload, required String kind, String? selected, required int now, required bool permitted}) => _door.call(302, (o) {
      o.text(payload);
      o.text(kind);
      o.maybe(selected, (v) => o.text(v));
      o.i64(now);
      o.flag(permitted);
    }, (i) => i.text());

/// The destination, if it is still available to this account.
String? homeOpen({required HomeAccess start, required HomeAccess now, required String destinations, required String tap}) => _door.call(303, (o) {
      _putHomeAccess(o, start);
      _putHomeAccess(o, now);
      o.text(destinations);
      o.text(tap);
    }, (i) => i.maybe(() => i.text()));

/// Make one snapshot for every installed widget. Clear the launcher when no sheet is returned.
Future<HomeSheet?> homeWidgets({required HomeAccess access, required List<String> installed, required String data, required int now}) => _door.ask(304, (o) {
      _putHomeAccess(o, access);
      o.list(installed, (v) => o.text(v));
      o.text(data);
      o.i64(now);
    }, (i) => i.maybe(() => _readHomeSheet(i)));

/// The queues to read and mark. For this call thread is the host’s local key for the card, independent of its source filter.
DashboardThreads? dashboardThreads({required String day, required String layout, required DashboardSelection selection, required int now}) => _door.call(305, (o) {
      o.text(day);
      o.text(layout);
      _putDashboardSelection(o, selection);
      o.i64(now);
    }, (i) => i.maybe(() => _readDashboardThreads(i)));

/// One or more panels over the same read of day, with optional said, contacts, led, radius and answer.
Future<String?> dashboardPanels({required String data, required String layout, required List<String> slots, required int now}) => _door.ask(306, (o) {
      o.text(data);
      o.text(layout);
      o.list(slots, (v) => o.text(v));
      o.i64(now);
    }, (i) => i.maybe(() => i.text()));

/// A new private key.
Uint8List newKey() => _door.call(307, (o) {}, (i) => i.bytes());

/// Whether 32 bytes are a private key, as all but one in 2^32 are.
bool keyFits(Uint8List own) => _door.call(308, (o) => o.bytes(own), (i) => i.flag());

/// The public key of a private one; none for 32 bytes that are no private key, as one in 2^32 is.
Uint8List? publicKey(Uint8List own) => _door.call(309, (o) => o.bytes(own), (i) => i.maybe(() => i.bytes()));

/// The whole point a public key stands for: 4, then x and y, 65 bytes. None for one that is no public key.
Uint8List? publicPoint(Uint8List key) => _door.call(310, (o) => o.bytes(key), (i) => i.maybe(() => i.bytes()));

/// What the holders of two keys both arrive at: the x of one's private times the other's public. Never a key
/// by itself, always through `hkdf` first. None for a peer that is no public key.
Uint8List? agree(Uint8List own, Uint8List peer) => _door.call(311, (o) {
      o.bytes(own);
      o.bytes(peer);
    }, (i) => i.maybe(() => i.bytes()));

/// The key two people share for their conversation, by the private key of one and the public key of the other.
/// None for a peer that is no public key.
Uint8List? conversationKey(Uint8List own, Uint8List peer) => _door.call(312, (o) {
      o.bytes(own);
      o.bytes(peer);
    }, (i) => i.maybe(() => i.bytes()));

/// A signature over `message`, the same each time.
Uint8List? sign(Uint8List own, Uint8List message) => _door.call(313, (o) {
      o.bytes(own);
      o.bytes(message);
    }, (i) => i.maybe(() => i.bytes()));

/// Whether `signature` is over `message` by the holder of `by`: a public key, or the whole point of one.
bool verify({required Uint8List by, required Uint8List message, required Uint8List signature}) => _door.call(314, (o) {
      o.bytes(by);
      o.bytes(message);
      o.bytes(signature);
    }, (i) => i.flag());

/// `verify`, for many.
Future<List<bool>> verifyAll(List<Signed> signed) => _door.ask(315, (o) => o.list(signed, (v) => _putSigned(o, v)), (i) => i.list(() => i.flag()));

/// The key for what goes by a route between this device, whose private key is `own`, and each of `peers`, by
/// their public keys. None for one that is no public key.
Future<List<Uint8List?>> routeKeys(Uint8List own, List<Uint8List> peers) => _door.ask(316, (o) {
      o.bytes(own);
      o.list(peers, (v) => o.bytes(v));
    }, (i) => i.list(() => i.maybe(() => i.bytes())));

/// Trusted entry points in dispatch order, followed by the connections.
List<BuiltInPlugin> pluginCatalog(bool appStore) => _door.call(317, (o) => o.flag(appStore), (i) => i.list(() => _readBuiltInPlugin(i)));

/// The names of an area's pages, in settings order with dispatch order breaking ties.
List<String> pluginPages(PluginArea area) => _door.call(318, (o) => o.u8(area.index), (i) => i.list(() => i.text()));

/// Why this change cannot be made. For an update, taken excludes the copy being replaced.
String? pluginRefusal({required PluginChange what, required PluginEntry entry, required List<String> ids, required List<String> taken}) => _door.call(319, (o) {
      o.u8(what.index);
      _putPluginEntry(o, entry);
      o.list(ids, (v) => o.text(v));
      o.list(taken, (v) => o.text(v));
    }, (i) => i.maybe(() => i.text()));

/// The preference used for an ordinary switch.
String pluginSwitchKey(String id, PluginArea area) => _door.call(320, (o) {
      o.text(id);
      o.u8(area.index);
    }, (i) => i.text());

/// Which plugins are on here and in calls, in the order given.
List<PluginAccess> pluginAccess({required List<PluginSwitch> switches, required bool devMode, required bool appStore}) => _door.call(321, (o) {
      o.list(switches, (v) => _putPluginSwitch(o, v));
      o.flag(devMode);
      o.flag(appStore);
    }, (i) => i.list(() => _readPluginAccess(i)));

/// The conversations filed by hand. An empty section means the main list.
List<PluginFiling> pluginFiling(String kept) => _door.call(322, (o) => o.text(kept), (i) => i.list(() => _readPluginFiling(i)));

/// Moving back to the section the rules chose lets the rules decide again.
String pluginFile({required String kept, required int thread, String? section, String? automatic}) => _door.call(323, (o) {
      o.text(kept);
      o.i64(thread);
      o.maybe(section, (v) => o.text(v));
      o.maybe(automatic, (v) => o.text(v));
    }, (i) => i.text());

/// What a cached classification depends on, in dispatch order.
String pluginSwitches({required int version, required bool contacts, required List<bool> on, required String tuned}) => _door.call(324, (o) {
      o.i64(version);
      o.flag(contacts);
      o.list(on, (v) => o.flag(v));
      o.text(tuned);
    }, (i) => i.text());

/// Only changes to these plugins affect text already shown.
String pluginTextMark(List<PluginTextChoices> plugins) => _door.call(325, (o) => o.list(plugins, (v) => _putPluginTextChoices(o, v)), (i) => i.text());

/// The new classifier revision after a change of one of its settings.
String pluginTuned(String kept) => _door.call(326, (o) => o.text(kept), (i) => i.text());

/// Whether this installation may take the place of a circle's approved copy.
bool pluginCircleGrant({required bool on, String? digest, required String installed}) => _door.call(327, (o) {
      o.flag(on);
      o.maybe(digest, (v) => o.text(v));
      o.text(installed);
    }, (i) => i.flag());

/// Which settings pages exist and when to show each.
PluginPageRule pluginPageRule({required String id, required PluginArea area, required bool circleOnly, bool? networkSoon, required bool settings, required bool on, required bool devMode, required bool callsHere}) => _door.call(328, (o) {
      o.text(id);
      o.u8(area.index);
      o.flag(circleOnly);
      o.maybe(networkSoon, (v) => o.flag(v));
      o.flag(settings);
      o.flag(on);
      o.flag(devMode);
      o.flag(callsHere);
    }, (i) => _readPluginPageRule(i));

/// Newer copies, replacements by a different developer and the listings to draw after installed copies.
ShelfOffers pluginOffers({required List<ShelfCopy> installed, required List<ShelfCopy> listings, required List<String> dev, required bool storeAllowed}) => _door.call(329, (o) {
      o.list(installed, (v) => _putShelfCopy(o, v));
      o.list(listings, (v) => _putShelfCopy(o, v));
      o.list(dev, (v) => o.text(v));
      o.flag(storeAllowed);
    }, (i) => _readShelfOffers(i));

/// The lists and headings to show, in order. Matches, when present, are the positions found by search.
PluginShelves pluginShelves({required List<ShelfItem> items, required bool market, required bool appStore, required bool storeAllowed, required bool head, String? selected, List<int>? matches}) => _door.call(330, (o) {
      o.list(items, (v) => _putShelfItem(o, v));
      o.flag(market);
      o.flag(appStore);
      o.flag(storeAllowed);
      o.flag(head);
      o.maybe(selected, (v) => o.text(v));
      o.maybe(matches, (v) => o.u32s(v));
    }, (i) => _readPluginShelves(i));

/// The featured names before looking at which of them are installed here.
List<String> pluginFeatured(bool appStore) => _door.call(331, (o) => o.flag(appStore), (i) => i.list(() => i.text()));

/// The sections of the marketplace. The open Updates page stays when the last update finishes.
List<String> pluginTabs({required bool updates, required bool readingUpdates, required bool storeAllowed, required bool devMode, required bool devAllowed, required bool admin, required bool signer}) => _door.call(332, (o) {
      o.flag(updates);
      o.flag(readingUpdates);
      o.flag(storeAllowed);
      o.flag(devMode);
      o.flag(devAllowed);
      o.flag(admin);
      o.flag(signer);
    }, (i) => i.list(() => i.text()));

/// Which of two pages with the same id to open, or where a named setting was found.
int? pluginLink({required List<ShelfLink> items, String? id, required bool listing, String? seek}) => _door.call(333, (o) {
      o.list(items, (v) => _putShelfLink(o, v));
      o.maybe(id, (v) => o.text(v));
      o.flag(listing);
      o.maybe(seek, (v) => o.text(v));
    }, (i) => i.maybe(() => i.u32()));

/// Why a listing can't be installed here, before anything is asked of the person.
ListingProblem? pluginListingProblem({required bool texts, required bool mobile, required bool sorts, required bool newerApp}) => _door.call(334, (o) {
      o.flag(texts);
      o.flag(mobile);
      o.flag(sorts);
      o.flag(newerApp);
    }, (i) => i.maybe(() => ListingProblem.values[i.u8()]));

/// What to do with a press. A signed-in connection asks before disconnecting.
ShelfActions pluginActions({required ShelfItem item, required bool available, required bool blocked, required bool network, required bool signedIn, required bool agreed}) => _door.call(335, (o) {
      _putShelfItem(o, item);
      o.flag(available);
      o.flag(blocked);
      o.flag(network);
      o.flag(signedIn);
      o.flag(agreed);
    }, (i) => _readShelfActions(i));

/// The positions of new consent lines, as shown on this device. Only unchanged permissions can update quietly.
ShelfConsent pluginConsent({required List<String> reaches, required List<String> adds, required List<String> previous}) => _door.call(336, (o) {
      o.list(reaches, (v) => o.text(v));
      o.list(adds, (v) => o.text(v));
      o.list(previous, (v) => o.text(v));
    }, (i) => _readShelfConsent(i));

/// After a consent sheet closes, the approved file belongs to the installation it was shown for.
bool pluginApproval({required bool accepted, required bool sameStore, String? before, String? installed}) => _door.call(337, (o) {
      o.flag(accepted);
      o.flag(sameStore);
      o.maybe(before, (v) => o.text(v));
      o.maybe(installed, (v) => o.text(v));
    }, (i) => i.flag());

/// `clear` from one name to another (16 bytes each), who share the key `pair`, for each of `readers`. It is
/// post-quantum where all of them have an ML-KEM key here, `bound` in the way older builds can't read. None
/// where a key is none.
Uint8List? packetSeal({required Uint8List from, required Uint8List to, required Uint8List pair, required Uint8List clear, required List<Reader> readers, required bool bound}) => _door.call(338, (o) {
      o.bytes(from);
      o.bytes(to);
      o.bytes(pair);
      o.bytes(clear);
      o.list(readers, (v) => _putReader(o, v));
      o.flag(bound);
    }, (i) => i.maybe(() => i.bytes()));

/// What was said in a packet, to the holder of the private key `own` and the seed of an ML-KEM key, which are
/// those its entry for `device` names. None where anything does not fit.
Uint8List? packetOpen({required Uint8List from, required Uint8List to, required Uint8List pair, required Uint8List packet, required Uint8List device, required Uint8List own, Uint8List? seed}) => _door.call(339, (o) {
      o.bytes(from);
      o.bytes(to);
      o.bytes(pair);
      o.bytes(packet);
      o.bytes(device);
      o.bytes(own);
      o.maybe(seed, (v) => o.bytes(v));
    }, (i) => i.maybe(() => i.bytes()));

/// A packet's outside; none for what is no packet, or of a scheme from after this build.
Outside? packetOutside(Uint8List packet) => _door.call(340, (o) => o.bytes(packet), (i) => i.maybe(() => _readOutside(i)));

/// The id or relay credential for an offer or a saved key.
String? pairLabel(Uint8List key, String label) => _door.call(361, (o) {
      o.bytes(key);
      o.text(label);
    }, (i) => i.maybe(() => i.text()));

/// The cache worker keeps only this derived key.
Uint8List? pairCacheKey(Uint8List key) => _door.call(362, (o) => o.bytes(key), (i) => i.maybe(() => i.bytes()));

/// The worker runs on its own thread. Its key is already a cache key.
Uint8List? pairCacheRecord({required Uint8List key, required Uint8List value, required bool read}) => _door.call(363, (o) {
      o.bytes(key);
      o.bytes(value);
      o.flag(read);
    }, (i) => i.maybe(() => i.bytes()));

/// The first stable key made from a displayed pairing offer.
Uint8List? pairShared({required Uint8List own, required Uint8List peer, required Uint8List secret}) => _door.call(364, (o) {
      o.bytes(own);
      o.bytes(peer);
      o.bytes(secret);
    }, (i) => i.maybe(() => i.bytes()));

/// Used by hosts that already made an ephemeral key for their hello.
List<Uint8List>? pairKeys({required Uint8List key, required Uint8List own, required Uint8List peer, required Uint8List deskNonce, required Uint8List phoneNonce}) => _door.call(365, (o) {
      o.bytes(key);
      o.bytes(own);
      o.bytes(peer);
      o.bytes(deskNonce);
      o.bytes(phoneNonce);
    }, (i) => i.maybe(() => i.list(() => i.bytes())));

/// A frame for a host that supplies the directional key and counter.
Uint8List? pairBody({required Uint8List key, required int number, required Uint8List value, required bool read}) => _door.call(366, (o) {
      o.bytes(key);
      o.i64(number);
      o.bytes(value);
      o.flag(read);
    }, (i) => i.maybe(() => i.bytes()));

/// What scanning the code would offer, without keeping it.
String? pairPeek(String text) => _door.call(367, (o) => o.text(text), (i) => i.maybe(() => i.text()));

/// A pairing as a link or as words.
String? pairWords({required Uint8List public, required Uint8List secret, required String name, required String modeName, required String relay, required bool link}) => _door.call(368, (o) {
      o.bytes(public);
      o.bytes(secret);
      o.text(name);
      o.text(modeName);
      o.text(relay);
      o.flag(link);
    }, (i) => i.maybe(() => i.text()));

/// A pairing's id, channel and relay greeting. During pairing the secret is sixteen bytes, afterwards the stable key.
String? pairRelay({required Uint8List key, required bool phone, required String base}) => _door.call(369, (o) {
      o.bytes(key);
      o.flag(phone);
      o.text(base);
    }, (i) => i.maybe(() => i.text()));

/// The name of a pairing in an incoming hello. It is still to be proved.
String? pairWho(Uint8List frame) => _door.call(370, (o) => o.bytes(frame), (i) => i.maybe(() => i.text()));

/// A frame with its length for a local connection.
Uint8List? pairTcp(Uint8List frame) => _door.call(371, (o) => o.bytes(frame), (i) => i.maybe(() => i.bytes()));

/// The body length, or zero to close the connection.
int pairLength(Uint8List head) => _door.call(372, (o) => o.bytes(head), (i) => i.u32());

/// A record for the computer's cache, sealed under the pairing's stable key.
Future<Uint8List?> pairCache(Uint8List key, Uint8List clear) => _door.ask(373, (o) {
      o.bytes(key);
      o.bytes(clear);
    }, (i) => i.maybe(() => i.bytes()));

/// Opens a kept record, including one kept before the connection changed keys.
Future<Uint8List?> pairRecall(Uint8List key, Uint8List sealed) => _door.ask(374, (o) {
      o.bytes(key);
      o.bytes(sealed);
    }, (i) => i.maybe(() => i.bytes()));

/// Equality ignores map insertion order while retaining list order.
bool pairSame(String left, String right) => _door.call(375, (o) {
      o.text(left);
      o.text(right);
    }, (i) => i.flag());

/// Join a short reading to an older one. None requires a full read.
String? pairJoin({required String had, required String recent, required int window}) => _door.call(376, (o) {
      o.text(had);
      o.text(recent);
      o.u32(window);
    }, (i) => i.maybe(() => i.text()));

/// The stamp of an answer as written by either device.
String? pairStamp(String answer) => _door.call(377, (o) => o.text(answer), (i) => i.maybe(() => i.text()));

/// Sends just the stamp if the other end already has this answer.
String? pairStamped(String? has, String answer) => _door.call(378, (o) {
      o.maybe(has, (v) => o.text(v));
      o.text(answer);
    }, (i) => i.maybe(() => i.text()));

/// The next connection to try. Local candidates are in the order given, remembered, discovered.
String pairFind({required String how, required String relay, required List<String> given, String? remembered, required List<String> found, required bool ready, required String live, required int elapsed, required int sinceUpgrade, required int failures}) => _door.call(379, (o) {
      o.text(how);
      o.text(relay);
      o.list(given, (v) => o.text(v));
      o.maybe(remembered, (v) => o.text(v));
      o.list(found, (v) => o.text(v));
      o.flag(ready);
      o.text(live);
      o.i64(elapsed);
      o.i64(sinceUpgrade);
      o.u32(failures);
    }, (i) => i.text());

/// A receipt in Android's existing order and k: entries. The oldest goes past 500.
String pairReceipt(String order, String key) => _door.call(402, (o) {
      o.text(order);
      o.text(key);
    }, (i) => i.text());

/// The pieces to ask for next. A pair is used only after a whole first piece, where two can go.
List<int> pairOffsets({required int have, required int total, required bool window}) => _door.call(403, (o) {
      o.i64(have);
      o.i64(total);
      o.flag(window);
    }, (i) => i.i64s());

/// The image type accepted for computer uploads.
String? pairPicture(String path) => _door.call(404, (o) => o.text(path), (i) => i.maybe(() => i.text()));

/// A batch of one or two requests for the phone to take pieces of this upload.
Future<List<String>> pairPut({required String upload, required Uint8List bytes, required int have, required bool window}) => _door.ask(405, (o) {
      o.text(upload);
      o.bytes(bytes);
      o.i64(have);
      o.flag(window);
    }, (i) => i.list(() => i.text()));

/// SHA-256: 32 bytes.
Uint8List sha256(Uint8List bytes) => _door.call(410, (o) => o.bytes(bytes), (i) => i.bytes());

/// Keccak-256, as Ethereum has it: not the SHA-3 it became.
Uint8List keccak256(Uint8List bytes) => _door.call(411, (o) => o.bytes(bytes), (i) => i.bytes());

/// HMAC-SHA256: 32 bytes.
Uint8List hmac(Uint8List key, Uint8List bytes) => _door.call(412, (o) {
      o.bytes(key);
      o.bytes(bytes);
    }, (i) => i.bytes());

/// HKDF-SHA256 (RFC 5869): `length` bytes for one purpose, `info`, out of a secret that is no key yet.
Uint8List hkdf({required Uint8List secret, required Uint8List salt, required Uint8List info, required int length}) => _door.call(413, (o) {
      o.bytes(secret);
      o.bytes(salt);
      o.bytes(info);
      o.u32(length);
    }, (i) => i.bytes());

/// Random bytes for a key, a name or a salt.
Uint8List randomBytes(int count) => _door.call(414, (o) => o.u32(count), (i) => i.bytes());

/// `clear` sealed with AES-256-GCM and bound to some words, which have to be said again to open it: a nonce of
/// 12 random bytes, what was sealed, and a tag of 16.
Uint8List seal({required Uint8List key, required Uint8List bound, required Uint8List clear}) => _door.call(415, (o) {
      o.bytes(key);
      o.bytes(bound);
      o.bytes(clear);
    }, (i) => i.bytes());

/// What `seal` sealed; none where any of it is not what it was sealed with.
Uint8List? unseal({required Uint8List key, required Uint8List bound, required Uint8List sealed}) => _door.call(416, (o) {
      o.bytes(key);
      o.bytes(bound);
      o.bytes(sealed);
    }, (i) => i.maybe(() => i.bytes()));

/// `seal` for the two ends that count a nonce of their own and so need not send it. It must never be the same
/// twice for one key.
Uint8List sealAt({required Uint8List key, required Uint8List nonce, required Uint8List bound, required Uint8List clear}) => _door.call(417, (o) {
      o.bytes(key);
      o.bytes(nonce);
      o.bytes(bound);
      o.bytes(clear);
    }, (i) => i.bytes());

Uint8List? unsealAt({required Uint8List key, required Uint8List nonce, required Uint8List bound, required Uint8List sealed}) => _door.call(418, (o) {
      o.bytes(key);
      o.bytes(nonce);
      o.bytes(bound);
      o.bytes(sealed);
    }, (i) => i.maybe(() => i.bytes()));

/// `seal_at`, with ChaCha20-Poly1305 (RFC 8439).
Uint8List chachaSeal({required Uint8List key, required Uint8List nonce, required Uint8List bound, required Uint8List clear}) => _door.call(419, (o) {
      o.bytes(key);
      o.bytes(nonce);
      o.bytes(bound);
      o.bytes(clear);
    }, (i) => i.bytes());

Uint8List? chachaUnseal({required Uint8List key, required Uint8List nonce, required Uint8List bound, required Uint8List sealed}) => _door.call(420, (o) {
      o.bytes(key);
      o.bytes(nonce);
      o.bytes(bound);
      o.bytes(sealed);
    }, (i) => i.maybe(() => i.bytes()));

/// `sha256`, for what is large.
Future<Uint8List> sha256Large(Uint8List bytes) => _door.ask(421, (o) => o.bytes(bytes), (i) => i.bytes());

/// `unseal`, for many; none for one there is none of, too.
Future<List<Uint8List?>> unsealAll(List<Sealed?> all) => _door.ask(422, (o) => o.list(all, (v) => o.maybe(v, (v) => _putSealed(o, v))), (i) => i.list(() => i.maybe(() => i.bytes())));

/// The seed of an account's recovery words, written with one space between them (BIP-39): 64 bytes.
Uint8List wordsSeed(String words, String passphrase) => _door.call(423, (o) {
      o.text(words);
      o.text(passphrase);
    }, (i) => i.bytes());

/// PBKDF2 with HMAC-SHA256: a key of 32 bytes.
Future<Uint8List> pbkdf2({required Uint8List words, required Uint8List salt, required int rounds}) => _door.ask(424, (o) {
      o.bytes(words);
      o.bytes(salt);
      o.u32(rounds);
    }, (i) => i.bytes());

/// Argon2id (RFC 9106): a key of 32 bytes, in `memory` KiB gone over `passes` times.
Future<Uint8List> argon2id({required Uint8List password, required Uint8List salt, required int memory, required int passes, required int lanes}) => _door.ask(425, (o) {
      o.bytes(password);
      o.bytes(salt);
      o.u32(memory);
      o.u32(passes);
      o.u32(lanes);
    }, (i) => i.bytes());

/// scrypt (RFC 7914) in blocks of 8: a key of 32 bytes, at a cost of 2 to the `cost`.
Future<Uint8List> scrypt({required Uint8List password, required Uint8List salt, required int cost}) => _door.ask(426, (o) {
      o.bytes(password);
      o.bytes(salt);
      o.u8(cost);
    }, (i) => i.bytes());

/// The private key at the end of `path` from a seed (BIP-32). None where a step comes to no key, as one in
/// 2^127 does.
Uint8List? chainKey(Uint8List seed, List<int> path) => _door.call(427, (o) {
      o.bytes(seed);
      o.u32s(path);
    }, (i) => i.maybe(() => i.bytes()));

/// The public key of a private one.
Uint8List? chainPublic(Uint8List own) => _door.call(428, (o) => o.bytes(own), (i) => i.maybe(() => i.bytes()));

/// A signature over `hash`, the same each time, with the lower s of the two there are, as chains ask.
Uint8List? chainSign(Uint8List own, Uint8List hash) => _door.call(429, (o) {
      o.bytes(own);
      o.bytes(hash);
    }, (i) => i.maybe(() => i.bytes()));

/// Whose signature over `hash` it is: their public key. The last byte may be 0 or 1 too.
Uint8List? chainSigner(Uint8List hash, Uint8List signature) => _door.call(430, (o) {
      o.bytes(hash);
      o.bytes(signature);
    }, (i) => i.maybe(() => i.bytes()));

/// The public key of a private one, by its seed: 1,184 bytes.
Uint8List kemPublic(Uint8List seed) => _door.call(431, (o) => o.bytes(seed), (i) => i.bytes());

/// Whether it is a public key: of the right length, and each number in it below the most there is.
bool kemFits(Uint8List key) => _door.call(432, (o) => o.bytes(key), (i) => i.flag());

/// A new secret for the holder of `key`. None for what is no such key.
Wrapped? kemWrap(Uint8List key) => _door.call(433, (o) => o.bytes(key), (i) => i.maybe(() => _readWrapped(i)));

/// The secret `sent` tells of. One that was changed on the way comes to another secret, and nothing says so.
/// None for what is not as long as one.
Uint8List? kemUnwrap(Uint8List seed, Uint8List sent) => _door.call(434, (o) {
      o.bytes(seed);
      o.bytes(sent);
    }, (i) => i.maybe(() => i.bytes()));

/// `key` for one inbox, from someone who has `circle` too. None where a key of the inbox's is none.
Boxed? boxFor({required Uint8List circle, required Uint8List key, required Inbox inbox}) => _door.call(435, (o) {
      o.bytes(circle);
      o.bytes(key);
      _putInbox(o, inbox);
    }, (i) => i.maybe(() => _readBoxed(i)));

/// What is in a box, to the holder of the inbox's private key `own` and the seed of its ML-KEM key.
Uint8List? unbox({required Uint8List circle, required String about, required Uint8List own, Uint8List? seed, required Uint8List once, Uint8List? sent, required Uint8List sealed}) => _door.call(436, (o) {
      o.bytes(circle);
      o.text(about);
      o.bytes(own);
      o.maybe(seed, (v) => o.bytes(v));
      o.bytes(once);
      o.maybe(sent, (v) => o.bytes(v));
      o.bytes(sealed);
    }, (i) => i.maybe(() => i.bytes()));

/// `box_for`, for each of many.
Future<List<Boxed?>> boxAll({required Uint8List circle, required Uint8List key, required List<Inbox> inboxes}) => _door.ask(437, (o) {
      o.bytes(circle);
      o.bytes(key);
      o.list(inboxes, (v) => _putInbox(o, v));
    }, (i) => i.list(() => i.maybe(() => _readBoxed(i))));

/// The public key of a WireGuard key, as a VPN's server knows this device by. None for what is no key.
Uint8List? tunnelPublic(Uint8List own) => _door.call(438, (o) => o.bytes(own), (i) => i.maybe(() => i.bytes()));

/// Writes to a new file at `out` the pieces of `map` that are in the packages at `bases`. Says of each piece
/// whether it is there: 1, or 0.
Future<Uint8List> stageUpdate({required Uint8List map, required String out, required List<String> bases}) => _door.ask(439, (o) {
      o.bytes(map);
      o.text(out);
      o.list(bases, (v) => o.text(v));
    }, (i) => i.bytes());

/// The map of the package at `path`, as a release publishes it.
Future<Uint8List> updateMap(String path) => _door.ask(440, (o) => o.text(path), (i) => i.bytes());

/// The relative references must be resolved against the feed before use.
UpdateRelease? updateDescription({required String text, String? own, String? part, required bool android}) => _door.call(441, (o) {
      o.text(text);
      o.maybe(own, (v) => o.text(v));
      o.maybe(part, (v) => o.text(v));
      o.flag(android);
    }, (i) => i.maybe(() => _readUpdateRelease(i)));

bool updateSameOrigin(UpdateOrigin feed, UpdateOrigin resolved) => _door.call(442, (o) {
      _putUpdateOrigin(o, feed);
      _putUpdateOrigin(o, resolved);
    }, (i) => i.flag());

UpdateFile? updateChunkRef(String text, bool android) => _door.call(443, (o) {
      o.text(text);
      o.flag(android);
    }, (i) => i.maybe(() => _readUpdateFile(i)));

Uint8List updateStatement(String kind, UpdateRelease item) => _door.call(444, (o) {
      o.text(kind);
      _putUpdateRelease(o, item);
    }, (i) => i.bytes());

bool updateTrusted({required String kind, required UpdateRelease item, required List<String> keys}) => _door.call(445, (o) {
      o.text(kind);
      _putUpdateRelease(o, item);
      o.list(keys, (v) => o.text(v));
    }, (i) => i.flag());

/// A ready or manual install still learns whether a newer minimum is in force.
UpdateAction updateCheck(UpdateStatus state) => _door.call(446, (o) => _putUpdateStatus(o, state), (i) => UpdateAction.values[i.u8()]);

UpdateAction updateOffer({required UpdateStatus state, UpdateRelease? item, String? kind, required List<String> keys}) => _door.call(447, (o) {
      _putUpdateStatus(o, state);
      o.maybe(item, (v) => _putUpdateRelease(o, v));
      o.maybe(kind, (v) => o.text(v));
      o.list(keys, (v) => o.text(v));
    }, (i) => UpdateAction.values[i.u8()]);

UpdateDecision updateInstalled({required UpdateStatus state, required String answer, required bool afterRestart}) => _door.call(448, (o) {
      _putUpdateStatus(o, state);
      o.text(answer);
      o.flag(afterRestart);
    }, (i) => _readUpdateDecision(i));

/// Read the same validated map on Android, desktop and the release tools.
UpdateMapInfo? updateMapInfo({required Uint8List raw, int? expectedSize, String? expectedSha256}) => _door.call(449, (o) {
      o.bytes(raw);
      o.maybe(expectedSize, (v) => o.i64(v));
      o.maybe(expectedSha256, (v) => o.text(v));
    }, (i) => i.maybe(() => _readUpdateMapInfo(i)));

bool updateNewer(int build, int installed) => _door.call(450, (o) {
      o.i64(build);
      o.i64(installed);
    }, (i) => i.flag());

UpdatePlan? updateDownload(int bytes, bool allow) => _door.call(451, (o) {
      o.i64(bytes);
      o.flag(allow);
    }, (i) => i.maybe(() => _readUpdatePlan(i)));

UpdateResponse updateResponse({required int status, String? content, required UpdateRange interval, required int bytes, required bool first, required bool incremental}) => _door.call(452, (o) {
      o.i64(status);
      o.maybe(content, (v) => o.text(v));
      _putUpdateRange(o, interval);
      o.i64(bytes);
      o.flag(first);
      o.flag(incremental);
    }, (i) => UpdateResponse.values[i.u8()]);

UpdateResponse updateInterrupted({required int offset, required int end, required int attempt, required bool interrupted, required bool rejected}) => _door.call(453, (o) {
      o.i64(offset);
      o.i64(end);
      o.u32(attempt);
      o.flag(interrupted);
      o.flag(rejected);
    }, (i) => UpdateResponse.values[i.u8()]);

bool updateDue({required UpdateLook look, required int now, required int last, required bool debug, required bool busy}) => _door.call(454, (o) {
      o.u8(look.index);
      o.i64(now);
      o.i64(last);
      o.flag(debug);
      o.flag(busy);
    }, (i) => i.flag());

UpdateAction updateAndroid({required bool silentOnly, required bool silent, required bool permission}) => _door.call(455, (o) {
      o.flag(silentOnly);
      o.flag(silent);
      o.flag(permission);
    }, (i) => UpdateAction.values[i.u8()]);

UpdateNoticeKind updateNotice({String? version, required String phase, required bool automatic, required bool canInstall}) => _door.call(456, (o) {
      o.maybe(version, (v) => o.text(v));
      o.text(phase);
      o.flag(automatic);
      o.flag(canInstall);
    }, (i) => UpdateNoticeKind.values[i.u8()]);

/// Validate the release's map, populate a fresh partial file and return only the ranges still needed.
/// No per-piece tables pass back through Dart or JNI during a real transfer.
Future<UpdatePlan> prepareUpdate({required Uint8List map, required String out, required List<String> bases, required int bytes, required String sha256, required int gap, required double least}) => _door.ask(457, (o) {
      o.bytes(map);
      o.text(out);
      o.list(bases, (v) => o.text(v));
      o.i64(bytes);
      o.text(sha256);
      o.i64(gap);
      o.f64(least);
    }, (i) => _readUpdatePlan(i));

HostingLimits? hostingLimits(String text) => _door.call(458, (o) => o.text(text), (i) => i.maybe(() => _readHostingLimits(i)));

String hostingWrite(HostingLimits limits) => _door.call(459, (o) => _putHostingLimits(o, limits), (i) => i.text());

List<HostWeight> hostingWeights(String text) => _door.call(460, (o) => o.text(text), (i) => i.list(() => _readHostWeight(i)));

HostingBudget hostingBudget(int disk, List<int> weights) => _door.call(461, (o) {
      o.i64(disk);
      o.i64s(weights);
    }, (i) => _readHostingBudget(i));

int hostingPublicDisk(String text) => _door.call(462, (o) => o.text(text), (i) => i.i64());

String hostingShare(String text, bool on) => _door.call(463, (o) {
      o.text(text);
      o.flag(on);
    }, (i) => i.text());

HostingRoutes hostingRoutes(HostingOptions state) => _door.call(464, (o) => _putHostingOptions(o, state), (i) => _readHostingRoutes(i));

HostPreparation hostingPrepare({required bool configured, required bool elsewhere, required bool unreadable, int? free, required int total, required bool fresh}) => _door.call(465, (o) {
      o.flag(configured);
      o.flag(elsewhere);
      o.flag(unreadable);
      o.maybe(free, (v) => o.i64(v));
      o.i64(total);
      o.flag(fresh);
    }, (i) => HostPreparation.values[i.u8()]);

HostAdjustment hostingAdjust({HostingLimits? before, required HostingLimits after, required bool running, required bool metered, required bool quick}) => _door.call(466, (o) {
      o.maybe(before, (v) => _putHostingLimits(o, v));
      _putHostingLimits(o, after);
      o.flag(running);
      o.flag(metered);
      o.flag(quick);
    }, (i) => HostAdjustment.values[i.u8()]);

String hostingCode(String typed) => _door.call(467, (o) => o.text(typed), (i) => i.text());

HostingPair? hostingPair(String link) => _door.call(468, (o) => o.text(link), (i) => i.maybe(() => _readHostingPair(i)));

String? hostingVia(String link) => _door.call(469, (o) => o.text(link), (i) => i.maybe(() => i.text()));

String hostingLink({required String relay, required String code, required String via}) => _door.call(470, (o) {
      o.text(relay);
      o.text(code);
      o.text(via);
    }, (i) => i.text());

String hostingPairRecord({required String salt, required String code, required int now}) => _door.call(471, (o) {
      o.text(salt);
      o.text(code);
      o.i64(now);
    }, (i) => i.text());

HostingAttempt? hostingAttempt({required String record, String? code, required int now}) => _door.call(472, (o) {
      o.text(record);
      o.maybe(code, (v) => o.text(v));
      o.i64(now);
    }, (i) => i.maybe(() => _readHostingAttempt(i)));

List<HostingDevice> hostingDevices(String record) => _door.call(473, (o) => o.text(record), (i) => i.list(() => _readHostingDevice(i)));

String? hostingManagers({required String record, HostingDevice? add, String? remove}) => _door.call(474, (o) {
      o.text(record);
      o.maybe(add, (v) => _putHostingDevice(o, v));
      o.maybe(remove, (v) => o.text(v));
    }, (i) => i.maybe(() => i.text()));

/// The signer's public details go in the packet. Only the bytes to sign leave the device core.
HostingMessage? hostingRequest(HostingCommand input) => _door.call(475, (o) => _putHostingCommand(o, input), (i) => i.maybe(() => _readHostingMessage(i)));

HostingMessage? hostingAnswer(HostingReply input) => _door.call(476, (o) => _putHostingReply(o, input), (i) => i.maybe(() => _readHostingMessage(i)));

String? hostingCheck({required String text, required String relay, String? nonce, required int now}) => _door.call(477, (o) {
      o.text(text);
      o.text(relay);
      o.maybe(nonce, (v) => o.text(v));
      o.i64(now);
    }, (i) => i.maybe(() => i.text()));

Uint8List? hostingCanonical(String text) => _door.call(478, (o) => o.text(text), (i) => i.maybe(() => i.bytes()));

String? hostingOtherHub(String via, String? own) => _door.call(479, (o) {
      o.text(via);
      o.maybe(own, (v) => o.text(v));
    }, (i) => i.maybe(() => i.text()));

String? hostingEnvelope(String relay, String request) => _door.call(480, (o) {
      o.text(relay);
      o.text(request);
    }, (i) => i.maybe(() => i.text()));

bool hostingMatched({required String text, required String relay, required String nonce}) => _door.call(481, (o) {
      o.text(text);
      o.text(relay);
      o.text(nonce);
    }, (i) => i.flag());

HostResponse? hostingResponse({required String text, required String relay, required String nonce}) => _door.call(482, (o) {
      o.text(text);
      o.text(relay);
      o.text(nonce);
    }, (i) => i.maybe(() => _readHostResponse(i)));

String? hostingGrants(String text) => _door.call(483, (o) => o.text(text), (i) => i.maybe(() => i.text()));

String hostingRoom(String room) => _door.call(484, (o) => o.text(room), (i) => i.text());

bool hostingLan(String interface, Uint8List address) => _door.call(485, (o) {
      o.text(interface);
      o.bytes(address);
    }, (i) => i.flag());

bool hostingAdmit({required bool local, required int open, required int most, required int mine, required int each}) => _door.call(486, (o) {
      o.flag(local);
      o.i64(open);
      o.i64(most);
      o.i64(mine);
      o.i64(each);
    }, (i) => i.flag());

bool hostingBridge({required int active, required bool connected, required bool enabled}) => _door.call(487, (o) {
      o.i64(active);
      o.flag(connected);
      o.flag(enabled);
    }, (i) => i.flag());

Uint8List hostingHop(String room, String relay) => _door.call(488, (o) {
      o.text(room);
      o.text(relay);
    }, (i) => i.bytes());

HostHop? hostingIncoming(Uint8List frame) => _door.call(489, (o) => o.bytes(frame), (i) => i.maybe(() => _readHostHop(i)));

String? hostingTarget({required bool enabled, required bool selected, String? own, String? node, required String target, required List<HostRouteGrant> grants}) => _door.call(490, (o) {
      o.flag(enabled);
      o.flag(selected);
      o.maybe(own, (v) => o.text(v));
      o.maybe(node, (v) => o.text(v));
      o.text(target);
      o.list(grants, (v) => _putHostRouteGrant(o, v));
    }, (i) => i.maybe(() => i.text()));

String? hostingZone(String link) => _door.call(491, (o) => o.text(link), (i) => i.maybe(() => i.text()));

HostedPlace? hostingCoordinates(String value) => _door.call(492, (o) => o.text(value), (i) => i.maybe(() => _readHostedPlace(i)));

HostedPlace? hostingPlace(String table, String zone) => _door.call(493, (o) {
      o.text(table);
      o.text(zone);
    }, (i) => i.maybe(() => _readHostedPlace(i)));

bool? hostingPolicy(String text) => _door.call(494, (o) => o.text(text), (i) => i.maybe(() => i.flag()));

String hostingMark(bool required) => _door.call(495, (o) => o.flag(required), (i) => i.text());

HostPass hostingCredential(bool? required, bool present) => _door.call(496, (o) {
      o.maybe(required, (v) => o.flag(v));
      o.flag(present);
    }, (i) => HostPass.values[i.u8()]);

List<HostCircleNote> hostingNotes(String raw) => _door.call(497, (o) => o.text(raw), (i) => i.list(() => _readHostCircleNote(i)));

String hostingNote(List<HostCircleNote> circles, List<String> chosen) => _door.call(498, (o) {
      o.list(circles, (v) => _putHostCircleNote(o, v));
      o.list(chosen, (v) => o.text(v));
    }, (i) => i.text());

List<HostEvent> hostingActivity(String raw) => _door.call(499, (o) => o.text(raw), (i) => i.list(() => _readHostEvent(i)));

String hostingLogEntries(List<HostEvent> entries) => _door.call(500, (o) => o.list(entries, (v) => _putHostEvent(o, v)), (i) => i.text());

HostTransfer? hostingReceive(String raw, String side) => _door.call(501, (o) {
      o.text(raw);
      o.text(side);
    }, (i) => i.maybe(() => _readHostTransfer(i)));

String? hostingGive({required String side, required int at, required String settings, String? pass}) => _door.call(502, (o) {
      o.text(side);
      o.i64(at);
      o.text(settings);
      o.maybe(pass, (v) => o.text(v));
    }, (i) => i.maybe(() => i.text()));

List<RelayPeer> hostingPeers(String raw) => _door.call(503, (o) => o.text(raw), (i) => i.list(() => _readRelayPeer(i)));

String hostingPeer({required String raw, required String relay, String? label, required String via}) => _door.call(504, (o) {
      o.text(raw);
      o.text(relay);
      o.maybe(label, (v) => o.text(v));
      o.text(via);
    }, (i) => i.text());

List<String> hostingCircles(String raw) => _door.call(505, (o) => o.text(raw), (i) => i.list(() => i.text()));

String hostingChoose({required String raw, required String room, required bool on}) => _door.call(506, (o) {
      o.text(raw);
      o.text(room);
      o.flag(on);
    }, (i) => i.text());

String hostingStats(String raw) => _door.call(507, (o) => o.text(raw), (i) => i.text());

HostSnapshot hostingSnapshot({required String raw, required String path, required int used}) => _door.call(508, (o) {
      o.text(raw);
      o.text(path);
      o.i64(used);
    }, (i) => _readHostSnapshot(i));

bool hostingPort(int port) => _door.call(509, (o) => o.i64(port), (i) => i.flag());

String? hostingHub({required String typed, required String defaultVia, required bool plain}) => _door.call(510, (o) {
      o.text(typed);
      o.text(defaultVia);
      o.flag(plain);
    }, (i) => i.maybe(() => i.text()));

String hostingSavedHub(String text, String defaultVia) => _door.call(511, (o) {
      o.text(text);
      o.text(defaultVia);
    }, (i) => i.text());

List<String> hostingActions(HostCounters before, HostCounters after) => _door.call(512, (o) {
      _putHostCounters(o, before);
      _putHostCounters(o, after);
    }, (i) => i.list(() => i.text()));

HostMove hostingMove(HostPosition state) => _door.call(513, (o) => _putHostPosition(o, state), (i) => HostMove.values[i.u8()]);

HostingAction hostingNetwork(HostObservation state) => _door.call(514, (o) => _putHostObservation(o, state), (i) => HostingAction.values[i.u8()]);

HostingAction hostingBackground({required bool away, required bool running, required bool starting, required bool on}) => _door.call(515, (o) {
      o.flag(away);
      o.flag(running);
      o.flag(starting);
      o.flag(on);
    }, (i) => HostingAction.values[i.u8()]);

String? hostingSeen({required String raw, required String nonce, required int now}) => _door.call(516, (o) {
      o.text(raw);
      o.text(nonce);
      o.i64(now);
    }, (i) => i.maybe(() => i.text()));

String hostingDeviceName(String name) => _door.call(517, (o) => o.text(name), (i) => i.text());

List<String> hostingKnown(String raw) => _door.call(518, (o) => o.text(raw), (i) => i.list(() => i.text()));

String? hostingSelect({required String raw, required String room, required bool on}) => _door.call(519, (o) {
      o.text(raw);
      o.text(room);
      o.flag(on);
    }, (i) => i.maybe(() => i.text()));

HostingPane hostingPane({required bool configured, required bool local, required bool standalone, required bool remote, required bool circles, required bool again, required bool initial}) => _door.call(520, (o) {
      o.flag(configured);
      o.flag(local);
      o.flag(standalone);
      o.flag(remote);
      o.flag(circles);
      o.flag(again);
      o.flag(initial);
    }, (i) => _readHostingPane(i));

HostingSummary hostingSummary({required bool configured, required bool on, required bool running, required bool circlesOnly, required bool chosen}) => _door.call(521, (o) {
      o.flag(configured);
      o.flag(on);
      o.flag(running);
      o.flag(circlesOnly);
      o.flag(chosen);
    }, (i) => HostingSummary.values[i.u8()]);

HostingWizard hostingWizard({required int step, required bool on, required bool remote, required bool busy, required bool phone, required bool android}) => _door.call(522, (o) {
      o.u32(step);
      o.flag(on);
      o.flag(remote);
      o.flag(busy);
      o.flag(phone);
      o.flag(android);
    }, (i) => _readHostingWizard(i));

HostingDriveChoice? hostingDrive({required List<HostDrive> drives, required String path, required int disk, required bool initial, required bool dashboard}) => _door.call(523, (o) {
      o.list(drives, (v) => _putHostDrive(o, v));
      o.text(path);
      o.i64(disk);
      o.flag(initial);
      o.flag(dashboard);
    }, (i) => i.maybe(() => _readHostingDriveChoice(i)));

HostingStorage hostingStorage(int disk, int? available) => _door.call(524, (o) {
      o.i64(disk);
      o.maybe(available, (v) => o.i64(v));
    }, (i) => _readHostingStorage(i));

HostingTraffic hostingTraffic(HostingLimits limits, bool phone) => _door.call(525, (o) {
      _putHostingLimits(o, limits);
      o.flag(phone);
    }, (i) => _readHostingTraffic(i));

List<HostingDivision> hostingDivisions(HostingLimits limits, List<String> rooms) => _door.call(526, (o) {
      _putHostingLimits(o, limits);
      o.list(rooms, (v) => o.text(v));
    }, (i) => i.list(() => _readHostingDivision(i)));

HostingSelection hostingSelection({required List<String> rooms, required List<String> chosen, required List<String> declined, required List<String> before}) => _door.call(527, (o) {
      o.list(rooms, (v) => o.text(v));
      o.list(chosen, (v) => o.text(v));
      o.list(declined, (v) => o.text(v));
      o.list(before, (v) => o.text(v));
    }, (i) => _readHostingSelection(i));

HostingDashboard hostingDashboard({required bool hosting, required bool offers, required bool away, required bool reach, required bool on, required String state, required bool circlesOnly, required bool chosen, required String via, required bool switching, required bool capped, required bool diskLow, required bool freeKnown}) => _door.call(528, (o) {
      o.flag(hosting);
      o.flag(offers);
      o.flag(away);
      o.flag(reach);
      o.flag(on);
      o.text(state);
      o.flag(circlesOnly);
      o.flag(chosen);
      o.text(via);
      o.flag(switching);
      o.flag(capped);
      o.flag(diskLow);
      o.flag(freeKnown);
    }, (i) => _readHostingDashboard(i));

HostingUsage hostingUsage({required int given, required int cap, int? disk, int? month, required int used, required int traffic}) => _door.call(529, (o) {
      o.i64(given);
      o.i64(cap);
      o.maybe(disk, (v) => o.i64(v));
      o.maybe(month, (v) => o.i64(v));
      o.i64(used);
      o.i64(traffic);
    }, (i) => _readHostingUsage(i));

HostingChart hostingChart(String span, List<int> kinds) => _door.call(530, (o) {
      o.text(span);
      o.i64s(kinds);
    }, (i) => _readHostingChart(i));

int hostingTop(List<int> samples, int seconds) => _door.call(531, (o) {
      o.i64s(samples);
      o.u32(seconds);
    }, (i) => i.i64());

HostingLog hostingLog(int entries, bool expanded) => _door.call(532, (o) {
      o.u32(entries);
      o.flag(expanded);
    }, (i) => _readHostingLog(i));

HostingReach hostingReach({required bool on, required bool up, required bool place, required bool lan, required bool addresses, required bool built, required bool direct, required bool url, required bool helped}) => _door.call(533, (o) {
      o.flag(on);
      o.flag(up);
      o.flag(place);
      o.flag(lan);
      o.flag(addresses);
      o.flag(built);
      o.flag(direct);
      o.flag(url);
      o.flag(helped);
    }, (i) => _readHostingReach(i));

bool hostingJoin(bool hosted, bool federated) => _door.call(534, (o) {
      o.flag(hosted);
      o.flag(federated);
    }, (i) => i.flag());

bool hostingSharing(bool on, bool capable) => _door.call(535, (o) {
      o.flag(on);
      o.flag(capable);
    }, (i) => i.flag());

bool hostingCanTransfer({required bool browser, required bool mac, required bool windows, required bool linux, required bool allowed}) => _door.call(536, (o) {
      o.flag(browser);
      o.flag(mac);
      o.flag(windows);
      o.flag(linux);
      o.flag(allowed);
    }, (i) => i.flag());

HostingTransfer hostingTransfer({required bool mac, required bool installed, required bool away}) => _door.call(537, (o) {
      o.flag(mac);
      o.flag(installed);
      o.flag(away);
    }, (i) => HostingTransfer.values[i.u8()]);

int? hostingPaired(List<String> before, List<String> after) => _door.call(538, (o) {
      o.list(before, (v) => o.text(v));
      o.list(after, (v) => o.text(v));
    }, (i) => i.maybe(() => i.u32()));

HostingRemote hostingRemote(bool reached, bool failed) => _door.call(539, (o) {
      o.flag(reached);
      o.flag(failed);
    }, (i) => HostingRemote.values[i.u8()]);

HostingAge hostingAge(int milliseconds, bool waiting) => _door.call(540, (o) {
      o.i64(milliseconds);
      o.flag(waiting);
    }, (i) => _readHostingAge(i));

HostingAmount hostingAmount(int bytes, bool binary) => _door.call(541, (o) {
      o.i64(bytes);
      o.flag(binary);
    }, (i) => _readHostingAmount(i));

/// The rail as it is drawn, of the things in `present`: each where it was put, the new ones at the end. A folder
/// with fewer than two of its things there is drawn as those things alone.
List<RailSlot> railArrange(String order, List<String> present) => _door.call(550, (o) {
      o.text(order);
      o.list(present, (v) => o.text(v));
    }, (i) => i.list(() => _readRailSlot(i)));

/// The folders of an order.
List<RailFolder> railFolders(String order) => _door.call(551, (o) => o.text(order), (i) => i.list(() => _readRailFolder(i)));

ApiServing apiServing({required bool store, required bool local, required bool agents, required bool lan, required bool remote, required String port}) => _door.call(564, (o) {
      o.flag(store);
      o.flag(local);
      o.flag(agents);
      o.flag(lan);
      o.flag(remote);
      o.text(port);
    }, (i) => _readApiServing(i));

String apiToken(String kept) => _door.call(565, (o) => o.text(kept), (i) => i.text());

bool apiSame(String one, String other) => _door.call(566, (o) {
      o.text(one);
      o.text(other);
    }, (i) => i.flag());

/// Agent means that the bearer must still resolve to an active delegation.
ApiAccess apiAccess({required String auth, required String token, required bool local, required bool agents, required bool loopback}) => _door.call(567, (o) {
      o.text(auth);
      o.text(token);
      o.flag(local);
      o.flag(agents);
      o.flag(loopback);
    }, (i) => ApiAccess.values[i.u8()]);

String apiMethods(bool store) => _door.call(568, (o) => o.flag(store), (i) => i.text());

List<String> apiAllowed() => _door.call(569, (o) {}, (i) => i.list(() => i.text()));

/// Only methods registered on this device are advertised. The desktop may run just the agent gateway.
String apiDescribe(String registry, bool agent) => _door.call(570, (o) {
      o.text(registry);
      o.flag(agent);
    }, (i) => i.text());

/// Authenticated HTTP, a call in Settings, or an opened relay request. The caller supplies the decoded path.
ApiRoute apiRoute({required String verb, required String path, required String body, required String registry, required bool agent}) => _door.call(571, (o) {
      o.text(verb);
      o.text(path);
      o.text(body);
      o.text(registry);
      o.flag(agent);
    }, (i) => _readApiRoute(i));

/// The part of the host response that belongs on the wire.
String apiResult({required String method, required String params, required String raw}) => _door.call(572, (o) {
      o.text(method);
      o.text(params);
      o.text(raw);
    }, (i) => i.text());

String apiHostError(String error) => _door.call(573, (o) => o.text(error), (i) => i.text());

String apiAgentError(String error) => _door.call(574, (o) => o.text(error), (i) => i.text());

ApiRoute? apiCheckNetwork({required String id, String? name, required bool ready}) => _door.call(575, (o) {
      o.text(id);
      o.maybe(name, (v) => o.text(v));
      o.flag(ready);
    }, (i) => i.maybe(() => _readApiRoute(i)));

ApiRoute apiDevPack({required bool developer, required bool remove, String? pack, String? text}) => _door.call(576, (o) {
      o.flag(developer);
      o.flag(remove);
      o.maybe(pack, (v) => o.text(v));
      o.maybe(text, (v) => o.text(v));
    }, (i) => _readApiRoute(i));

/// A result or a refusal, with the request's id where it had one.
ApiRoute apiAnswer({String? id, required String result, String? code, required String message}) => _door.call(577, (o) {
      o.maybe(id, (v) => o.text(v));
      o.text(result);
      o.maybe(code, (v) => o.text(v));
      o.text(message);
    }, (i) => _readApiRoute(i));

/// One page of a poll across all the spaces the agent can read.
String apiPoll({required String messages, required int after, String? afterId, required int limit}) => _door.call(578, (o) {
      o.text(messages);
      o.i64(after);
      o.maybe(afterId, (v) => o.text(v));
      o.i64(limit);
    }, (i) => i.text());

String apiNewSecret() => _door.call(583, (o) {}, (i) => i.text());

Uint8List? apiSecret(String connection) => _door.call(584, (o) => o.text(connection), (i) => i.maybe(() => i.bytes()));

String apiChannel(Uint8List secret) => _door.call(585, (o) => o.bytes(secret), (i) => i.text());

String apiRelayToken(Uint8List secret) => _door.call(586, (o) => o.bytes(secret), (i) => i.text());

Uint8List apiSeal(Uint8List secret, Uint8List clear) => _door.call(587, (o) {
      o.bytes(secret);
      o.bytes(clear);
    }, (i) => i.bytes());

Uint8List? apiOpen(Uint8List secret, Uint8List sealed) => _door.call(588, (o) {
      o.bytes(secret);
      o.bytes(sealed);
    }, (i) => i.maybe(() => i.bytes()));

String apiRelayBase(String hub) => _door.call(589, (o) => o.text(hub), (i) => i.text());

ExportPlan exportPlan({required int messages, required int files, required bool web, required bool saves}) => _door.call(597, (o) {
      o.i64(messages);
      o.i64(files);
      o.flag(web);
      o.flag(saves);
    }, (i) => _readExportPlan(i));

bool exportFits({required int total, required int size, required int most}) => _door.call(598, (o) {
      o.i64(total);
      o.i64(size);
      o.i64(most);
    }, (i) => i.flag());

String exportName({required String title, required String day, required String ending}) => _door.call(599, (o) {
      o.text(title);
      o.text(day);
      o.text(ending);
    }, (i) => i.text());

String exportFile(String name, List<String> taken) => _door.call(600, (o) {
      o.text(name);
      o.list(taken, (v) => o.text(v));
    }, (i) => i.text());

String exportAttachment({String? name, required int id, required String mime}) => _door.call(601, (o) {
      o.maybe(name, (v) => o.text(v));
      o.i64(id);
      o.text(mime);
    }, (i) => i.text());

/// Messages in chronological order. Messages sent at the same instant keep their original order.
String exportChat({required String title, required String now, String? place, required List<ExportMessage> mutLines, required bool asJson}) => _door.call(602, (o) {
      o.text(title);
      o.text(now);
      o.maybe(place, (v) => o.text(v));
      o.list(mutLines, (v) => _putExportMessage(o, v));
      o.flag(asJson);
    }, (i) => i.text());

FeedbackNudge feedbackNudge({required String kept, required bool done, required bool sent}) => _door.call(603, (o) {
      o.text(kept);
      o.flag(done);
      o.flag(sent);
    }, (i) => _readFeedbackNudge(i));

FeedbackPage feedbackPage({String? username, required String text, required bool sending, required bool picking, required int shots}) => _door.call(604, (o) {
      o.maybe(username, (v) => o.text(v));
      o.text(text);
      o.flag(sending);
      o.flag(picking);
      o.i64(shots);
    }, (i) => _readFeedbackPage(i));

FeedbackShot feedbackShot({required String name, required String mime, required int size}) => _door.call(605, (o) {
      o.text(name);
      o.text(mime);
      o.i64(size);
    }, (i) => _readFeedbackShot(i));

String apiAgentConfig({required String name, required String token, required int port}) => _door.call(606, (o) {
      o.text(name);
      o.text(token);
      o.i64(port);
    }, (i) => i.text());

List<int?> apiAgentHours() => _door.call(607, (o) {}, (i) => i.list(() => i.maybe(() => i.i64())));

String? apiAgentName(String text) => _door.call(608, (o) => o.text(text), (i) => i.maybe(() => i.text()));

TestSummary diagnosticsTests(List<int> passed, List<int> failed) => _door.call(609, (o) {
      o.i64s(passed);
      o.i64s(failed);
    }, (i) => _readTestSummary(i));

TestTime diagnosticsTime(int ms) => _door.call(610, (o) => o.i64(ms), (i) => _readTestTime(i));

SyncNeed diagnosticsSync({required bool online, required bool circles, required bool spaces, required bool ready, required bool chosen}) => _door.call(611, (o) {
      o.flag(online);
      o.flag(circles);
      o.flag(spaces);
      o.flag(ready);
      o.flag(chosen);
    }, (i) => SyncNeed.values[i.u8()]);

List<ReportLine> reportContext(List<ReportLine> lines, int index) => _door.call(612, (o) {
      o.list(lines, (v) => _putReportLine(o, v));
      o.i64(index);
    }, (i) => i.list(() => _readReportLine(i)));

String? reportText(String raw, bool fit) => _door.call(613, (o) {
      o.text(raw);
      o.flag(fit);
    }, (i) => i.maybe(() => i.text()));

ReportRead? reportOpen(String sealed, Uint8List own) => _door.call(614, (o) {
      o.text(sealed);
      o.bytes(own);
    }, (i) => i.maybe(() => _readReportRead(i)));

Uint8List reportWords(Uint8List bytes) => _door.call(615, (o) => o.bytes(bytes), (i) => i.bytes());

List<ReportMade> reportsMade(String kept) => _door.call(616, (o) => o.text(kept), (i) => i.list(() => _readReportMade(i)));

String reportAdd(String kept, ReportMade one) => _door.call(617, (o) {
      o.text(kept);
      _putReportMade(o, one);
    }, (i) => i.text());

String? feedbackUrl(String hub) => _door.call(618, (o) => o.text(hub), (i) => i.maybe(() => i.text()));

String feedbackHeaders({required Uint8List key, required int time, required Uint8List signature}) => _door.call(619, (o) {
      o.bytes(key);
      o.i64(time);
      o.bytes(signature);
    }, (i) => i.text());

bool feedbackRetry({required int status, required String hub, required String ours, required bool mayLeave}) => _door.call(620, (o) {
      o.i64(status);
      o.text(hub);
      o.text(ours);
      o.flag(mayLeave);
    }, (i) => i.flag());

FeedbackReply feedbackAnswer(int status, Uint8List body) => _door.call(621, (o) {
      o.i64(status);
      o.bytes(body);
    }, (i) => _readFeedbackReply(i));

/// The device signs the fitted text and supplies the public key. Only this envelope goes to the relay.
Future<String?> reportSeal({required String text, required Uint8List key, required Uint8List signature, required List<String> reviewers}) => _door.ask(622, (o) {
      o.text(text);
      o.bytes(key);
      o.bytes(signature);
      o.list(reviewers, (v) => o.text(v));
    }, (i) => i.maybe(() => i.text()));

Future<FeedbackRequest> feedbackRequest({required String hub, required int time, required FeedbackForm form}) => _door.ask(623, (o) {
      o.text(hub);
      o.i64(time);
      _putFeedbackForm(o, form);
    }, (i) => _readFeedbackRequest(i));

/// The order that puts `times` oldest first, those of one moment staying as they were.
List<int> oldestFirst(List<int> times) => _door.call(624, (o) => o.i64s(times), (i) => i.u32s());

/// Whether an older version left conversations in the file `old_form` that are to be taken in as those in the
/// database at `file` are opened ([`chats_begin`]), which can be long work.
Future<bool> chatsLeftOver(String file, String oldForm) => _door.ask(625, (o) {
      o.text(file);
      o.text(oldForm);
    }, (i) => i.flag());

/// How the device reads the phone: lot sizes and delays, in milliseconds.
PhoneReading listReading() => _door.call(652, (o) {}, (i) => _readPhoneReading(i));

/// The line for a person, including outside the list, from their chats in linking order.
PersonLine? listPerson({required String id, required List<PersonLine> members, required List<bool> archived, bool? page}) => _door.call(653, (o) {
      o.text(id);
      o.list(members, (v) => _putPersonLine(o, v));
      o.list(archived, (v) => o.flag(v));
      o.maybe(page, (v) => o.flag(v));
    }, (i) => i.maybe(() => _readPersonLine(i)));

/// Which chat of a person an answer goes to: the newest, unless a choice was made since.
String? listTarget({required List<String> addresses, required List<int> times, String? chosen, required int at}) => _door.call(654, (o) {
      o.list(addresses, (v) => o.text(v));
      o.i64s(times);
      o.maybe(chosen, (v) => o.text(v));
      o.i64(at);
    }, (i) => i.maybe(() => i.text()));

/// The chats to read in an archive that is not open. It has no spaces to read.
List<String> listArchiveRead(List<ListMark> rows) => _door.call(655, (o) => o.list(rows, (v) => _putListMark(o, v)), (i) => i.list(() => i.text()));

/// What was read, after the phone and the services have all answered.
ListTotal listReadResult(List<bool> results) => _door.call(656, (o) => o.list(results, (v) => o.flag(v)), (i) => _readListTotal(i));

/// What the phone moved. Only successful writes may be undone, once.
ListMoves listArchiveResult({required List<int> ids, required List<bool> results, required bool archived, required bool undo}) => _door.call(657, (o) {
      o.i64s(ids);
      o.list(results, (v) => o.flag(v));
      o.flag(archived);
      o.flag(undo);
    }, (i) => _readListMoves(i));

/// The dock counts the badges actually on the navigation.
int listDock({required int messages, int? archive, required List<int> circles, required int requests}) => _door.call(658, (o) {
      o.u32(messages);
      o.maybe(archive, (v) => o.u32(v));
      o.u32s(circles);
      o.u32(requests);
    }, (i) => i.u32());

/// Of these messages of a chat, the oldest first, those that have a row of their own in it: their keys, the newest first.
List<String> withRows({required ChatKind kind, required bool folds, required List<Said> said}) => _door.call(672, (o) {
      o.u8(kind.index);
      o.flag(folds);
      o.list(said, (v) => _putSaid(o, v));
    }, (i) => i.list(() => i.text()));

SentWith sentWith(String body) => _door.call(682, (o) => o.text(body), (i) => _readSentWith(i));

/// The effect a message sets off over the chat: the one that is named in it, else one by its words, else one by its emoji
/// where there is nothing else in it.
ScreenEffect? effectFor(String body) => _door.call(683, (o) => o.text(body), (i) => i.maybe(() => ScreenEffect.values[i.u8()]));

/// Whether a text is emoji and nothing else, with what joins them, and no more characters than `most`.
bool onlyEmoji(String text, int most) => _door.call(684, (o) {
      o.text(text);
      o.u32(most);
    }, (i) => i.flag());

SetsOff setsOff(ScreenEffect effect) => _door.call(685, (o) => o.u8(effect.index), (i) => _readSetsOff(i));

/// The words that give a reaction, or take it off, to a message with these words, or to a picture or video of no words.
String reactionText({required String emoji, required String to, required bool video, required bool removed}) => _door.call(686, (o) {
      o.text(emoji);
      o.text(to);
      o.flag(video);
      o.flag(removed);
    }, (i) => i.text());

/// How such a text is said in one line, as the list of chats has it. None for any other message.
String? reactionLine(String text) => _door.call(687, (o) => o.text(text), (i) => i.maybe(() => i.text()));

/// The start of a message as an answer to it quotes it: one line, and of an answer the answer.
String answerQuote(String words) => _door.call(688, (o) => o.text(words), (i) => i.text());

/// What is sent to answer a message with these words.
String answerText(String to, String answer) => _door.call(689, (o) {
      o.text(to);
      o.text(answer);
    }, (i) => i.text());

/// None for a message that is no answer.
Answer? readAnswer(String body) => _door.call(690, (o) => o.text(body), (i) => i.maybe(() => _readAnswer(i)));

/// What stands for a message in one line: an answer without what it quotes, and nothing of an effect.
String messageLine(String body) => _door.call(691, (o) => o.text(body), (i) => i.text());

/// What is sent of a message that was edited to say this.
String correctionText(String words) => _door.call(692, (o) => o.text(words), (i) => i.text());

/// What tells a chat between two of a tip on a message with these words, or on a picture of none.
String tipText({required int amount, required String on, required String id}) => _door.call(693, (o) {
      o.u32(amount);
      o.text(on);
      o.text(id);
    }, (i) => i.text());

/// How a message begins on its way to these numbers and usernames. `friend` is whether the one it is to is a friend. For
/// [`Asks::Again`], `files` is whether it was a picture message.
Going sendToPeople({required Asks asks, required List<String> to, required bool friend, required bool words, required bool files, required Sender from}) => _door.call(694, (o) {
      o.u8(asks.index);
      o.list(to, (v) => o.text(v));
      o.flag(friend);
      o.flag(words);
      o.flag(files);
      o.u8(from.index);
    }, (i) => _readGoing(i));

/// The same in a group of friends, or one of Google Messages. `open`: it can be written in from here, or its people are
/// known.
Going sendToGroup({required Asks asks, required bool google, required bool open, required bool words, required bool files}) => _door.call(695, (o) {
      o.u8(asks.index);
      o.flag(google);
      o.flag(open);
      o.flag(words);
      o.flag(files);
    }, (i) => _readGoing(i));

/// What follows now that the step was done, or failed. `went` is none where it broke off, so that nobody knows: it is not
/// tried another way then. `same` is whether the friend and the account are those it was written to.
Going sendOn({required Going going, bool? went, required bool same}) => _door.call(696, (o) {
      _putGoing(o, going);
      o.maybe(went, (v) => o.flag(v));
      o.flag(same);
    }, (i) => _readGoing(i));

/// For the box `written` was sent from. `left` is what is in it now, `same_place` whether it is the box of the same chat
/// and account, and `in_use` whether a message is edited or answered in it, or there are files.
GiveBack giveBack({required String written, required NoWay why, required String left, required bool samePlace, required bool inUse}) => _door.call(697, (o) {
      o.text(written);
      o.u8(why.index);
      o.text(left);
      o.flag(samePlace);
      o.flag(inUse);
    }, (i) => GiveBack.values[i.u8()]);

/// What is put away, read from the text it is kept in.
Away snoozedIn(String kept) => _door.call(698, (o) => o.text(kept), (i) => _readAway(i));

/// What is kept once a reaction was given. Taking one off counts for nothing.
String reactionGiven({required String kept, required String emoji, required int now}) => _door.call(712, (o) {
      o.text(kept);
      o.text(emoji);
      o.i64(now);
    }, (i) => i.text());

/// The reactions to offer, as many as `base`: those given most before the others of `base`. Where not `any` can be given,
/// only those of `base`.
List<String> reactionsOffered({required String kept, required List<String> base, required bool any}) => _door.call(713, (o) {
      o.text(kept);
      o.list(base, (v) => o.text(v));
      o.flag(any);
    }, (i) => i.list(() => i.text()));

/// A folder change is immediate: its id is used by the very next drag, even before a turn can return.
SpaceFolders spaceFolders({required String kept, required String action, required String id, required String name, String? folder, required List<SpaceFolder> groups, required List<FiledSpace> filed}) => _door.call(714, (o) {
      o.text(kept);
      o.text(action);
      o.text(id);
      o.text(name);
      o.maybe(folder, (v) => o.text(v));
      o.list(groups, (v) => _putSpaceFolder(o, v));
      o.list(filed, (v) => _putFiledSpace(o, v));
    }, (i) => _readSpaceFolders(i));

List<String> personalSpaceKeys() => _door.call(715, (o) {}, (i) => i.list(() => i.text()));

/// The first space with a seed wins. Groups and phone spaces come before one's own, then circles.
List<int> spaceOrder(List<String> seeds) => _door.call(716, (o) => o.list(seeds, (v) => o.text(v)), (i) => i.u32s());

/// Thread replies count toward the read mark even when the last line in the main chat is older.
SpaceCounts spaceCounts({required List<SpaceLine> lines, required String me, required int since, required List<String> except}) => _door.call(717, (o) {
      o.list(lines, (v) => _putSpaceLine(o, v));
      o.text(me);
      o.i64(since);
      o.list(except, (v) => o.text(v));
    }, (i) => _readSpaceCounts(i));

/// Lines are in message order, gatherings in newest first order.
LiveChatView? liveChat({required LiveSpace space, required int now, required List<LivePerson> people, required List<String> present, required List<String> friends, required List<String> speaking, required List<LiveLine> lines, required List<LivePoll> polls}) => _door.call(732, (o) {
      _putLiveSpace(o, space);
      o.i64(now);
      o.list(people, (v) => _putLivePerson(o, v));
      o.list(present, (v) => o.text(v));
      o.list(friends, (v) => o.text(v));
      o.list(speaking, (v) => o.text(v));
      o.list(lines, (v) => _putLiveLine(o, v));
      o.list(polls, (v) => _putLivePoll(o, v));
    }, (i) => i.maybe(() => _readLiveChatView(i)));

/// Rebuild on the latest view before sending; nobody may be added, removed or renamed after review.
LivePreview? livePreview({required bool mayInvite, required bool waiting, required bool voice, required List<LiveGuest> suggestions, required List<String> selected, String? reviewed}) => _door.call(733, (o) {
      o.flag(mayInvite);
      o.flag(waiting);
      o.flag(voice);
      o.list(suggestions, (v) => _putLiveGuest(o, v));
      o.list(selected, (v) => o.text(v));
      o.maybe(reviewed, (v) => o.text(v));
    }, (i) => i.maybe(() => _readLivePreview(i)));

SpaceAlert? spaceMentionAlert({required bool on, required bool showing, required String room, required String space, String? circle, required String me, required int readAt, required List<MentionLine> fresh}) => _door.call(734, (o) {
      o.flag(on);
      o.flag(showing);
      o.text(room);
      o.text(space);
      o.maybe(circle, (v) => o.text(v));
      o.text(me);
      o.i64(readAt);
      o.list(fresh, (v) => _putMentionLine(o, v));
    }, (i) => i.maybe(() => _readSpaceAlert(i)));

/// Mark a gathering seen even when its notification is suppressed.
SpaceAlerts spaceGatheringAlerts({required int now, required String kept, required String room, required String space, required String circle, required bool voice, required bool on, required bool showing, required bool snoozed, required bool inCall, required List<LiveGathering> goals}) => _door.call(735, (o) {
      o.i64(now);
      o.text(kept);
      o.text(room);
      o.text(space);
      o.text(circle);
      o.flag(voice);
      o.flag(on);
      o.flag(showing);
      o.flag(snoozed);
      o.flag(inCall);
      o.list(goals, (v) => _putLiveGathering(o, v));
    }, (i) => _readSpaceAlerts(i));

/// A single roster read for the people on a page. The role includes fields a newer app may have written.
List<SpaceRights> spaceRights({required String text, required String actor, required List<String> ids}) => _door.call(736, (o) {
      o.text(text);
      o.text(actor);
      o.list(ids, (v) => o.text(v));
    }, (i) => i.list(() => _readSpaceRights(i)));

/// The indexes of the supplied rows. Resolve equal ranks or times in the order shown already.
List<int> spaceRowOrder(List<int> values, bool newestFirst) => _door.call(737, (o) {
      o.i64s(values);
      o.flag(newestFirst);
    }, (i) => i.u32s());

List<String> spacePermissions(bool files, List<String>? chosen) => _door.call(738, (o) {
      o.flag(files);
      o.maybe(chosen, (v) => o.list(v, (v) => o.text(v)));
    }, (i) => i.list(() => i.text()));

List<String> spaceRoles(bool files) => _door.call(739, (o) => o.flag(files), (i) => i.list(() => i.text()));

bool spaceRosterTrusted(String text, String owner) => _door.call(740, (o) {
      o.text(text);
      o.text(owner);
    }, (i) => i.flag());

Uint8List? spaceRosterWords(String text) => _door.call(741, (o) => o.text(text), (i) => i.maybe(() => i.bytes()));

Uint8List spaceGrantWords(String owner, String id) => _door.call(742, (o) {
      o.text(owner);
      o.text(id);
    }, (i) => i.bytes());

RoomPoll? spacePoll({required List<String> options, required bool multi, required bool shown}) => _door.call(743, (o) {
      o.list(options, (v) => o.text(v));
      o.flag(multi);
      o.flag(shown);
    }, (i) => i.maybe(() => _readRoomPoll(i)));

List<int> spaceVote({required List<int> mine, required int option, required bool multi}) => _door.call(744, (o) {
      o.u32s(mine);
      o.u32(option);
      o.flag(multi);
    }, (i) => i.u32s());

GatheringDraft? spaceGather({required int now, required bool mayInvite, required bool waiting, required bool featured, required int needed, required int minutes, required String activity}) => _door.call(745, (o) {
      o.i64(now);
      o.flag(mayInvite);
      o.flag(waiting);
      o.flag(featured);
      o.i64(needed);
      o.i64(minutes);
      o.text(activity);
    }, (i) => i.maybe(() => _readGatheringDraft(i)));

/// Read the clipboard at most once, only on a new installation with no pending invite.
PendingSpaceLink pendingSpaceLink({required bool checked, required bool fresh, String? held, String? saved}) => _door.call(746, (o) {
      o.flag(checked);
      o.flag(fresh);
      o.maybe(held, (v) => o.text(v));
      o.maybe(saved, (v) => o.text(v));
    }, (i) => _readPendingSpaceLink(i));

String? pendingSpaceInvite(String text) => _door.call(747, (o) => o.text(text), (i) => i.maybe(() => i.text()));

String spaceReviewQuestion() => _door.call(748, (o) {}, (i) => i.text());

String spaceReviewPrompt(String text, Verdict verdict) => _door.call(749, (o) {
      o.text(text);
      _putVerdict(o, verdict);
    }, (i) => i.text());

Review? spaceReviewAnswer(String answer) => _door.call(750, (o) => o.text(answer), (i) => i.maybe(() => _readReview(i)));

bool spaceReviewLocal(String scheme, String host) => _door.call(751, (o) {
      o.text(scheme);
      o.text(host);
    }, (i) => i.flag());

bool spaceReviewChoice({required String kind, required bool apple, required String scheme, required String host, required String model}) => _door.call(752, (o) {
      o.text(kind);
      o.flag(apple);
      o.text(scheme);
      o.text(host);
      o.text(model);
    }, (i) => i.flag());

/// Preserve a previous opt-in when moving to an Apple device.
String spaceReviewer({required String kind, required bool apple, required bool qwen, required String scheme, required String host, required String model}) => _door.call(753, (o) {
      o.text(kind);
      o.flag(apple);
      o.flag(qwen);
      o.text(scheme);
      o.text(host);
      o.text(model);
    }, (i) => i.text());

bool spaceReviewAsk({required bool held, required bool available, required bool acting, required bool allowed}) => _door.call(754, (o) {
      o.flag(held);
      o.flag(available);
      o.flag(acting);
      o.flag(allowed);
    }, (i) => i.flag());

/// Recheck after an asynchronous model answer: nothing unreviewable or replaced can be let through.
bool spaceReviewApprove({required bool acting, required bool canReview, required bool current, required bool same, Review? review}) => _door.call(755, (o) {
      o.flag(acting);
      o.flag(canReview);
      o.flag(current);
      o.flag(same);
      o.maybe(review, (v) => _putReview(o, v));
    }, (i) => i.flag());

TextRoster spaceTextPeople(String people, String stopped) => _door.call(756, (o) {
      o.text(people);
      o.text(stopped);
    }, (i) => _readTextRoster(i));

List<TextMember>? spaceTextRoom({required TextRoster roster, required String id, required String number}) => _door.call(757, (o) {
      _putTextRoster(o, roster);
      o.text(id);
      o.text(number);
    }, (i) => i.maybe(() => i.list(() => _readTextMember(i))));

bool spaceTextOut(TextLine line) => _door.call(758, (o) => _putTextLine(o, line), (i) => i.flag());

String spaceTextBody(TextLine line) => _door.call(759, (o) => _putTextLine(o, line), (i) => i.text());

String spaceTextIn(String name, String body) => _door.call(760, (o) {
      o.text(name);
      o.text(body);
    }, (i) => i.text());

bool spaceTextStop(String body) => _door.call(761, (o) => o.text(body), (i) => i.flag());

String? spaceTextAnswer({required String theirs, required String number, required String name}) => _door.call(762, (o) {
      o.text(theirs);
      o.text(number);
      o.text(name);
    }, (i) => i.maybe(() => i.text()));

TextMember? spaceTextOpen(Uint8List key, String said) => _door.call(763, (o) {
      o.bytes(key);
      o.text(said);
    }, (i) => i.maybe(() => _readTextMember(i)));

/// Keep only Google Messages' cookies from the pasted browser request.
String gmCookies(String pasted) => _door.call(771, (o) => o.text(pasted), (i) => i.text());

/// The required cookie names that the sign-in lacks.
List<String> gmMissing(String pasted) => _door.call(772, (o) => o.text(pasted), (i) => i.list(() => i.text()));

/// One request, without the newline the host writes.
String? gmRequest({required int id, required String op, required String args}) => _door.call(773, (o) {
      o.i64(id);
      o.text(op);
      o.text(args);
    }, (i) => i.maybe(() => i.text()));

/// An answer to one question, or the changes to make for one event. Absent keys leave the local value alone.
String? gmLine(String line, bool phone) => _door.call(774, (o) {
      o.text(line);
      o.flag(phone);
    }, (i) => i.maybe(() => i.text()));

/// The helper's page sizes, restart backoff and the remaining wait after pairing. Zero ends polling.
GmReadPlan gmReadPlan({required bool phone, required int requested, required int restarts, required int polls, required bool paired, required bool connected}) => _door.call(775, (o) {
      o.flag(phone);
      o.i32(requested);
      o.i32(restarts);
      o.i32(polls);
      o.flag(paired);
      o.flag(connected);
    }, (i) => _readGmReadPlan(i));

/// After taking the phone's reading lock, skip requests covered by an earlier successful reading.
GmReading? gmBegin({required int covered, required int mine, required int asked}) => _door.call(776, (o) {
      o.i64(covered);
      o.i64(mine);
      o.i64(asked);
    }, (i) => i.maybe(() => _readGmReading(i)));

/// Before the first answer, a retried question can cover later requests too.
GmReading gmQuestion(GmReading reading, int asked) => _door.call(777, (o) {
      _putGmReading(o, reading);
      o.i64(asked);
    }, (i) => _readGmReading(i));

/// A failed read leaves the other requests pending.
int gmFinished(GmReading reading, bool complete) => _door.call(778, (o) {
      _putGmReading(o, reading);
      o.flag(complete);
    }, (i) => i.i64());

/// Distinct changed threads in order of discovery, including partial progress when the reading stops.
List<int> gmChanged(List<int> threads) => _door.call(779, (o) => o.i64s(threads), (i) => i.i64s());

/// A conversation notification with redacted messages left out. A known group cannot be downgraded when only a single writer is visible.
GmNotice? gmNotification({required List<GmNoticeLine> lines, String? shortcut, required String fallback, required String key, String? title, required bool flagged, required bool knownGroup, required bool redacted, required int posted}) => _door.call(780, (o) {
      o.list(lines, (v) => _putGmNoticeLine(o, v));
      o.maybe(shortcut, (v) => o.text(v));
      o.text(fallback);
      o.text(key);
      o.maybe(title, (v) => o.text(v));
      o.flag(flagged);
      o.flag(knownGroup);
      o.flag(redacted);
      o.i64(posted);
    }, (i) => i.maybe(() => _readGmNotice(i)));

/// Where to ask Android for a direct thread. For a business either spelling leads to the same fallback number.
GmThread gmThread({required String conversation, required GmKept chat, required List<String> known, int? previous}) => _door.call(781, (o) {
      o.text(conversation);
      _putGmKept(o, chat);
      o.list(known, (v) => o.text(v));
      o.maybe(previous, (v) => o.i64(v));
    }, (i) => _readGmThread(i));

/// First (newest) matching direct chat kept by the bridge.
int? gmPhoneDirect(List<String> addresses, List<GmKept> chats) => _door.call(782, (o) {
      o.list(addresses, (v) => o.text(v));
      o.list(chats, (v) => _putGmKept(o, v));
    }, (i) => i.maybe(() => i.u32()));

/// Next available route after any declined attempts. A send with an unknown result must not be retried.
GmDelivery gmBeside({required List<String> addresses, required bool group, required bool files, required bool canUseHelper, required bool canReply, required bool uncertain}) => _door.call(783, (o) {
      o.list(addresses, (v) => o.text(v));
      o.flag(group);
      o.flag(files);
      o.flag(canUseHelper);
      o.flag(canReply);
      o.flag(uncertain);
    }, (i) => GmDelivery.values[i.u8()]);

/// A notification can repeat recent lines, or supply the actual picture for an earlier placeholder.
GmInsertion gmInsertNotice({required GmCopy row, required List<GmCopy> notified, required List<GmCopy> web}) => _door.call(784, (o) {
      _putGmCopy(o, row);
      o.list(notified, (v) => _putGmCopy(o, v));
      o.list(web, (v) => _putGmCopy(o, v));
    }, (i) => _readGmInsertion(i));

/// A picture before its id is known, and when it arrives.
GmMedia? gmMedia({required String message, required int index, required bool outgoing, required String media}) => _door.call(785, (o) {
      o.text(message);
      o.u32(index);
      o.flag(outgoing);
      o.text(media);
    }, (i) => i.maybe(() => _readGmMedia(i)));

/// Which of this conversation's sent files to use for a preview. Remove expired positions and the claimed file in one host operation.
GmClaim gmClaimSent({required List<int> times, required int now, required bool exists}) => _door.call(786, (o) {
      o.i64s(times);
      o.i64(now);
      o.flag(exists);
    }, (i) => _readGmClaim(i));

/// The identity, lookup key and fallback label of a business sender.
GmBusiness gmBusiness(String address) => _door.call(787, (o) => o.text(address), (i) => _readGmBusiness(i));

/// Whether this is a name someone gave the business.
bool gmIsName(String title, String? address) => _door.call(788, (o) {
      o.text(title);
      o.maybe(address, (v) => o.text(v));
    }, (i) => i.flag());

/// The newest name of each direct business chat. The database returns them oldest first.
String gmNames(List<GmKept> chats) => _door.call(789, (o) => o.list(chats, (v) => _putGmKept(o, v)), (i) => i.text());

/// Which direct chats to bring together, including notifications that gave only the name.
bool gmSameBusiness({required String key, required String name, required GmKept chat}) => _door.call(790, (o) {
      o.text(key);
      o.text(name);
      _putGmKept(o, chat);
    }, (i) => i.flag());

/// Takes pins and mutes from any joined thread, an archive from all, only onto an empty thread.
List<String> gmJoinFlags({required List<String> flags, required List<String> from, required int to, required bool fresh, required bool every}) => _door.call(791, (o) {
      o.list(flags, (v) => o.text(v));
      o.list(from, (v) => o.text(v));
      o.i64(to);
      o.flag(fresh);
      o.flag(every);
    }, (i) => i.list(() => i.text()));

/// The group name embedded in the provider's stand-in address.
String gmGroupName(String address) => _door.call(792, (o) => o.text(address), (i) => i.text());

/// A stand-in and what it describes.
String? gmStandIn(String text) => _door.call(793, (o) => o.text(text), (i) => i.maybe(() => i.text()));

/// Whether a notification and a web message within the same time window are one.
bool gmSameMessage({required String noted, required bool notedMedia, required String web, required bool webMedia}) => _door.call(794, (o) {
      o.text(noted);
      o.flag(notedMedia);
      o.text(web);
      o.flag(webMedia);
    }, (i) => i.flag());

/// What the conversation list says when there is no caption.
String gmSummary(String text, List<String> types) => _door.call(795, (o) {
      o.text(text);
      o.list(types, (v) => o.text(v));
    }, (i) => i.text());

/// Still in progress. A later event supplies the real message.
bool gmDownloading(String status) => _door.call(796, (o) => o.text(status), (i) => i.flag());

/// A terminal status as it is kept in the phone's bridge.
String? gmNotDownloaded(String status) => _door.call(797, (o) => o.text(status), (i) => i.maybe(() => i.text()));

/// The visible message, if any. On the phone an old pending update counts as sent.
GmContent? gmContent({required String status, required String words, required bool media, required bool outgoing, bool? unread, int? elapsed}) => _door.call(798, (o) {
      o.text(status);
      o.text(words);
      o.flag(media);
      o.flag(outgoing);
      o.maybe(unread, (v) => o.flag(v));
      o.maybe(elapsed, (v) => o.i64(v));
    }, (i) => i.maybe(() => _readGmContent(i)));

/// Tells the store what to replace, retaining a download and earlier words when an update omits them.
GmStored? gmToldAgain(GmStored have, GmStored next) => _door.call(799, (o) {
      _putGmStored(o, have);
      _putGmStored(o, next);
    }, (i) => i.maybe(() => _readGmStored(i)));

/// Pairs each bridge row once with the closest still available provider row on the same side.
List<GmMatch> gmAndroidCopies(List<GmCopy> have, List<GmCopy> bridge) => _door.call(800, (o) {
      o.list(have, (v) => _putGmCopy(o, v));
      o.list(bridge, (v) => _putGmCopy(o, v));
    }, (i) => i.list(() => _readGmMatch(i)));

/// A first sync is history. Subsequent readings allow five minutes of clock skew.
GmNews gmNews({required bool fresh, required bool outgoing, required bool read, required bool live, required int time, required int before, required int readHere, required int now, required bool changed}) => _door.call(801, (o) {
      o.flag(fresh);
      o.flag(outgoing);
      o.flag(read);
      o.flag(live);
      o.i64(time);
      o.i64(before);
      o.i64(readHere);
      o.i64(now);
      o.flag(changed);
    }, (i) => _readGmNews(i));

/// The provider's existing direct numbers remain valid. New numbers avoid the desktop and the missing-thread sentinel.
int gmNumber({required GmNumber kind, required String id, int? kept}) => _door.call(802, (o) {
      o.u8(kind.index);
      o.text(id);
      o.maybe(kept, (v) => o.i64(v));
    }, (i) => i.i64());

/// The number of an outgoing chat before Google has named it.
int gmPending(List<String> addresses) => _door.call(803, (o) => o.list(addresses, (v) => o.text(v)), (i) => i.i64());

/// A group placeholder is never a direct recipient.
bool gmPlaceholder(String address) => _door.call(804, (o) => o.text(address), (i) => i.flag());

/// The common lookup key of two direct chats with the same people.
String gmPeopleKey(List<String> addresses) => _door.call(805, (o) => o.list(addresses, (v) => o.text(v)), (i) => i.text());

/// One notification of a group can have a single visible writer.
bool gmGroupNotice({required bool flagged, required List<String> senders, required int addressCount, required bool known}) => _door.call(806, (o) {
      o.flag(flagged);
      o.list(senders, (v) => o.text(v));
      o.i32(addressCount);
      o.flag(known);
    }, (i) => i.flag());

/// Conversation identity supplied by Android, kept apart from the web session.
String gmNoticeId(String? shortcut, String key) => _door.call(807, (o) {
      o.maybe(shortcut, (v) => o.text(v));
      o.text(key);
    }, (i) => i.text());

/// None for a direct chat, empty for a group the phone cannot identify.
String? gmBinding(int thread, List<GmSource> rows) => _door.call(808, (o) {
      o.i64(thread);
      o.list(rows, (v) => _putGmSource(o, v));
    }, (i) => i.maybe(() => i.text()));

/// Where a selected phone group can be reached. A failed group reply has no other destination.
GmTarget? gmGroupTarget({required int thread, required String selected, String? current, required bool googleDefault}) => _door.call(809, (o) {
      o.i64(thread);
      o.text(selected);
      o.maybe(current, (v) => o.text(v));
      o.flag(googleDefault);
    }, (i) => i.maybe(() => _readGmTarget(i)));

/// Selects a current, exclusive group reply action by its position in the active notifications.
int? gmReply({required String shortcut, required int now, required List<GmAction> active}) => _door.call(810, (o) {
      o.text(shortcut);
      o.i64(now);
      o.list(active, (v) => _putGmAction(o, v));
    }, (i) => i.maybe(() => i.u32()));

/// Rechecks a desktop group against the current session and every conversation with this number.
String? gmDesktopGroup({required int thread, required String selected, String? current, required List<GmSource> chats, required bool paired, required bool connected, required bool inactive}) => _door.call(811, (o) {
      o.i64(thread);
      o.text(selected);
      o.maybe(current, (v) => o.text(v));
      o.list(chats, (v) => _putGmSource(o, v));
      o.flag(paired);
      o.flag(connected);
      o.flag(inactive);
    }, (i) => i.maybe(() => i.text()));

/// The key for comparing a conversation to a phone thread. Own addresses are left out.
String? gmConversationKey(String conversation) => _door.call(812, (o) => o.text(conversation), (i) => i.maybe(() => i.text()));

/// The conversation as one of the phone's text chats.
String? gmRow(String conversation) => _door.call(813, (o) => o.text(conversation), (i) => i.maybe(() => i.text()));

/// Direct chats may be found by address, only where there is a single match.
String? gmDirect(List<String> addresses, String conversations) => _door.call(814, (o) {
      o.list(addresses, (v) => o.text(v));
      o.text(conversations);
    }, (i) => i.maybe(() => i.text()));

/// Fold only direct chats. Two groups may have exactly the same people.
String? gmFold({required String phone, required String conversations, required bool archived}) => _door.call(815, (o) {
      o.text(phone);
      o.text(conversations);
      o.flag(archived);
    }, (i) => i.maybe(() => i.text()));

/// The rows, newest first, each with its original index under source. The host uses it for media keys and message handles.
String? gmMessages(String conversation, String items) => _door.call(816, (o) {
      o.text(conversation);
      o.text(items);
    }, (i) => i.maybe(() => i.text()));

/// Counts votes of a poll, each person once. `me` is this device's person, `person` what their votes are counted under
/// ([`RoomState`]).
RoomTally pollTally({required RoomPoll poll, required List<RoomVote> votes, required String me, required String person}) => _door.call(817, (o) {
      _putRoomPoll(o, poll);
      o.list(votes, (v) => _putRoomVote(o, v));
      o.text(me);
      o.text(person);
    }, (i) => _readRoomTally(i));

/// What the automod makes of `words` by the rules in force ([`RoomRoles`]): why something waits, or why it can't be said.
Verdict roomVerdict(String words, String rules) => _door.call(818, (o) {
      o.text(words);
      o.text(rules);
    }, (i) => _readVerdict(i));

int callPatience() => _door.call(864, (o) {}, (i) => i.i64());

CallWaitReason? callWait({required CallStage stage, required bool lost, required bool discord, int? mic, required List<WaitingOn> people}) => _door.call(865, (o) {
      o.u8(stage.index);
      o.flag(lost);
      o.flag(discord);
      o.maybe(mic, (v) => o.i64(v));
      o.list(people, (v) => _putWaitingOn(o, v));
    }, (i) => i.maybe(() => _readCallWaitReason(i)));

/// The names and keys of a call and the chat beside it.
CallNames callNames(CallChannel channel) => _door.call(866, (o) => _putCallChannel(o, channel), (i) => _readCallNames(i));

String callGroupSeed(String group) => _door.call(867, (o) => o.text(group), (i) => i.text());

String callFriendSeed(String me, String other) => _door.call(868, (o) {
      o.text(me);
      o.text(other);
    }, (i) => i.text());

CallChannel callNew({required String name, required String owner, required SpaceKind kind}) => _door.call(869, (o) {
      o.text(name);
      o.text(owner);
      o.u8(kind.index);
    }, (i) => _readCallChannel(i));

String callLink(CallChannel channel, String? relay) => _door.call(870, (o) {
      _putCallChannel(o, channel);
      o.maybe(relay, (v) => o.text(v));
    }, (i) => i.text());

CallChannel? callFromLink(String link) => _door.call(871, (o) => o.text(link), (i) => i.maybe(() => _readCallChannel(i)));

String callJson(CallChannel channel, bool whole) => _door.call(872, (o) {
      _putCallChannel(o, channel);
      o.flag(whole);
    }, (i) => i.text());

CallChannel? callRead(String json, bool whole) => _door.call(873, (o) {
      o.text(json);
      o.flag(whole);
    }, (i) => i.maybe(() => _readCallChannel(i)));

String? songId(String text) => _door.call(922, (o) => o.text(text), (i) => i.maybe(() => i.text()));

bool songTrack(String track) => _door.call(923, (o) => o.text(track), (i) => i.flag());

bool songCover(String cover) => _door.call(924, (o) => o.text(cover), (i) => i.flag());

SongInfo songLookup(String track, String data) => _door.call(925, (o) {
      o.text(track);
      o.text(data);
    }, (i) => _readSongInfo(i));

SongInfo? songRead(String data, bool named) => _door.call(926, (o) {
      o.text(data);
      o.flag(named);
    }, (i) => i.maybe(() => _readSongInfo(i)));

String songWrite(SongInfo song) => _door.call(927, (o) => _putSongInfo(o, song), (i) => i.text());

SongHeard songLoad(String data) => _door.call(928, (o) => o.text(data), (i) => _readSongHeard(i));

bool songAd(SongHeard heard) => _door.call(929, (o) => _putSongHeard(o, heard), (i) => i.flag());

String? songLoaded(SongHeard heard) => _door.call(930, (o) => _putSongHeard(o, heard), (i) => i.maybe(() => i.text()));

SongState? songState(String data, int now) => _door.call(931, (o) {
      o.text(data);
      o.i64(now);
    }, (i) => i.maybe(() => _readSongState(i)));

String songSay(SongState state) => _door.call(932, (o) => _putSongState(o, state), (i) => i.text());

int songPlace(SongState state, int now) => _door.call(933, (o) {
      _putSongState(o, state);
      o.i64(now);
    }, (i) => i.i64());

SongRefusal? songRoom(List<SongEntry> next, String by) => _door.call(934, (o) {
      o.list(next, (v) => _putSongEntry(o, v));
      o.text(by);
    }, (i) => i.maybe(() => SongRefusal.values[i.u8()]));

CaptionBook captionPut({required CaptionBook book, required String who, required String words, required bool done, required bool mine, required int now}) => _door.call(941, (o) {
      _putCaptionBook(o, book);
      o.text(who);
      o.text(words);
      o.flag(done);
      o.flag(mine);
      o.i64(now);
    }, (i) => _readCaptionBook(i));

CaptionBook captionLeave(CaptionBook book) => _door.call(942, (o) => _putCaptionBook(o, book), (i) => _readCaptionBook(i));

CaptionBook? captionTranslate({required CaptionBook book, required int id, required String words}) => _door.call(943, (o) {
      _putCaptionBook(o, book);
      o.i64(id);
      o.text(words);
    }, (i) => i.maybe(() => _readCaptionBook(i)));

List<int> captionShown(CaptionBook book, int now) => _door.call(944, (o) {
      _putCaptionBook(o, book);
      o.i64(now);
    }, (i) => i.i64s());

/// Effective gain automation, including every voice affected by a solo.
RecordingControls recordingChange({required RecordingControls state, required String key, required String control, required double value, required int sample, required List<String> among}) => _door.call(945, (o) {
      _putRecordingControls(o, state);
      o.text(key);
      o.text(control);
      o.f64(value);
      o.i64(sample);
      o.list(among, (v) => o.text(v));
    }, (i) => _readRecordingControls(i));

double recordingGain(List<GainPoint> points, int sample) => _door.call(946, (o) {
      o.list(points, (v) => _putGainPoint(o, v));
      o.i64(sample);
    }, (i) => i.f64());

/// One frame of stereo drift, at the smallest possible discontinuity.
List<int> musicDrift(List<int> samples, bool more) => _door.call(947, (o) {
      o.i16s(samples);
      o.flag(more);
    }, (i) => i.i16s());

/// A stable sort preserves track order for simultaneous speech.
List<SpokenLine> spokenOrder(List<List<SpokenLine>> tracks) => _door.call(948, (o) => o.list(tracks, (v) => o.list(v, (v) => _putSpokenLine(o, v))), (i) => i.list(() => _readSpokenLine(i)));

String spokenTime(int ms) => _door.call(949, (o) => o.i64(ms), (i) => i.text());

String spokenText({required List<SpokenLine> lines, String? summary, required bool subtitles}) => _door.call(950, (o) {
      o.list(lines, (v) => _putSpokenLine(o, v));
      o.maybe(summary, (v) => o.text(v));
      o.flag(subtitles);
    }, (i) => i.text());

MusicHeader? musicHeader(Uint8List bytes, int most) => _door.call(951, (o) {
      o.bytes(bytes);
      o.u32(most);
    }, (i) => i.maybe(() => _readMusicHeader(i)));

int musicAdjust(int direction, double offset) => _door.call(952, (o) {
      o.i32(direction);
      o.f64(offset);
    }, (i) => i.i32());

/// A call's listener choices, delivery reports and instructions, in device order.
MusicDistribution musicDistribute({MusicDistribution? state, required String action, required String id, required bool on, required bool slow, required int now, required List<MusicReport> reports}) => _door.call(953, (o) {
      o.maybe(state, (v) => _putMusicDistribution(o, v));
      o.text(action);
      o.text(id);
      o.flag(on);
      o.flag(slow);
      o.i64(now);
      o.list(reports, (v) => _putMusicReport(o, v));
    }, (i) => _readMusicDistribution(i));

/// Prefer a remote share, then a speaking camera, then the newest camera.
/// Local pictures are the last choice. Return the original media slot to the host.
int? screenPicture({required List<ScreenCandidate> items, String? talker, required bool screensOnly}) => _door.call(954, (o) {
      o.list(items, (v) => _putScreenCandidate(o, v));
      o.maybe(talker, (v) => o.text(v));
      o.flag(screensOnly);
    }, (i) => i.maybe(() => i.u32()));

int? screenLoudest(List<ScreenCandidate> items, double threshold) => _door.call(955, (o) {
      o.list(items, (v) => _putScreenCandidate(o, v));
      o.f64(threshold);
    }, (i) => i.maybe(() => i.u32()));

StageCounts screenStageCount(List<StageMember> members) => _door.call(956, (o) => o.list(members, (v) => _putStageMember(o, v)), (i) => _readStageCounts(i));

String screenLayout({required CallBox room, required int count, required bool video, required bool staged, required double gap}) => _door.call(957, (o) {
      _putCallBox(o, room);
      o.u32(count);
      o.flag(video);
      o.flag(staged);
      o.f64(gap);
    }, (i) => i.text());

CallGrid screenGrid({required CallBox room, required int count, required double gap, required CallBox least, required double widest, required double tallest, required List<double> shapes}) => _door.call(958, (o) {
      _putCallBox(o, room);
      o.u32(count);
      o.f64(gap);
      _putCallBox(o, least);
      o.f64(widest);
      o.f64(tallest);
      o.f64s(shapes);
    }, (i) => _readCallGrid(i));

CallBox? screenTile({required CallBox cell, required double ratio, required CallBox least}) => _door.call(959, (o) {
      _putCallBox(o, cell);
      o.f64(ratio);
      _putCallBox(o, least);
    }, (i) => i.maybe(() => _readCallBox(i)));

CallRatios? screenRatios(List<double> shapes) => _door.call(960, (o) => o.f64s(shapes), (i) => i.maybe(() => _readCallRatios(i)));

CallGrid screenFaces({required CallBox room, required int count, required double gapX, required double gapY, required double least, required double most, required double name}) => _door.call(961, (o) {
      _putCallBox(o, room);
      o.u32(count);
      o.f64(gapX);
      o.f64(gapY);
      o.f64(least);
      o.f64(most);
      o.f64(name);
    }, (i) => _readCallGrid(i));

CallStageLayout screenStage({required CallBox room, required int others, required double gap, required double aspect, required double widest}) => _door.call(962, (o) {
      _putCallBox(o, room);
      o.u32(others);
      o.f64(gap);
      o.f64(aspect);
      o.f64(widest);
    }, (i) => _readCallStageLayout(i));

double screenPeek({required double extent, required double least, required double gap}) => _door.call(963, (o) {
      o.f64(extent);
      o.f64(least);
      o.f64(gap);
    }, (i) => i.f64());

CallRow screenRow({required CallBox room, required int count, required double gap, required double counter}) => _door.call(964, (o) {
      _putCallBox(o, room);
      o.u32(count);
      o.f64(gap);
      o.f64(counter);
    }, (i) => _readCallRow(i));

String screenSpeaker({required List<CallFace> people, String? current, int? elapsed, required int hold, required double threshold}) => _door.call(965, (o) {
      o.list(people, (v) => _putCallFace(o, v));
      o.maybe(current, (v) => o.text(v));
      o.maybe(elapsed, (v) => o.i64(v));
      o.i64(hold);
      o.f64(threshold);
    }, (i) => i.text());

List<String> screenSeats({required List<CallFace> people, required int places, required List<String> before}) => _door.call(966, (o) {
      o.list(people, (v) => _putCallFace(o, v));
      o.u32(places);
      o.list(before, (v) => o.text(v));
    }, (i) => i.list(() => i.text()));

List<String> screenStrip({required List<String> before, required List<String> ids, String? large}) => _door.call(967, (o) {
      o.list(before, (v) => o.text(v));
      o.list(ids, (v) => o.text(v));
      o.maybe(large, (v) => o.text(v));
    }, (i) => i.list(() => i.text()));

double floorRadius(int people) => _door.call(968, (o) => o.u32(people), (i) => i.f64());

double floorGain({required double distance, required bool together, required bool edge}) => _door.call(969, (o) {
      o.f64(distance);
      o.flag(together);
      o.flag(edge);
    }, (i) => i.f64());

/// The listener is first, followed by current call members.
FloorRoom floorRoom(List<FloorGroup> groups, List<FloorGuest> guests) => _door.call(970, (o) {
      o.list(groups, (v) => _putFloorGroup(o, v));
      o.list(guests, (v) => _putFloorGuest(o, v));
    }, (i) => _readFloorRoom(i));

FloorPlace floorWalk({required FloorPoint at, required double facing, required FloorPoint way, FloorPoint? target, required double seconds}) => _door.call(971, (o) {
      _putFloorPoint(o, at);
      o.f64(facing);
      _putFloorPoint(o, way);
      o.maybe(target, (v) => _putFloorPoint(o, v));
      o.f64(seconds);
    }, (i) => _readFloorPlace(i));

String floorName(String name) => _door.call(972, (o) => o.text(name), (i) => i.text());

FloorGroup? floorGroup(String raw) => _door.call(973, (o) => o.text(raw), (i) => i.maybe(() => _readFloorGroup(i)));

FloorPlace? floorPlace(String raw) => _door.call(974, (o) => o.text(raw), (i) => i.maybe(() => _readFloorPlace(i)));

/// A simultaneous removal wins over a rename. A device that missed it can still learn it later.
List<FloorGroup>? floorGroups({required List<FloorGroup> known, required String raw, required bool restoring, required int now}) => _door.call(975, (o) {
      o.list(known, (v) => _putFloorGroup(o, v));
      o.text(raw);
      o.flag(restoring);
      o.i64(now);
    }, (i) => i.maybe(() => i.list(() => _readFloorGroup(i))));

List<DeskTrack> studioTracks(List<DeskVoice> voices) => _door.call(976, (o) => o.list(voices, (v) => _putDeskVoice(o, v)), (i) => i.list(() => _readDeskTrack(i)));

/// Mono PCM, little endian. Ignore a final incomplete sample.
DeskMeter studioLevel(Uint8List bytes) => _door.call(977, (o) => o.bytes(bytes), (i) => _readDeskMeter(i));

double studioGain(double place) => _door.call(978, (o) => o.f64(place), (i) => i.f64());

double studioPlace(double gain) => _door.call(979, (o) => o.f64(gain), (i) => i.f64());

double studioDb(double level) => _door.call(980, (o) => o.f64(level), (i) => i.f64());

DeskMeter studioMeter(List<DeskLevel> voices) => _door.call(981, (o) => o.list(voices, (v) => _putDeskLevel(o, v)), (i) => _readDeskMeter(i));

List<double> studioWave({required List<DeskSamples> rows, required int start, required int step}) => _door.call(982, (o) {
      o.list(rows, (v) => _putDeskSamples(o, v));
      o.i64(start);
      o.i64(step);
    }, (i) => i.f64s());

int studioTick(double pixels) => _door.call(983, (o) => o.f64(pixels), (i) => i.u32());

String callOpus({required String sdp, required int kbps, required bool stereo, required bool fec}) => _door.call(984, (o) {
      o.text(sdp);
      o.u32(kbps);
      o.flag(stereo);
      o.flag(fec);
    }, (i) => i.text());

CallPicture callPicture(int height, int others) => _door.call(985, (o) {
      o.u32(height);
      o.u32(others);
    }, (i) => _readCallPicture(i));

CallChoice callDevice({required String id, required String name, required List<CallDevice> there}) => _door.call(986, (o) {
      o.text(id);
      o.text(name);
      o.list(there, (v) => _putCallDevice(o, v));
    }, (i) => _readCallChoice(i));

/// The sign-in that a helper keeps in the file `name` of its folder, for the person's other devices, as the account's
/// record of them has it. `key` opens the file. None where there is none to give.
String? helperSignIn({required LinkedService network, required Uint8List file, required String name, Uint8List? key}) => _door.call(1003, (o) {
      o.u8(network.index);
      o.bytes(file);
      o.text(name);
      o.maybe(key, (v) => o.bytes(v));
    }, (i) => i.maybe(() => i.text()));

/// A line of a helper's log as the app's own log keeps it. None for one that isn't kept.
String? helperLogLine(LinkedService network, String line) => _door.call(1004, (o) {
      o.u8(network.index);
      o.text(line);
    }, (i) => i.maybe(() => i.text()));

/// Pins built into an Android release. Only shared libraries can be started by its linker.
List<PinnedHelper> helperAndroid(String words) => _door.call(1027, (o) => o.text(words), (i) => i.list(() => _readPinnedHelper(i)));

/// Whether the session needs its original key, even when the key store is locked.
bool helperSealed(Uint8List head) => _door.call(1028, (o) => o.bytes(head), (i) => i.flag());

/// All chats hidden from the main list. Archived chats can still be found in the directory.
List<String> linkedExcluded({required String archived, required String deleted, required String blocked, required List<String> held}) => _door.call(1032, (o) {
      o.text(archived);
      o.text(deleted);
      o.text(blocked);
      o.list(held, (v) => o.text(v));
    }, (i) => i.list(() => i.text()));

/// A list, in the order the person put things there.
List<String> linkedList(String kept) => _door.call(1033, (o) => o.text(kept), (i) => i.list(() => i.text()));

String linkedListSet({required String kept, required String item, required bool on}) => _door.call(1034, (o) {
      o.text(kept);
      o.text(item);
      o.flag(on);
    }, (i) => i.text());

List<BlockedPerson> linkedBlockedPeople(LinkedBlocks kept) => _door.call(1035, (o) => _putLinkedBlocks(o, kept), (i) => i.list(() => _readBlockedPerson(i)));

/// A change made on this device.
LinkedBlocks linkedKeepBlock({required LinkedBlocks kept, required BlockedPerson person, required bool on}) => _door.call(1036, (o) {
      _putLinkedBlocks(o, kept);
      _putBlockedPerson(o, person);
      o.flag(on);
    }, (i) => _readLinkedBlocks(i));

/// A service may have sent just one page.
LinkedBlocks linkedTakeBlocks({required LinkedBlocks kept, required List<BlockedPerson> people, required bool whole}) => _door.call(1037, (o) {
      _putLinkedBlocks(o, kept);
      o.list(people, (v) => _putBlockedPerson(o, v));
      o.flag(whole);
    }, (i) => _readLinkedBlocks(i));

/// Workspaces switched off or hidden, kept separately.
List<String> linkedWorkspacesIn(String kept) => _door.call(1038, (o) => o.text(kept), (i) => i.list(() => i.text()));

String? linkedWorkspaceSet({required String kept, required String id, required bool on}) => _door.call(1039, (o) {
      o.text(kept);
      o.text(id);
      o.flag(on);
    }, (i) => i.maybe(() => i.text()));

/// A direct message on Slack is local to its workspace. Discord has one per person.
/// A hidden conversation wins even if an older route is still in the directory.
List<DirectChat> linkedDirects({required bool slack, required List<RosterTeam> teams, required List<DirectChat> chats, required List<String> hidden, String? me}) => _door.call(1040, (o) {
      o.flag(slack);
      o.list(teams, (v) => _putRosterTeam(o, v));
      o.list(chats, (v) => _putDirectChat(o, v));
      o.list(hidden, (v) => o.text(v));
      o.maybe(me, (v) => o.text(v));
    }, (i) => i.list(() => _readDirectChat(i)));

/// Typing never sends a directory lookup to a service. A helper can search the rosters it already holds.
List<RosterAsk> linkedRosters({LinkedService? network, required List<String> teams, required String query}) => _door.call(1041, (o) {
      o.maybe(network, (v) => o.u8(v.index));
      o.list(teams, (v) => o.text(v));
      o.text(query);
    }, (i) => i.list(() => _readRosterAsk(i)));

String? linkedLookupNumber(String query) => _door.call(1042, (o) => o.text(query), (i) => i.maybe(() => i.text()));

bool linkedMatches({required String name, String? handle, String? number, required String query}) => _door.call(1043, (o) {
      o.text(name);
      o.maybe(handle, (v) => o.text(v));
      o.maybe(number, (v) => o.text(v));
      o.text(query);
    }, (i) => i.flag());

bool linkedCanEdit({required bool workspaces, required bool mine, required String id}) => _door.call(1044, (o) {
      o.flag(workspaces);
      o.flag(mine);
      o.text(id);
    }, (i) => i.flag());

bool linkedAcceptsLookup(String query) => _door.call(1045, (o) => o.text(query), (i) => i.flag());

/// A directory search is never added to the account's own contacts.
List<FoundContact> linkedDirectory({required String rows, String? me, required List<String> hidden}) => _door.call(1046, (o) {
      o.text(rows);
      o.maybe(me, (v) => o.text(v));
      o.list(hidden, (v) => o.text(v));
    }, (i) => i.list(() => _readFoundContact(i)));

/// Which choices belong to the account. The list of blocks observed here never leaves this device.
bool linkedShared(String key) => _door.call(1047, (o) => o.text(key), (i) => i.flag());

/// Recover entries from a satellite without undoing a newer addition at home.
RecoveredList linkedRecoverList({required String home, required String removed, required String edge, required String gone}) => _door.call(1048, (o) {
      o.text(home);
      o.text(removed);
      o.text(edge);
      o.text(gone);
    }, (i) => _readRecoveredList(i));

/// Joins in insertion order. An absent base and a base known to be empty are different.
JoinedList linkedJoinList({required String key, required String local, required String remote, String? base, required String held, required String removed}) => _door.call(1049, (o) {
      o.text(key);
      o.text(local);
      o.text(remote);
      o.maybe(base, (v) => o.text(v));
      o.text(held);
      o.text(removed);
    }, (i) => _readJoinedList(i));

/// The order on the rail is also the order in which the app offers launch slots.
List<LinkedAdapter> linkedAdapters() => _door.call(1050, (o) {}, (i) => i.list(() => LinkedAdapter.values[i.u8()]));

/// A device's first start may meet a session kept before switches existed. A newer choice always wins.
LinkedLaunch linkedLaunch({required String choice, required bool official, required bool helper, bool? kept}) => _door.call(1051, (o) {
      o.text(choice);
      o.flag(official);
      o.flag(helper);
      o.maybe(kept, (v) => o.flag(v));
    }, (i) => LinkedLaunch.values[i.u8()]);

/// A delayed launch checks the switch again, after the previous network had its head start.
int linkedStartAfter({required int slot, required int delay, required int spacing}) => _door.call(1052, (o) {
      o.u32(slot);
      o.i64(delay);
      o.i64(spacing);
    }, (i) => i.i64());

bool linkedStartDue({required bool official, required String choice, required bool stopping, required bool started}) => _door.call(1053, (o) {
      o.flag(official);
      o.text(choice);
      o.flag(stopping);
      o.flag(started);
    }, (i) => i.flag());

/// Finishing an automatic start must never undo a manual switch or an account change.
String? linkedSettled({required bool unset, required bool same, required bool stopping, required String choice, required bool started}) => _door.call(1054, (o) {
      o.flag(unset);
      o.flag(same);
      o.flag(stopping);
      o.text(choice);
      o.flag(started);
    }, (i) => i.maybe(() => i.text()));

/// A helper may still have the old session. Keep this marker until it accepted the sign-out.
LinkedSignOut linkedSignOutMarker(String id, bool waits) => _door.call(1055, (o) {
      o.text(id);
      o.flag(waits);
    }, (i) => _readLinkedSignOut(i));

bool linkedRetired(String id, String choice) => _door.call(1056, (o) {
      o.text(id);
      o.text(choice);
    }, (i) => i.flag());

LinkedSwitch linkedSwitch(String id, bool on) => _door.call(1057, (o) {
      o.text(id);
      o.flag(on);
    }, (i) => _readLinkedSwitch(i));

/// A place in the list of services. None for a network without a browser sign-in.
LinkedOffer? linkedOffer(LinkedService network) => _door.call(1058, (o) => o.u8(network.index), (i) => i.maybe(() => _readLinkedOffer(i)));

bool linkedCodeValid(String code) => _door.call(1059, (o) => o.text(code), (i) => i.flag());

/// A selection may no longer be the one that was on screen.
LinkedRefusal? linkedDestination({required bool available, required bool writable, String? target, required bool deleted}) => _door.call(1060, (o) {
      o.flag(available);
      o.flag(writable);
      o.maybe(target, (v) => o.text(v));
      o.flag(deleted);
    }, (i) => i.maybe(() => LinkedRefusal.values[i.u8()]));

String linkedReplyTarget({required bool threads, required String message, String? root}) => _door.call(1061, (o) {
      o.flag(threads);
      o.text(message);
      o.maybe(root, (v) => o.text(v));
    }, (i) => i.text());

/// A cursor may not lead back to a page that was already read.
bool linkedMore({required String next, required bool more, required bool repeated}) => _door.call(1062, (o) {
      o.text(next);
      o.flag(more);
      o.flag(repeated);
    }, (i) => i.flag());

/// How long before the next start of a helper that keeps ending.
int helperWait(int ends) => _door.call(1063, (o) => o.u32(ends), (i) => i.i64());

/// What to do after a helper ends. Its host keeps the timer and the process.
HelperRetry helperRestart({required int ends, int? ran, required bool on}) => _door.call(1064, (o) {
      o.u32(ends);
      o.maybe(ran, (v) => o.i64(v));
      o.flag(on);
    }, (i) => _readHelperRetry(i));

/// The workspace a chat is of by its id alone.
String? linkedWorkspaceOf(LinkedService network, String chat) => _door.call(1065, (o) {
      o.u8(network.index);
      o.text(chat);
    }, (i) => i.maybe(() => i.text()));

/// The page of a message at the service, by that of its chat. None for one the service has given no id yet.
String? linkedPage(String page, String id) => _door.call(1066, (o) {
      o.text(page);
      o.text(id);
    }, (i) => i.maybe(() => i.text()));

/// The question for a chat; `tries` wrong answers came before it.
CheckQuestion checkQuestion({required String network, required String chat, required int tries}) => _door.call(1117, (o) {
      o.text(network);
      o.text(chat);
      o.u32(tries);
    }, (i) => _readCheckQuestion(i));

/// What is sent, which says that it is automatic. `again`: after a wrong answer.
String checkWords(String question, bool again) => _door.call(1118, (o) {
      o.text(question);
      o.flag(again);
    }, (i) => i.text());

/// Whether a reply answers a question.
bool checkPasses(CheckQuestion question, String reply) => _door.call(1119, (o) {
      _putCheckQuestion(o, question);
      o.text(reply);
    }, (i) => i.flag());

/// The cookies in what was pasted. Only those `wanted`; all of them where none is named.
List<Cookie> cookiesIn(String pasted, List<String> wanted) => _door.call(1120, (o) {
      o.text(pasted);
      o.list(wanted, (v) => o.text(v));
    }, (i) => i.list(() => _readCookie(i)));

/// The token in what was pasted, for a service that signs in with one beside its cookies: Slack's wherever it is,
/// else what a copied request is authorized with, which is Discord's, else a token pasted alone.
String? tokenIn(String pasted) => _door.call(1121, (o) => o.text(pasted), (i) => i.maybe(() => i.text()));

/// Channels in their groups, by what is kept of what the person changed.
List<ChannelGroup> channelGroups(String kept, List<PlacedChannel> channels) => _door.call(1122, (o) {
      o.text(kept);
      o.list(channels, (v) => _putPlacedChannel(o, v));
    }, (i) => i.list(() => _readChannelGroup(i)));

/// What is to be kept once a channel was put into a group as drawn now, before another one or at its end.
String channelMoved({required String kept, required List<ChannelGroup> drawn, required String channel, required String group, String? before}) => _door.call(1123, (o) {
      o.text(kept);
      o.list(drawn, (v) => _putChannelGroup(o, v));
      o.text(channel);
      o.text(group);
      o.maybe(before, (v) => o.text(v));
    }, (i) => i.text());

/// The same once a group was put at a place among those drawn now.
String channelGroupMoved({required String kept, required List<ChannelGroup> drawn, required String group, required int to}) => _door.call(1124, (o) {
      o.text(kept);
      o.list(drawn, (v) => _putChannelGroup(o, v));
      o.text(group);
      o.u32(to);
    }, (i) => i.text());

/// The same once a row was moved in the list as one column, with each group's heading over its channels.
String channelRowMoved({required String kept, required List<ChannelGroup> drawn, required int from, required int to}) => _door.call(1125, (o) {
      o.text(kept);
      o.list(drawn, (v) => _putChannelGroup(o, v));
      o.u32(from);
      o.u32(to);
    }, (i) => i.text());

/// The same once the person made a group, the last of all.
String channelGroupMade({required String kept, required List<ChannelGroup> drawn, required String id, required String name}) => _door.call(1126, (o) {
      o.text(kept);
      o.list(drawn, (v) => _putChannelGroup(o, v));
      o.text(id);
      o.text(name);
    }, (i) => i.text());

String channelGroupNamed({required String kept, required String group, required String name}) => _door.call(1127, (o) {
      o.text(kept);
      o.text(group);
      o.text(name);
    }, (i) => i.text());

/// The same once the person took a group of theirs away.
String channelGroupDropped(String kept, String group) => _door.call(1128, (o) {
      o.text(kept);
      o.text(group);
    }, (i) => i.text());

/// Every person with a chat linked, by what is kept.
List<ChatPerson> chatPeople(String kept) => _door.call(1129, (o) => o.text(kept), (i) => i.list(() => _readChatPerson(i)));

/// What is to be kept of this and of what another device has, the same on both.
String chatLinksJoined(String ours, String theirs) => _door.call(1130, (o) {
      o.text(ours);
      o.text(theirs);
    }, (i) => i.text());

/// Makes two chats one person's, with every chat that either was linked to. `person` is their id where neither was.
String chatsLinked({required String kept, required String chat, required String other, required String person, required int now}) => _door.call(1131, (o) {
      o.text(kept);
      o.text(chat);
      o.text(other);
      o.text(person);
      o.i64(now);
    }, (i) => i.text());

/// Takes a chat from the person it is linked to.
String chatUnlinked({required String kept, required String chat, required int now}) => _door.call(1132, (o) {
      o.text(kept);
      o.text(chat);
      o.i64(now);
    }, (i) => i.text());

/// Every chat of a person on its own again.
String chatsSeparated({required String kept, required String person, required int now}) => _door.call(1133, (o) {
      o.text(kept);
      o.text(person);
      o.i64(now);
    }, (i) => i.text());

/// The person is written to on this chat from now on.
String chatChosen({required String kept, required String person, required String chat, required int now}) => _door.call(1134, (o) {
      o.text(kept);
      o.text(person);
      o.text(chat);
      o.i64(now);
    }, (i) => i.text());

/// The name a relay knows this circle by.
String circleRoomHash(String room) => _door.call(1145, (o) => o.text(room), (i) => i.text());

/// Whether an invite to the testers' circle is still due on this install.
String circleAlpha({required String kept, required bool store, required bool newInstall, required bool seen}) => _door.call(1146, (o) {
      o.text(kept);
      o.flag(store);
      o.flag(newInstall);
      o.flag(seen);
    }, (i) => i.text());

/// Delay for the one retry of a lookup that failed.
int? circleAlphaRetry(bool last) => _door.call(1147, (o) => o.flag(last), (i) => i.maybe(() => i.i64()));

/// What may be written in this space, including a delegated post and a hosted assistant.
bool circlePost({required String record, required String circle, required String space, required String id, required String same, required bool assistant, String? proof, required String principal, required bool out, required bool revoked, required bool history, int? at, required String room, String? message, required int now}) => _door.call(1148, (o) {
      o.text(record);
      o.text(circle);
      o.text(space);
      o.text(id);
      o.text(same);
      o.flag(assistant);
      o.maybe(proof, (v) => o.text(v));
      o.text(principal);
      o.flag(out);
      o.flag(revoked);
      o.flag(history);
      o.maybe(at, (v) => o.i64(v));
      o.text(room);
      o.maybe(message, (v) => o.text(v));
      o.i64(now);
    }, (i) => i.flag());

/// A permission of the composer needs the right to post as well.
bool circleRequiresPost(SpaceKind kind, CircleRight right) => _door.call(1149, (o) {
      o.u8(kind.index);
      o.u8(right.index);
    }, (i) => i.flag());

bool circleAgentChoice({required SpaceKind kind, required bool blend, required bool may, required SpaceWriters writers, required bool system, required bool sms}) => _door.call(1150, (o) {
      o.u8(kind.index);
      o.flag(blend);
      o.flag(may);
      o.u8(writers.index);
      o.flag(system);
      o.flag(sms);
    }, (i) => i.flag());

/// The words who comes into a circle is greeted with, for someone of this name.
String circleWelcomeFor(String text, String name) => _door.call(1151, (o) {
      o.text(text);
      o.text(name);
    }, (i) => i.text());

/// The first link to a circle in a text.
String? circleLinkIn(String text) => _door.call(1152, (o) => o.text(text), (i) => i.maybe(() => i.text()));

/// The circle a link is to, or what stands after its `#`.
CircleOfLink? circleOfLink(String link) => _door.call(1153, (o) => o.text(link), (i) => i.maybe(() => _readCircleOfLink(i)));

/// What someone wrote as an invite word, as one; none where nothing of it is left.
String? circleWordTidy(String said) => _door.call(1154, (o) => o.text(said), (i) => i.maybe(() => i.text()));

/// Why a word can't be had, before any relay is asked.
WordProblem? circleWordProblem(String said) => _door.call(1155, (o) => o.text(said), (i) => i.maybe(() => WordProblem.values[i.u8()]));

/// The link that brings whoever opens it to an invite word.
String circleWordLink(String word) => _door.call(1156, (o) => o.text(word), (i) => i.text());

/// The word in the first such link of a text.
String? circleWordIn(String text) => _door.call(1157, (o) => o.text(text), (i) => i.maybe(() => i.text()));

/// A circle as a record shows it to the person `me`: one that is written by hand, or not joined yet. `seed`: empty for
/// a record alone. None where it is no record.
CircleShown? circleRead({required String seed, required String owner, required String record, required String me}) => _door.call(1158, (o) {
      o.text(seed);
      o.text(owner);
      o.text(record);
      o.text(me);
    }, (i) => i.maybe(() => _readCircleShown(i)));

/// The steps with a role that `me` can make for some of these people, and for whom.
List<CircleSteps> circleSteps({required String record, required String me, required List<String> ids}) => _door.call(1159, (o) {
      o.text(record);
      o.text(me);
      o.list(ids, (v) => o.text(v));
    }, (i) => i.list(() => _readCircleSteps(i)));

/// What `me` can allow someone by name in each space, and take back, in the order of the spaces.
List<CircleGives> circleGives({required String record, required String me, required String id}) => _door.call(1160, (o) {
      o.text(record);
      o.text(me);
      o.text(id);
    }, (i) => i.list(() => _readCircleGives(i)));

/// A record as a step with a role for these people would leave it. None where `me` can't make it.
CircleRecord? circleAfterStep({required String record, required String me, required List<String> ids, required RoleStep step, required String role}) => _door.call(1161, (o) {
      o.text(record);
      o.text(me);
      o.list(ids, (v) => o.text(v));
      o.u8(step.index);
      o.text(role);
    }, (i) => i.maybe(() => _readCircleRecord(i)));

/// The same for something someone is allowed in one space by name, or no longer.
CircleRecord? circleAfterDirect({required String record, required String me, required String id, required String space, required CircleRight right, required bool on}) => _door.call(1162, (o) {
      o.text(record);
      o.text(me);
      o.text(id);
      o.text(space);
      o.u8(right.index);
      o.flag(on);
    }, (i) => i.maybe(() => _readCircleRecord(i)));

/// Seals something said in a circle under its newest key. `keys`: those of its line. `base`: the key that the space or
/// the call has without them. None where the newest is still to come.
Uint8List? circleSeal({required Uint8List keys, required Uint8List base, required CirclePurpose purpose, required Uint8List clear}) => _door.call(1163, (o) {
      o.bytes(keys);
      o.bytes(base);
      o.u8(purpose.index);
      o.bytes(clear);
    }, (i) => i.maybe(() => i.bytes()));

List<CircleOpened> circleOpen({required Uint8List keys, required Uint8List base, required CirclePurpose purpose, required List<Uint8List> sealed, required int now}) => _door.call(1164, (o) {
      o.bytes(keys);
      o.bytes(base);
      o.u8(purpose.index);
      o.list(sealed, (v) => o.bytes(v));
      o.i64(now);
    }, (i) => i.list(() => _readCircleOpened(i)));

/// Which banner takes precedence when more than one invite waits.
CircleBanner circleBanner({required bool ringing, required bool tab, required bool invite, required bool offer, required bool alpha, required bool joined, required bool named}) => _door.call(1246, (o) {
      o.flag(ringing);
      o.flag(tab);
      o.flag(invite);
      o.flag(offer);
      o.flag(alpha);
      o.flag(joined);
      o.flag(named);
    }, (i) => CircleBanner.values[i.u8()]);

/// What the circle page opens when it is handed an invite.
CircleTarget? circleTarget(String text) => _door.call(1247, (o) => o.text(text), (i) => i.maybe(() => _readCircleTarget(i)));

/// The headings of a circle, including the empty ones. Ungrouped spaces come first.
CircleLayout circleLayout({required List<String> headings, required List<CircleRow> spaces, String? selected}) => _door.call(1248, (o) {
      o.list(headings, (v) => o.text(v));
      o.list(spaces, (v) => _putCircleRow(o, v));
      o.maybe(selected, (v) => o.text(v));
    }, (i) => _readCircleLayout(i));

/// Counts a person in two calls only once, at their first place.
CircleActivity circleActivity(List<CircleRoom> rooms) => _door.call(1249, (o) => o.list(rooms, (v) => _putCircleRoom(o, v)), (i) => _readCircleActivity(i));

/// The newest threads to show under a space.
List<int> circleThreads(List<int> times) => _door.call(1250, (o) => o.i64s(times), (i) => i.u32s());

/// Pressing on a wide screen also joins a voice space if the person can enter it.
bool circlePress({required bool wide, required bool shell, required SpaceKind kind, required bool calls, required bool sms, required bool joined, required bool joining, required bool allowed, required bool removed, required bool outside}) => _door.call(1251, (o) {
      o.flag(wide);
      o.flag(shell);
      o.u8(kind.index);
      o.flag(calls);
      o.flag(sms);
      o.flag(joined);
      o.flag(joining);
      o.flag(allowed);
      o.flag(removed);
      o.flag(outside);
    }, (i) => i.flag());

SpaceInvitation spaceInvitation(bool group, bool blend) => _door.call(1252, (o) {
      o.flag(group);
      o.flag(blend);
    }, (i) => SpaceInvitation.values[i.u8()]);

List<String> spaceInviteInside(List<String>? joined, List<String> there) => _door.call(1253, (o) {
      o.maybe(joined, (v) => o.list(v, (v) => o.text(v)));
      o.list(there, (v) => o.text(v));
    }, (i) => i.list(() => i.text()));

/// Sections in sidebar order. A person who can only renew keys still sees the overview.
List<CircleSection> circleSections({required int rights, required bool owner, required bool renew, required bool ios, required bool store}) => _door.call(1254, (o) {
      o.u32(rights);
      o.flag(owner);
      o.flag(renew);
      o.flag(ios);
      o.flag(store);
    }, (i) => i.list(() => CircleSection.values[i.u8()]));

/// Why a role or a particular grant cannot be changed. The table offers only grants the actor holds.
CircleControls circleControls({required int rights, required int mine, required bool owner, required bool everyone, required bool below}) => _door.call(1255, (o) {
      o.u32(rights);
      o.u32(mine);
      o.flag(owner);
      o.flag(everyone);
      o.flag(below);
    }, (i) => _readCircleControls(i));

/// What will change when one grant in the roles table is toggled.
CircleGrant circleToggle({required int rights, required CircleRight right, required bool everyone}) => _door.call(1256, (o) {
      o.u32(rights);
      o.u8(right.index);
      o.flag(everyone);
    }, (i) => _readCircleGrant(i));

/// The sections of the drawer, with the people in each by name.
List<DrawerGroup> circleMemberGroups(List<DrawerPerson> people) => _door.call(1257, (o) => o.list(people, (v) => _putDrawerPerson(o, v)), (i) => i.list(() => _readDrawerGroup(i)));

/// When the invite was made and how long it may still be taken up.
InviteAge blendInviteAge({required int made, required int joined, required int now}) => _door.call(1261, (o) {
      o.i64(made);
      o.i64(joined);
      o.i64(now);
    }, (i) => _readInviteAge(i));

/// The first link as it came, including its relay.
String? blendLinkIn(String text) => _door.call(1262, (o) => o.text(text), (i) => i.maybe(() => i.text()));

BlendLink? blendLinkRead(String text) => _door.call(1263, (o) => o.text(text), (i) => i.maybe(() => _readBlendLink(i)));

String blendLinkMake(BlendLink invite, String? relay) => _door.call(1264, (o) {
      _putBlendLink(o, invite);
      o.maybe(relay, (v) => o.text(v));
    }, (i) => i.text());

String blendIdentity(String secret) => _door.call(1265, (o) => o.text(secret), (i) => i.text());

BlendRefusal? blendWhy({required String record, required String me, required String link, required int now}) => _door.call(1266, (o) {
      o.text(record);
      o.text(me);
      o.text(link);
      o.i64(now);
    }, (i) => i.maybe(() => BlendRefusal.values[i.u8()]));

/// The device's copy of one blend's keys is used by sockets and players between turns.
Uint8List? blendSeal({required String keys, required String seed, required Uint8List base, required CirclePurpose purpose, required Uint8List clear}) => _door.call(1267, (o) {
      o.text(keys);
      o.text(seed);
      o.bytes(base);
      o.u8(purpose.index);
      o.bytes(clear);
    }, (i) => i.maybe(() => i.bytes()));

BlendOpened blendOpen({required String keys, required String seed, required Uint8List base, required CirclePurpose purpose, required Uint8List sealed, required int now, required int newestAt}) => _door.call(1268, (o) {
      o.text(keys);
      o.text(seed);
      o.bytes(base);
      o.u8(purpose.index);
      o.bytes(sealed);
      o.i64(now);
      o.i64(newestAt);
    }, (i) => _readBlendOpened(i));

/// A name that says nothing of what it is for, and is another for every account: what a line of it is called.
String hiddenName({required String account, required String service, required String user, String? of}) => _door.call(1281, (o) {
      o.text(account);
      o.text(service);
      o.text(user);
      o.maybe(of, (v) => o.text(v));
    }, (i) => i.text());

/// Whether a choice of the filters, or of the other choices, may be this.
bool choiceCarried(String choice, String value) => _door.call(1282, (o) {
      o.text(choice);
      o.text(value);
    }, (i) => i.flag());

/// The names of the choices that are carried in a slot.
List<String> choicesCarried(int slot) => _door.call(1283, (o) => o.u8(slot), (i) => i.list(() => i.text()));

/// `address` is signed in to on a device that was in the account `was`, or in the one it was last signed out of; `me` is
/// the identity of who signs in, or empty. What becomes of what is kept of a person's own, of all that is `kept`, with the
/// `pieces` of a profile that have choices.
ThingsTurned ownThingsTurn({required List<ToKeep> kept, required List<String> pieces, required String address, String? was, required String me}) => _door.call(1284, (o) {
      o.list(kept, (v) => _putToKeep(o, v));
      o.list(pieces, (v) => o.text(v));
      o.text(address);
      o.maybe(was, (v) => o.text(v));
      o.text(me);
    }, (i) => _readThingsTurned(i));

/// The account at `from` is at `to` now, the same person's: what is to be kept of whose the things here are, and of the
/// records its devices share.
List<ToKeep> accountGoesOn({required List<ToKeep> kept, required String from, required String to}) => _door.call(1285, (o) {
      o.list(kept, (v) => _putToKeep(o, v));
      o.text(from);
      o.text(to);
    }, (i) => i.list(() => _readToKeep(i)));

/// Twelve new words to confirm, and the address they make.
AccountWords accountDraft() => _door.call(1308, (o) {}, (i) => _readAccountWords(i));

String? accountAddress(String words) => _door.call(1309, (o) => o.text(words), (i) => i.maybe(() => i.text()));

String accountHolds(String profile) => _door.call(1310, (o) => o.text(profile), (i) => i.text());

bool accountTakeDue(int last, int now) => _door.call(1311, (o) {
      o.i64(last);
      o.i64(now);
    }, (i) => i.flag());

bool accountRenewDue(String last, int now) => _door.call(1312, (o) {
      o.text(last);
      o.i64(now);
    }, (i) => i.flag());

/// A password key, for a new copy or with the settings the sign-in asked for.
Future<String?> accountStretch(String password, String? settings) => _door.ask(1313, (o) {
      o.text(password);
      o.maybe(settings, (v) => o.text(v));
    }, (i) => i.maybe(() => i.text()));

/// Opens the locally kept copy, for example to show the words.
Future<EntryStep?> accountUnlock({required String password, required String copy, required String address}) => _door.ask(1314, (o) {
      o.text(password);
      o.text(copy);
      o.text(address);
    }, (i) => i.maybe(() => _readEntryStep(i)));

Future<String?> accountKeptCopy({required String words, required String address, required String copy}) => _door.ask(1315, (o) {
      o.text(words);
      o.text(address);
      o.text(copy);
    }, (i) => i.maybe(() => i.text()));

String entryCode(String request, String by) => _door.call(1330, (o) {
      o.text(request);
      o.text(by);
    }, (i) => i.text());

String entryText(String username, String number) => _door.call(1331, (o) {
      o.text(username);
      o.text(number);
    }, (i) => i.text());

EntryWaiting entryWaiting({required EntryWaiting was, String? said, String? address, String? over, required int now}) => _door.call(1332, (o) {
      _putEntryWaiting(o, was);
      o.maybe(said, (v) => o.text(v));
      o.maybe(address, (v) => o.text(v));
      o.maybe(over, (v) => o.text(v));
      o.i64(now);
    }, (i) => _readEntryWaiting(i));

String entryApprove({required EntryAsk ask, required String address, required bool yes, required int at}) => _door.call(1333, (o) {
      _putEntryAsk(o, ask);
      o.text(address);
      o.flag(yes);
      o.i64(at);
    }, (i) => i.text());

String entryAnswer({required EntryAsk ask, required String address, required bool yes, required int at, required Uint8List signature}) => _door.call(1334, (o) {
      _putEntryAsk(o, ask);
      o.text(address);
      o.flag(yes);
      o.i64(at);
      o.bytes(signature);
    }, (i) => i.text());

String rosterNumber() => _door.call(1335, (o) {}, (i) => i.text());

String rosterHello({required String address, required String number, required String hub}) => _door.call(1336, (o) {
      o.text(address);
      o.text(number);
      o.text(hub);
    }, (i) => i.text());

String? rosterVouched(String said) => _door.call(1337, (o) => o.text(said), (i) => i.maybe(() => i.text()));

bool rosterRemoved({required String proof, required String address, required String number, required int joined}) => _door.call(1338, (o) {
      o.text(proof);
      o.text(address);
      o.text(number);
      o.i64(joined);
    }, (i) => i.flag());

List<RosterDevice> rosterList(String said, String mine) => _door.call(1339, (o) {
      o.text(said);
      o.text(mine);
    }, (i) => i.list(() => _readRosterDevice(i)));

/// Decides whether this device is still listed, including a number from a start over cut short.
RosterReply rosterCheck({required String said, required String address, required String number, required String hub, required int joined, required bool browser, required bool standalone, String? recovery}) => _door.call(1340, (o) {
      o.text(said);
      o.text(address);
      o.text(number);
      o.text(hub);
      o.i64(joined);
      o.flag(browser);
      o.flag(standalone);
      o.maybe(recovery, (v) => o.text(v));
    }, (i) => _readRosterReply(i));

/// An observation of the account's other devices, by their hub names. None for a list means it was not read.
SiblingsSeen siblingsSeen({required String here, required String kept, required String linked, required int now, required List<SiblingHeard> heard, required List<String> listed, required bool look, String? mine, String? paired}) => _door.call(1341, (o) {
      o.text(here);
      o.text(kept);
      o.text(linked);
      o.i64(now);
      o.list(heard, (v) => _putSiblingHeard(o, v));
      o.list(listed, (v) => o.text(v));
      o.flag(look);
      o.maybe(mine, (v) => o.text(v));
      o.maybe(paired, (v) => o.text(v));
    }, (i) => _readSiblingsSeen(i));

/// A signed request by a device that is still in this account. Leave is also possible without its words.
Future<String?> rosterAsk({required RosterRequest what, required EntryDevice device, String? words, required String address, required String number, required int now}) => _door.ask(1342, (o) {
      o.u8(what.index);
      _putEntryDevice(o, device);
      o.maybe(words, (v) => o.text(v));
      o.text(address);
      o.text(number);
      o.i64(now);
    }, (i) => i.maybe(() => i.text()));

RecoveryFiles recoveryFiles({required String kept, required RecoveryDrive old, required RecoveryDrive next}) => _door.call(1343, (o) {
      o.text(kept);
      _putRecoveryDrive(o, old);
      _putRecoveryDrive(o, next);
    }, (i) => _readRecoveryFiles(i));

RecoveryCopied recoveryCopied({required String kept, required RecoveryDrive old, required List<String> queued, required List<String> gone}) => _door.call(1344, (o) {
      o.text(kept);
      _putRecoveryDrive(o, old);
      o.list(queued, (v) => o.text(v));
      o.list(gone, (v) => o.text(v));
    }, (i) => _readRecoveryCopied(i));

String? inviteNumber(String raw) => _door.call(1345, (o) => o.text(raw), (i) => i.maybe(() => i.text()));

String inviteHash(String proved) => _door.call(1346, (o) => o.text(proved), (i) => i.text());

String? inviteRead(String text) => _door.call(1347, (o) => o.text(text), (i) => i.maybe(() => i.text()));

List<String> inviteNumbers(List<String> texted, String? own) => _door.call(1348, (o) {
      o.list(texted, (v) => o.text(v));
      o.maybe(own, (v) => o.text(v));
    }, (i) => i.list(() => i.text()));

Uint8List? inviteWords(String number, String invite) => _door.call(1349, (o) {
      o.text(number);
      o.text(invite);
    }, (i) => i.maybe(() => i.bytes()));

/// Whether it is time to check this number again. A direct request has no previous number.
String? invitesAsk({required String proved, String? last, required int at, required int now}) => _door.call(1350, (o) {
      o.text(proved);
      o.maybe(last, (v) => o.text(v));
      o.i64(at);
      o.i64(now);
    }, (i) => i.maybe(() => i.text()));

String? invitesHeld(String proved, List<String> ids) => _door.call(1351, (o) {
      o.text(proved);
      o.list(ids, (v) => o.text(v));
    }, (i) => i.maybe(() => i.text()));

Future<Uint8List> inviteKey(String proved, Uint8List salt) => _door.ask(1352, (o) {
      o.text(proved);
      o.bytes(salt);
    }, (i) => i.bytes());

Future<String?> inviteSeal(String invite, InviteTo to) => _door.ask(1353, (o) {
      o.text(invite);
      _putInviteTo(o, to);
    }, (i) => i.maybe(() => i.text()));

/// One request per batch, signed where this device has a key.
Future<List<String>> invitesLeave(String invite, List<InviteTo> to) => _door.ask(1354, (o) {
      o.text(invite);
      o.list(to, (v) => _putInviteTo(o, v));
    }, (i) => i.list(() => i.text()));

/// Opens no more than one number can have waiting.
Future<InviteOffers> invitesOpen(String proved, String answer) => _door.ask(1355, (o) {
      o.text(proved);
      o.text(answer);
    }, (i) => _readInviteOffers(i));

/// The progress of a model download.
LocalDownload? localDownload(String line) => _door.call(1375, (o) => o.text(line), (i) => i.maybe(() => _readLocalDownload(i)));

/// Words received from the local model.
LocalToken? localToken(String line) => _door.call(1376, (o) => o.text(line), (i) => i.maybe(() => _readLocalToken(i)));

/// A conversation with a model verified by the loopback client.
String? localChat({required String tag, required List<LocalWord> messages, int? context}) => _door.call(1377, (o) {
      o.text(tag);
      o.list(messages, (v) => _putLocalWord(o, v));
      o.maybe(context, (v) => o.i64(v));
    }, (i) => i.maybe(() => i.text()));

/// A short question without the conversation or any tools.
String localSummary({required String system, required String words, int? threads}) => _door.call(1378, (o) {
      o.text(system);
      o.text(words);
      o.maybe(threads, (v) => o.i64(v));
    }, (i) => i.text());

/// Which models in the list are installed here.
List<String> localInstalled(String tags) => _door.call(1379, (o) => o.text(tags), (i) => i.list(() => i.text()));

/// Whether this model runs on the device.
bool localVerified(String model) => _door.call(1380, (o) => o.text(model), (i) => i.flag());

/// Whether the app knows this local model tag.
bool localKnown(String tag) => _door.call(1381, (o) => o.text(tag), (i) => i.flag());

/// Whether this key is of the right form for this service.
bool assistantAccepts(Assistant who, String key) => _door.call(1382, (o) {
      o.u8(who.index);
      o.text(key);
    }, (i) => i.flag());

/// The desk settings used both for drawing the switches and when working on a task.
String assistantSettings(Assistant who, String settings) => _door.call(1383, (o) {
      o.u8(who.index);
      o.text(settings);
    }, (i) => i.text());

/// What this computer may not do.
String? assistantRefusal({required Assistant who, required String settings, required String command}) => _door.call(1384, (o) {
      o.u8(who.index);
      o.text(settings);
      o.text(command);
    }, (i) => i.maybe(() => i.text()));

/// The provider's full name for the model in settings.
String assistantModel(Assistant who, String name) => _door.call(1405, (o) {
      o.u8(who.index);
      o.text(name);
    }, (i) => i.text());

/// The charge for one reply, including reads from the provider's cache.
double assistantCost({required Assistant who, required String model, required String usage}) => _door.call(1406, (o) {
      o.u8(who.index);
      o.text(model);
      o.text(usage);
    }, (i) => i.f64());

/// The tools in a new or resumed task.
String assistantTools(bool old, bool browser) => _door.call(1407, (o) {
      o.flag(old);
      o.flag(browser);
    }, (i) => i.text());

/// Prepare a saved conversation before asking again. Nothing comes back if it is unchanged.
String? assistantTrim(String messages, bool pictures) => _door.call(1408, (o) {
      o.text(messages);
      o.flag(pictures);
    }, (i) => i.maybe(() => i.text()));

/// A non-streaming request for an answer in a circle.
String codexQuestion({required String model, required String effort, required String system, required String messages, required String tools, required int most}) => _door.call(1409, (o) {
      o.text(model);
      o.text(effort);
      o.text(system);
      o.text(messages);
      o.text(tools);
      o.i64(most);
    }, (i) => i.text());

/// A reply in the same shape as a circle's other conversations.
String? codexReply(String body) => _door.call(1410, (o) => o.text(body), (i) => i.maybe(() => i.text()));

/// Checks the service before a key is put into a request.
bool assistantWrongKey(Assistant who, String key) => _door.call(1411, (o) {
      o.u8(who.index);
      o.text(key);
    }, (i) => i.flag());

/// What is told to a task when it is first taken.
String assistantSystem({required Assistant who, required String settings, required String folder, required String task, required String tools, required String request}) => _door.call(1412, (o) {
      o.u8(who.index);
      o.text(settings);
      o.text(folder);
      o.text(task);
      o.text(tools);
      o.text(request);
    }, (i) => i.text());

/// A short description of what the computer is doing.
String assistantDoing({required String tool, required String input, required bool browser}) => _door.call(1413, (o) {
      o.text(tool);
      o.text(input);
      o.flag(browser);
    }, (i) => i.text());

/// Whether a reply asks for the person's answer.
bool assistantAsks(String words) => _door.call(1414, (o) => o.text(words), (i) => i.flag());

/// The name a task's log goes by on disk.
String assistantLogName(String task) => _door.call(1415, (o) => o.text(task), (i) => i.text());

/// The name for a file that came in a task's thread.
String assistantFileName(String name, int others) => _door.call(1416, (o) {
      o.text(name);
      o.u32(others);
    }, (i) => i.text());

/// A PDF for a conversation, if it can be shown.
Future<String?> assistantPdf(String path) => _door.ask(1417, (o) => o.text(path), (i) => i.maybe(() => i.text()));

/// An editor action, confined to the task's folder. The host makes pictures ready.
Future<TaskEdit> assistantEdit(String root, String input) => _door.ask(1418, (o) {
      o.text(root);
      o.text(input);
    }, (i) => _readTaskEdit(i));

/// Named account and device from the circle manifest. Earlier manifests did not name a device.
CircleAnswerer circleAnswerer({required Assistant who, required bool on, required String choices}) => _door.call(1429, (o) {
      o.u8(who.index);
      o.flag(on);
      o.text(choices);
    }, (i) => _readCircleAnswerer(i));

/// Whether this is the installation that answers.
bool circleHosts({required CircleAnswerer config, String? me, String? device}) => _door.call(1430, (o) {
      _putCircleAnswerer(o, config);
      o.maybe(me, (v) => o.text(v));
      o.maybe(device, (v) => o.text(v));
    }, (i) => i.flag());

/// Recognizes both a separate speaker and a note written by the named host.
bool circleSpoke({required Assistant who, required CircleAnswerer config, required String from, String? plugin}) => _door.call(1431, (o) {
      o.u8(who.index);
      _putCircleAnswerer(o, config);
      o.text(from);
      o.maybe(plugin, (v) => o.text(v));
    }, (i) => i.flag());

/// Typed names and mentions, followed by any command in the question.
CirclePrompt circlePrompt({required Assistant who, required String text, String? speaker, required List<CircleMention> mentions, required String from, required bool note, required bool reply}) => _door.call(1432, (o) {
      o.u8(who.index);
      o.text(text);
      o.maybe(speaker, (v) => o.text(v));
      o.list(mentions, (v) => _putCircleMention(o, v));
      o.text(from);
      o.flag(note);
      o.flag(reply);
    }, (i) => _readCirclePrompt(i));

/// The first sighting counts even if it is not a circle member's message.
List<CircleAdmission> circleCandidates({required int now, required bool host, required bool agents, required bool store, required List<CircleCandidate> items}) => _door.call(1433, (o) {
      o.i64(now);
      o.flag(host);
      o.flag(agents);
      o.flag(store);
      o.list(items, (v) => _putCircleCandidate(o, v));
    }, (i) => i.list(() => _readCircleAdmission(i)));

/// A person's rolling hour. A refused question uses none of it.
CircleQuota circleQuota({required List<int> times, required int now, required bool permitted}) => _door.call(1434, (o) {
      o.i64s(times);
      o.i64(now);
      o.flag(permitted);
    }, (i) => _readCircleQuota(i));

/// Select the visible history first, then keep its newest complete lines.
List<String> circleContext({required Assistant who, required List<CircleContextLine> items, required String id, required int at, String? thread, required bool private}) => _door.call(1435, (o) {
      o.u8(who.index);
      o.list(items, (v) => _putCircleContextLine(o, v));
      o.text(id);
      o.i64(at);
      o.maybe(thread, (v) => o.text(v));
      o.flag(private);
    }, (i) => i.list(() => i.text()));

/// Split at paragraphs, then lines and spaces, never more than four messages.
List<String> circlePieces(String words, int most) => _door.call(1436, (o) {
      o.text(words);
      o.u32(most);
    }, (i) => i.list(() => i.text()));

/// The kept setup, including the separate opt-in for Codex.
String circleFixSetup(Assistant who, String raw) => _door.call(1437, (o) {
      o.u8(who.index);
      o.text(raw);
    }, (i) => i.text());

/// Check device, space and person before acting on any command, including a stop.
CircleFixPlan circleFixPlan({required Assistant who, required CirclePrompt prompt, required CircleFixPolicy policy, required String raw}) => _door.call(1438, (o) {
      o.u8(who.index);
      _putCirclePrompt(o, prompt);
      _putCircleFixPolicy(o, policy);
      o.text(raw);
    }, (i) => _readCircleFixPlan(i));

/// Which people the person at the answering computer has allowed.
List<String> circleFixAllow({required List<String> ids, required String id, required bool on}) => _door.call(1439, (o) {
      o.list(ids, (v) => o.text(v));
      o.text(id);
      o.flag(on);
    }, (i) => i.list(() => i.text()));

/// A separate branch and folder for the request.
CircleWork circleWork({required Assistant who, required String id, required String what, String? reply, required String repo}) => _door.call(1440, (o) {
      o.u8(who.index);
      o.text(id);
      o.text(what);
      o.maybe(reply, (v) => o.text(v));
      o.text(repo);
    }, (i) => _readCircleWork(i));

/// Whether a local program reported that its sign-in failed.
bool circleSignInFailed(String said) => _door.call(1441, (o) => o.text(said), (i) => i.flag());

/// The next patch number from the project's version line.
String? circleNextVersion(String text) => _door.call(1442, (o) => o.text(text), (i) => i.maybe(() => i.text()));

/// A request contains no credential. The host adds the header when it sends it.
CircleHttp circleHttp({required Assistant who, required String model, required String system, required String messages, String? tools}) => _door.call(1443, (o) {
      o.u8(who.index);
      o.text(model);
      o.text(system);
      o.text(messages);
      o.maybe(tools, (v) => o.text(v));
    }, (i) => _readCircleHttp(i));

/// What the service said or wants next.
CircleResponse circleResponse({required Assistant who, required int status, required String body, required bool tools}) => _door.call(1444, (o) {
      o.u8(who.index);
      o.i64(status);
      o.text(body);
      o.flag(tools);
    }, (i) => _readCircleResponse(i));

/// The tools this browser supports.
List<String> driverMembers() => _door.call(1445, (o) {}, (i) => i.list(() => i.text()));

/// The address supplied to Page.navigate.
String? driverAddress(String raw) => _door.call(1446, (o) => o.text(raw), (i) => i.maybe(() => i.text()));

/// A keyboard modifier held with a key.
int? driverModifier(String name) => _door.call(1447, (o) => o.text(name), (i) => i.maybe(() => i.i64()));

/// The requested sequence and the limits for its inputs.
BrowserInput driverInput(String name, String input) => _door.call(1448, (o) {
      o.text(name);
      o.text(input);
    }, (i) => _readBrowserInput(i));

/// A piece of the current viewport in CSS pixels.
BrowserZoom? driverZoom(List<double> region) => _door.call(1449, (o) => o.f64s(region), (i) => i.maybe(() => _readBrowserZoom(i)));

/// Words in a browser result.
String driverClip(String text, int most) => _door.call(1450, (o) {
      o.text(text);
      o.u32(most);
    }, (i) => i.text());

/// A new tab reports only itself. Listing and switching keep any other changes for the next result.
BrowserState driverState({required List<BrowserTab> tabs, String? active, required List<String> pending, String? opened, required bool changes}) => _door.call(1451, (o) {
      o.list(tabs, (v) => _putBrowserTab(o, v));
      o.maybe(active, (v) => o.text(v));
      o.list(pending, (v) => o.text(v));
      o.maybe(opened, (v) => o.text(v));
      o.flag(changes);
    }, (i) => _readBrowserState(i));

/// Ordered key events, with a separate repeat that does not replay editing commands.
BrowserChord driverChord(String chord, bool mac) => _door.call(1452, (o) {
      o.text(chord);
      o.flag(mac);
    }, (i) => _readBrowserChord(i));

/// The tools available with this circle's board settings.
String circleBoardTools(bool board) => _door.call(1453, (o) => o.flag(board), (i) => i.text());

/// A parsed Notion link takes precedence over a bare database id.
String? circleBoardId(String raw, String? link) => _door.call(1454, (o) {
      o.text(raw);
      o.maybe(link, (v) => o.text(v));
    }, (i) => i.maybe(() => i.text()));

/// Next API request or the answer for the assistant. No credential travels with a question.
CircleBoardTurn circleBoardTurn({required CircleBoardQuestion question, String? first, String? second}) => _door.call(1455, (o) {
      _putCircleBoardQuestion(o, question);
      o.maybe(first, (v) => o.text(v));
      o.maybe(second, (v) => o.text(v));
    }, (i) => _readCircleBoardTurn(i));

CircleTools circleTools(bool release) => _door.call(1456, (o) => o.flag(release), (i) => _readCircleTools(i));

List<String>? circleArguments(String command, bool release) => _door.call(1457, (o) {
      o.text(command);
      o.flag(release);
    }, (i) => i.maybe(() => i.list(() => i.text())));

/// How the service is known to this account.
String pictureIdentity(PictureService service) => _door.call(1458, (o) => _putPictureService(o, service), (i) => i.text());

/// Where this account's sign-ins are kept.
String pictureVault(String owner) => _door.call(1459, (o) => o.text(owner), (i) => i.text());

/// Whether to put this text in a header.
bool pictureToken(String token) => _door.call(1460, (o) => o.text(token), (i) => i.flag());

/// What is said to the service about the picture.
String pictureDirection(PictureKind kind) => _door.call(1461, (o) => o.u8(kind.index), (i) => i.text());

/// What size to make it.
int pictureSide(PictureKind kind) => _door.call(1462, (o) => o.u8(kind.index), (i) => i.u32());

/// A service's HTTP refusal.
PictureProblem? pictureRefusal(int status) => _door.call(1463, (o) => o.u32(status), (i) => i.maybe(() => PictureProblem.values[i.u8()]));

/// The service's name in the settings of Codex.
String pictureCodexName(PictureService service, String owner) => _door.call(1464, (o) {
      _putPictureService(o, service);
      o.text(owner);
    }, (i) => i.text());

/// How to start Codex with that service alone. Tests use a server on this computer.
List<String> pictureSettings({required PictureService service, required String owner, int? testPort}) => _door.call(1465, (o) {
      _putPictureService(o, service);
      o.text(owner);
      o.maybe(testPort, (v) => o.u32(v));
    }, (i) => i.list(() => i.text()));

/// Whether the browser may be opened here.
bool pictureMayOpen(PictureService service, String url) => _door.call(1466, (o) {
      _putPictureService(o, service);
      o.text(url);
    }, (i) => i.flag());

/// Where to send the sign-in or a renewal.
String pictureTradeUrl(PictureService service) => _door.call(1467, (o) => _putPictureService(o, service), (i) => i.text());

/// What to send for a renewal.
String pictureRenewal(PictureService service, String refresh) => _door.call(1468, (o) {
      _putPictureService(o, service);
      o.text(refresh);
    }, (i) => i.text());

/// What a sign-in brought, ready to keep in the vault.
String? pictureGrant({required String answer, String? had, required int now}) => _door.call(1469, (o) {
      o.text(answer);
      o.maybe(had, (v) => o.text(v));
      o.i64(now);
    }, (i) => i.maybe(() => i.text()));

/// Whether to renew a sign-in.
bool pictureStale(String kept, int now) => _door.call(1470, (o) {
      o.text(kept);
      o.i64(now);
    }, (i) => i.flag());

/// A task that stops sending progress may be on a sleeping computer.
int? assistantQuiet({required TaskStatus status, int? seen, required int now}) => _door.call(1477, (o) {
      o.u8(status.index);
      o.maybe(seen, (v) => o.i64(v));
      o.i64(now);
    }, (i) => i.maybe(() => i.i64()));

/// Which lines of a conversation are a question for the reply model.
ReplyQuestion? modelQuestion(List<ModelLine> lines) => _door.call(1478, (o) => o.list(lines, (v) => _putModelLine(o, v)), (i) => i.maybe(() => _readReplyQuestion(i)));

/// A phone uses only already installed translation packs for a summary.
String? modelTranslation({required String state, required String answer, String? translated}) => _door.call(1479, (o) {
      o.text(state);
      o.text(answer);
      o.maybe(translated, (v) => o.text(v));
    }, (i) => i.maybe(() => i.text()));

/// The stable catalogue, including file names stored by earlier versions.
ModelTable modelTable(String os) => _door.call(1480, (o) => o.text(os), (i) => _readModelTable(i));

/// A missing general choice denotes the original model. An empty choice explicitly selects none.
ModelSelection modelSelected({required List<String> installed, String? general, String? summaries, required bool inference, required bool desktop}) => _door.call(1481, (o) {
      o.list(installed, (v) => o.text(v));
      o.maybe(general, (v) => o.text(v));
      o.maybe(summaries, (v) => o.text(v));
      o.flag(inference);
      o.flag(desktop);
    }, (i) => _readModelSelection(i));

/// A change is applied only once the host has written the choice and, for a download, verified and renamed its file.
ModelChange? modelManage(ModelManagement input) => _door.call(1482, (o) => _putModelManagement(o, input), (i) => i.maybe(() => _readModelChange(i)));

/// Resume an incomplete file. A 416 starts over once. A 200 in reply to a range replaces the old bytes.
ModelTransfer modelTransfer({required int have, int? most, int? status, required int length}) => _door.call(1483, (o) {
      o.i64(have);
      o.maybe(most, (v) => o.i64(v));
      o.maybe(status, (v) => o.i64(v));
      o.i64(length);
    }, (i) => _readModelTransfer(i));

/// A cancelled download keeps its partial file. A wrong digest cannot activate a model.
String modelFinish({required String name, required bool stopped, required String digest}) => _door.call(1484, (o) {
      o.text(name);
      o.flag(stopped);
      o.text(digest);
    }, (i) => i.text());

/// Switching providers cancels work for the affected selection alone.
ModelSwitch modelSwitch({required ModelSelection old, required ModelSelection next, required bool activeSummary, String? loaded, required bool loadedPaced, required bool pace}) => _door.call(1485, (o) {
      _putModelSelection(o, old);
      _putModelSelection(o, next);
      o.flag(activeSummary);
      o.maybe(loaded, (v) => o.text(v));
      o.flag(loadedPaced);
      o.flag(pace);
    }, (i) => _readModelSwitch(i));

/// Parameters for a resident engine on this device.
ModelSettings modelSettings(int processors) => _door.call(1486, (o) => o.i64(processors), (i) => _readModelSettings(i));

/// Recheck the request when it reaches the front of the queue.
ModelJob? modelRun(ModelRun input) => _door.call(1487, (o) => _putModelRun(o, input), (i) => i.maybe(() => _readModelJob(i)));

/// A load failure rests that model for two minutes. A summary failure waits for an explicit retry.
ModelError modelFailure({required String reason, required bool ollama, required bool summary, required bool loaded, required int now}) => _door.call(1488, (o) {
      o.text(reason);
      o.flag(ollama);
      o.flag(summary);
      o.flag(loaded);
      o.i64(now);
    }, (i) => _readModelError(i));

/// The provider that may answer a request on this device.
String localProvider({required String method, required bool inference, required bool ollama, required bool general, required bool summaries, required bool apple, required bool remote, required bool wanted}) => _door.call(1489, (o) {
      o.text(method);
      o.flag(inference);
      o.flag(ollama);
      o.flag(general);
      o.flag(summaries);
      o.flag(apple);
      o.flag(remote);
      o.flag(wanted);
    }, (i) => i.text());

/// At most three suggestions from the on-device model.
List<String>? modelReplies(String answer) => _door.call(1490, (o) => o.text(answer), (i) => i.maybe(() => i.list(() => i.text())));

/// Which devices can answer, and the budget read from this computer's saved setup.
AssistantOptions assistantOptions({required Assistant who, required String settings, required bool enabled, required bool desktop}) => _door.call(1491, (o) {
      o.u8(who.index);
      o.text(settings);
      o.flag(enabled);
      o.flag(desktop);
    }, (i) => _readAssistantOptions(i));

/// The reviewed package, version and digest have to describe this exact image service.
bool pictureReviewed(PictureReview review) => _door.call(1492, (o) => _putPictureReview(o, review), (i) => i.flag());

/// Arrange only the tasks present in this thread view, given oldest first. Indices refer to that list.
TaskArrangement assistantArrange({required List<AssistantTaskItem> items, required String layout, required String filter, required int total, required bool archived}) => _door.call(1493, (o) {
      o.list(items, (v) => _putAssistantTaskItem(o, v));
      o.text(layout);
      o.text(filter);
      o.u32(total);
      o.flag(archived);
    }, (i) => _readTaskArrangement(i));

bool lockValid(String pin) => _door.call(1494, (o) => o.text(pin), (i) => i.flag());

List<int> lockChoices() => _door.call(1495, (o) {}, (i) => i.i64s());

int lockWait({required int fails, required int until, required int now}) => _door.call(1496, (o) {
      o.i64(fails);
      o.i64(until);
      o.i64(now);
    }, (i) => i.i64());

bool lockShowsWords({required String said, required bool here, required bool widget, required int now}) => _door.call(1497, (o) {
      o.text(said);
      o.flag(here);
      o.flag(widget);
      o.i64(now);
    }, (i) => i.flag());

String lockSecret() => _door.call(1498, (o) {}, (i) => i.text());

String lockLink(String secret, String who) => _door.call(1499, (o) {
      o.text(secret);
      o.text(who);
    }, (i) => i.text());

Uint8List lockClientHash(Uint8List challenge) => _door.call(1500, (o) => o.bytes(challenge), (i) => i.bytes());

String vaultId() => _door.call(1520, (o) {}, (i) => i.text());

String? vaultName(String account) => _door.call(1521, (o) => o.text(account), (i) => i.maybe(() => i.text()));

String? vaultPassword(int length, bool digits) => _door.call(1522, (o) {
      o.i64(length);
      o.flag(digits);
    }, (i) => i.maybe(() => i.text()));

int? vaultSlot(String record) => _door.call(1523, (o) => o.text(record), (i) => i.maybe(() => i.u8()));

int vaultMost() => _door.call(1524, (o) {}, (i) => i.u32());

String vaultKind() => _door.call(1525, (o) {}, (i) => i.text());

VaultCard? vaultCard(String text) => _door.call(1526, (o) => o.text(text), (i) => i.maybe(() => _readVaultCard(i)));

String vaultCardText({required String id, required bool once, required int expires}) => _door.call(1527, (o) {
      o.text(id);
      o.flag(once);
      o.i64(expires);
    }, (i) => i.text());

bool vaultActive(int expires, int now) => _door.call(1528, (o) {
      o.i64(expires);
      o.i64(now);
    }, (i) => i.flag());

/// Make a scoped paper and the exact bytes for the person's signer.
AgentIssue? agentIssue({required Uint8List agentKey, required Uint8List personKey, required String name, required String person, required String kind, required String hue, bool? everywhere, required List<String> circles, required List<String> spaces, required int at, int? ends}) => _door.call(1543, (o) {
      o.bytes(agentKey);
      o.bytes(personKey);
      o.text(name);
      o.text(person);
      o.text(kind);
      o.text(hue);
      o.maybe(everywhere, (v) => o.flag(v));
      o.list(circles, (v) => o.text(v));
      o.list(spaces, (v) => o.text(v));
      o.i64(at);
      o.maybe(ends, (v) => o.i64(v));
    }, (i) => i.maybe(() => _readAgentIssue(i)));

String agentHandle(String seed, bool circle) => _door.call(1544, (o) {
      o.text(seed);
      o.flag(circle);
    }, (i) => i.text());

bool agentIsHandle(String text) => _door.call(1545, (o) => o.text(text), (i) => i.flag());

String? agentPaper(String text) => _door.call(1546, (o) => o.text(text), (i) => i.maybe(() => i.text()));

bool agentVerify(String text, int? at) => _door.call(1547, (o) {
      o.text(text);
      o.maybe(at, (v) => o.i64(v));
    }, (i) => i.flag());

bool agentCovers({required String text, required String circle, required String space}) => _door.call(1548, (o) {
      o.text(text);
      o.text(circle);
      o.text(space);
    }, (i) => i.flag());

Uint8List? agentWords({required String text, required String room, required String id, required int at}) => _door.call(1549, (o) {
      o.text(text);
      o.text(room);
      o.text(id);
      o.i64(at);
    }, (i) => i.maybe(() => i.bytes()));

String? agentProof(String text) => _door.call(1550, (o) => o.text(text), (i) => i.maybe(() => i.text()));

bool agentSaid({required String text, required String by, required String circle, required String space, int? at, String? room, String? id, int? now}) => _door.call(1551, (o) {
      o.text(text);
      o.text(by);
      o.text(circle);
      o.text(space);
      o.maybe(at, (v) => o.i64(v));
      o.maybe(room, (v) => o.text(v));
      o.maybe(id, (v) => o.text(v));
      o.maybe(now, (v) => o.i64(v));
    }, (i) => i.flag());

Uint8List? agentRevocationWords({required String agent, required Uint8List key, required int at}) => _door.call(1552, (o) {
      o.text(agent);
      o.bytes(key);
      o.i64(at);
    }, (i) => i.maybe(() => i.bytes()));

bool agentNoticeHolds(String text) => _door.call(1553, (o) => o.text(text), (i) => i.flag());

String agentNewToken() => _door.call(1554, (o) {}, (i) => i.text());

/// Where this paper lets its holder read and write, in the order of the circles and spaces given.
List<List<String>> agentSpaces({required String text, required List<AgentCircle> circles, required int now}) => _door.call(1555, (o) {
      o.text(text);
      o.list(circles, (v) => _putAgentCircle(o, v));
      o.i64(now);
    }, (i) => i.list(() => i.list(() => i.text())));

/// Page after filtering by thread, writer and cursor.
List<String> agentRead({required List<AgentLine> messages, required int most, int? after, required String afterId, required bool ahead, String? thread, String? but}) => _door.call(1556, (o) {
      o.list(messages, (v) => _putAgentLine(o, v));
      o.i64(most);
      o.maybe(after, (v) => o.i64(v));
      o.text(afterId);
      o.flag(ahead);
      o.maybe(thread, (v) => o.text(v));
      o.maybe(but, (v) => o.text(v));
    }, (i) => i.list(() => i.text()));

/// What the holder's key signs to claim a name on the chain, or to let go of it. `name`: its hash in hex, as in all
/// that follow. `nonce`: how many the key signed before, by the chain's own word.
NameWords? nameWords({required bool lettingGo, required String name, required Uint8List key, required int nonce, required int now}) => _door.call(1568, (o) {
      o.flag(lettingGo);
      o.text(name);
      o.bytes(key);
      o.i64(nonce);
      o.i64(now);
    }, (i) => i.maybe(() => _readNameWords(i)));

/// What a circle asks, from `pay` in its record.
PassTerms? passTerms(String pay) => _door.call(1573, (o) => o.text(pay), (i) => i.maybe(() => _readPassTerms(i)));

PassBack? passBack(PassAccount account, int now) => _door.call(1574, (o) {
      _putPassAccount(o, account);
      o.i64(now);
    }, (i) => i.maybe(() => _readPassBack(i)));

/// What the relay says of an account's Stardust on the chain; none where it counts that itself.
OnChain? stardustOnChain(String said) => _door.call(1584, (o) => o.text(said), (i) => i.maybe(() => _readOnChain(i)));

String stardustKept(OnChain it) => _door.call(1585, (o) => _putOnChain(o, it), (i) => i.text());

/// What reaches the one that so much Stardust is for.
int stardustAfterFee(Hold hold, int count) => _door.call(1586, (o) {
      _putHold(o, hold);
      o.i64(count);
    }, (i) => i.i64());

/// What a tip on a message in a space is kept under at the relay.
String tipInSpace(String room, String message) => _door.call(1587, (o) {
      o.text(room);
      o.text(message);
    }, (i) => i.text());

/// The same for a chat of two, whichever of them asks.
String tipInChat({required String one, required String other, required String tip}) => _door.call(1588, (o) {
      o.text(one);
      o.text(other);
      o.text(tip);
    }, (i) => i.text());

List<ChainSeen> moneyChains() => _door.call(1606, (o) {}, (i) => i.list(() => _readChainSeen(i)));

List<CoinSeen> moneyCoins() => _door.call(1607, (o) {}, (i) => i.list(() => _readCoinSeen(i)));

Contracts moneyContracts() => _door.call(1608, (o) {}, (i) => _readContracts(i));

/// An amount in a coin's smallest unit, written out in full.
String coinsSaid(String units, int places) => _door.call(1609, (o) {
      o.text(units);
      o.u32(places);
    }, (i) => i.text());

/// The same with at most `most` places, cut and never rounded up.
String coinsSaidAbout({required String units, required int places, required int most}) => _door.call(1610, (o) {
      o.text(units);
      o.u32(places);
      o.u32(most);
    }, (i) => i.text());

String? coinsTyped(String typed, int places) => _door.call(1611, (o) {
      o.text(typed);
      o.u32(places);
    }, (i) => i.maybe(() => i.text()));

/// What was typed as an amount of a coin. `held`: what the wallet has of it, where that is known.
Typed paymentAmount({required String coin, required String typed, String? held}) => _door.call(1612, (o) {
      o.text(coin);
      o.text(typed);
      o.maybe(held, (v) => o.text(v));
    }, (i) => _readTyped(i));

/// What was typed as whom to pay. `from`: the address that pays.
Typed paymentTarget({required String coin, required String typed, required String from}) => _door.call(1613, (o) {
      o.text(coin);
      o.text(typed);
      o.text(from);
    }, (i) => _readTyped(i));

/// An address that can be paid, with its checksum.
String? walletAddress(String typed) => _door.call(1614, (o) => o.text(typed), (i) => i.maybe(() => i.text()));

/// Whether a message may be a card, by how it begins.
bool likeCard(String words) => _door.call(1615, (o) => o.text(words), (i) => i.flag());

/// A card as one line of a list shows it.
String cardLine(String words) => _door.call(1616, (o) => o.text(words), (i) => i.text());

String cardNote(String note) => _door.call(1617, (o) => o.text(note), (i) => i.text());

CardSeen? readCard(String words) => _door.call(1618, (o) => o.text(words), (i) => i.maybe(() => _readCardSeen(i)));

/// The message that a card is sent as; none where something of it is no good.
String? writeCard(CardSeen card) => _door.call(1619, (o) => _putCardSeen(o, card), (i) => i.maybe(() => i.text()));

/// Whether a payment is for a request: by its id, and just what was asked for.
bool paysRequest(String request, String payment) => _door.call(1620, (o) {
      o.text(request);
      o.text(payment);
    }, (i) => i.flag());

/// How the names begin that what goes and comes is kept under, of the account's own room too. Whatever is kept under such
/// a name is told before the network begins.
List<String> netNames() => _door.call(1642, (o) {}, (i) => i.list(() => i.text()));

/// That in words to show.
String notSentWords(NotSent why) => _door.call(1662, (o) => o.u8(why.index), (i) => i.text());

/// Node identity used by each transport, including an in-memory one.
String? directNodeId(Uint8List secret) => _door.call(1663, (o) => o.bytes(secret), (i) => i.maybe(() => i.text()));

Uint8List? deviceCardWords({required String account, required String device, required String node, required int made, required int until}) => _door.call(1664, (o) {
      o.text(account);
      o.text(device);
      o.text(node);
      o.i64(made);
      o.i64(until);
    }, (i) => i.maybe(() => i.bytes()));

String? deviceCardRead({required String raw, required int now, required bool known}) => _door.call(1665, (o) {
      o.text(raw);
      o.i64(now);
      o.flag(known);
    }, (i) => i.maybe(() => i.text()));

/// The files outside backups named by the ledger's index.
List<String> ledgerFiles(String index) => _door.call(1682, (o) => o.text(index), (i) => i.list(() => i.text()));

/// Direct and LAN have their own choices. Hiding the address leaves the choice of Direct intact.
NetworkChoices networkChoices({required List<Kept> kept, required String home, required bool directByDefault, required bool hidden}) => _door.call(1687, (o) {
      o.list(kept, (v) => _putKept(o, v));
      o.text(home);
      o.flag(directByDefault);
      o.flag(hidden);
    }, (i) => _readNetworkChoices(i));

bool formerHub(String url) => _door.call(1688, (o) => o.text(url), (i) => i.flag());

bool networkOnline(String mode, bool away) => _door.call(1689, (o) {
      o.text(mode);
      o.flag(away);
    }, (i) => i.flag());

bool networkCallDirect({required bool chosen, required bool helpersOnly, required bool friend}) => _door.call(1690, (o) {
      o.flag(chosen);
      o.flag(helpersOnly);
      o.flag(friend);
    }, (i) => i.flag());

bool networkPostQuantum(String kept) => _door.call(1691, (o) => o.text(kept), (i) => i.flag());

/// A phone number the data text route can reach.
bool smsNumber(String address) => _door.call(1692, (o) => o.text(address), (i) => i.flag());

/// Which route choice changes, and what to put there.
Kept networkSetRoute({required String id, required bool on, required List<String> disabled}) => _door.call(1693, (o) {
      o.text(id);
      o.flag(on);
      o.list(disabled, (v) => o.text(v));
    }, (i) => _readKept(i));

String? networkPass(String kept, String url) => _door.call(1694, (o) {
      o.text(kept);
      o.text(url);
    }, (i) => i.maybe(() => i.text()));

String networkPassText(String url, String pass) => _door.call(1695, (o) {
      o.text(url);
      o.text(pass);
    }, (i) => i.text());

/// Whether a circle's relays may still be gone over one to the other, as its grants are now.
bool circleHopHolds(CircleHop hop, CirclesReach now) => _door.call(1709, (o) {
      _putCircleHop(o, hop);
      _putCirclesReach(o, now);
    }, (i) => i.flag());

/// The host that a sign-in at this address is bound to.
String linkHost(String url) => _door.call(1727, (o) => o.text(url), (i) => i.text());

/// A USB board never replaces a chosen board elsewhere.
RadioPlug radioPlug({required String kept, required bool hasRoute, required bool up}) => _door.call(1757, (o) {
      o.text(kept);
      o.flag(hasRoute);
      o.flag(up);
    }, (i) => RadioPlug.values[i.u8()]);

String radioName(int node) => _door.call(1758, (o) => o.u32(node), (i) => i.text());

/// Newest conversations first, with a group placed by the last of its members to send or hear.
RecentRoutes recentRoutes(List<RouteUsed> used, List<RecentGroup> groups) => _door.call(1780, (o) {
      o.list(used, (v) => _putRouteUsed(o, v));
      o.list(groups, (v) => _putRecentGroup(o, v));
    }, (i) => _readRecentRoutes(i));

/// The bytes a hosting claim is sent and authenticated with.
RewardClaim rewardClaim({required String hub, required String path, required int now, required int last}) => _door.call(1781, (o) {
      o.text(hub);
      o.text(path);
      o.i64(now);
      o.i64(last);
    }, (i) => _readRewardClaim(i));

RewardList rewardList(int status, Uint8List body) => _door.call(1782, (o) {
      o.u32(status);
      o.bytes(body);
    }, (i) => _readRewardList(i));

/// Read the device's choices before a connection can be made.
TunnelChoices tunnelChoices({required String way, required String hop, required String hops, required String onions}) => _door.call(1783, (o) {
      o.text(way);
      o.text(hop);
      o.text(hops);
      o.text(onions);
    }, (i) => _readTunnelChoices(i));

bool tunnelLocal(String host) => _door.call(1784, (o) => o.text(host), (i) => i.flag());

/// A hop must be different from the relay it dials. Check this before contacting it.
HopChoice tunnelHop(String typed, String relay) => _door.call(1785, (o) {
      o.text(typed);
      o.text(relay);
    }, (i) => _readHopChoice(i));

/// Where the hop says it can take a connection.
List<String>? tunnelDestinations(String body) => _door.call(1786, (o) => o.text(body), (i) => i.maybe(() => i.list(() => i.text())));

TunnelNo? tunnelCheck({required TunnelWay way, required bool tor, required String relay, List<String>? destinations}) => _door.call(1787, (o) {
      o.u8(way.index);
      o.flag(tor);
      o.text(relay);
      o.maybe(destinations, (v) => o.list(v, (v) => o.text(v)));
    }, (i) => i.maybe(() => TunnelNo.values[i.u8()]));

int tunnelPort(String scheme, int port) => _door.call(1788, (o) {
      o.text(scheme);
      o.u32(port);
    }, (i) => i.u32());

DialPlan tunnelDial({required Exits exits, required String host, required String scheme, required int port, required int direct}) => _door.call(1789, (o) {
      _putExits(o, exits);
      o.text(host);
      o.text(scheme);
      o.u32(port);
      o.i64(direct);
    }, (i) => _readDialPlan(i));

OnionName? tunnelLearn(String host, String onion) => _door.call(1790, (o) {
      o.text(host);
      o.text(onion);
    }, (i) => i.maybe(() => _readOnionName(i)));

/// The order on the network page, including Direct while it is stopped.
List<String> routeOrder({required List<String> routes, required List<String> order, required bool direct}) => _door.call(1791, (o) {
      o.list(routes, (v) => o.text(v));
      o.list(order, (v) => o.text(v));
      o.flag(direct);
    }, (i) => i.list(() => i.text()));

List<RouteSummary> routeSummary({required bool on, required bool anyone, required List<RouteStatus> routes}) => _door.call(1792, (o) {
      o.flag(on);
      o.flag(anyone);
      o.list(routes, (v) => _putRouteStatus(o, v));
    }, (i) => i.list(() => _readRouteSummary(i)));

bool vpnKey(String key) => _door.call(1797, (o) => o.text(key), (i) => i.flag());

String vpnWalletWords({required String wallet, required String node, required String device, required String hubId, required String nonce}) => _door.call(1798, (o) {
      o.text(wallet);
      o.text(node);
      o.text(device);
      o.text(hubId);
      o.text(nonce);
    }, (i) => i.text());

Uint8List vpnAppWords({required String path, required int time, required String sha}) => _door.call(1799, (o) {
      o.text(path);
      o.i64(time);
      o.text(sha);
    }, (i) => i.bytes());

/// What the person typed, or a link that was shared, as a relay's address; empty for nothing, none for what is no
/// address.
String? relayTidy(String typed) => _door.call(1812, (o) => o.text(typed), (i) => i.maybe(() => i.text()));

/// A hub's address in the one way it is kept and compared.
String? relayCanonical(String address) => _door.call(1813, (o) => o.text(address), (i) => i.maybe(() => i.text()));

/// Whether it can be the relay in `maya@relay.example.com`.
bool relayIsHost(String host) => _door.call(1814, (o) => o.text(host), (i) => i.flag());

/// The relay in someone's app that this is the address of.
Hosted? relayHosted(String address) => _door.call(1815, (o) => o.text(address), (i) => i.maybe(() => _readHosted(i)));

String relayWritten(Hosted relay) => _door.call(1816, (o) => _putHosted(o, relay), (i) => i.text());

bool relayIsHosted(String address) => _door.call(1817, (o) => o.text(address), (i) => i.flag());

/// The hub of a relay on the network one is on.
String relayLocalHub(String address, int port) => _door.call(1818, (o) {
      o.text(address);
      o.u16(port);
    }, (i) => i.text());

/// The link that hands over a relay's address, and the address such a link hands over.
String relayLinkTo(String address) => _door.call(1819, (o) => o.text(address), (i) => i.text());

String? relayInLink(String link) => _door.call(1820, (o) => o.text(link), (i) => i.maybe(() => i.text()));

List<OfficialIs> relaysOfficial() => _door.call(1821, (o) {}, (i) => i.list(() => _readOfficialIs(i)));

/// The code of the one of Uplink's own relays that is at this address, under any of its names.
String? relayOfficial(String address) => _door.call(1822, (o) => o.text(address), (i) => i.maybe(() => i.text()));

/// Whether it is the first of them.
bool relayIsHome(String address) => _door.call(1823, (o) => o.text(address), (i) => i.flag());

/// The host that a link or a username made on this relay names. None for Uplink's own, which goes without saying.
String? relayForLinks(String address) => _door.call(1824, (o) => o.text(address), (i) => i.maybe(() => i.text()));

/// How far the first of Uplink's relays is from another, by what that says at `/mesh`; none where they have no link.
int? relayOnward(String mesh) => _door.call(1825, (o) => o.text(mesh), (i) => i.maybe(() => i.i64()));

/// The least version a feed asks everyone for. None for one it does not offer itself, or that is no version.
String? versionRequired(String least, String offered) => _door.call(1826, (o) {
      o.text(least);
      o.text(offered);
    }, (i) => i.maybe(() => i.text()));

bool versionBehind(String installed, String least) => _door.call(1827, (o) {
      o.text(installed);
      o.text(least);
    }, (i) => i.flag());

/// The address that an account's record names for the relay in use.
String? relayHere(RelayInUse here) => _door.call(1828, (o) => _putRelayInUse(o, here), (i) => i.maybe(() => i.text()));

/// Whether the host after a username's `@` is the relay in use, or one with the same usernames, as Uplink's all have.
bool relayHostIsHere(RelayInUse here, String host) => _door.call(1829, (o) {
      _putRelayInUse(o, here);
      o.text(host);
    }, (i) => i.flag());

/// Which of some friends are shown, by their places among them: of those under one username, the newest.
List<int> friendsShown(List<NamedSince> all) => _door.call(1830, (o) => o.list(all, (v) => _putNamedSince(o, v)), (i) => i.u32s());

/// The record this is, as JSON, where it is signed and good at `now`: of the account `whose` and with this key in
/// base64, where they are known.
HomeIs? homeCheck({required String json, required int now, String? whose, String? key}) => _door.call(1862, (o) {
      o.text(json);
      o.i64(now);
      o.maybe(whose, (v) => o.text(v));
      o.maybe(key, (v) => o.text(v));
    }, (i) => i.maybe(() => _readHomeIs(i)));

/// Whether the first of two records of an account is believed, and not the other.
bool homeIsNewer(String one, String other) => _door.call(1863, (o) {
      o.text(one);
      o.text(other);
    }, (i) => i.flag());

/// The move this is, as JSON, where both keys signed it: from the account `old`, where that is known.
MoveIs? moveCheck({required String json, required int now, String? old}) => _door.call(1864, (o) {
      o.text(json);
      o.i64(now);
      o.maybe(old, (v) => o.text(v));
    }, (i) => i.maybe(() => _readMoveIs(i)));

/// What the old key signs for a move to the new one; or with its signature, what the new key signs. None for what no
/// move can say.
Uint8List? moveToSign({required Uint8List old, required Uint8List to, required String device, required int at, Uint8List? signed}) => _door.call(1865, (o) {
      o.bytes(old);
      o.bytes(to);
      o.text(device);
      o.i64(at);
      o.maybe(signed, (v) => o.bytes(v));
    }, (i) => i.maybe(() => i.bytes()));

/// The move with both signatures.
MoveIs? moveSigned({required Uint8List old, required Uint8List to, required String device, required int at, required Uint8List byOld, required Uint8List byTo}) => _door.call(1866, (o) {
      o.bytes(old);
      o.bytes(to);
      o.text(device);
      o.i64(at);
      o.bytes(byOld);
      o.bytes(byTo);
    }, (i) => i.maybe(() => _readMoveIs(i)));

/// What a link says that adds someone. None for any other text.
AddLink? addLinkRead(String text) => _door.call(1867, (o) => o.text(text), (i) => i.maybe(() => _readAddLink(i)));

/// The link that adds the account `id` by its `username`. The relay it is on is said only with the account, which holds
/// what that relay answers to it.
String addLink({required String username, String? id, String? relay, String? referral}) => _door.call(1868, (o) {
      o.text(username);
      o.maybe(id, (v) => o.text(v));
      o.maybe(relay, (v) => o.text(v));
      o.maybe(referral, (v) => o.text(v));
    }, (i) => i.text());

/// Whether it can be a username.
bool usernameFits(String typed) => _door.call(1869, (o) => o.text(typed), (i) => i.flag());

Username usernameSplit(String typed) => _door.call(1870, (o) => o.text(typed), (i) => _readUsername(i));

/// The sixty digits two accounts share, by their names and keys. None where one is no key.
String? safetyNumber({required String myId, required String myKey, required String theirId, required String theirKey}) => _door.call(1871, (o) {
      o.text(myId);
      o.text(myKey);
      o.text(theirId);
      o.text(theirKey);
    }, (i) => i.maybe(() => i.text()));

/// What the code on the other's screen carries.
String safetyCode(String digits) => _door.call(1872, (o) => o.text(digits), (i) => i.text());

Scanned safetyCompare(String scanned, String digits) => _door.call(1873, (o) {
      o.text(scanned);
      o.text(digits);
    }, (i) => Scanned.values[i.u8()]);

/// Whether a friend was compared under the key held for them now. `kept` is every friend who was.
bool safetyWasCompared({required String kept, required String id, required String key}) => _door.call(1874, (o) {
      o.text(kept);
      o.text(id);
      o.text(key);
    }, (i) => i.flag());

/// The friends who were compared, with this one under `key`, or without them.
String safetyMark({required String kept, required String id, String? key}) => _door.call(1875, (o) {
      o.text(kept);
      o.text(id);
      o.maybe(key, (v) => o.text(v));
    }, (i) => i.text());

/// The 33 bytes of an account's key, in base64 or in hex.
Uint8List? accountKey(String key) => _door.call(1876, (o) => o.text(key), (i) => i.maybe(() => i.bytes()));

/// The files that some words from a friend are the card of. None for any other words.
FilesSent? filesSentRead(String words) => _door.call(1877, (o) => o.text(words), (i) => i.maybe(() => _readFilesSent(i)));

/// The files of a card that came without its words, as JSON.
FilesSent? filesSentOf(String card) => _door.call(1878, (o) => o.text(card), (i) => i.maybe(() => _readFilesSent(i)));

/// The card of some files, the JSON of `s`, their seed, and `a`, a list of them. None where they are too many.
Card? filesSentCard(String card) => _door.call(1879, (o) => o.text(card), (i) => i.maybe(() => _readCard(i)));

/// What a list shows of a message: a card's line, or the message as it is.
String filesSentPreview(String words) => _door.call(1880, (o) => o.text(words), (i) => i.text());

/// How many bytes the small picture of each may have where so many files go together.
int filesSentPictureRoom(int files) => _door.call(1881, (o) => o.u32(files), (i) => i.u32());

/// The seed of the space an account keeps the files it sends friends in, from the key its devices share.
String filesSentSeed(Uint8List sharedKey) => _door.call(1882, (o) => o.bytes(sharedKey), (i) => i.text());

/// How this file is shown, and the type to give it when sent.
FileType fileType({required String name, required String mime, required bool heic}) => _door.call(1883, (o) {
      o.text(name);
      o.text(mime);
      o.flag(heic);
    }, (i) => _readFileType(i));

/// An ending the system treats as a program.
String? programEnding(String name) => _door.call(1884, (o) => o.text(name), (i) => i.maybe(() => i.text()));

/// The ending it may be kept under.
String keptEnding(String name) => _door.call(1885, (o) => o.text(name), (i) => i.text());

/// Whether the system knows the kind by the name alone.
bool knownEnding(String name) => _door.call(1886, (o) => o.text(name), (i) => i.flag());

/// Whether opening these bytes would start a program.
bool startsAsProgram(Uint8List head, bool known) => _door.call(1887, (o) {
      o.bytes(head);
      o.flag(known);
    }, (i) => i.flag());

/// What may be offered through Drop or Share Location.
bool dropFits(String body, bool location) => _door.call(1888, (o) {
      o.text(body);
      o.flag(location);
    }, (i) => i.flag());

/// The seed an account's devices share for their files.
String ownFilesSeed(Uint8List shared) => _door.call(1889, (o) => o.bytes(shared), (i) => i.text());

/// The signer used by all devices for their own files.
Uint8List? ownFilesKey(String seed) => _door.call(1890, (o) => o.text(seed), (i) => i.maybe(() => i.bytes()));

/// Explain a folder move from the rows already on screen.
FileDenial? folderDenial({required List<String> folders, required List<FileAuthor> files, String? id, String? roster, required String me, required String from, String? to}) => _door.call(1899, (o) {
      o.list(folders, (v) => o.text(v));
      o.list(files, (v) => _putFileAuthor(o, v));
      o.maybe(id, (v) => o.text(v));
      o.maybe(roster, (v) => o.text(v));
      o.text(me);
      o.text(from);
      o.maybe(to, (v) => o.text(v));
    }, (i) => i.maybe(() => FileDenial.values[i.u8()]));

/// The same requests for a single operation as for a transfer or a reading.
FileRequest filesEnsure({required String owner, String? roster, String? circle}) => _door.call(1900, (o) {
      o.text(owner);
      o.maybe(roster, (v) => o.text(v));
      o.maybe(circle, (v) => o.text(v));
    }, (i) => _readFileRequest(i));

FileRequest filesInfo() => _door.call(1901, (o) {}, (i) => _readFileRequest(i));

FileRequest filesLog(int after) => _door.call(1902, (o) => o.i64(after), (i) => _readFileRequest(i));

FileRequest filesAppend(Uint8List sealed, int? after) => _door.call(1903, (o) {
      o.bytes(sealed);
      o.maybe(after, (v) => o.i64(v));
    }, (i) => _readFileRequest(i));

FileRequest filesReserve(int size) => _door.call(1904, (o) => o.i64(size), (i) => _readFileRequest(i));

FileRequest filesState(String blob) => _door.call(1905, (o) => o.text(blob), (i) => _readFileRequest(i));

FileRequest filesPiece({required String blob, required int offset, required int length}) => _door.call(1906, (o) {
      o.text(blob);
      o.i64(offset);
      o.i64(length);
    }, (i) => _readFileRequest(i));

FileRequest filesFinish(String blob) => _door.call(1907, (o) => o.text(blob), (i) => _readFileRequest(i));

FileRequest filesRemove(String blob, String? roster) => _door.call(1908, (o) {
      o.text(blob);
      o.maybe(roster, (v) => o.text(v));
    }, (i) => _readFileRequest(i));

FileRange filesRange({required String blob, required int start, int? end}) => _door.call(1909, (o) {
      o.text(blob);
      o.i64(start);
      o.maybe(end, (v) => o.i64(v));
    }, (i) => _readFileRange(i));

int fileTailFrom() => _door.call(1910, (o) {}, (i) => i.i64());

/// Read the two files together before there is a signer or a connection.
FileRead? filesLoad({required String whole, String? tail, required String room, required String owner, String? id, String? roster}) => _door.call(1911, (o) {
      o.text(whole);
      o.maybe(tail, (v) => o.text(v));
      o.text(room);
      o.text(owner);
      o.maybe(id, (v) => o.text(v));
      o.maybe(roster, (v) => o.text(v));
    }, (i) => i.maybe(() => _readFileRead(i)));

/// Show the same entries under a changed roster, including when offline.
FileChanges? filesReplay({required List<String> entries, required String owner, String? id, String? roster, int? strict}) => _door.call(1912, (o) {
      o.list(entries, (v) => o.text(v));
      o.text(owner);
      o.maybe(id, (v) => o.text(v));
      o.maybe(roster, (v) => o.text(v));
      o.maybe(strict, (v) => o.i64(v));
    }, (i) => i.maybe(() => _readFileChanges(i)));

/// Replace the whole after a failed append, including any lines still on their way.
String? filesRepair(String held, int mark) => _door.call(1913, (o) {
      o.text(held);
      o.i64(mark);
    }, (i) => i.maybe(() => i.text()));

/// Check the device's roster or a roster that came in the log against the room owner.
bool filesTrusted(String roster, String owner) => _door.call(1914, (o) {
      o.text(roster);
      o.text(owner);
    }, (i) => i.flag());

bool filesFollows({required String roster, String? last, String? held}) => _door.call(1915, (o) {
      o.text(roster);
      o.maybe(last, (v) => o.text(v));
      o.maybe(held, (v) => o.text(v));
    }, (i) => i.flag());

bool filesPermits({String? roster, String? id, required String by, String? adder}) => _door.call(1916, (o) {
      o.maybe(roster, (v) => o.text(v));
      o.maybe(id, (v) => o.text(v));
      o.text(by);
      o.maybe(adder, (v) => o.text(v));
    }, (i) => i.flag());

/// Words for the holder of the device key.
FileOpWords fileOpWords({required String entry, required String room, required int after, required String hash, required int revision, required Uint8List key}) => _door.call(1917, (o) {
      o.text(entry);
      o.text(room);
      o.i64(after);
      o.text(hash);
      o.i64(revision);
      o.bytes(key);
    }, (i) => _readFileOpWords(i));

FileBelief fileBelief(String room, FileOpCheck entry) => _door.call(1918, (o) {
      o.text(room);
      _putFileOpCheck(o, entry);
    }, (i) => _readFileBelief(i));

String fileCleanName(String name) => _door.call(1919, (o) => o.text(name), (i) => i.text());

String? fileCleanFolder(String path) => _door.call(1920, (o) => o.text(path), (i) => i.maybe(() => i.text()));

Future<List<FileBelief>> fileBeliefs(String room, List<FileOpCheck> entries) => _door.ask(1921, (o) {
      o.text(room);
      o.list(entries, (v) => _putFileOpCheck(o, v));
    }, (i) => i.list(() => _readFileBelief(i)));

/// What the browser can read whole into the tab for a preview.
bool filesPreview({required String name, required String mime, required int size}) => _door.call(1931, (o) {
      o.text(name);
      o.text(mime);
      o.i64(size);
    }, (i) => i.flag());

/// What must stay in the app instead of being handed to a system opener.
bool filesRuns({required String path, String? name, String? real, required Uint8List head}) => _door.call(1932, (o) {
      o.text(path);
      o.maybe(name, (v) => o.text(v));
      o.maybe(real, (v) => o.text(v));
      o.bytes(head);
    }, (i) => i.flag());

/// The files that can be drawn before their download mark has been written.
bool filesDrawn(String path) => _door.call(1933, (o) => o.text(path), (i) => i.flag());

/// Follow the open folder when an ancestor moves.
String? filesFollow({String? here, required String from, String? to}) => _door.call(1934, (o) {
      o.maybe(here, (v) => o.text(v));
      o.text(from);
      o.maybe(to, (v) => o.text(v));
    }, (i) => i.maybe(() => i.text()));

/// One attachment plan before the first local copy or upload.
FilesPicks filesPicks({required List<String> paths, required List<int> sizes, required bool windows, required bool assistant, required bool drop}) => _door.call(1935, (o) {
      o.list(paths, (v) => o.text(v));
      o.i64s(sizes);
      o.flag(windows);
      o.flag(assistant);
      o.flag(drop);
    }, (i) => _readFilesPicks(i));

/// Recheck the account and destination after a picker or a transfer returns.
bool filesSameTarget({String? sender, String? recipient, String? nowSender, String? nowRecipient}) => _door.call(1936, (o) {
      o.maybe(sender, (v) => o.text(v));
      o.maybe(recipient, (v) => o.text(v));
      o.maybe(nowSender, (v) => o.text(v));
      o.maybe(nowRecipient, (v) => o.text(v));
    }, (i) => i.flag());

/// A selected folder after the device has resolved links and dots.
String? filesFolderProblem({required String path, String? home, required List<String> own, required List<String> others, required bool folds}) => _door.call(1937, (o) {
      o.text(path);
      o.maybe(home, (v) => o.text(v));
      o.list(own, (v) => o.text(v));
      o.list(others, (v) => o.text(v));
      o.flag(folds);
    }, (i) => i.maybe(() => i.text()));

/// Whether an entry counts when walking a folder. None means to include it.
String? filesWalk({required String name, required int deep, required bool link, int? modified, required int now}) => _door.call(1938, (o) {
      o.text(name);
      o.u32(deep);
      o.flag(link);
      o.maybe(modified, (v) => o.i64(v));
      o.i64(now);
    }, (i) => i.maybe(() => i.text()));

/// A place the recipient can read. An area is rounded before a packet can be made.
String? dropPlace({required double lat, required double lon, required bool area}) => _door.call(1939, (o) {
      o.f64(lat);
      o.f64(lon);
      o.flag(area);
    }, (i) => i.maybe(() => i.text()));

/// The map can fetch only tiles at this address, with a fresh permission.
String? dropTile({required String url, required String method, required bool allowed}) => _door.call(1940, (o) {
      o.text(url);
      o.text(method);
      o.flag(allowed);
    }, (i) => i.maybe(() => i.text()));

/// A map tile stays a week. Old tiles are looked for twice a day.
String dropTileDue({required int now, int? modified, int? lastSweep}) => _door.call(1941, (o) {
      o.i64(now);
      o.maybe(modified, (v) => o.i64(v));
      o.maybe(lastSweep, (v) => o.i64(v));
    }, (i) => i.text());

/// Both ends check again when a device call comes back.
bool dropAllowed({required bool own, required bool location, required bool signedIn, required bool verified, required bool hasKey}) => _door.call(1942, (o) {
      o.flag(own);
      o.flag(location);
      o.flag(signedIn);
      o.flag(verified);
      o.flag(hasKey);
    }, (i) => i.flag());

/// Friends by name, or spaces in circle order. Equal names remain in their original order.
List<String> filesTargets(List<FilesDestination> targets, bool friends) => _door.call(1943, (o) {
      o.list(targets, (v) => _putFilesDestination(o, v));
      o.flag(friends);
    }, (i) => i.list(() => i.text()));

/// A folder before a connection is available. Apply the same roster and strict boundary as live files.
Future<FilesPage?> filesOfflinePage(FilesHeld held, FilesLook look) => _door.ask(1944, (o) {
      _putFilesHeld(o, held);
      _putFilesLook(o, look);
    }, (i) => i.maybe(() => _readFilesPage(i)));

/// The same choices for the log kept on disk.
Future<FilesMenu?> filesOfflineMenu({required FilesHeld held, required String target, required bool isFolder, required FilesDevice device}) => _door.ask(1945, (o) {
      _putFilesHeld(o, held);
      o.text(target);
      o.flag(isFolder);
      _putFilesDevice(o, device);
    }, (i) => i.maybe(() => _readFilesMenu(i)));

/// The paths eligible for inspection, once per entry. Inspect both stream siblings together.
List<String> filesCacheNames(List<String> names, bool streamsOnly) => _door.call(1961, (o) {
      o.list(names, (v) => o.text(v));
      o.flag(streamsOnly);
    }, (i) => i.list(() => i.text()));

/// A broken policy must be reported, never replaced with a smaller one.
FilesLimits? filesCacheRead(String text) => _door.call(1962, (o) => o.text(text), (i) => i.maybe(() => _readFilesLimits(i)));

/// Encode the two choices in the order kept since version one.
String? filesCacheWrite(FilesLimits limits) => _door.call(1963, (o) => _putFilesLimits(o, limits), (i) => i.maybe(() => i.text()));

/// Tightening either bound calls for a sweep immediately after the new policy is durable.
bool filesCacheTighter(FilesLimits current, FilesLimits next) => _door.call(1964, (o) {
      _putFilesLimits(o, current);
      _putFilesLimits(o, next);
    }, (i) => i.flag());

/// A candidate's turn. The host passes live byte counts, including failed removals and replacements.
bool filesCacheRemove({required bool stream, required int parts, required int modified, bool? clear, int? cutoff, int? limit, required int total}) => _door.call(1965, (o) {
      o.flag(stream);
      o.u32(parts);
      o.i64(modified);
      o.maybe(clear, (v) => o.flag(v));
      o.maybe(cutoff, (v) => o.i64(v));
      o.maybe(limit, (v) => o.i64(v));
      o.i64(total);
    }, (i) => i.flag());

/// Indices in deletion order. A stream's modified time is the later of its parts' times.
Future<List<int>> filesCacheOrder(List<FilesCacheEntry> entries, bool? clear) => _door.ask(1966, (o) {
      o.list(entries, (v) => _putFilesCacheEntry(o, v));
      o.maybe(clear, (v) => o.flag(v));
    }, (i) => i.u32s());

List<UploadRecord> uploadsRead(String text) => _door.call(1967, (o) => o.text(text), (i) => i.list(() => _readUploadRecord(i)));

/// Rewrite a queue after signing out before the first upload starts.
String uploadsKeep(List<UploadRecord> records) => _door.call(1968, (o) => o.list(records, (v) => _putUploadRecord(o, v)), (i) => i.text());

/// Parallel reads for this device and its connection.
int fileReaders(bool call, int cores) => _door.call(1981, (o) {
      o.flag(call);
      o.u32(cores);
    }, (i) => i.u32());

/// Inspect the entries a pass would resume with, without starting a pass.
String folderEntries(String? record, Uint8List? journal) => _door.call(1989, (o) {
      o.maybe(record, (v) => o.text(v));
      o.maybe(journal, (v) => o.bytes(v));
    }, (i) => i.text());

/// A folder's kept name is tied to the room and the full local path.
String folderRecord(String room, String root) => _door.call(1990, (o) {
      o.text(room);
      o.text(root);
    }, (i) => i.text());

/// The bytes to give the device that signs a file or link request.
Uint8List fileWords({required String method, required String path, required int time, required String sha}) => _door.call(1995, (o) {
      o.text(method);
      o.text(path);
      o.i64(time);
      o.text(sha);
    }, (i) => i.bytes());

/// A link to the viewer. The key never goes to the relay.
String dealUrl({required String id, required Uint8List key, required String host}) => _door.call(1996, (o) {
      o.text(id);
      o.bytes(key);
      o.text(host);
    }, (i) => i.text());

/// Make the sealed request for a new link, omitting the file descriptions outside it.
FileRequest? dealMake({required String room, required Uint8List key, required int end, required LinkDetails details}) => _door.call(1997, (o) {
      o.text(room);
      o.bytes(key);
      o.i64(end);
      _putLinkDetails(o, details);
    }, (i) => i.maybe(() => _readFileRequest(i)));

FileRequest dealList() => _door.call(1998, (o) {}, (i) => _readFileRequest(i));

FileRequest dealLooks(String id) => _door.call(1999, (o) => o.text(id), (i) => _readFileRequest(i));

FileRequest dealChange({required String id, bool? on, int? end}) => _door.call(2000, (o) {
      o.text(id);
      o.maybe(on, (v) => o.flag(v));
      o.maybe(end, (v) => o.i64(v));
    }, (i) => _readFileRequest(i));

FileRequest dealRemove(String id) => _door.call(2001, (o) => o.text(id), (i) => _readFileRequest(i));

LinkVisit? dealVisit(String record, Uint8List key) => _door.call(2002, (o) {
      o.text(record);
      o.bytes(key);
    }, (i) => i.maybe(() => _readLinkVisit(i)));

/// Only the descriptions the device has a key for.
Future<List<SharedLink>> dealLinks(String answer, String keys) => _door.ask(2003, (o) {
      o.text(answer);
      o.text(keys);
    }, (i) => i.list(() => _readSharedLink(i)));

Future<List<LinkVisit>> dealViews(String answer, Uint8List key) => _door.ask(2004, (o) {
      o.text(answer);
      o.bytes(key);
    }, (i) => i.list(() => _readLinkVisit(i)));

/// Whether the wallet signed the words put to it.
bool packSigned({required String key, required String words, required String signature}) => _door.call(2005, (o) {
      o.text(key);
      o.text(words);
      o.text(signature);
    }, (i) => i.flag());

/// A package and its approval outside the registry.
bool packApproved({required String approval, required String id, required String version, required String sha256, required List<String> keys, required List<String> retired}) => _door.call(2006, (o) {
      o.text(approval);
      o.text(id);
      o.text(version);
      o.text(sha256);
      o.list(keys, (v) => o.text(v));
      o.list(retired, (v) => o.text(v));
    }, (i) => i.flag());

/// An individual withdrawal.
bool packWithdrawn(String revocation, List<String> keys) => _door.call(2007, (o) {
      o.text(revocation);
      o.list(keys, (v) => o.text(v));
    }, (i) => i.flag());

/// Who may review packages, as the contract answered.
List<String>? packTeam(String answer) => _door.call(2008, (o) => o.text(answer), (i) => i.maybe(() => i.list(() => i.text())));

/// What a reviewer signs for one visit to the queue.
String packVisit(String key, int at) => _door.call(2009, (o) {
      o.text(key);
      o.i64(at);
    }, (i) => i.text());

/// What a reviewer signs to approve one package.
String packApprove({required String id, required String version, required String sha256}) => _door.call(2010, (o) {
      o.text(id);
      o.text(version);
      o.text(sha256);
    }, (i) => i.text());

/// What a reviewer signs to withdraw one package.
String packRevoke({required String id, required String sha256, required int at, required String why}) => _door.call(2011, (o) {
      o.text(id);
      o.text(sha256);
      o.i64(at);
      o.text(why);
    }, (i) => i.text());

/// A development copy's id, even where its rules have errors.
String? packId(Uint8List bytes) => _door.call(2012, (o) => o.bytes(bytes), (i) => i.maybe(() => i.text()));

/// Check a file or the bytes a reviewer received. Only valid packs can be signed.
AuthorCheck authorCheck({required Uint8List bytes, required String app, required bool submission}) => _door.call(2024, (o) {
      o.bytes(bytes);
      o.text(app);
      o.flag(submission);
    }, (i) => _readAuthorCheck(i));

AuthorVersion authorVersion({required String value, String? current, required bool approved}) => _door.call(2025, (o) {
      o.text(value);
      o.maybe(current, (v) => o.text(v));
      o.flag(approved);
    }, (i) => _readAuthorVersion(i));

/// Take edits from a saved draft only for the same plugin. The rest comes from its new file.
AuthorDraft? authorOpen({required String base, String? draft, String? current, String? start, AuthorEarlier? from, required List<AuthorEarlier> earlier}) => _door.call(2026, (o) {
      o.text(base);
      o.maybe(draft, (v) => o.text(v));
      o.maybe(current, (v) => o.text(v));
      o.maybe(start, (v) => o.text(v));
      o.maybe(from, (v) => _putAuthorEarlier(o, v));
      o.list(earlier, (v) => _putAuthorEarlier(o, v));
    }, (i) => i.maybe(() => _readAuthorDraft(i)));

AuthorForm? authorForm({required String base, required String fields, String? user, required List<String> shots, required String app, String? current, required bool available}) => _door.call(2027, (o) {
      o.text(base);
      o.text(fields);
      o.maybe(user, (v) => o.text(v));
      o.list(shots, (v) => o.text(v));
      o.text(app);
      o.maybe(current, (v) => o.text(v));
      o.flag(available);
    }, (i) => i.maybe(() => _readAuthorForm(i)));

ReviewList reviewList({required List<ReviewEntry> open, required List<ReviewEntry> recent, required String query}) => _door.call(2028, (o) {
      o.list(open, (v) => _putReviewEntry(o, v));
      o.list(recent, (v) => _putReviewEntry(o, v));
      o.text(query);
    }, (i) => _readReviewList(i));

/// Compute hashes locally. A previous version is eligible for revocation only if it belongs to this plugin.
ReviewAudit reviewAudit({required Uint8List bytes, required String app, required ReviewListing row, Uint8List? previous, String? advertised}) => _door.call(2029, (o) {
      o.bytes(bytes);
      o.text(app);
      _putReviewListing(o, row);
      o.maybe(previous, (v) => o.bytes(v));
      o.maybe(advertised, (v) => o.text(v));
    }, (i) => _readReviewAudit(i));

/// A missing download blocks approval without claiming a mismatch.
String? reviewBlocked(ReviewAudit read, ReviewAccess access) => _door.call(2030, (o) {
      _putReviewAudit(o, read);
      _putReviewAccess(o, access);
    }, (i) => i.maybe(() => i.text()));

String? reviewPretty(Uint8List bytes) => _door.call(2031, (o) => o.bytes(bytes), (i) => i.maybe(() => i.text()));

List<String>? reviewDiff({required List<String> before, required List<String> after, required int most}) => _door.call(2032, (o) {
      o.list(before, (v) => o.text(v));
      o.list(after, (v) => o.text(v));
      o.u32(most);
    }, (i) => i.maybe(() => i.list(() => i.text())));

List<String> reviewShown(List<String> lines, int context) => _door.call(2033, (o) {
      o.list(lines, (v) => o.text(v));
      o.u32(context);
    }, (i) => i.list(() => i.text()));

/// What this copy can do here, in the order to show it before consent.
List<String>? packLines({required String digest, Uint8List? package, required bool phone}) => _door.call(2034, (o) {
      o.text(digest);
      o.maybe(package, (v) => o.bytes(v));
      o.flag(phone);
    }, (i) => i.maybe(() => i.list(() => i.text())));

/// The command for an offered button. Check the text again at the moment of the press.
PackPress? packButton({required String digest, Uint8List? package, required PackOffer offer, required PackText text}) => _door.call(2035, (o) {
      o.text(digest);
      o.maybe(package, (v) => o.bytes(v));
      _putPackOffer(o, offer);
      _putPackText(o, text);
    }, (i) => i.maybe(() => _readPackPress(i)));

/// Copy and toast limits are shared across a pack's buttons and its open pages.
PackRecent? packSpoke({PackRecent? had, required bool copy, required int now}) => _door.call(2036, (o) {
      o.maybe(had, (v) => _putPackRecent(o, v));
      o.flag(copy);
      o.i64(now);
    }, (i) => i.maybe(() => _readPackRecent(i)));

/// A tool's values live only as long as its page. Its named fields and what a press may do are checked here.
PackPage? packPage({required String digest, Uint8List? package, required List<PackField> kept, PackField? edit, int? press, PackPlayer? player}) => _door.call(2037, (o) {
      o.text(digest);
      o.maybe(package, (v) => o.bytes(v));
      o.list(kept, (v) => _putPackField(o, v));
      o.maybe(edit, (v) => _putPackField(o, v));
      o.maybe(press, (v) => o.u32(v));
      o.maybe(player, (v) => _putPackPlayer(o, v));
    }, (i) => i.maybe(() => _readPackPage(i)));

/// Whether packs may see this text and, if asked, act on it.
bool packAllows(PackText text, bool act) => _door.call(2038, (o) {
      _putPackText(o, text);
      o.flag(act);
    }, (i) => i.flag());

/// A batch for one checked program. A menu or row uses tags already held by the list.
List<PackResult>? packRun({required String digest, Uint8List? package, required List<PackTag> choices, required List<PackText> texts, PackPlace? at}) => _door.call(2039, (o) {
      o.text(digest);
      o.maybe(package, (v) => o.bytes(v));
      o.list(choices, (v) => _putPackTag(o, v));
      o.list(texts, (v) => _putPackText(o, v));
      o.maybe(at, (v) => _putPackPlace(o, v));
    }, (i) => i.maybe(() => i.list(() => _readPackResult(i))));

/// Accounts for time spent on a pack after its first run. A slow text is tried twice before it counts.
PackCost packCost({PackCost? had, required int at, required int took, required int count, int? again}) => _door.call(2040, (o) {
      o.maybe(had, (v) => _putPackCost(o, v));
      o.i64(at);
      o.i64(took);
      o.u32(count);
      o.maybe(again, (v) => o.i64(v));
    }, (i) => _readPackCost(i));

/// The same host over HTTPS, or HTTP on this device only.
String? marketPlace(String hub) => _door.call(2041, (o) => o.text(hub), (i) => i.maybe(() => i.text()));

bool marketHome(String hub) => _door.call(2042, (o) => o.text(hub), (i) => i.flag());

bool marketCode(String code) => _door.call(2043, (o) => o.text(code), (i) => i.flag());

/// The words of a submission, report, or decision.
String marketWords(String typed) => _door.call(2044, (o) => o.text(typed), (i) => i.text());

String? marketProblem(String words, int most) => _door.call(2045, (o) {
      o.text(words);
      o.u32(most);
    }, (i) => i.maybe(() => i.text()));

String marketCut(String words, int most) => _door.call(2046, (o) {
      o.text(words);
      o.u32(most);
    }, (i) => i.text());

/// Does the developer have any submissions or listings to ask about?
bool marketWanted(String kept) => _door.call(2047, (o) => o.text(kept), (i) => i.flag());

/// The developer sent a submission just now.
String marketSubmitted({required String kept, required String id, required String status}) => _door.call(2048, (o) {
      o.text(kept);
      o.text(id);
      o.text(status);
    }, (i) => i.text());

/// What became of the developer's own submissions and listings.
MarketHeard marketHeard(String kept, String said) => _door.call(2049, (o) {
      o.text(kept);
      o.text(said);
    }, (i) => _readMarketHeard(i));

/// Sign the exact bytes passed to the transport, including the path of a relay mounted below the root.
Future<MarketRequest?> marketRequest({required MarketOp op, required String hub, required String id, required int number, Uint8List? body, String? mark, required MarketSigner signer}) => _door.ask(2050, (o) {
      o.u8(op.index);
      o.text(hub);
      o.text(id);
      o.u32(number);
      o.maybe(body, (v) => o.bytes(v));
      o.maybe(mark, (v) => o.text(v));
      _putMarketSigner(o, signer);
    }, (i) => i.maybe(() => _readMarketRequest(i)));

/// A successful reply may be drawn directly from the bytes. Keep the relay's reasons for a refusal.
Future<MarketFailure?> marketAnswer({required MarketOp op, required int status, required Uint8List body, required bool review}) => _door.ask(2051, (o) {
      o.u8(op.index);
      o.u32(status);
      o.bytes(body);
      o.flag(review);
    }, (i) => i.maybe(() => _readMarketFailure(i)));

/// The instructions for the model chosen on this device.
String? recapPrompt({required String kind, required String text, required String code, required String language}) => _door.call(2056, (o) {
      o.text(kind);
      o.text(text);
      o.text(code);
      o.text(language);
    }, (i) => i.maybe(() => i.text()));

String recapShortPrompt(String code, String language) => _door.call(2057, (o) {
      o.text(code);
      o.text(language);
    }, (i) => i.text());

String recapName({required String kind, required String text, required String code}) => _door.call(2058, (o) {
      o.text(kind);
      o.text(text);
      o.text(code);
    }, (i) => i.text());

bool recapAllowed(String text, bool recap) => _door.call(2059, (o) {
      o.text(text);
      o.flag(recap);
    }, (i) => i.flag());

String? recapClean(String answer) => _door.call(2060, (o) => o.text(answer), (i) => i.maybe(() => i.text()));

String? recapChecked(String answer, String transcript) => _door.call(2061, (o) {
      o.text(answer);
      o.text(transcript);
    }, (i) => i.maybe(() => i.text()));

String? recapLabel(String answer) => _door.call(2062, (o) => o.text(answer), (i) => i.maybe(() => i.text()));

/// An unread conversation, newest messages first, with addresses for the speakers.
String? recapUnread(List<RecapSource> lines, List<RecapPerson> people) => _door.call(2063, (o) {
      o.list(lines, (v) => _putRecapSource(o, v));
      o.list(people, (v) => _putRecapPerson(o, v));
    }, (i) => i.maybe(() => i.text()));

String recapTranscript(List<RecapSource> lines) => _door.call(2064, (o) => o.list(lines, (v) => _putRecapSource(o, v)), (i) => i.text());

/// The recent sections of the open chat in order, with hidden and empty messages already omitted.
List<RecapSection> recapSections(List<List<RecapSource>> groups) => _door.call(2065, (o) => o.list(groups, (v) => o.list(v, (v) => _putRecapSource(o, v))), (i) => i.list(() => _readRecapSection(i)));

/// The whole week is split in one pass. The device recognizes its translated attachment labels.
List<RecapBatch> recapWeek(List<RecapSource> lines, List<bool> files) => _door.call(2066, (o) {
      o.list(lines, (v) => _putRecapSource(o, v));
      o.list(files, (v) => o.flag(v));
    }, (i) => i.list(() => _readRecapBatch(i)));

/// The pause between requests for a model.
int recapRest(int work, bool unseen) => _door.call(2067, (o) {
      o.i64(work);
      o.flag(unseen);
    }, (i) => i.i64());

/// Local time is supplied by the device, including an offset change within the coming week.
int? recapPlan({required String text, required int sent, required int offset, int? change, required int next}) => _door.call(2078, (o) {
      o.text(text);
      o.i64(sent);
      o.i64(offset);
      o.maybe(change, (v) => o.i64(v));
      o.i64(next);
    }, (i) => i.maybe(() => i.i64()));

bool recapOpenChat({required bool muted, required bool blocked, required bool archived, required bool snoozed, required bool deleted, required bool hidden, required bool held, required bool scam, required bool service, required bool away}) => _door.call(2079, (o) {
      o.flag(muted);
      o.flag(blocked);
      o.flag(archived);
      o.flag(snoozed);
      o.flag(deleted);
      o.flag(hidden);
      o.flag(held);
      o.flag(scam);
      o.flag(service);
      o.flag(away);
    }, (i) => i.flag());

String recapHide({required String raw, required String chat, required bool hide}) => _door.call(2080, (o) {
      o.text(raw);
      o.text(chat);
      o.flag(hide);
    }, (i) => i.text());

String recapTopicKey(String id, String? address) => _door.call(2081, (o) {
      o.text(id);
      o.maybe(address, (v) => o.text(v));
    }, (i) => i.text());

bool recapTopicAllowed(String words) => _door.call(2082, (o) => o.text(words), (i) => i.flag());

/// The caller resolves the references again from local messages only, immediately before the edit.
String? recapEditTopics({required String raw, required String action, required String name, required String refs, required String visible, required bool flag, required String earlier, required String later}) => _door.call(2083, (o) {
      o.text(raw);
      o.text(action);
      o.text(name);
      o.text(refs);
      o.text(visible);
      o.flag(flag);
      o.text(earlier);
      o.text(later);
    }, (i) => i.maybe(() => i.text()));

/// Oldest first, with the end index exclusive.
List<RecapRange> recapRanges({required List<RecapMark> marks, required bool turns, required List<String> bookmarks, required List<List<String>> folds}) => _door.call(2084, (o) {
      o.list(marks, (v) => _putRecapMark(o, v));
      o.flag(turns);
      o.list(bookmarks, (v) => o.text(v));
      o.list(folds, (v) => o.list(v, (v) => o.text(v)));
    }, (i) => i.list(() => _readRecapRange(i)));

RecapExcerpt recapExcerpt(List<RecapMark> marks) => _door.call(2085, (o) => o.list(marks, (v) => _putRecapMark(o, v)), (i) => _readRecapExcerpt(i));

List<RecapChunk> recapChunks(List<RecapMark> marks, List<RecapRange> ranges) => _door.call(2086, (o) {
      o.list(marks, (v) => _putRecapMark(o, v));
      o.list(ranges, (v) => _putRecapRange(o, v));
    }, (i) => i.list(() => _readRecapChunk(i)));

List<String> recapWords(String text) => _door.call(2087, (o) => o.text(text), (i) => i.list(() => i.text()));

List<List<String>> recapFolds(String raw) => _door.call(2088, (o) => o.text(raw), (i) => i.list(() => i.list(() => i.text())));

String recapFolded(List<List<String>> groups) => _door.call(2089, (o) => o.list(groups, (v) => o.list(v, (v) => o.text(v))), (i) => i.text());

bool recapTakes(String layout, String kind) => _door.call(2090, (o) {
      o.text(layout);
      o.text(kind);
    }, (i) => i.flag());

/// Apply a single edit to the original layout of a gesture.
String? recapLayout({required String layout, required String action, required String key, required int x, required int y, required int minimum, required String options}) => _door.call(2091, (o) {
      o.text(layout);
      o.text(action);
      o.text(key);
      o.i64(x);
      o.i64(y);
      o.i64(minimum);
      o.text(options);
    }, (i) => i.maybe(() => i.text()));

/// Addresses of rows stay with the app, separate from the sheet of public display data.
RecapSheet recapSheet({String? owner, required int now, required int offset, required String layout, required List<String> kinds, required List<RecapCard> cards, required List<RecapCard> quiet, required List<RecapDraft> drafts, required List<RecapRoom> rooms, required List<RecapSpace> spaces, required List<RecapLater> later, required List<RecapReminder> reminders, required List<RecapChanged> changes, required List<RecapCall> calls, required List<RecapNetwork> networks, required String scheduled, required String thread}) => _door.call(2092, (o) {
      o.maybe(owner, (v) => o.text(v));
      o.i64(now);
      o.i64(offset);
      o.text(layout);
      o.list(kinds, (v) => o.text(v));
      o.list(cards, (v) => _putRecapCard(o, v));
      o.list(quiet, (v) => _putRecapCard(o, v));
      o.list(drafts, (v) => _putRecapDraft(o, v));
      o.list(rooms, (v) => _putRecapRoom(o, v));
      o.list(spaces, (v) => _putRecapSpace(o, v));
      o.list(later, (v) => _putRecapLater(o, v));
      o.list(reminders, (v) => _putRecapReminder(o, v));
      o.list(changes, (v) => _putRecapChanged(o, v));
      o.list(calls, (v) => _putRecapCall(o, v));
      o.list(networks, (v) => _putRecapNetwork(o, v));
      o.text(scheduled);
      o.text(thread);
    }, (i) => _readRecapSheet(i));

/// Restore a pending burst and include each new source, or take the chats whose turn it is.
RecapClock recapClock({RecapClock? previous, required List<String> changed, required int now}) => _door.call(2093, (o) {
      o.maybe(previous, (v) => _putRecapClock(o, v));
      o.list(changed, (v) => o.text(v));
      o.i64(now);
    }, (i) => _readRecapClock(i));

/// Refresh all sources that the provider reported, including ones that have gone quiet.
List<String> recapDay({required List<RecapCard> rows, required List<String> sources, required int now}) => _door.call(2094, (o) {
      o.list(rows, (v) => _putRecapCard(o, v));
      o.list(sources, (v) => o.text(v));
      o.i64(now);
    }, (i) => i.list(() => i.text()));

/// A Discord server as the picker shows it.
String clonePreview(String body) => _door.call(2095, (o) => o.text(body), (i) => i.text());

/// A fresh plan of the circle a server would become.
String clonePlan({required String body, List<String>? picked, required bool threads}) => _door.call(2096, (o) {
      o.text(body);
      o.maybe(picked, (v) => o.list(v, (v) => o.text(v)));
      o.flag(threads);
    }, (i) => i.text());

int cloneGrants(String value, bool role) => _door.call(2097, (o) {
      o.text(value);
      o.flag(role);
    }, (i) => i.u32());

String cloneHue(int color) => _door.call(2098, (o) => o.i64(color), (i) => i.text());

bool cloneArchiveSeed(String seed) => _door.call(2099, (o) => o.text(seed), (i) => i.flag());

String? cloneMessage(String body) => _door.call(2100, (o) => o.text(body), (i) => i.maybe(() => i.text()));

String? cloneIndex(String body) => _door.call(2101, (o) => o.text(body), (i) => i.maybe(() => i.text()));

bool cloneHolds({required int at, int? after, int? before}) => _door.call(2102, (o) {
      o.i64(at);
      o.maybe(after, (v) => o.i64(v));
      o.maybe(before, (v) => o.i64(v));
    }, (i) => i.flag());

List<int> clonePalette() => _door.call(2103, (o) {}, (i) => i.i64s());

int cloneChunkSize() => _door.call(2104, (o) {}, (i) => i.u32());

CloneDates cloneDates({required int a, required int aEnd, required int b, required int bEnd}) => _door.call(2105, (o) {
      o.i64(a);
      o.i64(aEnd);
      o.i64(b);
      o.i64(bEnd);
    }, (i) => _readCloneDates(i));

int cloneLast(int now, int days) => _door.call(2106, (o) {
      o.i64(now);
      o.i64(days);
    }, (i) => i.i64());

int? clonePage(int count, int page) => _door.call(2107, (o) {
      o.u32(count);
      o.i64(page);
    }, (i) => i.maybe(() => i.u32()));

/// A v1 archive page in reading order, ignoring malformed records.
Future<String?> cloneChunk(Uint8List bytes) => _door.ask(2108, (o) => o.bytes(bytes), (i) => i.maybe(() => i.text()));

UsageClock usageBegin() => _door.call(2115, (o) {}, (i) => _readUsageClock(i));

UsageClock usageNewOwner(UsageClock clock) => _door.call(2116, (o) => _putUsageClock(o, clock), (i) => _readUsageClock(i));

UsageClock usageRevoke(UsageClock clock) => _door.call(2117, (o) => _putUsageClock(o, clock), (i) => _readUsageClock(i));

List<String> usageFirsts() => _door.call(2118, (o) {}, (i) => i.list(() => i.text()));

int usageVerdict(int status, String? passed) => _door.call(2119, (o) {
      o.i64(status);
      o.maybe(passed, (v) => o.text(v));
    }, (i) => i.i32());

int usageRetry(int failures) => _door.call(2120, (o) => o.u32(failures), (i) => i.i64());

bool usagePermissions({required bool granted, required bool contacts, String? pending, required String previous}) => _door.call(2121, (o) {
      o.flag(granted);
      o.flag(contacts);
      o.maybe(pending, (v) => o.text(v));
      o.text(previous);
    }, (i) => i.flag());

UsageAdded? usageAdd({required UsageClock clock, required String name, required String props, required String device, required int now, required String timestamp, required String owner, required String id, required String session, required String acknowledged, required List<String> pending, required List<bool> priorities}) => _door.call(2122, (o) {
      _putUsageClock(o, clock);
      o.text(name);
      o.text(props);
      o.text(device);
      o.i64(now);
      o.text(timestamp);
      o.text(owner);
      o.text(id);
      o.text(session);
      o.text(acknowledged);
      o.list(pending, (v) => o.text(v));
      o.list(priorities, (v) => o.flag(v));
    }, (i) => i.maybe(() => _readUsageAdded(i)));

List<UsageRow>? usageRestore({required String raw, required List<String> current, required bool enabled}) => _door.call(2123, (o) {
      o.text(raw);
      o.list(current, (v) => o.text(v));
      o.flag(enabled);
    }, (i) => i.maybe(() => i.list(() => _readUsageRow(i))));

String usageSave(List<String> waiting) => _door.call(2124, (o) => o.list(waiting, (v) => o.text(v)), (i) => i.text());

/// The caller supplies the flight on replies only. Waiting may have changed while the request was away.
UsageReply usageSend({required UsageClock clock, required List<String> waiting, UsageFlight? sent, required int status, required int now, required bool enabled}) => _door.call(2125, (o) {
      _putUsageClock(o, clock);
      o.list(waiting, (v) => o.text(v));
      o.maybe(sent, (v) => _putUsageFlight(o, v));
      o.i64(status);
      o.i64(now);
      o.flag(enabled);
    }, (i) => _readUsageReply(i));

String? gameProgram(String path, List<String> extra) => _door.call(2126, (o) {
      o.text(path);
      o.list(extra, (v) => o.text(v));
    }, (i) => i.maybe(() => i.text()));

String? gameBundle(String path) => _door.call(2127, (o) => o.text(path), (i) => i.maybe(() => i.text()));

bool gamePlayer(String id) => _door.call(2128, (o) => o.text(id), (i) => i.flag());

/// Only the names reach presence. Unrecognised Mac programs need a local lookup in their Info.plist.
GameScan gameScan({required List<String> paths, required List<String> extra, required bool mac}) => _door.call(2129, (o) {
      o.list(paths, (v) => o.text(v));
      o.list(extra, (v) => o.text(v));
      o.flag(mac);
    }, (i) => _readGameScan(i));

GameList gameList({required List<GameSeen> seen, required List<String> found, required List<String> hidden, required int now}) => _door.call(2130, (o) {
      o.list(seen, (v) => _putGameSeen(o, v));
      o.list(found, (v) => o.text(v));
      o.list(hidden, (v) => o.text(v));
      o.i64(now);
    }, (i) => _readGameList(i));

GamePlaying? gameHeard({required String name, int? since, required bool music, required String artist, required int length, required int now}) => _door.call(2131, (o) {
      o.text(name);
      o.maybe(since, (v) => o.i64(v));
      o.flag(music);
      o.text(artist);
      o.i64(length);
      o.i64(now);
    }, (i) => i.maybe(() => _readGamePlaying(i)));

bool gameSameSong(GamePlaying song, GamePlaying previous) => _door.call(2132, (o) {
      _putGamePlaying(o, song);
      _putGamePlaying(o, previous);
    }, (i) => i.flag());

/// A change of audience also clears the old audience's last announcement.
GameNotice gameNotice({GamePlaying? found, GamePlaying? previous, required bool gameFriends, required bool gameSpaces, required bool musicFriends, required bool musicSpaces, required bool wasFriends, required bool wasSpaces, int? told, required int again, required int now}) => _door.call(2133, (o) {
      o.maybe(found, (v) => _putGamePlaying(o, v));
      o.maybe(previous, (v) => _putGamePlaying(o, v));
      o.flag(gameFriends);
      o.flag(gameSpaces);
      o.flag(musicFriends);
      o.flag(musicSpaces);
      o.flag(wasFriends);
      o.flag(wasSpaces);
      o.maybe(told, (v) => o.i64(v));
      o.i64(again);
      o.i64(now);
    }, (i) => _readGameNotice(i));

NoteOpened noteOpen(String raw) => _door.call(2134, (o) => o.text(raw), (i) => _readNoteOpened(i));

String noteKeep({required String history, int? folded, required NoteOutbox outbox}) => _door.call(2135, (o) {
      o.text(history);
      o.maybe(folded, (v) => o.i64(v));
      _putNoteOutbox(o, outbox);
    }, (i) => i.text());

NoteEdit noteWrite({required String history, required String text, required int at, required String id}) => _door.call(2136, (o) {
      o.text(history);
      o.text(text);
      o.i64(at);
      o.text(id);
    }, (i) => _readNoteEdit(i));

NoteEdit? noteReceive(String history, String message) => _door.call(2137, (o) {
      o.text(history);
      o.text(message);
    }, (i) => i.maybe(() => _readNoteEdit(i)));

String noteParagraphs(List<String> messages) => _door.call(2138, (o) => o.list(messages, (v) => o.text(v)), (i) => i.text());

NoteImport noteFold({int? folded, String? text, required List<NoteMessage> messages}) => _door.call(2139, (o) {
      o.maybe(folded, (v) => o.i64(v));
      o.maybe(text, (v) => o.text(v));
      o.list(messages, (v) => _putNoteMessage(o, v));
    }, (i) => _readNoteImport(i));

NoteDelivery noteSend({required NoteOutbox outbox, String? body, int? sent, required bool went, required int now}) => _door.call(2140, (o) {
      _putNoteOutbox(o, outbox);
      o.maybe(body, (v) => o.text(v));
      o.maybe(sent, (v) => o.i64(v));
      o.flag(went);
      o.i64(now);
    }, (i) => _readNoteDelivery(i));

String? noteAnswerKey(String body) => _door.call(2141, (o) => o.text(body), (i) => i.maybe(() => i.text()));

NoteRequest noteAsk({required NoteRequests requests, String? head, required String device, bool? went, required int now}) => _door.call(2142, (o) {
      _putNoteRequests(o, requests);
      o.maybe(head, (v) => o.text(v));
      o.text(device);
      o.maybe(went, (v) => o.flag(v));
      o.i64(now);
    }, (i) => _readNoteRequest(i));

ThemeDetails themeDetails(ThemeColours look) => _door.call(2143, (o) => _putThemeColours(o, look), (i) => _readThemeDetails(i));

ThemeColours? themeRead(String text) => _door.call(2144, (o) => o.text(text), (i) => i.maybe(() => _readThemeColours(i)));

List<ThemeColours> themeSaved(String raw) => _door.call(2145, (o) => o.text(raw), (i) => i.list(() => _readThemeColours(i)));

/// A local edit can replace an existing code. Shared edits only add or remove a valid code.
String? themeEdit({required String raw, required String code, String? replacing, required bool add, required bool shared}) => _door.call(2146, (o) {
      o.text(raw);
      o.text(code);
      o.maybe(replacing, (v) => o.text(v));
      o.flag(add);
      o.flag(shared);
    }, (i) => i.maybe(() => i.text()));

ThemeChoice themeChoose({required String used, String? next, required bool ghost, required String bubble, required String before}) => _door.call(2147, (o) {
      o.text(used);
      o.maybe(next, (v) => o.text(v));
      o.flag(ghost);
      o.text(bubble);
      o.text(before);
    }, (i) => _readThemeChoice(i));

bool signInNetwork(List<String> interfaces) => _door.call(2148, (o) => o.list(interfaces, (v) => o.text(v)), (i) => i.flag());

int signInWait(int begins) => _door.call(2149, (o) => o.u32(begins), (i) => i.i64());

HelpAnswer signInAnswer(String raw, bool status) => _door.call(2150, (o) {
      o.text(raw);
      o.flag(status);
    }, (i) => _readHelpAnswer(i));

HelpChoice signInChoice({required bool can, required bool off, required int on, required bool syncing, required bool was, required String saved, required bool remember}) => _door.call(2151, (o) {
      o.flag(can);
      o.flag(off);
      o.i64(on);
      o.flag(syncing);
      o.flag(was);
      o.text(saved);
      o.flag(remember);
    }, (i) => _readHelpChoice(i));

HelpStep signInStep({required Uint8List memory, required HelpEvent event, required int now, HelpTelegram? telegram, HelpScreen? screen, List<String>? networks, required String id, required String body, required bool yes, required int number, HelpAnswer? answer}) => _door.call(2152, (o) {
      o.bytes(memory);
      o.u8(event.index);
      o.i64(now);
      o.maybe(telegram, (v) => _putHelpTelegram(o, v));
      o.maybe(screen, (v) => _putHelpScreen(o, v));
      o.maybe(networks, (v) => o.list(v, (v) => o.text(v)));
      o.text(id);
      o.text(body);
      o.flag(yes);
      o.u32(number);
      o.maybe(answer, (v) => _putHelpAnswer(o, v));
    }, (i) => _readHelpStep(i));

LoginOffer loginOffer({required String service, required String client, required bool supportsCode, required bool hasApp, required bool hasPage, required bool pages, required bool ready, required bool ownSession, required bool workspaces, required bool passcode}) => _door.call(2153, (o) {
      o.text(service);
      o.text(client);
      o.flag(supportsCode);
      o.flag(hasApp);
      o.flag(hasPage);
      o.flag(pages);
      o.flag(ready);
      o.flag(ownSession);
      o.flag(workspaces);
      o.flag(passcode);
    }, (i) => _readLoginOffer(i));

/// A synced sign-in can finish while the user is reading a warning or choosing another way.
LoginChoice loginChoose({required bool ready, required bool supportsCode, required LoginWay previous, required LoginWay next}) => _door.call(2154, (o) {
      o.flag(ready);
      o.flag(supportsCode);
      o.u8(previous.index);
      o.u8(next.index);
    }, (i) => _readLoginChoice(i));

LoginArrival loginIncoming({required bool ready, required bool passcode, required bool finishing}) => _door.call(2155, (o) {
      o.flag(ready);
      o.flag(passcode);
      o.flag(finishing);
    }, (i) => LoginArrival.values[i.u8()]);

/// The host reports field presence and validity. No field contents are needed here.
LoginForm loginForm(LoginFields fields) => _door.call(2156, (o) => _putLoginFields(o, fields), (i) => _readLoginForm(i));

/// A retryable failure reopens the choice, even after approval has begun.
LoginCode loginCode({required bool error, required bool again, required bool who, required bool approved, required bool check, required bool app, required bool drawn}) => _door.call(2157, (o) {
      o.flag(error);
      o.flag(again);
      o.flag(who);
      o.flag(approved);
      o.flag(check);
      o.flag(app);
      o.flag(drawn);
    }, (i) => _readLoginCode(i));

LoginTelegram loginTelegram({required String step, required String shown, required bool ready, required bool byCode, required bool asked, required bool remote, required bool phoneReady}) => _door.call(2158, (o) {
      o.text(step);
      o.text(shown);
      o.flag(ready);
      o.flag(byCode);
      o.flag(asked);
      o.flag(remote);
      o.flag(phoneReady);
    }, (i) => _readLoginTelegram(i));

String loginError(String message) => _door.call(2159, (o) => o.text(message), (i) => i.text());

/// Distinguish an empty server, which Matrix accepts, from an incomplete form.
String? loginMatrix({required String server, required String user, required bool hasPassword}) => _door.call(2160, (o) {
      o.text(server);
      o.text(user);
      o.flag(hasPassword);
    }, (i) => i.maybe(() => i.text()));

LoginWindow loginWindow(String state, bool active) => _door.call(2161, (o) {
      o.text(state);
      o.flag(active);
    }, (i) => _readLoginWindow(i));

LoginDevice loginDevice(String client, String? app) => _door.call(2162, (o) {
      o.text(client);
      o.maybe(app, (v) => o.text(v));
    }, (i) => _readLoginDevice(i));

LoginPairing loginPairing({required bool phone, required bool byNumber, required bool drawn, required bool qr, required bool code, required bool available}) => _door.call(2163, (o) {
      o.flag(phone);
      o.flag(byNumber);
      o.flag(drawn);
      o.flag(qr);
      o.flag(code);
      o.flag(available);
    }, (i) => _readLoginPairing(i));

String? loginNumber(String current, String? suggested) => _door.call(2164, (o) {
      o.text(current);
      o.maybe(suggested, (v) => o.text(v));
    }, (i) => i.maybe(() => i.text()));

LoginLaunch loginWhatsapp(String code) => _door.call(2165, (o) => o.text(code), (i) => _readLoginLaunch(i));

LoginLaunch loginSignal() => _door.call(2166, (o) {}, (i) => _readLoginLaunch(i));

LoginShare loginShare({required bool closed, required bool code, required bool asking, required bool sharing, required bool open, required bool linked}) => _door.call(2167, (o) {
      o.flag(closed);
      o.flag(code);
      o.flag(asking);
      o.flag(sharing);
      o.flag(open);
      o.flag(linked);
    }, (i) => _readLoginShare(i));

int? loginAsk(List<String> pending, List<String> raised) => _door.call(2168, (o) {
      o.list(pending, (v) => o.text(v));
      o.list(raised, (v) => o.text(v));
    }, (i) => i.maybe(() => i.u32()));

List<LoginApp> loginApps({required List<LoginApp> known, required List<LoginCandidate> networks, required String texts}) => _door.call(2169, (o) {
      o.list(known, (v) => _putLoginApp(o, v));
      o.list(networks, (v) => _putLoginCandidate(o, v));
      o.text(texts);
    }, (i) => i.list(() => _readLoginApp(i)));

LoginConnect loginConnect(bool enabled, String state) => _door.call(2170, (o) {
      o.flag(enabled);
      o.text(state);
    }, (i) => _readLoginConnect(i));

/// The official list comes first. Each group keeps Settings' order.
LoginGroups loginGroups(List<LoginNetwork> networks) => _door.call(2171, (o) => o.list(networks, (v) => _putLoginNetwork(o, v)), (i) => _readLoginGroups(i));

LoginCard loginCard(LoginNetwork network) => _door.call(2172, (o) => _putLoginNetwork(o, network), (i) => _readLoginCard(i));

LoginHealth loginHealth(List<LoginLink> links) => _door.call(2173, (o) => o.list(links, (v) => _putLoginLink(o, v)), (i) => _readLoginHealth(i));

LoginClock loginAgo(int at, int now) => _door.call(2174, (o) {
      o.i64(at);
      o.i64(now);
    }, (i) => _readLoginClock(i));

LoginPage? loginPage(String service) => _door.call(2175, (o) => o.text(service), (i) => i.maybe(() => _readLoginPage(i)));

bool profileClient(String client) => _door.call(2176, (o) => o.text(client), (i) => i.flag());

ProfileAttempt profileAttempt(String client, String redirect) => _door.call(2177, (o) {
      o.text(client);
      o.text(redirect);
    }, (i) => _readProfileAttempt(i));

/// None leaves the attempt open. A refusal is the empty result and closes the listener.
String? profileArrived({required int port, required String state, required ProfileArrival arrival}) => _door.call(2178, (o) {
      o.i64(port);
      o.text(state);
      _putProfileArrival(o, arrival);
    }, (i) => i.maybe(() => i.text()));

String profileExchange({required String client, required String verifier, required String redirect, required String code}) => _door.call(2179, (o) {
      o.text(client);
      o.text(verifier);
      o.text(redirect);
      o.text(code);
    }, (i) => i.text());

String? profileBearer(String response) => _door.call(2180, (o) => o.text(response), (i) => i.maybe(() => i.text()));

String? profileLabel(String response) => _door.call(2181, (o) => o.text(response), (i) => i.maybe(() => i.text()));

bool profileAvailable({required bool configured, required bool desktop, required bool standalone}) => _door.call(2182, (o) {
      o.flag(configured);
      o.flag(desktop);
      o.flag(standalone);
    }, (i) => i.flag());

bool profileReturn(String problem) => _door.call(2183, (o) => o.text(problem), (i) => i.flag());

bool profileRestore({String? owner, String? current, required bool changed, required bool busy, String? name}) => _door.call(2184, (o) {
      o.maybe(owner, (v) => o.text(v));
      o.maybe(current, (v) => o.text(v));
      o.flag(changed);
      o.flag(busy);
      o.maybe(name, (v) => o.text(v));
    }, (i) => i.flag());

/// First satisfiable interval requested by the local player. Both ends are inclusive.
StreamSpan? streamRange(String header, int size) => _door.call(2185, (o) {
      o.text(header);
      o.i64(size);
    }, (i) => i.maybe(() => _readStreamSpan(i)));

/// Only a dropped or short read is retried. Refusals and stopped reads are final.
int? streamRetry(int attempt, bool offline) => _door.call(2186, (o) {
      o.u32(attempt);
      o.flag(offline);
    }, (i) => i.maybe(() => i.u32()));

/// What can be asked of a core that is running. Each is a turn of its own, in the order they are asked.
extension Turns on Core {
/// Restoring the vault invalidates every service response that was still in flight.
Future<WorkVault?> workOpen({required int seat, required String kept, required int version}) => _turn(15, (o) {
      o.u32(seat);
      o.text(kept);
      o.i64(version);
    }, (i) => i.maybe(() => _readWorkVault(i)));

Future<void> workClose(int seat) => _turn(16, (o) => o.u32(seat), (i) {});

/// Prepare what the device will write. The live accounts change only after a successful write.
Future<String?> workPrepare({required int seat, required String key, String? add}) => _turn(17, (o) {
      o.u32(seat);
      o.text(key);
      o.maybe(add, (v) => o.text(v));
    }, (i) => i.maybe(() => i.text()));

Future<WorkVault?> workSaved({required int seat, required String key, String? add}) => _turn(18, (o) {
      o.u32(seat);
      o.text(key);
      o.maybe(add, (v) => o.text(v));
    }, (i) => i.maybe(() => _readWorkVault(i)));

Future<void> workForget(int seat, String key) => _turn(19, (o) {
      o.u32(seat);
      o.text(key);
    }, (i) {});

Future<WorkRead?> workRead({required int seat, required String url, required bool fresh, required int at}) => _turn(20, (o) {
      o.u32(seat);
      o.text(url);
      o.flag(fresh);
      o.i64(at);
    }, (i) => i.maybe(() => _readWorkRead(i)));

/// The account tried, including attempts followed by another account for the same link.
Future<bool?> workAnswered({required int seat, required String url, required int version, required int index, String? error}) => _turn(21, (o) {
      o.u32(seat);
      o.text(url);
      o.i64(version);
      o.u32(index);
      o.maybe(error, (v) => o.text(v));
    }, (i) => i.maybe(() => i.flag()));

Future<bool> workFinish({required int seat, required int ticket, required int version, required int at, required bool moving, String? error}) => _turn(22, (o) {
      o.u32(seat);
      o.u32(ticket);
      o.i64(version);
      o.i64(at);
      o.flag(moving);
      o.maybe(error, (v) => o.text(v));
    }, (i) => i.flag());

Future<int?> workEditor({required int seat, required String url, required String id}) => _turn(23, (o) {
      o.u32(seat);
      o.text(url);
      o.text(id);
    }, (i) => i.maybe(() => i.u32()));

/// Begins for an account, with what is kept of its searches. An app that is locked is nobody's, whose `profile` is
/// empty.
Future<void> searchBegin(String profile, List<Ahead> calendar) => _turn(97, (o) {
      o.text(profile);
      o.list(calendar, (v) => _putAhead(o, v));
    }, (i) {});

/// The app is out of sight, or back: nothing runs on its own then.
Future<void> searchRest(bool on) => _turn(98, (o) => o.flag(on), (i) {});

/// Tells every place there is to look in, in place of those told before, what the person is called in them, and who is
/// blocked besides friends.
Future<void> searchPlaces({required String you, required List<SearchBlocked> blocked, required List<SearchPlace> places}) => _turn(99, (o) {
      o.text(you);
      o.list(blocked, (v) => _putSearchBlocked(o, v));
      o.list(places, (v) => _putSearchPlace(o, v));
    }, (i) {});

/// Hands over what the app has of these places, in place of what it handed over before.
Future<void> searchHand(List<SearchContent> all) => _turn(100, (o) => o.list(all, (v) => _putSearchContent(o, v)), (i) {});

/// Something that is searched is another now. It is asked for soon ([`search_fill`](crate::running::search_fill)).
Future<void> searchNews() => _turn(101, (o) {}, (i) {});

/// Asks something under a number, instead of what was asked before. `search_answer` has the answer, more than once
/// where not everything is here yet.
Future<void> searchAsk(int number, SearchAsk ask) => _turn(102, (o) {
      o.u32(number);
      _putSearchAsk(o, ask);
    }, (i) {});

/// Nobody searches any more.
Future<void> searchEnd() => _turn(103, (o) {}, (i) {});

/// Saves a search under a name.
Future<SearchNamed> searchSave(String name, SearchSpec spec) => _turn(104, (o) {
      o.text(name);
      _putSearchSpec(o, spec);
    }, (i) => SearchNamed.values[i.u8()]);

Future<void> searchDelete(String name) => _turn(105, (o) => o.text(name), (i) {});

/// Says what a saved search runs on and does. It is stopped until it is started again.
Future<void> searchSet({required String name, required SearchTrigger trigger, SearchEffect? effect}) => _turn(106, (o) {
      o.text(name);
      o.u8(trigger.index);
      o.maybe(effect, (v) => o.u8(v.index));
    }, (i) {});

/// Has a saved search run on its own from now on, or no more.
Future<void> searchStart(String name, bool on) => _turn(107, (o) {
      o.text(name);
      o.flag(on);
    }, (i) {});

/// Does what the saved search that is tried does to all that it finds, and says to how many that is.
Future<int> searchApply() => _turn(108, (o) {}, (i) => i.u32());

/// Takes back all that the last of these did.
Future<void> searchUndo() => _turn(109, (o) {}, (i) {});

/// Gives something that was found a tag of the person's own, or takes that away.
Future<void> searchTag({required String place, required String key, required String tag}) => _turn(110, (o) {
      o.text(place);
      o.text(key);
      o.text(tag);
    }, (i) {});

/// Reminds of something that was found, or puts it in the digest; or takes it out of there.
Future<void> searchMark({required String place, required String key, required SearchEffect effect, required bool on}) => _turn(111, (o) {
      o.text(place);
      o.text(key);
      o.u8(effect.index);
      o.flag(on);
    }, (i) {});

/// What was found.
Stream<SearchAnswer> searchAnswer() => _watch(112, (o) {}, (i) => _readSearchAnswer(i));

/// The person's searches.
Stream<SearchLibrary> searchLibrary() => _watch(113, (o) {}, (i) => _readSearchLibrary(i));

/// Reads one batch from the same store as the chat, without adding its messages to any screen's feed.
Future<void> searchLinked(List<SearchLinked> chats, String locked) => _turn(114, (o) {
      o.list(chats, (v) => _putSearchLinked(o, v));
      o.text(locked);
    }, (i) {});

/// Begins or ends the current account's cache.
Future<void> shownBegin() => _turn(127, (o) {}, (i) {});

/// A changed or newly visible bubble. None if no rule should run.
Future<ShownRequest?> shownRequest({required String id, required String text, required String mark, required bool enabled, required int most}) => _turn(128, (o) {
      o.text(id);
      o.text(text);
      o.text(mark);
      o.flag(enabled);
      o.u32(most);
    }, (i) => i.maybe(() => _readShownRequest(i)));

/// Whether the answer still belongs to this bubble. Retry delays are in milliseconds.
Future<bool> shownAnswer({required String id, required int ticket, int? again}) => _turn(129, (o) {
      o.text(id);
      o.u32(ticket);
      o.maybe(again, (v) => o.i64(v));
    }, (i) => i.flag());

/// Ask again when drawn. None invalidates every answer, as when the paired device becomes available.
Future<void> shownAgain(String? id) => _turn(130, (o) => o.maybe(id, (v) => o.text(v)), (i) {});

/// Swap the translated and original text.
Future<void> shownFlip(String id) => _turn(131, (o) => o.text(id), (i) {});

/// Changes to visible translations.
Stream<List<ShownChange>> shownChanges() => _watch(132, (o) {}, (i) => i.list(() => _readShownChange(i)));

/// A session replaced or closed. None closes it, and every previous grant goes with it.
Future<void> workspaceSession(String provider, String? saved) => _turn(204, (o) {
      o.text(provider);
      o.maybe(saved, (v) => o.text(v));
    }, (i) {});

/// A plugin's one opportunity, kept in memory until it is spent or revoked.
Future<int?> workspaceGrant({required String plugin, required WorkspaceAddress address, required WorkspaceEffect effect}) => _turn(205, (o) {
      o.text(plugin);
      _putWorkspaceAddress(o, address);
      o.u8(effect.index);
    }, (i) => i.maybe(() => i.u32()));

Future<void> workspaceRevoke(int id) => _turn(206, (o) => o.u32(id), (i) {});

/// Caller, operation and address are bound together. The last tap spends the grant even if the host cancels.
Future<WorkspaceOutcome> workspaceUse({required int id, required String caller, required WorkspaceEffect operation, required WorkspaceAddress destination, required bool active, required WorkspaceAccess state, required WorkspaceMessageState found}) => _turn(207, (o) {
      o.u32(id);
      o.text(caller);
      o.u8(operation.index);
      _putWorkspaceAddress(o, destination);
      o.flag(active);
      _putWorkspaceAccess(o, state);
      _putWorkspaceMessageState(o, found);
    }, (i) => WorkspaceOutcome.values[i.u8()]);

/// Only a label and stable reference are kept, in the helper's private cache.
Future<WorkspaceOutcome> workspaceSave({required String plugin, required WorkspaceAddress address, required String label, required bool follow}) => _turn(208, (o) {
      o.text(plugin);
      _putWorkspaceAddress(o, address);
      o.text(label);
      o.flag(follow);
    }, (i) => WorkspaceOutcome.values[i.u8()]);

/// Remove one item, or purge the matching tool, chat or workspace at sign-out.
Future<bool> workspacePurge({required String provider, String? plugin, String? team, String? chat, String? handle}) => _turn(209, (o) {
      o.text(provider);
      o.maybe(plugin, (v) => o.text(v));
      o.maybe(team, (v) => o.text(v));
      o.maybe(chat, (v) => o.text(v));
      o.maybe(handle, (v) => o.text(v));
    }, (i) => i.flag());

/// An event on the helper's existing stream. A deletion is terminal. Remember only the last eight signatures.
Future<void> workspaceObserve({required String provider, required String account, required String team, required String chat, required String message, required bool allowed, required WorkspaceChange change, String? revision}) => _turn(210, (o) {
      o.text(provider);
      o.text(account);
      o.text(team);
      o.text(chat);
      o.text(message);
      o.flag(allowed);
      o.u8(change.index);
      o.maybe(revision, (v) => o.text(v));
    }, (i) {});

/// A lost connection leaves a gap in what is known of a watched source.
Future<void> workspaceGap(String provider, String? team) => _turn(211, (o) {
      o.text(provider);
      o.maybe(team, (v) => o.text(v));
    }, (i) {});

/// The authenticated tool's own list, or the person's management page across tools.
Stream<List<WorkspaceSource>> workspaceSaved({required String provider, required String account, required String team, String? plugin}) => _watch(212, (o) {
      o.text(provider);
      o.text(account);
      o.text(team);
      o.maybe(plugin, (v) => o.text(v));
    }, (i) => i.list(() => _readWorkspaceSource(i)));

/// The part of the account cache to keep. Access grants never go to disk.
Stream<String?> workspaceKept(String provider) => _watch(213, (o) => o.text(provider), (i) => i.maybe(() => i.text()));

/// A confirmation starts a single pass. No part of a pass is carried across a restart.
Future<CleanProgress?> cleanerStart(List<CleanThread> selection, bool confirmed) => _turn(232, (o) {
      o.list(selection, (v) => _putCleanThread(o, v));
      o.flag(confirmed);
    }, (i) => i.maybe(() => _readCleanProgress(i)));

/// The device tried one deletion. A stopped pass cannot start the next one.
Future<CleanProgress?> cleanerTried({required int job, required int thread, required bool success}) => _turn(233, (o) {
      o.u32(job);
      o.i64(thread);
      o.flag(success);
    }, (i) => i.maybe(() => _readCleanProgress(i)));

/// End a pass on Stop or if the sheet goes away.
Future<CleanProgress?> cleanerStop(int job) => _turn(234, (o) => o.u32(job), (i) => i.maybe(() => _readCleanProgress(i)));

/// Starts over. End the sockets belonging to the previous device before starting this one.
Future<void> pairBegin() => _turn(341, (o) {}, (i) {});

/// Makes a code to show on a computer. The private key stays in this core.
Future<String?> pairOffer({required String name, required String how, required String relay}) => _turn(342, (o) {
      o.text(name);
      o.text(how);
      o.text(relay);
    }, (i) => i.maybe(() => i.text()));

/// Adopt the same offer on a second connection attempt. A retry cannot extend its life.
Future<bool> pairShow(Uint8List own, String text) => _turn(343, (o) {
      o.bytes(own);
      o.text(text);
    }, (i) => i.flag());

/// A phone takes a code. The relay channel is temporary until both confirm.
Future<bool> pairScan(String text, String? how) => _turn(344, (o) {
      o.text(text);
      o.maybe(how, (v) => o.text(v));
    }, (i) => i.flag());

/// The QR code and the two ways to meet, until it expires.
Future<String?> pairPending() => _turn(345, (o) {}, (i) => i.maybe(() => i.text()));

/// Opens the computer's end. No saved key means this is the offer on screen.
Future<PairStep> pairDial({required int line, required bool local, required String name, required String app, required String how, Uint8List? key, Uint8List? link}) => _turn(346, (o) {
      o.u32(line);
      o.flag(local);
      o.text(name);
      o.text(app);
      o.text(how);
      o.maybe(key, (v) => o.bytes(v));
      o.maybe(link, (v) => o.bytes(v));
    }, (i) => _readPairStep(i));

/// A phone service that already holds a pending offer supplies the agreed key and its public half.
/// The service looks them up by the offer id. A saved connection still has to prove its own id.
Future<PairStep> pairAdmit({required int line, required bool local, required String name, required String app, required String how, required Uint8List frame, Uint8List? key, Uint8List? under, Uint8List? public}) => _turn(347, (o) {
      o.u32(line);
      o.flag(local);
      o.text(name);
      o.text(app);
      o.text(how);
      o.bytes(frame);
      o.maybe(key, (v) => o.bytes(v));
      o.maybe(under, (v) => o.bytes(v));
      o.maybe(public, (v) => o.bytes(v));
    }, (i) => _readPairStep(i));

/// The phone's key store recorded the matching code and stable id for this connection.
Future<PairStep> pairKept(int line, String who) => _turn(348, (o) {
      o.u32(line);
      o.text(who);
    }, (i) => _readPairStep(i));

/// A phone received a hello. Give the stored keys for the id named in it, if any.
Future<PairStep> pairAccept({required int line, required bool local, required String name, required String app, required String how, required Uint8List frame, Uint8List? key, Uint8List? link, Uint8List? next}) => _turn(349, (o) {
      o.u32(line);
      o.flag(local);
      o.text(name);
      o.text(app);
      o.text(how);
      o.bytes(frame);
      o.maybe(key, (v) => o.bytes(v));
      o.maybe(link, (v) => o.bytes(v));
      o.maybe(next, (v) => o.bytes(v));
    }, (i) => _readPairStep(i));

/// One complete frame arrived, without a TCP length. None for state means the socket closes.
Future<PairStep> pairFrame(int line, Uint8List frame) => _turn(350, (o) {
      o.u32(line);
      o.bytes(frame);
    }, (i) => _readPairStep(i));

/// The digits match here. No requests go through before both confirmations.
Future<PairStep> pairConfirm(int line) => _turn(351, (o) => o.u32(line), (i) => _readPairStep(i));

/// What must be saved by the key store, only for the pending write.
Future<Uint8List?> pairMaterial(int line) => _turn(352, (o) => o.u32(line), (i) => i.maybe(() => i.bytes()));

/// The device completed the requested key-store change.
Future<PairStep> pairStored(int line, bool ok) => _turn(353, (o) {
      o.u32(line);
      o.flag(ok);
    }, (i) => _readPairStep(i));

/// Called when the line's next deadline comes. Closes a silent phone or a handshake that did not finish.
Future<PairStep> pairDue(int line) => _turn(354, (o) => o.u32(line), (i) => _readPairStep(i));

/// Sends a request. Its assigned number is in message.
Future<PairStep> pairRequest({required int line, required String method, String? args, required int timeout}) => _turn(355, (o) {
      o.u32(line);
      o.text(method);
      o.maybe(args, (v) => o.text(v));
      o.i64(timeout);
    }, (i) => _readPairStep(i));

/// The phone's answer, or its existing refusal in words.
Future<PairStep> pairAnswer({required int line, required int number, required String result, String? error}) => _turn(356, (o) {
      o.u32(line);
      o.i64(number);
      o.text(result);
      o.maybe(error, (v) => o.text(v));
    }, (i) => _readPairStep(i));

/// Says what happened here. A local unpair waits for the key store before sending its last event.
Future<PairStep> pairEvent({required int line, required String name, String? args}) => _turn(357, (o) {
      o.u32(line);
      o.text(name);
      o.maybe(args, (v) => o.text(v));
    }, (i) => _readPairStep(i));

/// Releases one transport's keys, counters and pending calls.
Future<void> pairClose(int line) => _turn(358, (o) => o.u32(line), (i) {});

/// The code is no longer on screen.
Future<void> pairCancel() => _turn(359, (o) {}, (i) {});

/// What the two ends have confirmed on this connection.
Stream<PairState?> pairState(int line) => _watch(360, (o) => o.u32(line), (i) => i.maybe(() => _readPairState(i)));

/// Begins the paired computer's cache, with any reads it still owes this phone.
Future<void> pairTexts(String readWaiting) => _turn(380, (o) => o.text(readWaiting), (i) {});

/// Which device answers a call when this computer has its own account.
Future<String> pairRoute(String method, String args) => _turn(381, (o) {
      o.text(method);
      o.text(args);
    }, (i) => i.text());

/// A conversation is no longer current, or all of them after reconnecting.
Future<void> pairStale(int? thread) => _turn(382, (o) => o.maybe(thread, (v) => o.i64(v)), (i) {});

/// Empty the disk mirror without losing live drafts, pending sends or reads.
Future<void> pairClearCache() => _turn(383, (o) {}, (i) {});

/// Current order of the mirror. A partial list is for display only.
Future<List<int>> pairOrder() => _turn(384, (o) {}, (i) => i.i64s());

/// Pending messages only. The host already has the provider's rows.
Future<String> pairWaiting(int thread) => _turn(385, (o) => o.i64(thread), (i) => i.text());

Future<int> pairWaitCount() => _turn(386, (o) {}, (i) => i.u32());

/// A full list, or part of one. Only a full replacement removes missing conversations.
Future<List<int>> pairList(String items, bool whole) => _turn(387, (o) {
      o.text(items);
      o.flag(whole);
    }, (i) => i.i64s());

/// A single changed conversation. The answer is whether to signal a new message or clear its notice.
Future<String> pairChanged(int thread, String? row) => _turn(388, (o) {
      o.i64(thread);
      o.maybe(row, (v) => o.text(v));
    }, (i) => i.text());

/// The computer can keep this list without replacing a full one by one page.
Future<String?> pairKeepList() => _turn(389, (o) {}, (i) => i.maybe(() => i.text()));

/// The newest conversations to read ahead.
Future<List<int>> pairAhead() => _turn(390, (o) {}, (i) => i.i64s());

/// What to fetch on opening a conversation, if anything.
Future<PairRead> pairRead({required int thread, required int limit, required bool local}) => _turn(391, (o) {
      o.i64(thread);
      o.u32(limit);
      o.flag(local);
    }, (i) => _readPairRead(i));

/// Messages from the phone or its cache. False for a window with no overlap means ask for all wanted.
Future<bool> pairRows({required int thread, required String items, required int want, required bool window, bool? kept}) => _turn(392, (o) {
      o.i64(thread);
      o.text(items);
      o.u32(want);
      o.flag(window);
      o.maybe(kept, (v) => o.flag(v));
    }, (i) => i.flag());

/// The record for t<thread>.bin. Pending sends never go into this record.
Future<String?> pairKeepRows(int thread) => _turn(393, (o) => o.i64(thread), (i) => i.maybe(() => i.text()));

/// What is available now. Topic discovery reads kept rows alone.
Future<String> pairMessages(int thread, int? localLimit) => _turn(394, (o) {
      o.i64(thread);
      o.maybe(localLimit, (v) => o.u32(v));
    }, (i) => i.text());

/// Evicts only rows already safe on disk and not open or being read.
Future<List<int>> pairTrim({int? saved, required List<int> busy, required bool constrained}) => _turn(395, (o) {
      o.maybe(saved, (v) => o.i64(v));
      o.i64s(busy);
      o.flag(constrained);
    }, (i) => i.i64s());

/// Marks a conversation read here and returns the pending reads to keep as read_waiting.
Future<String> pairMark(int thread, bool told) => _turn(396, (o) {
      o.i64(thread);
      o.flag(told);
    }, (i) => i.text());

/// Whether the phone still needs an old mark. A newer unread message is left alone.
Future<bool> pairOweRead(int thread, String row) => _turn(397, (o) {
      o.i64(thread);
      o.text(row);
    }, (i) => i.flag());

/// A draft is available even while the phone is away.
Future<String?> pairDraft(int thread, String? text) => _turn(398, (o) {
      o.i64(thread);
      o.maybe(text, (v) => o.text(v));
    }, (i) => i.maybe(() => i.text()));

/// Holds a send under its original name when the phone disappears. It must be an existing conversation.
Future<int?> pairQueue({required String key, required List<String> addresses, required String body}) => _turn(399, (o) {
      o.text(key);
      o.list(addresses, (v) => o.text(v));
      o.text(body);
    }, (i) => i.maybe(() => i.i64()));

/// The oldest send not yet taken, or the next one after the named send went or failed.
Future<String?> pairFlush(String? key, bool failed) => _turn(400, (o) {
      o.maybe(key, (v) => o.text(v));
      o.flag(failed);
    }, (i) => i.maybe(() => i.text()));

/// The rows the computer has of its phone's list, then only the rows that changed or went.
Stream<PairList> pairChats() => _watch(401, (o) {}, (i) => _readPairList(i));

/// A phone handles one authenticated request. It returns r, e, wait for a send already under way, or a device method with its arguments.
Future<String> pairPhone({required String owner, required String method, required String args, int? receipt}) => _turn(406, (o) {
      o.text(owner);
      o.text(method);
      o.text(args);
      o.maybe(receipt, (v) => o.i64(v));
    }, (i) => i.text());

/// Takes a completed upload once for the Android sender.
Future<Uint8List?> pairTake(String owner, String upload) => _turn(407, (o) {
      o.text(owner);
      o.text(upload);
    }, (i) => i.maybe(() => i.bytes()));

/// A named send ended. Write its receipt before releasing anyone waiting on it.
Future<void> pairSent(String key) => _turn(408, (o) => o.text(key), (i) {});

/// A picture or video from the device, in the format this computer asked for.
Future<String?> pairPiece(String args, Uint8List bytes) => _turn(409, (o) {
      o.text(args);
      o.bytes(bytes);
    }, (i) => i.maybe(() => i.text()));

/// Begins, with nothing in it yet.
Future<void> _begin() => _turn(542, (o) {}, (i) {});

/// What was kept by a part of it that begins next.
Future<void> _know(List<Kept> kept, List<Block> blocks) => _turn(543, (o) {
      o.list(kept, (v) => _putKept(o, v));
      o.list(blocks, (v) => _putBlock(o, v));
    }, (i) {});

/// Ends, and lets go of the files it had open. The next that comes for it is a new beginning.
Future<void> _end() => _turn(544, (o) {}, (i) {});

/// Fails, for a test of what comes after.
Future<void> _fail() => _turn(545, (o) {}, (i) {});

/// Nothing but the time.
Future<void> _wake() => _turn(546, (o) {}, (i) {});

/// The answer to a question; none where it could not be done.
Future<void> _said(int ticket, Uint8List? said) => _turn(547, (o) {
      o.u32(ticket);
      o.maybe(said, (v) => o.bytes(v));
    }, (i) {});

/// A watch nobody looks at any more.
Future<void> _unwatch(int watch) => _turn(548, (o) => o.u32(watch), (i) {});

/// Whose account is signed in to.
Future<void> signedIn(String me) => _turn(549, (o) => o.text(me), (i) {});

/// The rail begins, in the order it was kept in.
Future<void> railBegin() => _turn(552, (o) {}, (i) {});

/// Puts a thing or a folder before or after another on the rail, or at its end; a thing into a folder, there.
Future<void> railPlace({required List<String> present, required String id, String? folder, String? before, String? after}) => _turn(553, (o) {
      o.list(present, (v) => o.text(v));
      o.text(id);
      o.maybe(folder, (v) => o.text(v));
      o.maybe(before, (v) => o.text(v));
      o.maybe(after, (v) => o.text(v));
    }, (i) {});

/// A thing dropped onto another: a new folder of both in the other's place, or into the folder the other is in,
/// after it. The folder's id, or none where one of the two is not there any more.
Future<String?> railCombine({required List<String> present, required String key, required String onto}) => _turn(554, (o) {
      o.list(present, (v) => o.text(v));
      o.text(key);
      o.text(onto);
    }, (i) => i.maybe(() => i.text()));

/// Moves a thing or a folder up (-1) or down (1) by one among what is drawn beside it.
Future<void> railMove({required List<String> present, required String id, required int by}) => _turn(555, (o) {
      o.list(present, (v) => o.text(v));
      o.text(id);
      o.i32(by);
    }, (i) {});

/// Takes a thing out of its folder, to just after the folder.
Future<void> railTakeOut(List<String> present, String key) => _turn(556, (o) {
      o.list(present, (v) => o.text(v));
      o.text(key);
    }, (i) {});

/// Opens or closes a folder, on this device alone.
Future<void> railToggle(String folder) => _turn(557, (o) => o.text(folder), (i) {});

Future<void> railRename(String folder, String name) => _turn(558, (o) {
      o.text(folder);
      o.text(name);
    }, (i) {});

Future<void> railRecolor(String folder, String hue) => _turn(559, (o) {
      o.text(folder);
      o.text(hue);
    }, (i) {});

/// Takes a folder away and leaves its things in its place.
Future<void> railDissolve(String folder) => _turn(560, (o) => o.text(folder), (i) {});

/// Says the order to the account's other devices, and from now on each change of it: kept for them where it has one
/// they were not told of, or else to those that are there, which answer where theirs is newer.
Future<void> railSay() => _turn(561, (o) {}, (i) {});

/// The rail as another device of the account has it, and whether that asked for a newer one.
Future<void> railHeard({required int at, required String order, required bool ask}) => _turn(562, (o) {
      o.i64(at);
      o.text(order);
      o.flag(ask);
    }, (i) {});

/// The rail's order.
Stream<String> rail() => _watch(563, (o) {}, (i) => i.text());

/// Begins a call. The host sees a job only where a method needs the device. Nothing about
/// an open job is written to choices. Its method, parameters and client id stay bound together.
Future<ApiStep> apiStart({required String verb, required String path, required String body, required String registry, required bool agent, required String via}) => _turn(579, (o) {
      o.text(verb);
      o.text(path);
      o.text(body);
      o.text(registry);
      o.flag(agent);
      o.text(via);
    }, (i) => _readApiStep(i));

/// Complete only the original call, even when clients used the same id and answers came out of order.
Future<ApiRoute> apiFinish({required int number, required String raw, String? code, required String message}) => _turn(580, (o) {
      o.u32(number);
      o.text(raw);
      o.maybe(code, (v) => o.text(v));
      o.text(message);
    }, (i) => _readApiRoute(i));

/// No arguments, messages, credentials or provider errors are kept in the log.
Future<void> apiLogged({required String method, required String via, required int at, String? error}) => _turn(581, (o) {
      o.text(method);
      o.text(via);
      o.i64(at);
      o.maybe(error, (v) => o.text(v));
    }, (i) {});

Stream<List<ApiLog>> apiLog() => _watch(582, (o) {}, (i) => i.list(() => _readApiLog(i)));

/// Apply the current choice, closing any previous line and cancelling a waiting retry.
Future<void> apiRemote(String base, String? connection) => _turn(590, (o) {
      o.text(base);
      o.maybe(connection, (v) => o.text(v));
    }, (i) {});

/// The URL for this dial and the authentication line to give once open.
Future<List<String>?> apiDial(int line) => _turn(591, (o) => o.u32(line), (i) => i.maybe(() => i.list(() => i.text())));

Future<void> apiControl(int line, String text) => _turn(592, (o) {
      o.u32(line);
      o.text(text);
    }, (i) {});

Future<void> apiLost(int line, String why) => _turn(593, (o) {
      o.u32(line);
      o.text(why);
    }, (i) {});

Future<String?> apiReceived(int line, Uint8List sealed) => _turn(594, (o) {
      o.u32(line);
      o.bytes(sealed);
    }, (i) => i.maybe(() => i.text()));

Future<Uint8List?> apiReply(int line, String answer) => _turn(595, (o) {
      o.u32(line);
      o.text(answer);
    }, (i) => i.maybe(() => i.bytes()));

Stream<ApiLink> apiLink() => _watch(596, (o) {}, (i) => _readApiLink(i));

/// Opens the conversations kept in the database at `file`; without one, those in the blocks the core began with,
/// and what changes is handed over as such. Their numbers start from `base`. A database that is damaged is put
/// aside beside its place, and a new one begun. `again`: a turn failed since they were opened.
///
/// Before the core had them they were one JSON text, and an older version of the app that is put back reads and
/// writes them so. The file `old_form` has that ([`chats_keep_old_form`]), or in a browser the block `old`; it is
/// where a new database begins from, and what another has written there is taken in. So is `record`, which such a
/// version left somewhere else, in the file `record_file` where there are files: once they are open, all that was in
/// it is in the old form too, and it is needed no more. One that can't be read in its own place is put aside.
Future<ChatsBegun> chatsBegin({String? file, String? oldForm, required int base, Uint8List? record, String? recordFile, required bool again}) => _turn(626, (o) {
      o.maybe(file, (v) => o.text(v));
      o.maybe(oldForm, (v) => o.text(v));
      o.i64(base);
      o.maybe(record, (v) => o.bytes(v));
      o.maybe(recordFile, (v) => o.text(v));
      o.flag(again);
    }, (i) => _readChatsBegun(i));

/// Lets go of them and of the file they are in, and so of all else that is in it.
Future<void> chatsEnd() => _turn(627, (o) {}, (i) {});

/// All of them in the form they had before.
Future<Uint8List> chatsExport() => _turn(628, (o) {}, (i) => i.bytes());

/// Keeps them in that form for an older version to find, unless that was done less than `after` milliseconds ago and
/// nothing was deleted since. Leaves no log file behind.
Future<void> chatsKeepOldForm(int after) => _turn(629, (o) => o.i64(after), (i) {});

/// Tells who the friends are: the usernames of those who said yes, and all that are in the list for any reason.
/// Whether two conversations became one, where a friend was known by another name for a while.
Future<bool> chatsFriends(List<String> yes, List<String> all) => _turn(630, (o) {
      o.list(yes, (v) => o.text(v));
      o.list(all, (v) => o.text(v));
    }, (i) => i.flag());

/// Tells whether the person's notes to themself are kept here.
Future<void> chatsNotes(bool here) => _turn(631, (o) => o.flag(here), (i) {});

/// Something a friend wrote. `fresh`: it comes from the friend, and is news whatever its time says; else it is
/// a copy another device of the account passed on. `mid` is its own name, and one that is here is not kept again.
Future<ChatKept> chatIn({required String address, required String body, required int at, required bool fresh, String? mid}) => _turn(632, (o) {
      o.text(address);
      o.text(body);
      o.i64(at);
      o.flag(fresh);
      o.maybe(mid, (v) => o.text(v));
    }, (i) => _readChatKept(i));

/// Something the person wrote; the row it is. `at`: when, for one written on another device of the account, whose
/// `state` it then has.
Future<int> chatOut({required String address, required String body, int? at, String? mid, ChatState? state}) => _turn(633, (o) {
      o.text(address);
      o.text(body);
      o.maybe(at, (v) => o.i64(v));
      o.maybe(mid, (v) => o.text(v));
      o.maybe(state, (v) => o.u8(v.index));
    }, (i) => i.i64());

/// Something the person wrote that no way would take.
Future<int> chatNotSent(String address, String body) => _turn(634, (o) {
      o.text(address);
      o.text(body);
    }, (i) => i.i64());

/// What became of a message of the person's. That it was sent is news only of one on its way: another device
/// that passes it back knows no more than that it went.
Future<void> chatState(int id, ChatState state) => _turn(635, (o) {
      o.i64(id);
      o.u8(state.index);
    }, (i) {});

/// Takes back a message that is still on its way.
Future<void> chatTakeBack(int id) => _turn(636, (o) => o.i64(id), (i) {});

/// Takes a message away, whatever became of it. Whether it was here.
Future<bool> chatDeleteRow(int id) => _turn(637, (o) => o.i64(id), (i) => i.flag());

/// A line about a call. One that was missed is unread.
Future<void> chatCall({required String address, required String body, required int at, required bool out}) => _turn(638, (o) {
      o.text(address);
      o.text(body);
      o.i64(at);
      o.flag(out);
    }, (i) {});

/// The conversation with `address`, made where there is none.
Future<int> chatWith(String address) => _turn(639, (o) => o.text(address), (i) => i.i64());

/// The newest `most` rows, the newest first; all of them where that is 0.
Future<List<ChatRow>> chatRows(int thread, int most) => _turn(640, (o) {
      o.i64(thread);
      o.u32(most);
    }, (i) => i.list(() => _readChatRow(i)));

/// What the friend wrote that nobody has read yet, and the newest `most` of it.
Future<ChatUnread> chatUnread(int thread, int most) => _turn(641, (o) {
      o.i64(thread);
      o.u32(most);
    }, (i) => _readChatUnread(i));

/// The conversation in front of the person, what comes into it being read as it comes; none, or another's number.
Future<void> chatOpen(int thread) => _turn(642, (o) => o.i64(thread), (i) {});

/// The person has read a conversation up to its newest message. The account's other devices are told.
Future<void> chatRead(int thread) => _turn(643, (o) => o.i64(thread), (i) {});

/// Another device of the account has read a conversation up to `at`. Whether that is news here.
Future<bool> chatReadUpTo(String address, int at) => _turn(644, (o) {
      o.text(address);
      o.i64(at);
    }, (i) => i.flag());

/// Puts a conversation in the archive, pins it or mutes it, or no longer.
Future<void> chatMark({required int thread, required ChatMark mark, required bool on}) => _turn(645, (o) {
      o.i64(thread);
      o.u8(mark.index);
      o.flag(on);
    }, (i) {});

/// Notes how the conversations stood before the person's words on them were kept.
Future<void> chatsFindMarks() => _turn(646, (o) {}, (i) {});

/// Keeps what is half written in a conversation; nothing, where it is empty.
Future<void> chatDraft(int thread, String text) => _turn(647, (o) {
      o.i64(thread);
      o.text(text);
    }, (i) {});

Future<void> chatsDelete(List<int> threads) => _turn(648, (o) => o.i64s(threads), (i) {});

/// What is held here of the conversations with friends, for another device of the account: the newest `most` of
/// each, of those this device kept at or after `since` and before `before`. All of them where nothing is said.
Future<List<PastChat>> chatsHistory({int? most, int? since, int? before}) => _turn(649, (o) {
      o.maybe(most, (v) => o.u32(v));
      o.maybe(since, (v) => o.i64(v));
      o.maybe(before, (v) => o.i64(v));
    }, (i) => i.list(() => _readPastChat(i)));

/// Keeps what another device of the account holds of a conversation, [`HANDED`] rows at most, each in its place
/// and none twice. `read_at` is how far that device has read it, where it says. How many were new.
Future<int> chatKeepHistory({required String address, required List<PastRow> rows, int? readAt}) => _turn(650, (o) {
      o.text(address);
      o.list(rows, (v) => _putPastRow(o, v));
      o.maybe(readAt, (v) => o.i64(v));
    }, (i) => i.u32());

/// Every conversation there is.
Stream<ChatList> chats() => _watch(651, (o) {}, (i) => _readChatList(i));

/// Each lot of the phone's list. A single updated row begins a reading that does not remove other rows.
Future<PhonePage> listPage({required int view, required List<PhoneLine> lot, required List<int> gone, required bool start, required bool last, int? floor}) => _turn(659, (o) {
      o.u32(view);
      o.list(lot, (v) => _putPhoneLine(o, v));
      o.i64s(gone);
      o.flag(start);
      o.flag(last);
      o.maybe(floor, (v) => o.i64(v));
    }, (i) => _readPhonePage(i));

Future<void> listPagesEnd(int view) => _turn(660, (o) => o.u32(view), (i) {});

/// All the rows on the first turn and then those that changed. None for a choice or links that stayed as they were.
Future<void> listShow({required int view, required String chosen, required String typed, required bool watching, String? open, int? floor, List<ListKind>? kinds, required bool others, String? links, required List<ListItem> put, required List<String> gone}) => _turn(661, (o) {
      o.u32(view);
      o.text(chosen);
      o.text(typed);
      o.flag(watching);
      o.maybe(open, (v) => o.text(v));
      o.maybe(floor, (v) => o.i64(v));
      o.maybe(kinds, (v) => o.list(v, (v) => _putListKind(o, v)));
      o.flag(others);
      o.maybe(links, (v) => o.text(v));
      o.list(put, (v) => _putListItem(o, v));
      o.list(gone, (v) => o.text(v));
    }, (i) {});

/// The list is gone.
Future<void> listEnd(int view) => _turn(662, (o) => o.u32(view), (i) {});

Future<void> listMotion(int view, ListMotion motion) => _turn(663, (o) {
      o.u32(view);
      o.u8(motion.index);
    }, (i) {});

/// A press that will read this row, including where the phone answers a little later.
Future<void> listPress(int view, String key) => _turn(664, (o) {
      o.u32(view);
      o.text(key);
    }, (i) {});

/// Every unread row of the tab, including what has not yet been drawn. The same rule as its badge.
Future<List<String>> listReadAll(int view, String chosen) => _turn(665, (o) {
      o.u32(view);
      o.text(chosen);
    }, (i) => i.list(() => i.text()));

/// Conversations that can be selected as a group in this tab, regardless of its search.
Future<List<int>> listSelect(int view, String chosen) => _turn(666, (o) {
      o.u32(view);
      o.text(chosen);
    }, (i) => i.i64s());

/// The new value of the pin, or none if the row has gone.
Future<bool?> listPin(int view, String key) => _turn(667, (o) {
      o.u32(view);
      o.text(key);
    }, (i) => i.maybe(() => i.flag()));

/// The new value of the mute, or none if the row has gone.
Future<bool?> listMute(int view, String key) => _turn(668, (o) {
      o.u32(view);
      o.text(key);
    }, (i) => i.maybe(() => i.flag()));

/// The new archive state of the row.
Future<bool?> listArchive(int view, String key) => _turn(669, (o) {
      o.u32(view);
      o.text(key);
    }, (i) => i.maybe(() => i.flag()));

/// The sizes of the tabs and what Mark all read would read, in each.
Stream<List<ListBadge>> badges(int view) => _watch(670, (o) => o.u32(view), (i) => i.list(() => _readListBadge(i)));

/// The chosen tab and search of one open list, in order. Remove the changed and gone keys, then insert in the places given.
Stream<ListNews> chatList(int view) => _watch(671, (o) => o.u32(view), (i) => _readListNews(i));

/// Opens a chat under a number of the caller's. `own` is its conversation where the core has that, whose newest `most`
/// messages are read; those of any other come by [`open_chat_put`].
Future<void> openChat({required int chat, int? own, required ChatKind kind, required bool folds, required int most, required List<Ahead> calendar}) => _turn(673, (o) {
      o.u32(chat);
      o.maybe(own, (v) => o.i64(v));
      o.u8(kind.index);
      o.flag(folds);
      o.u32(most);
      o.list(calendar, (v) => _putAhead(o, v));
    }, (i) {});

/// It is found to be of another kind, or its reactions are put on their messages now, or no longer.
Future<void> openChatAs({required int chat, required ChatKind kind, required bool folds}) => _turn(674, (o) {
      o.u32(chat);
      o.u8(kind.index);
      o.flag(folds);
    }, (i) {});

/// Messages that came or are not as they were, the oldest first, and the keys of those that are gone. `older`: whether
/// there are older ones than those here, which is said as they are read.
Future<void> openChatPut({required int chat, required List<Said> put, required List<String> gone, bool? older}) => _turn(675, (o) {
      o.u32(chat);
      o.list(put, (v) => _putSaid(o, v));
      o.list(gone, (v) => o.text(v));
      o.maybe(older, (v) => o.flag(v));
    }, (i) {});

/// The lines that stand among its messages and are none, all of them. One is shown once the messages of its time are.
Future<void> openChatLines(int chat, List<Said> lines) => _turn(676, (o) {
      o.u32(chat);
      o.list(lines, (v) => _putSaid(o, v));
    }, (i) {});

/// Reads the `most` messages before those that are here, where the core has them.
Future<void> openChatOlder(int chat, int most) => _turn(677, (o) {
      o.u32(chat);
      o.u32(most);
    }, (i) {});

/// Shows a message as on its way, until it comes as sent or was not heard of for too long. One that failed is taken away as
/// any other.
Future<void> openChatSends(int chat, Said said) => _turn(678, (o) {
      o.u32(chat);
      _putSaid(o, said);
    }, (i) {});

/// The chat is in front of the person: whether there is anything in it to be told read.
Future<bool> openChatRead(int chat) => _turn(679, (o) => o.u32(chat), (i) => i.flag());

Future<void> openChatEnd(int chat) => _turn(680, (o) => o.u32(chat), (i) {});

/// What is in an open chat, once that is known.
Stream<OpenNews> openChatRows(int chat) => _watch(681, (o) => o.u32(chat), (i) => _readOpenNews(i));

/// Begins with what was kept, and does what became due meanwhile.
Future<void> laterBegin() => _turn(699, (o) {}, (i) {});

/// Keeps a message to go at a time, and answers what it is known by.
Future<String> schedule({required String kind, required String target, required String who, required String text, required int at}) => _turn(700, (o) {
      o.text(kind);
      o.text(target);
      o.text(who);
      o.text(text);
      o.i64(at);
    }, (i) => i.text());

Future<void> scheduleCancel(String id) => _turn(701, (o) => o.text(id), (i) {});

/// Sets another time for a message, which has another name from then on. False where it is being sent, or is no longer
/// there.
Future<bool> scheduleMove(String id, int at) => _turn(702, (o) {
      o.text(id);
      o.i64(at);
    }, (i) => i.flag());

/// Sends one now, however often it failed, where it is still there and not on its way.
Future<void> scheduleNow(String id) => _turn(703, (o) => o.text(id), (i) {});

/// One that was asked to be sent ([`planned_due`]) went, or `failed` says why it did not.
Future<void> scheduleWent(String id, String? failed) => _turn(704, (o) {
      o.text(id);
      o.maybe(failed, (v) => o.text(v));
    }, (i) {});

/// Puts a chat away until a time, or one of its messages with its words. `title` is what the chat is called.
Future<void> snooze({required String key, required int until, required String title, required String words}) => _turn(705, (o) {
      o.text(key);
      o.i64(until);
      o.text(title);
      o.text(words);
    }, (i) {});

/// Brings one back now, and nobody is told.
Future<void> unsnooze(String key) => _turn(706, (o) => o.text(key), (i) {});

/// A chat was opened: it goes back to its place.
Future<void> snoozeOpened(String chat) => _turn(707, (o) => o.text(chat), (i) {});

/// A message that is back was shown, or put away for good.
Future<void> snoozeDismiss(String key) => _turn(708, (o) => o.text(key), (i) {});

/// Takes over what another device of the account has put away in spaces, and until when: all of it, so what it had before
/// and no longer has is back.
Future<void> snoozeMirror(List<PutAway> away) => _turn(709, (o) => o.list(away, (v) => _putPutAway(o, v)), (i) {});

/// The messages that wait, the soonest first.
Stream<List<ScheduledMessage>> scheduled() => _watch(710, (o) {}, (i) => i.list(() => _readScheduledMessage(i)));

Stream<Away> snoozed() => _watch(711, (o) {}, (i) => _readAway(i));

Future<void> personalSpacesBegin() => _turn(718, (o) {}, (i) {});

Future<void> personalSpacesEnd() => _turn(719, (o) {}, (i) {});

/// The seeds currently on the device, including those that came with circles.
Future<void> spacesPresent(List<String> seeds) => _turn(720, (o) => o.list(seeds, (v) => o.text(v)), (i) {});

Future<CallChannel> spaceMake({required String name, required String owner, required SpaceKind kind}) => _turn(721, (o) {
      o.text(name);
      o.text(owner);
      o.u8(kind.index);
    }, (i) => _readCallChannel(i));

Future<bool> spaceTake(CallChannel space, bool fromPhone) => _turn(722, (o) {
      _putCallChannel(o, space);
      o.flag(fromPhone);
    }, (i) => i.flag());

Future<void> spaceForget(String seed, bool mine) => _turn(723, (o) {
      o.text(seed);
      o.flag(mine);
    }, (i) {});

/// Removes first, then takes only spaces newer than their last removal.
Future<List<String>> spacesTakeStandings(List<SpaceTime> left, List<SpaceHeld> held) => _turn(724, (o) {
      o.list(left, (v) => _putSpaceTime(o, v));
      o.list(held, (v) => _putSpaceHeld(o, v));
    }, (i) => i.list(() => i.text()));

Future<void> spaceArchive(String seed, bool on) => _turn(725, (o) {
      o.text(seed);
      o.flag(on);
    }, (i) {});

Future<double> spaceVolume(String id, double volume) => _turn(726, (o) {
      o.text(id);
      o.f64(volume);
    }, (i) => i.f64());

Future<void> spaceSilence(String id, bool on) => _turn(727, (o) {
      o.text(id);
      o.flag(on);
    }, (i) {});

Future<void> spaceSeen(String room) => _turn(728, (o) => o.text(room), (i) {});

Future<void> spaceListen(String seed, int? newest) => _turn(729, (o) {
      o.text(seed);
      o.maybe(newest, (v) => o.i64(v));
    }, (i) {});

Future<bool> spaceMarkRead({required String seed, int? newest, required bool local}) => _turn(730, (o) {
      o.text(seed);
      o.maybe(newest, (v) => o.i64(v));
      o.flag(local);
    }, (i) => i.flag());

Stream<PersonalSpaces> personalSpaces() => _watch(731, (o) {}, (i) => _readPersonalSpaces(i));

/// Forget the run's key and outstanding requests across account changes.
Future<void> spaceTextEnd() => _turn(764, (o) {}, (i) {});

Future<TextActions?> spaceTextAdd({required TextSpace space, required String name, required String number, String? member}) => _turn(765, (o) {
      _putTextSpace(o, space);
      o.text(name);
      o.text(number);
      o.maybe(member, (v) => o.text(v));
    }, (i) => i.maybe(() => _readTextActions(i)));

Future<TextActions> spaceTextRemove({required TextSpace space, required String number, required bool tell}) => _turn(766, (o) {
      _putTextSpace(o, space);
      o.text(number);
      o.flag(tell);
    }, (i) => _readTextActions(i));

Future<List<String>> spaceTextAsk(TextSpace space, List<String> present) => _turn(767, (o) {
      _putTextSpace(o, space);
      o.list(present, (v) => o.text(v));
    }, (i) => i.list(() => i.text()));

/// Only the named phone may ask; only a person asked in this space may give it a number, once per run.
Future<TextActions?> spaceTextSignal({required TextSpace space, required String from, required String said, String? own, required String name, required String username, required String fallback}) => _turn(768, (o) {
      _putTextSpace(o, space);
      o.text(from);
      o.text(said);
      o.maybe(own, (v) => o.text(v));
      o.text(name);
      o.text(username);
      o.text(fallback);
    }, (i) => i.maybe(() => _readTextActions(i)));

Future<List<TextRecipients>> spaceTextForward(TextSpace space, List<TextLine> fresh) => _turn(769, (o) {
      _putTextSpace(o, space);
      o.list(fresh, (v) => _putTextLine(o, v));
    }, (i) => i.list(() => _readTextRecipients(i)));

Future<TextActions?> spaceTextReceive({required TextSpace space, required String number, required List<ReceivedText> got}) => _turn(770, (o) {
      _putTextSpace(o, space);
      o.text(number);
      o.list(got, (v) => _putReceivedText(o, v));
    }, (i) => i.maybe(() => _readTextActions(i)));

/// Begins with what is kept of spaces in the device's database, which is at `file` where nothing else opened it yet;
/// without one, in the blocks the core began with.
Future<void> roomsBegin(String? file) => _turn(819, (o) => o.maybe(file, (v) => o.text(v)), (i) {});

/// Tells which ids people had before, each with the one it is now; and what someone is called whose name is unfit to
/// show, with `{id}` for the start of their id.
Future<void> roomsNames({required List<String> was, required List<String> now, required String standIn}) => _turn(820, (o) {
      o.list(was, (v) => o.text(v));
      o.list(now, (v) => o.text(v));
      o.text(standIn);
    }, (i) {});

/// Takes in what an earlier version kept of a space, or wrote since: the file with its messages, the one beside it,
/// and the app's choices about it, as they are. That is done before anything of the space is heard.
Future<void> roomTakeOld({required String space, Uint8List? file, Uint8List? tail, required List<Kept> choices}) => _turn(821, (o) {
      o.text(space);
      o.maybe(file, (v) => o.bytes(v));
      o.maybe(tail, (v) => o.bytes(v));
      o.list(choices, (v) => _putKept(o, v));
    }, (i) {});

/// What an earlier version would not find of a space as it is now, as choices of the app. The one that is named
/// `hangout_<space>_m` is the file with its messages, written whole before the one beside it is deleted.
Future<List<Kept>> roomGiveOld(String space) => _turn(822, (o) => o.text(space), (i) => i.list(() => _readKept(i)));

/// The newest messages kept of a space, whether it has a room now or not. The oldest first.
Future<List<RoomMessage>> roomMessages(String space, int most) => _turn(823, (o) {
      o.text(space);
      o.u32(most);
    }, (i) => i.list(() => _readRoomMessage(i)));

/// Lets go of all that is kept of every space, and of their rooms.
Future<void> roomsForget() => _turn(824, (o) {}, (i) {});

/// Begins a room, which goes by the number `room` from now on: the app's choice, and the same when the core is opened
/// anew, so that whatever watches the room goes on.
Future<void> roomBegin({required int room, required RoomSeat seat, required RoomSpace space, required RoomFacts facts, required RoomWho who}) => _turn(825, (o) {
      o.u32(room);
      _putRoomSeat(o, seat);
      _putRoomSpace(o, space);
      _putRoomFacts(o, facts);
      _putRoomWho(o, who);
    }, (i) {});

/// Leaves a room and lets go of it. What it kept stays.
Future<void> roomEnd(int room) => _turn(826, (o) => o.u32(room), (i) {});

/// Tells what became of the space: it is of another kind, or open to websites, or no longer.
Future<void> roomSpace(int room, RoomSpace space) => _turn(827, (o) {
      o.u32(room);
      _putRoomSpace(o, space);
    }, (i) {});

/// Tells what the circles know of the space, whenever that changes.
Future<void> roomFacts(int room, RoomFacts facts) => _turn(828, (o) {
      o.u32(room);
      _putRoomFacts(o, facts);
    }, (i) {});

/// Tells whether the newest key of the space is missing here: what is said there waits for it. It is told too when
/// any key came.
Future<void> roomLocked(int room, bool locked) => _turn(829, (o) {
      o.u32(room);
      o.flag(locked);
    }, (i) {});

/// Tells the room who this device's person is now. It is said again each time, for it is taken as true for a while.
Future<void> roomWho(int room, RoomWho who) => _turn(830, (o) {
      o.u32(room);
      _putRoomWho(o, who);
    }, (i) {});

/// Goes into the room on the relay, and stays there until it is closed.
Future<void> roomOpen(int room) => _turn(831, (o) => o.u32(room), (i) {});

Future<void> roomClose(int room) => _turn(832, (o) => o.u32(room), (i) {});

/// This device is in the room on the relay, though that was not waited for any more: with these.
Future<void> roomJoined(int room, List<String> there) => _turn(833, (o) {
      o.u32(room);
      o.list(there, (v) => o.text(v));
    }, (i) {});

/// The relay is gone, and the room with it.
Future<void> roomDropped(int room) => _turn(834, (o) => o.u32(room), (i) {});

Future<void> roomCame(int room, String id) => _turn(835, (o) {
      o.u32(room);
      o.text(id);
    }, (i) {});

Future<void> roomWent(int room, String id) => _turn(836, (o) {
      o.u32(room);
      o.text(id);
    }, (i) {});

/// What was said in the room, in the order it came. What the relay kept comes a few hundred at a time: each is checked, and
/// everything else waits for the turn to end.
Future<void> roomHeard(int room, List<RoomPacket> packets) => _turn(837, (o) {
      o.u32(room);
      o.list(packets, (v) => _putRoomPacket(o, v));
    }, (i) {});

/// The relay handed over all it had kept of the room up to `mark`. `room_kept` says whether all of that is kept here too,
/// once that is known.
Future<void> roomCaughtUp(int room, int mark) => _turn(838, (o) {
      o.u32(room);
      o.i64(mark);
    }, (i) {});

/// Asks the relay and those who are there for everything again. `room_done` says whether all of it came.
Future<void> roomAgain(int room, int task) => _turn(839, (o) {
      o.u32(room);
      o.u32(task);
    }, (i) {});

/// Says again what this person said in a blend in the last month, for its key was another than the others had.
/// Whether that was done.
Future<bool> roomSayAgain(int room) => _turn(840, (o) => o.u32(room), (i) => i.flag());

/// Says a message, given as it is said in the room: a poll, a file and an agent's word are messages too. What `draft`
/// lacks of its id, its time, its writer's name and what it answers is filled in. Of an agent's the app has found out
/// that it may, and to one that is paid for, or that pages read, it has added what shows so (`pr` and `im`). Whether it
/// is said.
Future<bool> roomSay(int room, String draft) => _turn(841, (o) {
      o.u32(room);
      o.text(draft);
    }, (i) => i.flag());

/// Whether `room_say` would say it, for one that is to be paid for first.
Future<bool> roomMaySay(int room, String draft) => _turn(842, (o) {
      o.u32(room);
      o.text(draft);
    }, (i) => i.flag());

/// Changes the words of a message, with whom they mention as a message has it.
Future<bool> roomEdit({required int room, required String id, required String words, required String mentions}) => _turn(843, (o) {
      o.u32(room);
      o.text(id);
      o.text(words);
      o.text(mentions);
    }, (i) => i.flag());

/// Takes a message away, out of the chat or from among those that wait for a moderator.
Future<bool> roomDelete(int room, String id) => _turn(844, (o) {
      o.u32(room);
      o.text(id);
    }, (i) => i.flag());

Future<bool> roomVote({required int room, required String poll, required Uint8List choices}) => _turn(845, (o) {
      o.u32(room);
      o.text(poll);
      o.bytes(choices);
    }, (i) => i.flag());

/// Puts an emoji on a message, or takes it off again.
Future<bool> roomReact({required int room, required String id, required String emoji}) => _turn(846, (o) {
      o.u32(room);
      o.text(id);
      o.text(emoji);
    }, (i) => i.flag());

/// Tells the others of a tip this person gave.
Future<void> roomTip({required int room, required String id, required String tip, required int amount}) => _turn(847, (o) {
      o.u32(room);
      o.text(id);
      o.text(tip);
      o.i64(amount);
    }, (i) {});

/// Says something another part of the app has to say there, as a packet in JSON: that somebody is typing, a picture,
/// what a blend's circles tell one another. `keep`: for those who come later too.
Future<void> roomTell({required int room, required String packet, required bool keep}) => _turn(848, (o) {
      o.u32(room);
      o.text(packet);
      o.flag(keep);
    }, (i) {});

/// In a space open to websites, has a message that is to be said be the circle's alone.
Future<void> roomKeepInside(int room, String id) => _turn(849, (o) {
      o.u32(room);
      o.text(id);
    }, (i) {});

/// Describes the space, or puts a message on top of it; without words neither. As with all that follow, `room_done`
/// says with the `task`'s number whether it was done.
Future<void> roomSetAbout({required int room, required int task, required String words}) => _turn(850, (o) {
      o.u32(room);
      o.u32(task);
      o.text(words);
    }, (i) {});

Future<void> roomSetPin({required int room, required int task, required String id}) => _turn(851, (o) {
      o.u32(room);
      o.u32(task);
      o.text(id);
    }, (i) {});

/// Gives somebody a role.
Future<void> roomSetRole({required int room, required int task, required String id, required String role}) => _turn(852, (o) {
      o.u32(room);
      o.u32(task);
      o.text(id);
      o.text(role);
    }, (i) {});

/// Has the space's `owner`, by the key they had before, make `id` an admin.
Future<void> roomGrant({required int room, required int task, required Uint8List owner, required String id}) => _turn(853, (o) {
      o.u32(room);
      o.u32(task);
      o.bytes(owner);
      o.text(id);
    }, (i) {});

Future<void> roomMute({required int room, required int task, required String id, required bool on}) => _turn(854, (o) {
      o.u32(room);
      o.u32(task);
      o.text(id);
      o.flag(on);
    }, (i) {});

/// Puts somebody out of the space, who may come in again.
Future<bool> roomRemove(int room, String id) => _turn(855, (o) {
      o.u32(room);
      o.text(id);
    }, (i) => i.flag());

Future<void> roomBan({required int room, required int task, required String id, required bool on}) => _turn(856, (o) {
      o.u32(room);
      o.u32(task);
      o.text(id);
      o.flag(on);
    }, (i) {});

/// Makes a role, given in JSON as a roster has it, or changes the one with its id.
Future<void> roomSaveRole({required int room, required int task, required String role}) => _turn(857, (o) {
      o.u32(room);
      o.u32(task);
      o.text(role);
    }, (i) {});

Future<void> roomDeleteRole({required int room, required int task, required String id}) => _turn(858, (o) {
      o.u32(room);
      o.u32(task);
      o.text(id);
    }, (i) {});

/// Has only some speak in the space and the rest listen, or everyone speak again.
Future<void> roomSetStage({required int room, required int task, required bool on}) => _turn(859, (o) {
      o.u32(room);
      o.u32(task);
      o.flag(on);
    }, (i) {});

/// The role of whoever is given none.
Future<void> roomSetNewcomer({required int room, required int task, required String role}) => _turn(860, (o) {
      o.u32(room);
      o.u32(task);
      o.text(role);
    }, (i) {});

/// Sets the automod's rules, given in JSON.
Future<void> roomSetAutomod({required int room, required int task, required String rules}) => _turn(861, (o) {
      o.u32(room);
      o.u32(task);
      o.text(rules);
    }, (i) {});

/// Lets a message through that waits for a moderator.
Future<void> roomApprove({required int room, required int task, required String id}) => _turn(862, (o) {
      o.u32(room);
      o.u32(task);
      o.text(id);
    }, (i) {});

/// What a room has to show.
Stream<RoomShows> room(int number) => _watch(863, (o) => o.u32(number), (i) => _readRoomShows(i));

/// Takes a call in before the microphone starts.
Future<void> callBegin({required int call, required CallChannel channel, required CallSeat seat}) => _turn(874, (o) {
      o.u32(call);
      _putCallChannel(o, channel);
      _putCallSeat(o, seat);
    }, (i) {});

/// The keys the chat of this one blend holds, with the time its newest came.
Future<void> callBlend({required int call, required List<int> epochs, required List<Uint8List> keys, required int newestAt}) => _turn(875, (o) {
      o.u32(call);
      o.i64s(epochs);
      o.list(keys, (v) => o.bytes(v));
      o.i64(newestAt);
    }, (i) {});

Future<void> callRights(int call, CallRights rights) => _turn(876, (o) {
      o.u32(call);
      _putCallRights(o, rights);
    }, (i) {});

Future<void> callEnter({required int call, required bool video, required bool moving}) => _turn(877, (o) {
      o.u32(call);
      o.flag(video);
      o.flag(moving);
    }, (i) {});

Future<void> callStarted(int call) => _turn(878, (o) => o.u32(call), (i) {});

Future<void> callEntered(int call, List<String> there) => _turn(879, (o) {
      o.u32(call);
      o.list(there, (v) => o.text(v));
    }, (i) {});

Future<void> callLeave(int call, bool quiet) => _turn(880, (o) {
      o.u32(call);
      o.flag(quiet);
    }, (i) {});

Future<void> callEvent({required int call, required CallEvent event, required String person, required List<String> there}) => _turn(881, (o) {
      o.u32(call);
      o.u8(event.index);
      o.text(person);
      o.list(there, (v) => o.text(v));
    }, (i) {});

/// A packet from the room, still sealed.
Future<void> callPacket({required int call, required String from, required Uint8List sealed}) => _turn(882, (o) {
      o.u32(call);
      o.text(from);
      o.bytes(sealed);
    }, (i) {});

Future<void> callDescribed({required int call, required int line, required String words}) => _turn(883, (o) {
      o.u32(call);
      o.u32(line);
      o.text(words);
    }, (i) {});

Future<void> callCandidate({required int call, required int line, required String candidate}) => _turn(884, (o) {
      o.u32(call);
      o.u32(line);
      o.text(candidate);
    }, (i) {});

Future<void> callPaths(int call, List<CallPath> paths) => _turn(885, (o) {
      o.u32(call);
      o.list(paths, (v) => _putCallPath(o, v));
    }, (i) {});

Future<void> callChange({required int call, required CallAction action, required bool on}) => _turn(886, (o) {
      o.u32(call);
      o.u8(action.index);
      o.flag(on);
    }, (i) {});

Future<bool> callShare(int call, bool sound) => _turn(887, (o) {
      o.u32(call);
      o.flag(sound);
    }, (i) => i.flag());

Future<void> callSharing({required int call, required bool on, required bool sound}) => _turn(888, (o) {
      o.u32(call);
      o.flag(on);
      o.flag(sound);
    }, (i) {});

Future<void> callRecord(int call, CallRecording? recording) => _turn(889, (o) {
      o.u32(call);
      o.maybe(recording, (v) => _putCallRecording(o, v));
    }, (i) {});

Future<void> callConsent({required int call, required String id, required bool yes}) => _turn(890, (o) {
      o.u32(call);
      o.text(id);
      o.flag(yes);
    }, (i) {});

Future<void> callCaption({required int call, required String words, required bool done}) => _turn(891, (o) {
      o.u32(call);
      o.text(words);
      o.flag(done);
    }, (i) {});

Future<void> callSay(int call, String packet) => _turn(892, (o) {
      o.u32(call);
      o.text(packet);
    }, (i) {});

/// A gesture. Its number follows the finger even if another one comes down before it is lifted.
Future<void> callWhisper({required int call, required int gesture, required WhisperAction action, required String person, required bool able}) => _turn(893, (o) {
      o.u32(call);
      o.u32(gesture);
      o.u8(action.index);
      o.text(person);
      o.flag(able);
    }, (i) {});

/// What changed in the call. Nothing crosses for another caption or frame of audio.
Stream<CallNews> callNews(int call) => _watch(894, (o) => o.u32(call), (i) => _readCallNews(i));

/// Starts watching for calls elsewhere. A device that is not watching can still send a command.
Future<void> remoteBegin({required String device, required String name, required bool watch, required bool probe}) => _turn(895, (o) {
      o.text(device);
      o.text(name);
      o.flag(watch);
      o.flag(probe);
    }, (i) {});

Future<void> remoteEnd() => _turn(896, (o) {}, (i) {});

Future<void> remoteHere(RemoteVoice? here) => _turn(897, (o) => o.maybe(here, (v) => _putRemoteVoice(o, v)), (i) {});

Future<void> remoteBack() => _turn(898, (o) {}, (i) {});

Future<void> remoteHeard({required bool mine, required int time, required String packet}) => _turn(899, (o) {
      o.flag(mine);
      o.i64(time);
      o.text(packet);
    }, (i) {});

Future<void> remoteAsk({required String device, required RemoteCommand command, required int value}) => _turn(900, (o) {
      o.text(device);
      o.u8(command.index);
      o.i64(value);
    }, (i) {});

Future<void> remoteMoved(String device, String room) => _turn(901, (o) {
      o.text(device);
      o.text(room);
    }, (i) {});

Future<void> remoteHide(String device) => _turn(902, (o) => o.text(device), (i) {});

Stream<RemoteCalls?> remoteCalls() => _watch(903, (o) {}, (i) => i.maybe(() => _readRemoteCalls(i)));

Future<void> ringsBegin(String me, List<String> own) => _turn(904, (o) {
      o.text(me);
      o.list(own, (v) => o.text(v));
    }, (i) {});

Future<void> ringMoved(CallChannel channel) => _turn(905, (o) => _putCallChannel(o, channel), (i) {});

Future<void> ringNoted(String? empty) => _turn(906, (o) => o.maybe(empty, (v) => o.text(v)), (i) {});

Future<void> ringOffer(CallChannel channel, String from) => _turn(907, (o) {
      _putCallChannel(o, channel);
      o.text(from);
    }, (i) {});

Future<void> ringTaken(String seed) => _turn(908, (o) => o.text(seed), (i) {});

Future<void> ringDismiss(String seed) => _turn(909, (o) => o.text(seed), (i) {});

/// The room this device must come into before it can ring a friend.
Future<RingStart> ringFriend({required String me, required CallFriend friend, required bool video}) => _turn(910, (o) {
      o.text(me);
      _putCallFriend(o, friend);
      o.flag(video);
    }, (i) => _readRingStart(i));

Future<List<RingSend>> ringGroup({required String me, required String id, required List<String> members, required String name}) => _turn(911, (o) {
      o.text(me);
      o.text(id);
      o.list(members, (v) => o.text(v));
      o.text(name);
    }, (i) => i.list(() => _readRingSend(i)));

Future<void> ringGroupSent(String id, int reached) => _turn(912, (o) {
      o.text(id);
      o.u32(reached);
    }, (i) {});

Future<void> ringJoining(CallChannel channel) => _turn(913, (o) => _putCallChannel(o, channel), (i) {});

Future<RingSend?> ringCameIn(String room, String name) => _turn(914, (o) {
      o.text(room);
      o.text(name);
    }, (i) => i.maybe(() => _readRingSend(i)));

/// A late answer for a previous ring is of no use for this one.
Future<void> ringSent(String number, bool reached) => _turn(915, (o) {
      o.text(number);
      o.flag(reached);
    }, (i) {});

Future<void> ringMet(String room) => _turn(916, (o) => o.text(room), (i) {});

Future<void> ringLeft(String room) => _turn(917, (o) => o.text(room), (i) {});

/// An answer from the system call screen can arrive after the ring has gone.
Future<void> ringAnswered(CallRing ring) => _turn(918, (o) => _putCallRing(o, ring), (i) {});

Future<void> ringHeard(IncomingRing incoming) => _turn(919, (o) => _putIncomingRing(o, incoming), (i) {});

Stream<String?> movedRoom() => _watch(920, (o) {}, (i) => i.maybe(() => i.text()));

Stream<CallRings> callRings() => _watch(921, (o) {}, (i) => _readCallRings(i));

Future<void> deckBegin({required int call, required String me, required bool opens}) => _turn(935, (o) {
      o.u32(call);
      o.text(me);
      o.flag(opens);
    }, (i) {});

Future<void> deckEnd(int call) => _turn(936, (o) => o.u32(call), (i) {});

Future<DeckChange?> deckHeard({required int call, SongHeard? heard, required int now}) => _turn(937, (o) {
      o.u32(call);
      o.maybe(heard, (v) => _putSongHeard(o, v));
      o.i64(now);
    }, (i) => i.maybe(() => _readDeckChange(i)));

Future<DeckChange?> deckAsk({required int call, required String from, required String data, required int now}) => _turn(938, (o) {
      o.u32(call);
      o.text(from);
      o.text(data);
      o.i64(now);
    }, (i) => i.maybe(() => _readDeckChange(i)));

Future<DeckChange?> deckAdd({required int call, required String by, required SongInfo song, required int now}) => _turn(939, (o) {
      o.u32(call);
      o.text(by);
      _putSongInfo(o, song);
      o.i64(now);
    }, (i) => i.maybe(() => _readDeckChange(i)));

Future<DeckChange?> deckKnown({required int call, required int id, required SongInfo song, required int now}) => _turn(940, (o) {
      o.u32(call);
      o.i64(id);
      _putSongInfo(o, song);
      o.i64(now);
    }, (i) => i.maybe(() => _readDeckChange(i)));

/// Begins with what was kept: the texts, copies and read marks that nobody said they have, and the askings of the
/// account's other devices that are open. What is of the conversations waits until those are open. `phone`: this device
/// keeps the records for numbers and acts on them. Any other goes by usernames alone.
Future<void> friendsBegin(bool phone, Routes routes) => _turn(987, (o) {
      o.flag(phone);
      _putRoutes(o, routes);
    }, (i) {});

Future<void> friendsEnd() => _turn(988, (o) {}, (i) {});

/// The account is signed out of: what is left of its copies, its marks and its catching up is nobody's.
Future<void> friendsForget() => _turn(989, (o) {}, (i) {});

/// Something about the routes or the people changed, and the routes are as they say now.
Future<void> friendsRoutes(Routes routes) => _turn(990, (o) => _putRoutes(o, routes), (i) {});

/// What went to an install and is still waiting for its answer, as it went. It said that it never came.
Future<Uint8List?> friendsHeldFor(String to, String id) => _turn(991, (o) {
      o.text(to);
      o.text(id);
    }, (i) => i.maybe(() => i.bytes()));

/// Looks whether a relay answers, where that is not known. The person sees something that friends could be offered in.
Future<void> friendsLook() => _turn(992, (o) {}, (i) {});

/// Asks someone to be friends. Where no key of theirs is here this phone's goes first, and the asking waits for
/// theirs. [`friends_did`] says when it is done, as for all that has a ticket.
Future<void> contactAdd(int ticket, String address) => _turn(993, (o) {
      o.u32(ticket);
      o.text(address);
    }, (i) {});

Future<void> contactAccept(String address) => _turn(994, (o) => o.text(address), (i) {});

Future<void> contactDecline(String address) => _turn(995, (o) => o.text(address), (i) {});

/// Stops being friends, or takes the asking back.
Future<void> contactRemove(String address) => _turn(996, (o) => o.text(address), (i) {});

/// Sends words to a friend, or keeps them with the person's notes. It did not go where this is no friend, where no route
/// is up that costs nothing, or where every route refused it, one of them maybe saying why. `tune`: the person's own.
Future<void> friendSend({required int ticket, required String address, required String words, String? tune}) => _turn(997, (o) {
      o.u32(ticket);
      o.text(address);
      o.text(words);
      o.maybe(tune, (v) => o.text(v));
    }, (i) {});

/// Tells a friend who is using the app now that the person is typing to them, or has stopped; and whether they have the
/// conversation open, where that is to be said.
Future<void> friendTypes({required String address, required bool on, bool? here}) => _turn(998, (o) {
      o.text(address);
      o.flag(on);
      o.maybe(here, (v) => o.flag(v));
    }, (i) {});

/// The person has read a conversation up to `at`, or a space, which is `s:` and its seed.
Future<void> friendsRead(String key, int at) => _turn(999, (o) {
      o.text(key);
      o.i64(at);
    }, (i) {});

/// Friends were taken in from the account's kept copy. What they said was passed over while they were nobody here, so
/// all of it is asked for again.
Future<void> friendsCatchUpAgain() => _turn(1000, (o) {}, (i) {});

/// This device has just become one of an account's: it asks for all that the others hold.
Future<void> friendsNowOfAccount() => _turn(1001, (o) {}, (i) {});

/// Where everyone stands, once the records have been read, and again each time they are.
Stream<FriendsNow> friends() => _watch(1002, (o) {}, (i) => _readFriendsNow(i));

/// Signs in with the cookies of a browser, that calls itself `agent` and was at `site`. X wants a passcode too. False
/// where one that it can't do without is missing, and nothing was begun.
Future<bool> linkedSignIn({required LinkedService network, required List<Cookie> cookies, required String passcode, required String agent, required String site}) => _turn(1005, (o) {
      o.u8(network.index);
      o.list(cookies, (v) => _putCookie(o, v));
      o.text(passcode);
      o.text(agent);
      o.text(site);
    }, (i) => i.flag());

/// Has a code made that another device signs this one in by.
Future<void> linkedSignInByCode(LinkedService network) => _turn(1006, (o) => o.u8(network.index), (i) {});

/// Signs in with a phone number: WhatsApp gives a code to type there, and Telegram sends one.
Future<void> linkedSignInByPhone(LinkedService network, String number) => _turn(1007, (o) {
      o.u8(network.index);
      o.text(number);
    }, (i) {});

/// Signs in on a server of Matrix, by its name, its address or a whole id. `plain`: the person was asked, and goes on
/// though anyone on the way there can read it.
Future<void> linkedSignInAt({required String server, required String user, required String password, required bool plain}) => _turn(1008, (o) {
      o.text(server);
      o.text(user);
      o.text(password);
      o.flag(plain);
    }, (i) {});

/// The same in the browser, which comes back to `redirect` with what [`linked_came_back`] takes.
Future<void> linkedSignInByBrowser({required String server, required String redirect, required bool plain}) => _turn(1009, (o) {
      o.text(server);
      o.text(redirect);
      o.flag(plain);
    }, (i) {});

Future<void> linkedCameBack(String token) => _turn(1010, (o) => o.text(token), (i) {});

/// The code that Telegram sent, and the password the person set for their account there.
Future<void> linkedSendCode(String code) => _turn(1011, (o) => o.text(code), (i) {});

Future<void> linkedSendPassword(String password) => _turn(1012, (o) => o.text(password), (i) {});

/// The person begins to sign in to Telegram, or begins again from the number.
Future<void> linkedSignInThere(bool again) => _turn(1013, (o) => o.flag(again), (i) {});

/// The person left the sign-in.
Future<void> linkedLeaveSigning(LinkedService network) => _turn(1014, (o) => o.u8(network.index), (i) {});

/// Has the recovery key of the person's Matrix account sign this device.
Future<void> linkedUnlock(int number, String key) => _turn(1015, (o) {
      o.i64(number);
      o.text(key);
    }, (i) {});

/// Lets another device of the person's in to Telegram, by the link that it shows.
Future<void> linkedApprove(int number, String link) => _turn(1016, (o) {
      o.i64(number);
      o.text(link);
    }, (i) {});

/// Telegram is to look to its connection: the network under the device is another, or it was asleep.
Future<void> linkedLookToIt() => _turn(1017, (o) {}, (i) {});

/// Pins a chat on Telegram itself, or puts it away in the archive there.
Future<void> linkedPinChat({required int number, required String chat, required bool on}) => _turn(1018, (o) {
      o.i64(number);
      o.text(chat);
      o.flag(on);
    }, (i) {});

Future<void> linkedArchive({required int number, required String chat, required bool on}) => _turn(1019, (o) {
      o.i64(number);
      o.text(chat);
      o.flag(on);
    }, (i) {});

/// The person is in this app, or no longer.
Future<void> linkedIsHere(LinkedService network, bool on) => _turn(1020, (o) {
      o.u8(network.index);
      o.flag(on);
    }, (i) {});

/// Asks the helper of an account for something the account has no part in: `args` is a JSON object.
/// [`linked_answered`](crate::running::linked_answered) has the answer under `number`.
Future<void> linkedAsk({required LinkedService network, required int number, required String op, required String args}) => _turn(1021, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(op);
      o.text(args);
    }, (i) {});

/// Looks up people in the network's own directory.
Future<void> linkedLookUp({required LinkedService network, required int number, required String query}) => _turn(1022, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(query);
    }, (i) {});

/// Blocks someone at the network itself, or no longer.
Future<void> linkedBlock({required LinkedService network, required int number, required String who, required bool on}) => _turn(1023, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(who);
      o.flag(on);
    }, (i) {});

Future<void> linkedBlocked(LinkedService network, int number) => _turn(1024, (o) {
      o.u8(network.index);
      o.i64(number);
    }, (i) {});

Future<void> linkedGroup({required LinkedService network, required int number, required String chat}) => _turn(1025, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(chat);
    }, (i) {});

Future<void> linkedChangeGroup({required LinkedService network, required int number, required String chat, required LinkedGroupChange change}) => _turn(1026, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(chat);
      _putLinkedGroupChange(o, change);
    }, (i) {});

/// Checks the helper named by this build each time it is to start.
Future<HelperWork> helperWant({required String name, required HelperFilePin pin, int? size}) => _turn(1029, (o) {
      o.text(name);
      _putHelperFilePin(o, pin);
      o.maybe(size, (v) => o.i64(v));
    }, (i) => _readHelperWork(i));

/// A file operation finished. Neither a partial file nor an unchecked one is ever handed back to run.
Future<HelperWork> helperDid({required String name, required HelperTask task, required int size, required String sha}) => _turn(1030, (o) {
      o.text(name);
      o.u8(task.index);
      o.i64(size);
      o.text(sha);
    }, (i) => _readHelperWork(i));

/// The caller stopped waiting or could not finish a file operation.
Future<void> helperCancel(String name) => _turn(1031, (o) => o.text(name), (i) {});

/// Begins an account with what is kept of it in the device's database. The file `old_form` has it as an older version of
/// the app keeps it, and is taken in where such a version wrote it. `off` and `hidden` are the workspaces the person
/// switched off, and took off the rail. `leaving`: it was signed out of, and no helper was told of that. `client` is for
/// Telegram alone. What the app keeps of messages that were chosen comes back, as it was last given to [`linked_keep_chosen`].
Future<String?> linkedBegin({required LinkedService network, String? oldForm, required List<String> off, required List<String> hidden, required bool leaving, LinkedClient? client}) => _turn(1067, (o) {
      o.u8(network.index);
      o.maybe(oldForm, (v) => o.text(v));
      o.list(off, (v) => o.text(v));
      o.list(hidden, (v) => o.text(v));
      o.flag(leaving);
      o.maybe(client, (v) => _putLinkedClient(o, v));
    }, (i) => i.maybe(() => i.text()));

/// Lets go of an account, which stays kept.
Future<void> linkedEnd(LinkedService network) => _turn(1068, (o) => o.u8(network.index), (i) {});

/// Keeps the accounts as an older version does, unless that was done less than `after` milliseconds ago and nothing was
/// deleted since.
Future<void> linkedKeepOldForm(int after) => _turn(1069, (o) => o.i64(after), (i) {});

/// Keeps what the app holds of messages that were chosen; none for nothing.
Future<void> linkedKeepChosen(LinkedService network, String? said) => _turn(1070, (o) {
      o.u8(network.index);
      o.maybe(said, (v) => o.text(v));
    }, (i) {});

/// The account's helper runs, and hears what [`linked_say`] gives. It is told first of a sign-out that is still untold.
Future<void> linkedStarted(LinkedService network) => _turn(1071, (o) => o.u8(network.index), (i) {});

/// A line the helper said. Whether it said something new: a message that was held already is none.
Future<bool> linkedCame(LinkedService network, String line) => _turn(1072, (o) {
      o.u8(network.index);
      o.text(line);
    }, (i) => i.flag());

/// The helper ended. Nothing it was asked will be answered.
Future<void> linkedLost(LinkedService network) => _turn(1073, (o) => o.u8(network.index), (i) {});

/// The person signed out: all that is held and kept of the account goes, and the helper is told as soon as one hears it.
/// It is done once one was told; refused where none is there to be, which the next one is.
Future<void> linkedSignOut(LinkedService network, int number) => _turn(1074, (o) {
      o.u8(network.index);
      o.i64(number);
    }, (i) {});

/// Asks the helper whether its service still answers. [`linked_pinged`] has what it says, under `number`.
Future<void> linkedPing({required LinkedService network, required int number, required bool byHand}) => _turn(1075, (o) {
      o.u8(network.index);
      o.u32(number);
      o.flag(byHand);
    }, (i) {});

/// Whether something is on its way to the helper that is not to be cut short.
Future<bool> linkedIsBusy(LinkedService network) => _turn(1076, (o) => o.u8(network.index), (i) => i.flag());

/// The chat that is on screen: what comes in it is not counted as unread.
Future<void> linkedWatch(LinkedService network, String? chat) => _turn(1077, (o) {
      o.u8(network.index);
      o.maybe(chat, (v) => o.text(v));
    }, (i) {});

/// Has the feed give these chats' messages from now on.
Future<void> linkedOpen(LinkedService network, List<String> chats) => _turn(1078, (o) {
      o.u8(network.index);
      o.list(chats, (v) => o.text(v));
    }, (i) {});

/// The newest messages of a chat, for this once.
Future<List<LinkedMessage>> linkedMessages({required LinkedService network, required String chat, required int newest}) => _turn(1079, (o) {
      o.u8(network.index);
      o.text(chat);
      o.u32(newest);
    }, (i) => i.list(() => _readLinkedMessage(i)));

/// Messages and chats as a helper gives them, a JSON list, made ready to be shown and kept nowhere.
Future<List<LinkedMessage>> linkedDraw({required LinkedService network, required String chat, required String messages}) => _turn(1080, (o) {
      o.u8(network.index);
      o.text(chat);
      o.text(messages);
    }, (i) => i.list(() => _readLinkedMessage(i)));

Future<List<LinkedChat>> linkedDrawChats(LinkedService network, String chats) => _turn(1081, (o) {
      o.u8(network.index);
      o.text(chats);
    }, (i) => i.list(() => _readLinkedChat(i)));

/// The workspaces the person switched off, and those they took off the rail.
Future<void> linkedChosen({required LinkedService network, required List<String> off, required List<String> hidden}) => _turn(1082, (o) {
      o.u8(network.index);
      o.list(off, (v) => o.text(v));
      o.list(hidden, (v) => o.text(v));
    }, (i) {});

/// Sends words. They show at once as on their way.
Future<void> linkedSend({required LinkedService network, required int number, required String chat, required LinkedWords words}) => _turn(1083, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(chat);
      _putLinkedWords(o, words);
    }, (i) {});

/// Sends a file, with the words that go with it.
Future<void> linkedSendFile({required LinkedService network, required int number, required String chat, required LinkedFile file, required LinkedWords words, required bool sticker}) => _turn(1084, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(chat);
      _putLinkedFile(o, file);
      _putLinkedWords(o, words);
      o.flag(sticker);
    }, (i) {});

Future<void> linkedReact({required LinkedService network, required int number, required String chat, required String id, required String emoji, required bool takes}) => _turn(1085, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(chat);
      o.text(id);
      o.text(emoji);
      o.flag(takes);
    }, (i) {});

Future<void> linkedReword({required LinkedService network, required int number, required String chat, required String id, required String text, required List<LinkedMention> mentions}) => _turn(1086, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(chat);
      o.text(id);
      o.text(text);
      o.list(mentions, (v) => _putLinkedMention(o, v));
    }, (i) {});

/// Takes a message back for everyone, or lets go of it here alone.
Future<void> linkedDelete({required LinkedService network, required int number, required String chat, required String id, required bool everyone}) => _turn(1087, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(chat);
      o.text(id);
      o.flag(everyone);
    }, (i) {});

/// Lets go of a chat with its messages, for the account alone.
Future<void> linkedDeleteChat({required LinkedService network, required int number, required String chat}) => _turn(1088, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(chat);
    }, (i) {});

/// The person writes in a chat.
Future<void> linkedTyping(LinkedService network, String chat) => _turn(1089, (o) {
      o.u8(network.index);
      o.text(chat);
    }, (i) {});

/// Has a chat's messages brought where few are held, or those before the oldest of them.
Future<void> linkedLoad({required LinkedService network, required int number, required String chat, required bool older}) => _turn(1090, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(chat);
      o.flag(older);
    }, (i) {});

/// Has a page of a thread brought, from where the one before it ended, or the messages around one.
Future<void> linkedLoadThread({required LinkedService network, required int number, required String chat, required String root, required String cursor, required String around}) => _turn(1091, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(chat);
      o.text(root);
      o.text(cursor);
      o.text(around);
    }, (i) {});

Future<void> linkedRead({required LinkedService network, required List<String> chats, required LinkedReading how}) => _turn(1092, (o) {
      o.u8(network.index);
      o.list(chats, (v) => o.text(v));
      o.u8(how.index);
    }, (i) {});

/// Replies in a thread were read up to one.
Future<void> linkedReadThread({required LinkedService network, required String chat, required String root, required String upto}) => _turn(1093, (o) {
      o.u8(network.index);
      o.text(chat);
      o.text(root);
      o.text(upto);
    }, (i) {});

/// Has the channels of a workspace listed, where that was a while ago: those the account is in, or with `all` every one.
Future<void> linkedChannels({required LinkedService network, required int number, required String workspace, required bool all}) => _turn(1094, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(workspace);
      o.flag(all);
    }, (i) {});

/// Finds the chat with someone, or has the service open one. Nothing is written in it.
Future<void> linkedOpenDirect({required LinkedService network, required int number, String? workspace, required String who, required String name}) => _turn(1095, (o) {
      o.u8(network.index);
      o.i64(number);
      o.maybe(workspace, (v) => o.text(v));
      o.text(who);
      o.text(name);
    }, (i) {});

Future<void> linkedJoin({required LinkedService network, required int number, required String chat}) => _turn(1096, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(chat);
    }, (i) {});

Future<void> linkedLeave({required LinkedService network, required int number, required String chat}) => _turn(1097, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(chat);
    }, (i) {});

Future<void> linkedMakeChannel({required LinkedService network, required int number, required String workspace, required String name, required bool private}) => _turn(1098, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(workspace);
      o.text(name);
      o.flag(private);
    }, (i) {});

Future<void> linkedSetTopic({required LinkedService network, required int number, required String chat, required String topic}) => _turn(1099, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(chat);
      o.text(topic);
    }, (i) {});

Future<void> linkedSetPurpose({required LinkedService network, required int number, required String chat, required String purpose}) => _turn(1100, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(chat);
      o.text(purpose);
    }, (i) {});

/// The messages pinned in a chat, the newest first.
Future<void> linkedPins({required LinkedService network, required int number, required String chat}) => _turn(1101, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(chat);
    }, (i) {});

Future<void> linkedPin({required LinkedService network, required int number, required String chat, required String id, required bool takes}) => _turn(1102, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(chat);
      o.text(id);
      o.flag(takes);
    }, (i) {});

/// Messages with these words in them, the newest first.
Future<void> linkedSearch({required LinkedService network, required int number, required String workspace, required String words}) => _turn(1103, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(workspace);
      o.text(words);
    }, (i) {});

/// The people of a workspace with these letters in their name; everyone for none.
Future<void> linkedMembers({required LinkedService network, required int number, required String workspace, required String letters}) => _turn(1104, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(workspace);
      o.text(letters);
    }, (i) {});

/// Who is in a channel, a page at a time.
Future<void> linkedChannelMembers({required LinkedService network, required int number, required String chat, required String cursor}) => _turn(1105, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(chat);
      o.text(cursor);
    }, (i) {});

/// Who someone is, for a card of them. `workspace`: where they are a member. `username` is for one known by that alone.
Future<void> linkedProfile({required LinkedService network, required int number, required String workspace, required String who, required String username}) => _turn(1106, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(workspace);
      o.text(who);
      o.text(username);
    }, (i) {});

/// Has the service asked who of these is active.
Future<void> linkedAskPresence({required LinkedService network, required int number, required String workspace, required List<String> who}) => _turn(1107, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(workspace);
      o.list(who, (v) => o.text(v));
    }, (i) {});

/// Signs out of one workspace of several.
Future<void> linkedSignOutOf({required LinkedService network, required int number, required String workspace}) => _turn(1108, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(workspace);
    }, (i) {});

/// Starts a thread in a channel on Discord, or on a `message` of it.
Future<void> linkedStartThread({required LinkedService network, required int number, required String parent, required String name, String? message, required bool private}) => _turn(1109, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(parent);
      o.text(name);
      o.maybe(message, (v) => o.text(v));
      o.flag(private);
    }, (i) {});

/// Opens an archived thread again.
Future<void> linkedReopenThread({required LinkedService network, required int number, required String parent, required String thread}) => _turn(1110, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(parent);
      o.text(thread);
    }, (i) {});

/// Where a file that was shown may be. None for one that wasn't.
Future<LinkedPlace?> linkedFile(LinkedService network, int file) => _turn(1111, (o) {
      o.u8(network.index);
      o.u32(file);
    }, (i) => i.maybe(() => _readLinkedPlace(i)));

/// A file is on this device, at `path`.
Future<void> linkedFileHere({required LinkedService network, required int file, required String path}) => _turn(1112, (o) {
      o.u8(network.index);
      o.u32(file);
      o.text(path);
    }, (i) {});

/// Has a file brought down to `path`. It is there once [`linked_file_here`] says so.
Future<void> linkedBring({required LinkedService network, required int number, required int file, required String path}) => _turn(1113, (o) {
      o.u8(network.index);
      o.i64(number);
      o.u32(file);
      o.text(path);
    }, (i) {});

/// The pictures of these are wanted, as they are on screen. The service is asked for a few at a time.
Future<void> linkedWantFaces({required LinkedService network, required List<String> who, String? workspace}) => _turn(1114, (o) {
      o.u8(network.index);
      o.list(who, (v) => o.text(v));
      o.maybe(workspace, (v) => o.text(v));
    }, (i) {});

/// People's names or pictures came with something the account has no part in. An empty one says nothing.
Future<void> linkedMeet(LinkedService network, List<LinkedFace> people) => _turn(1115, (o) {
      o.u8(network.index);
      o.list(people, (v) => _putLinkedFace(o, v));
    }, (i) {});

/// An account, once it has begun.
Stream<LinkedNews> linked(LinkedService network) => _watch(1116, (o) => o.u8(network.index), (i) => _readLinkedNews(i));

/// Begins with the groups the phone keeps, and what members are still owed. Before friends are begun nobody is one.
Future<void> groupsBegin() => _turn(1135, (o) {}, (i) {});

Future<void> groupsEnd() => _turn(1136, (o) {}, (i) {});

/// Makes a group out of friends, with the person as its admin. [`friends_did`] says which it is.
Future<void> groupMake({required int ticket, required String name, required List<String> addresses}) => _turn(1137, (o) {
      o.u32(ticket);
      o.text(name);
      o.list(addresses, (v) => o.text(v));
    }, (i) {});

Future<void> groupRename({required int ticket, required String id, required String name}) => _turn(1138, (o) {
      o.u32(ticket);
      o.text(id);
      o.text(name);
    }, (i) {});

/// Adds a friend to a group.
Future<void> groupAdd({required int ticket, required String id, required String address}) => _turn(1139, (o) {
      o.u32(ticket);
      o.text(id);
      o.text(address);
    }, (i) {});

/// Takes a member out of a group.
Future<void> groupRemove({required int ticket, required String id, required String member}) => _turn(1140, (o) {
      o.u32(ticket);
      o.text(id);
      o.text(member);
    }, (i) {});

/// Makes a member an admin, or no longer one.
Future<void> groupSetAdmin({required int ticket, required String id, required String member, required bool admin}) => _turn(1141, (o) {
      o.u32(ticket);
      o.text(id);
      o.text(member);
      o.flag(admin);
    }, (i) {});

/// Leaves a group. Its conversation is kept.
Future<void> groupLeave(int ticket, String id) => _turn(1142, (o) {
      o.u32(ticket);
      o.text(id);
    }, (i) {});

/// Sends words to everyone in a group. They did not go where the person is not in it or no route is up. Else they are
/// kept in its conversation, as sent where a route took them for anyone.
Future<void> groupSend({required int ticket, required String id, required String words}) => _turn(1143, (o) {
      o.u32(ticket);
      o.text(id);
      o.text(words);
    }, (i) {});

/// Tells those of a group who are using the app now that the person is typing there, or has stopped.
Future<void> groupTypes(String id, bool on) => _turn(1144, (o) {
      o.text(id);
      o.flag(on);
    }, (i) {});

/// Begins with what was kept. `keys`: what `keep_circle_keys` had kept last, empty where nothing was, and none where
/// the key store could not be read. `quantum`: keys are handed to this device safe from a quantum computer too.
Future<void> circlesBegin({String? keys, required String device, required bool quantum}) => _turn(1165, (o) {
      o.maybe(keys, (v) => o.text(v));
      o.text(device);
      o.flag(quantum);
    }, (i) {});

/// Lets go of every circle's key, and of this device's inbox for them: the person signed out.
Future<void> circlesForgetKeys() => _turn(1166, (o) {}, (i) {});

/// Whether keys are handed to this device safe from a quantum computer too, from the next time it says how.
Future<void> circlesQuantum(bool on) => _turn(1167, (o) => o.flag(on), (i) {});

/// Whose circles they are, by their public key, and the name they go by. From then on `sign` is asked for that
/// account, and every circle's room is opened. Without a key, all are closed.
Future<void> circlesSignIn(Uint8List? key, String name) => _turn(1168, (o) {
      o.maybe(key, (v) => o.bytes(v));
      o.text(name);
    }, (i) {});

/// Keeps at once what past words changed: before the place reached in the room of `seed` is noted, for what came
/// before that place does not come again; or in any, as the app is put away.
Future<void> circlesKeep(String? seed) => _turn(1169, (o) => o.maybe(seed, (v) => o.text(v)), (i) {});

/// This device is in a circle's room, or in it again, with who else is.
Future<void> circleRoomIn(String seed, List<String> here) => _turn(1170, (o) {
      o.text(seed);
      o.list(here, (v) => o.text(v));
    }, (i) {});

Future<void> circleRoomOut(String seed) => _turn(1171, (o) => o.text(seed), (i) {});

/// Someone else came into it, or went.
Future<void> circleRoomMoved({required String seed, required String id, required bool here}) => _turn(1172, (o) {
      o.text(seed);
      o.text(id);
      o.flag(here);
    }, (i) {});

/// A packet from the holder of `from` in a circle's room.
Future<void> circleHeard({required String seed, required String from, required Uint8List sealed}) => _turn(1173, (o) {
      o.text(seed);
      o.text(from);
      o.bytes(sealed);
    }, (i) {});

/// Asks for a circle's newest record, with all the relay still has of its room.
Future<void> circleAgain(int work, String seed) => _turn(1174, (o) {
      o.u32(work);
      o.text(seed);
    }, (i) {});

/// People who were heard of in a circle's spaces. `all`: nobody is missing among those heard of so far.
Future<void> circlePeople({required String seed, required List<SeenPerson> people, required bool all}) => _turn(1175, (o) {
      o.text(seed);
      o.list(people, (v) => _putSeenPerson(o, v));
      o.flag(all);
    }, (i) {});

/// People that a circle turned out not to have.
Future<void> circleForgetPeople(String seed, List<String> ids) => _turn(1176, (o) {
      o.text(seed);
      o.list(ids, (v) => o.text(v));
    }, (i) {});

/// Makes a circle. Its seed is what is said of the work.
Future<void> circleMake(int work, NewCircle circle) => _turn(1177, (o) {
      o.u32(work);
      _putNewCircle(o, circle);
    }, (i) {});

/// Comes into the circle of a link, with what an invite to it says where one waits. The circle's seed.
Future<String?> circleJoin(String link) => _turn(1178, (o) => o.text(link), (i) => i.maybe(() => i.text()));

/// Holds the circle of a link for the person to say whether they come in. `from`: who sent it, empty where nobody
/// did. Its seed, of one they are in too.
Future<String?> circleOffer(String link, String from) => _turn(1179, (o) {
      o.text(link);
      o.text(from);
    }, (i) => i.maybe(() => i.text()));

/// Whether there was such an invite.
Future<bool> circleAnswer(String seed, InviteAnswer answer) => _turn(1180, (o) {
      o.text(seed);
      o.u8(answer.index);
    }, (i) => i.flag());

/// Ends the hosted blends, then publishes a single empty record before leaving.
Future<void> circleDelete({required int work, required String seed, required String record}) => _turn(1181, (o) {
      o.u32(work);
      o.text(seed);
      o.text(record);
    }, (i) {});

Future<void> circleLeave(String seed) => _turn(1182, (o) => o.text(seed), (i) {});

/// The invite to a circle for a friend, a JSON object. `by`: the name the person goes by.
Future<String?> circleInvite(String seed, String by) => _turn(1183, (o) {
      o.text(seed);
      o.text(by);
    }, (i) => i.maybe(() => i.text()));

/// Tries the smaller stand-in once if the first would not go.
Future<void> circlePicture({required int work, required String seed, required bool banner, required String small, String? lighter, String? file}) => _turn(1184, (o) {
      o.u32(work);
      o.text(seed);
      o.flag(banner);
      o.text(small);
      o.maybe(lighter, (v) => o.text(v));
      o.maybe(file, (v) => o.text(v));
    }, (i) {});

/// Gives a circle another name, colour, icon or picture.
Future<void> circleLook({required int work, required String seed, required CircleLook look}) => _turn(1185, (o) {
      o.u32(work);
      o.text(seed);
      _putCircleLook(o, look);
    }, (i) {});

/// Has a circle found by a word, or by none. `relay`: the host its link has to name, if any. Where a relay will not
/// have the word, what is said of the work is why.
Future<void> circleWord({required int work, required String seed, String? word, String? relay}) => _turn(1186, (o) {
      o.u32(work);
      o.text(seed);
      o.maybe(word, (v) => o.text(v));
      o.maybe(relay, (v) => o.text(v));
    }, (i) {});

/// Claims the words of the person's circles again: a relay lets go of one that is not.
Future<void> circleWordsAgain(String? relay) => _turn(1187, (o) => o.maybe(relay, (v) => o.text(v)), (i) {});

/// Looks up the link a word stands for, which is what is said of the work: nothing where no circle has it.
Future<void> circleWordFind(int work, String word) => _turn(1188, (o) {
      o.u32(work);
      o.text(word);
    }, (i) {});

/// `rules`: the automod's, as a JSON object.
Future<void> circleAutomod({required int work, required String seed, required String rules}) => _turn(1189, (o) {
      o.u32(work);
      o.text(seed);
      o.text(rules);
    }, (i) {});

/// The words who comes in is greeted with, and the space they land in.
Future<void> circleWelcome({required int work, required String seed, required String text, String? space}) => _turn(1190, (o) {
      o.u32(work);
      o.text(seed);
      o.text(text);
      o.maybe(space, (v) => o.text(v));
    }, (i) {});

/// Where newcomers are greeted, and where the circle's own news is told; none for nowhere.
Future<void> circleGreetSpace({required int work, required String seed, String? space}) => _turn(1191, (o) {
      o.u32(work);
      o.text(seed);
      o.maybe(space, (v) => o.text(v));
    }, (i) {});

Future<void> circleSystemSpace({required int work, required String seed, String? space}) => _turn(1192, (o) {
      o.u32(work);
      o.text(seed);
      o.maybe(space, (v) => o.text(v));
    }, (i) {});

/// `choices`: what else is set of the plugin, as a JSON object.
Future<void> circlePlugin({required int work, required String seed, required String id, required bool on, required String choices}) => _turn(1193, (o) {
      o.u32(work);
      o.text(seed);
      o.text(id);
      o.flag(on);
      o.text(choices);
    }, (i) {});

/// Adds a space. Its seed is what is said of the work.
Future<void> circleAddSpace({required int work, required String seed, required NewCircleSpace space}) => _turn(1194, (o) {
      o.u32(work);
      o.text(seed);
      _putNewCircleSpace(o, space);
    }, (i) {});

/// Each none where it stays. `grouping`: the heading the space stands under, empty for none.
Future<void> circleEditSpace({required int work, required String seed, required String space, String? name, SpaceKind? kind, String? grouping}) => _turn(1195, (o) {
      o.u32(work);
      o.text(seed);
      o.text(space);
      o.maybe(name, (v) => o.text(v));
      o.maybe(kind, (v) => o.u8(v.index));
      o.maybe(grouping, (v) => o.text(v));
    }, (i) {});

Future<void> circleSlowMode({required int work, required String seed, required String space, required int seconds}) => _turn(1196, (o) {
      o.u32(work);
      o.text(seed);
      o.text(space);
      o.i64(seconds);
    }, (i) {});

Future<void> circleReadOnly({required int work, required String seed, required String space, required bool on}) => _turn(1197, (o) {
      o.u32(work);
      o.text(seed);
      o.text(space);
      o.flag(on);
    }, (i) {});

Future<void> circleAdminsOnly({required int work, required String seed, required String space, required bool on}) => _turn(1198, (o) {
      o.u32(work);
      o.text(seed);
      o.text(space);
      o.flag(on);
    }, (i) {});

Future<void> circleWriters({required int work, required String seed, required String space, required SpaceWriters who}) => _turn(1199, (o) {
      o.u32(work);
      o.text(seed);
      o.text(space);
      o.u8(who.index);
    }, (i) {});

/// Opens a space to the web, or closes it. It opens under a fresh seed, which is what is said of the work.
Future<void> circleWeb({required int work, required String seed, required String space, required bool on}) => _turn(1200, (o) {
      o.u32(work);
      o.text(seed);
      o.text(space);
      o.flag(on);
    }, (i) {});

/// Takes a space away; a blend it hosts is ended first.
Future<void> circleRemoveSpace({required int work, required String seed, required String space}) => _turn(1201, (o) {
      o.u32(work);
      o.text(seed);
      o.text(space);
    }, (i) {});

/// Moves a space to a place among all of them.
Future<void> circleMoveSpace({required int work, required String seed, required String space, required int to}) => _turn(1202, (o) {
      o.u32(work);
      o.text(seed);
      o.text(space);
      o.u32(to);
    }, (i) {});

/// Puts a space under a heading or none, before another there or last.
Future<void> circlePlaceSpace({required int work, required String seed, required String space, String? grouping, String? before}) => _turn(1203, (o) {
      o.u32(work);
      o.text(seed);
      o.text(space);
      o.maybe(grouping, (v) => o.text(v));
      o.maybe(before, (v) => o.text(v));
    }, (i) {});

Future<void> circleAddGrouping({required int work, required String seed, required String name}) => _turn(1204, (o) {
      o.u32(work);
      o.text(seed);
      o.text(name);
    }, (i) {});

Future<void> circleRenameGrouping({required int work, required String seed, required String from, required String to}) => _turn(1205, (o) {
      o.u32(work);
      o.text(seed);
      o.text(from);
      o.text(to);
    }, (i) {});

Future<void> circleRemoveGrouping({required int work, required String seed, required String name}) => _turn(1206, (o) {
      o.u32(work);
      o.text(seed);
      o.text(name);
    }, (i) {});

Future<void> circleMoveGrouping({required int work, required String seed, required String name, required int to}) => _turn(1207, (o) {
      o.u32(work);
      o.text(seed);
      o.text(name);
      o.u32(to);
    }, (i) {});

/// Opens a space to other circles, or ends that.
Future<void> circleBlend({required int work, required String seed, required String space, required bool on}) => _turn(1208, (o) {
      o.u32(work);
      o.text(seed);
      o.text(space);
      o.flag(on);
    }, (i) {});

/// Makes an invite for one more circle, whose link is what is said of the work. `to`: whom it is for.
Future<void> circleBlendInvite({required int work, required String seed, required String space, required String to}) => _turn(1209, (o) {
      o.u32(work);
      o.text(seed);
      o.text(space);
      o.text(to);
    }, (i) {});

/// Takes a circle out of a blend, by its id there; `unsent`: only an invite that never went out.
Future<void> circleBlendRemove({required int work, required String seed, required String space, required String id, required bool unsent}) => _turn(1210, (o) {
      o.u32(work);
      o.text(seed);
      o.text(space);
      o.text(id);
      o.flag(unsent);
    }, (i) {});

/// Takes back the invites that nobody took up in time.
Future<void> circleBlendSweep(String seed, String space) => _turn(1211, (o) {
      o.text(seed);
      o.text(space);
    }, (i) {});

/// Takes another circle's blend, by the link of its invite, into this one.
Future<void> circleBlendJoin({required int work, required String seed, required String link, String? grouping}) => _turn(1212, (o) {
      o.u32(work);
      o.text(seed);
      o.text(link);
      o.maybe(grouping, (v) => o.text(v));
    }, (i) {});

/// What a guest circle said in the room of a blend that is hosted here: `hi` or `bye`, with what it sealed.
Future<void> circleBlendHeard({required String space, required String id, required String what, required String sealed}) => _turn(1213, (o) {
      o.text(space);
      o.text(id);
      o.text(what);
      o.text(sealed);
    }, (i) {});

/// An entire role, or a new one, as it was reviewed.
Future<void> circleReviewedRole({required int work, required String seed, required String record, required NewCircleRole role}) => _turn(1214, (o) {
      o.u32(work);
      o.text(seed);
      o.text(record);
      _putNewCircleRole(o, role);
    }, (i) {});

/// The assignment or administrator change that the owner saw.
Future<void> circleReviewedMember({required int work, required String seed, required String record, required String id, List<String>? roles, bool? admin}) => _turn(1215, (o) {
      o.u32(work);
      o.text(seed);
      o.text(record);
      o.text(id);
      o.maybe(roles, (v) => o.list(v, (v) => o.text(v)));
      o.maybe(admin, (v) => o.flag(v));
    }, (i) {});

/// Changes a role, or everyone's rights, exactly as reviewed in the table.
Future<void> circleReviewedGrant({required int work, required String seed, required String record, String? role, required CircleRight right}) => _turn(1216, (o) {
      o.u32(work);
      o.text(seed);
      o.text(record);
      o.maybe(role, (v) => o.text(v));
      o.u8(right.index);
    }, (i) {});

Future<void> circleSaveRole({required int work, required String seed, required NewCircleRole role}) => _turn(1217, (o) {
      o.u32(work);
      o.text(seed);
      _putNewCircleRole(o, role);
    }, (i) {});

Future<void> circleDeleteRole({required int work, required String seed, required String role}) => _turn(1218, (o) {
      o.u32(work);
      o.text(seed);
      o.text(role);
    }, (i) {});

Future<void> circleMoveRole({required int work, required String seed, required String role, required int to}) => _turn(1219, (o) {
      o.u32(work);
      o.text(seed);
      o.text(role);
      o.u32(to);
    }, (i) {});

/// What everyone may do, as bits.
Future<void> circleEveryone({required int work, required String seed, required int rights}) => _turn(1220, (o) {
      o.u32(work);
      o.text(seed);
      o.u32(rights);
    }, (i) {});

/// What a space says of one right for a role, or `@` for everyone: allowed, refused, or nothing of its own.
Future<void> circleExcept({required int work, required String seed, required String space, required String role, required CircleRight right, bool? state}) => _turn(1221, (o) {
      o.u32(work);
      o.text(seed);
      o.text(space);
      o.text(role);
      o.u8(right.index);
      o.maybe(state, (v) => o.flag(v));
    }, (i) {});

Future<void> circleClearExceptions({required int work, required String seed, required String space, required String role}) => _turn(1222, (o) {
      o.u32(work);
      o.text(seed);
      o.text(space);
      o.text(role);
    }, (i) {});

/// Gives someone these roles and no others.
Future<void> circleRolesOf({required int work, required String seed, required String id, required List<String> roles}) => _turn(1223, (o) {
      o.u32(work);
      o.text(seed);
      o.text(id);
      o.list(roles, (v) => o.text(v));
    }, (i) {});

/// Changes what was reviewed only if all the people and the reviewed record still qualify.
Future<void> circleReviewedRoles({required int work, required String seed, required String record, required List<String> ids, required RoleStep step, required String role}) => _turn(1224, (o) {
      o.u32(work);
      o.text(seed);
      o.text(record);
      o.list(ids, (v) => o.text(v));
      o.u8(step.index);
      o.text(role);
    }, (i) {});

Future<void> circleReviewedRight({required int work, required String seed, required String record, required String id, required String space, required CircleRight right, required bool on}) => _turn(1225, (o) {
      o.u32(work);
      o.text(seed);
      o.text(record);
      o.text(id);
      o.text(space);
      o.u8(right.index);
      o.flag(on);
    }, (i) {});

/// One step with a role for several people, for all of them or none.
Future<void> circleStepRole({required int work, required String seed, required List<String> ids, required RoleStep step, required String role}) => _turn(1226, (o) {
      o.u32(work);
      o.text(seed);
      o.list(ids, (v) => o.text(v));
      o.u8(step.index);
      o.text(role);
    }, (i) {});

/// Allows someone one thing in one space by name, or no longer.
Future<void> circleDirect({required int work, required String seed, required String id, required String space, required CircleRight right, required bool on}) => _turn(1227, (o) {
      o.u32(work);
      o.text(seed);
      o.text(id);
      o.text(space);
      o.u8(right.index);
      o.flag(on);
    }, (i) {});

/// Makes someone an admin with the owner's word, or no longer.
Future<void> circleAdmin({required int work, required String seed, required String id, required bool on}) => _turn(1228, (o) {
      o.u32(work);
      o.text(seed);
      o.text(id);
      o.flag(on);
    }, (i) {});

/// An admin who went on under another key is made one again, or not.
Future<void> circleAdminAgain({required int work, required String seed, required String old, required String now, required bool yes}) => _turn(1229, (o) {
      o.u32(work);
      o.text(seed);
      o.text(old);
      o.text(now);
      o.flag(yes);
    }, (i) {});

/// Puts someone out, with another key for everyone else, or lets them back in.
Future<void> circleMember({required int work, required String seed, required String id, required MemberStep step}) => _turn(1230, (o) {
      o.u32(work);
      o.text(seed);
      o.text(id);
      o.u8(step.index);
    }, (i) {});

/// What the owner asks for being in the circle, a JSON object that is not signed yet, or nothing any more.
Future<void> circlePay({required int work, required String seed, String? terms}) => _turn(1231, (o) {
      o.u32(work);
      o.text(seed);
      o.maybe(terms, (v) => o.text(v));
    }, (i) {});

/// Lets someone in for nothing, or no longer.
Future<void> circleComped({required int work, required String seed, required String id, required bool on}) => _turn(1232, (o) {
      o.u32(work);
      o.text(seed);
      o.text(id);
      o.flag(on);
    }, (i) {});

/// Changes a circle's key for everyone in it.
Future<void> circleNewKey(int work, String seed) => _turn(1233, (o) {
      o.u32(work);
      o.text(seed);
    }, (i) {});

/// Asks for a circle's newest key where this device lacks it; again at once where the person said so.
Future<void> circleAskKey(String seed, bool again) => _turn(1234, (o) {
      o.text(seed);
      o.flag(again);
    }, (i) {});

/// Something was said in a circle: its key is changed the sooner the more was said under it.
Future<void> circleSaid(String seed) => _turn(1235, (o) => o.text(seed), (i) {});

/// Says in a circle what the person's own relay is to be there: offered, or granted where they may, with what it
/// gives; or, where `chosen` is not so, no longer.
Future<void> circleHostRelay({required int work, required String seed, required OwnRelay own, required bool chosen}) => _turn(1236, (o) {
      o.u32(work);
      o.text(seed);
      _putOwnRelay(o, own);
      o.flag(chosen);
    }, (i) {});

/// Accepts a relay someone offered; or ends one, as who offered it or who may sign the circle's record.
Future<void> circleAnswerRelay({required int work, required String seed, required String relay, required bool yes}) => _turn(1237, (o) {
      o.u32(work);
      o.text(seed);
      o.text(relay);
      o.flag(yes);
    }, (i) {});

/// Signs that a relay is the person's own, to be paid for what it keeps, unless the card there is (`had`) will do.
/// The new one is what is said of the work.
Future<void> circleKeeperCard({required int work, required String relay, String? had}) => _turn(1238, (o) {
      o.u32(work);
      o.text(relay);
      o.maybe(had, (v) => o.text(v));
    }, (i) {});

/// The account goes on under the key that was last signed in with, and `sign` is asked for the `old` one too.
/// `statement`: the move as both signed it, where the whole account started over; then the circles the old one owned
/// go under the new. It is said in every circle but those in `done`, and what is said of the work is where it was, the
/// seeds with a space between them.
Future<void> circlesGoOn({required int work, required Uint8List old, String? statement, required List<String> done}) => _turn(1239, (o) {
      o.u32(work);
      o.bytes(old);
      o.maybe(statement, (v) => o.text(v));
      o.list(done, (v) => o.text(v));
    }, (i) {});

/// The person says who the owner of a circle is that more than one claim, by the key. Whether that can be.
Future<bool> circleChooseOwner(String seed, String key) => _turn(1240, (o) {
      o.text(seed);
      o.text(key);
    }, (i) => i.flag());

/// The circles another device of the account has, a list as JSON. How many are new here.
Future<int> circlesShared(String circles) => _turn(1241, (o) => o.text(circles), (i) => i.u32());

/// All there is to tell the paired computer, a JSON object with `circles` and `circles_gone`.
Future<String> circlesForPair() => _turn(1242, (o) {}, (i) => i.text());

/// What the paired computer says with one of `circle`, `circle-join` and `circle-forget` as its `op`, and what it is
/// answered; both JSON objects.
Future<String> circlesPairSays(String what) => _turn(1243, (o) => o.text(what), (i) => i.text());

/// The same of the paired phone, whose list this computer takes over: what it lacks goes back to it by `tell_pair`.
Future<void> circlesPairHas(String all) => _turn(1244, (o) => o.text(all), (i) {});

/// The circles, for as long as they are looked at.
Stream<CirclesShown> circles() => _watch(1245, (o) {}, (i) => _readCirclesShown(i));

/// Starts again with this account's circles.
Future<void> circlePagesBegin() => _turn(1258, (o) {}, (i) {});

/// Places known to the host that are outside the chat rooms.
Future<void> circleCompany({required List<CircleCompany> spaces, required List<CircleAuthor> names, required String status, required String plate, required String me}) => _turn(1259, (o) {
      o.list(spaces, (v) => _putCircleCompany(o, v));
      o.list(names, (v) => _putCircleAuthor(o, v));
      o.text(status);
      o.text(plate);
      o.text(me);
    }, (i) {});

/// People by rank and then name, for every circle. A second reader starts with all rows too.
Stream<List<CircleMembers>> circleMembers() => _watch(1260, (o) {}, (i) => i.list(() => _readCircleMembers(i)));

/// A list handed over by a room running on a separate core.
Future<void> blendList(String seed, String list) => _turn(1269, (o) {
      o.text(seed);
      o.text(list);
    }, (i) {});

/// A friend's offer on the direct connection.
Future<void> blendIncoming({required bool friend, required String by, required String envelope}) => _turn(1270, (o) {
      o.flag(friend);
      o.text(by);
      o.text(envelope);
    }, (i) {});

/// A link opened here or received from a friend.
Future<String?> blendOffer(String link, String from) => _turn(1271, (o) {
      o.text(link);
      o.text(from);
    }, (i) => i.maybe(() => i.text()));

Future<void> blendAnswer(String id, InviteAnswer answer) => _turn(1272, (o) {
      o.text(id);
      o.u8(answer.index);
    }, (i) {});

Future<void> blendSpeak(String seed, String circle) => _turn(1273, (o) {
      o.text(seed);
      o.text(circle);
    }, (i) {});

Future<void> blendOpened(String seed) => _turn(1274, (o) => o.text(seed), (i) {});

Future<void> blendAsk(String seed) => _turn(1275, (o) => o.text(seed), (i) {});

Future<void> blendSettled(String seed) => _turn(1276, (o) => o.text(seed), (i) {});

Future<void> blendBring({required int work, required String circle, required String seed, required String guest}) => _turn(1277, (o) {
      o.u32(work);
      o.text(circle);
      o.text(seed);
      o.text(guest);
    }, (i) {});

Future<void> blendsSweep(String? only) => _turn(1278, (o) => o.maybe(only, (v) => o.text(v)), (i) {});

Future<void> blendLeave({required int work, required String circle, required String seed}) => _turn(1279, (o) {
      o.u32(work);
      o.text(circle);
      o.text(seed);
    }, (i) {});

Stream<BlendView> blendsShown() => _watch(1280, (o) {}, (i) => _readBlendView(i));

/// The relay is connected anew or no more, or another account is signed in to: what was read of the account's before is of
/// no use, and whoever waits for it is told so.
Future<void> accountAfresh() => _turn(1286, (o) {}, (i) {});

/// Reads what the relay keeps for the account, by its number there: 0 the lists, 1 the blob, and from 2 on the records. None
/// where nothing is kept.
Future<void> keptRead(int work, int index) => _turn(1287, (o) {
      o.u32(work);
      o.i64(index);
    }, (i) {});

/// Writes the lists (0) or the blob (1). `from_read`: over the one read last, and not where another device wrote since.
Future<void> keptWrite({required int work, required int index, required String whole, required bool fromRead}) => _turn(1288, (o) {
      o.u32(work);
      o.i64(index);
      o.text(whole);
      o.flag(fromRead);
    }, (i) {});

/// Another device of the account opens the lists with this key.
Future<void> listsKeyTake(String key) => _turn(1289, (o) => o.text(key), (i) {});

/// The records with these numbers are kept the same from now on, and nothing of them is before.
Future<void> recordsBegin(List<int> slots) => _turn(1290, (o) => o.i64s(slots), (i) {});

Future<void> recordsEnd() => _turn(1291, (o) {}, (i) {});

/// Something that is in them may have changed here.
Future<void> recordsTouched() => _turn(1292, (o) {}, (i) {});

/// They may have changed at the relay, or it is reached again.
Future<void> recordsSoon() => _turn(1293, (o) {}, (i) {});

/// Reads them now. No `not` in the answer: what is here is the account's as it stands, or there is none.
Future<void> recordsRead(int work) => _turn(1294, (o) => o.u32(work), (i) {});

/// What the devices of `account` carry to each other for whoever asks for it is kept the same from now on; an empty one is
/// none.
Future<void> carryBegin(String account) => _turn(1295, (o) => o.text(account), (i) {});

/// The person wants a topic carried on this device, or no more: 0 for the chats of other apps, 1 choices, 2 reminders,
/// 3 filters, 4 unfinished messages, 5 the settings of packs.
Future<void> carry(int slot, bool on) => _turn(1296, (o) {
      o.u8(slot);
      o.flag(on);
    }, (i) {});

/// Something that is carried may have changed here.
Future<void> carryTouched() => _turn(1297, (o) {}, (i) {});

/// It may have changed at the relay, or the relay is reached again.
Future<void> carrySoon() => _turn(1298, (o) {}, (i) {});

/// The person asks for what a relay lost to be mended.
Future<void> carryMend() => _turn(1299, (o) {}, (i) {});

Future<void> connectionFirst(String name) => _turn(1300, (o) => o.text(name), (i) {});

Future<void> connectionRename(String name, String label) => _turn(1301, (o) {
      o.text(name);
      o.text(label);
    }, (i) {});

/// Has a connection forgotten on every device, or told of again where it is here.
Future<void> connectionList(String name, bool on) => _turn(1302, (o) {
      o.text(name);
      o.flag(on);
    }, (i) {});

/// Hides a connection on this device alone.
Future<void> connectionHide(String name, bool yes) => _turn(1303, (o) {
      o.text(name);
      o.flag(yes);
    }, (i) {});

/// Keeps what is being written in a chat, or that it was sent or emptied. `from`: the one that was loaded there. What is
/// kept now, if anything.
Future<CarriedDraft?> draftWrite({required String chat, required String text, CarriedDraft? from}) => _turn(1304, (o) {
      o.text(chat);
      o.text(text);
      o.maybe(from, (v) => _putCarriedDraft(o, v));
    }, (i) => i.maybe(() => _readCarriedDraft(i)));

/// How carrying goes.
Stream<CarriedNow> carriedNow() => _watch(1305, (o) {}, (i) => _readCarriedNow(i));

/// The accounts at other apps of all the account's devices.
Stream<List<CarriedConnection>> carriedConnections() => _watch(1306, (o) {}, (i) => i.list(() => _readCarriedConnection(i)));

/// The unfinished messages of them, the one that was changed last first.
Stream<List<CarriedDraft>> carriedDrafts() => _watch(1307, (o) {}, (i) => i.list(() => _readCarriedDraft(i)));

Future<List<EntryStep>> accountMake({required int work, required EntryDevice device, required String words, Uint8List? identity, required String profile, required String key}) => _turn(1316, (o) {
      o.u32(work);
      _putEntryDevice(o, device);
      o.text(words);
      o.maybe(identity, (v) => o.bytes(v));
      o.text(profile);
      o.text(key);
    }, (i) => i.list(() => _readEntryStep(i)));

Future<List<EntryStep>> accountPassword({required int work, required EntryDevice device, required String username, String? code, String? number, required bool approve, required bool text}) => _turn(1317, (o) {
      o.u32(work);
      _putEntryDevice(o, device);
      o.text(username);
      o.maybe(code, (v) => o.text(v));
      o.maybe(number, (v) => o.text(v));
      o.flag(approve);
      o.flag(text);
    }, (i) => i.list(() => _readEntryStep(i)));

Future<List<EntryStep>> accountWords({required int work, required EntryDevice device, required String words}) => _turn(1318, (o) {
      o.u32(work);
      _putEntryDevice(o, device);
      o.text(words);
    }, (i) => i.list(() => _readEntryStep(i)));

Future<List<EntryStep>> accountJoin({required int work, required EntryDevice device, required String backup, String? sealed, String? key, Uint8List? was, required bool paired, required bool friends, required bool moved}) => _turn(1319, (o) {
      o.u32(work);
      _putEntryDevice(o, device);
      o.text(backup);
      o.maybe(sealed, (v) => o.text(v));
      o.maybe(key, (v) => o.text(v));
      o.maybe(was, (v) => o.bytes(v));
      o.flag(paired);
      o.flag(friends);
      o.flag(moved);
    }, (i) => i.list(() => _readEntryStep(i)));

Future<List<EntryStep>> accountResume({required int work, required String words, required String device, required Uint8List identity, required String by}) => _turn(1320, (o) {
      o.u32(work);
      o.text(words);
      o.text(device);
      o.bytes(identity);
      o.text(by);
    }, (i) => i.list(() => _readEntryStep(i)));

/// Seals this device's profile under a new password, or joins it with the relay's copy.
Future<List<EntryStep>> accountRenew({required int work, required EntryDevice device, required String address, required String backup, required String key, required bool password, required bool lists}) => _turn(1321, (o) {
      o.u32(work);
      _putEntryDevice(o, device);
      o.text(address);
      o.text(backup);
      o.text(key);
      o.flag(password);
      o.flag(lists);
    }, (i) => i.list(() => _readEntryStep(i)));

/// The reply to a relay question. No answer is different from a refusal.
Future<List<EntryStep>> entryHeard(int work, String? answer) => _turn(1322, (o) {
      o.u32(work);
      o.maybe(answer, (v) => o.text(v));
    }, (i) => i.list(() => _readEntryStep(i)));

Future<List<EntryStep>> entryStretched(int work, String key) => _turn(1323, (o) {
      o.u32(work);
      o.text(key);
    }, (i) => i.list(() => _readEntryStep(i)));

Future<List<EntryStep>> entryAwake(int work) => _turn(1324, (o) => o.u32(work), (i) => i.list(() => _readEntryStep(i)));

/// Abandons an unfinished operation, including its keys.
Future<void> entryCancel(int work) => _turn(1325, (o) => o.u32(work), (i) {});

Future<List<EntryStep>> recoveryMake({required int work, required RecoveryHere here, required Uint8List identity, required String words, required String next, required String key}) => _turn(1326, (o) {
      o.u32(work);
      _putRecoveryHere(o, here);
      o.bytes(identity);
      o.text(words);
      o.text(next);
      o.text(key);
    }, (i) => i.list(() => _readEntryStep(i)));

Future<List<EntryStep>> recoveryContinue({required int work, required RecoveryHere here, required String kept, required bool start}) => _turn(1327, (o) {
      o.u32(work);
      _putRecoveryHere(o, here);
      o.text(kept);
      o.flag(start);
    }, (i) => i.list(() => _readEntryStep(i)));

Future<List<EntryStep>> recoverySwitch({required int work, required EntryDevice device, required String profile}) => _turn(1328, (o) {
      o.u32(work);
      _putEntryDevice(o, device);
      o.text(profile);
    }, (i) => i.list(() => _readEntryStep(i)));

Future<List<EntryStep>> recoveryTold({required int work, required RecoveryTold friends, required RecoveryTold circles, required bool computers, required String files, required bool copied}) => _turn(1329, (o) {
      o.u32(work);
      _putRecoveryTold(o, friends);
      _putRecoveryTold(o, circles);
      o.flag(computers);
      o.text(files);
      o.flag(copied);
    }, (i) => i.list(() => _readEntryStep(i)));

/// Which plugins are on is the same on every device of the account from now on, where the person has not switched that
/// off.
Future<void> switchesBegin() => _turn(1356, (o) {}, (i) {});

/// Brings this device and the account's others into step now; `account_said` once that is done.
Future<void> switchesSync(int work) => _turn(1357, (o) => o.u32(work), (i) {});

/// The app came to the front.
Future<void> switchesFront() => _turn(1358, (o) {}, (i) {});

/// The person switched a plugin, at its version where it is a pack.
Future<void> pluginSwitched({required String id, required bool on, String? version}) => _turn(1359, (o) {
      o.text(id);
      o.flag(on);
      o.maybe(version, (v) => o.text(v));
    }, (i) {});

/// The person has them kept the same from now on, or no more.
Future<void> switchesSet(bool on) => _turn(1360, (o) => o.flag(on), (i) {});

/// What one waited for may be there now, as the marketplace's list of packs.
Future<void> switchesLookAgain() => _turn(1361, (o) {}, (i) {});

/// What was asked of a plugin with `plugin_turn` or `pack_fetch` is `done`, or to be tried again later.
Future<void> pluginDone(String id, bool done) => _turn(1362, (o) {
      o.text(id);
      o.flag(done);
    }, (i) {});

/// The account's sign-ins to other networks are the same on every device from now on.
Future<void> signInsBegin() => _turn(1363, (o) {}, (i) {});

Future<void> signInsEnd() => _turn(1364, (o) {}, (i) {});

/// Brings this device and the account's others into step now; `account_said` once that is done.
Future<void> signInsPull(int work) => _turn(1365, (o) => o.u32(work), (i) {});

/// The person signed in to a network here, with `made` where the network can't say with what: a JSON object.
Future<void> signInShare(String id, String made) => _turn(1366, (o) {
      o.text(id);
      o.text(made);
    }, (i) {});

/// The person signed out of a network here.
Future<void> signInUnshare(String id) => _turn(1367, (o) => o.text(id), (i) {});

/// The person signed in with `one`, a sign-in that the account keeps.
Future<void> signInTook(String id, String one) => _turn(1368, (o) {
      o.text(id);
      o.text(one);
    }, (i) {});

/// The sign-in that the account keeps for a network, a JSON object.
Future<void> signInKept(int work, String id) => _turn(1369, (o) {
      o.u32(work);
      o.text(id);
    }, (i) {});

/// On a phone: a computer that follows it asks for the sign-ins here, and says which it has itself. `account_said` has
/// the answer.
Future<void> signInsAsked(int work, String question) => _turn(1370, (o) {
      o.u32(work);
      o.text(question);
    }, (i) {});

/// The network that was to be started was, or can't be.
Future<void> networkStarted(String id) => _turn(1371, (o) => o.text(id), (i) {});

/// How the networks stand has changed.
Future<void> networksChanged() => _turn(1372, (o) {}, (i) {});

/// The network was signed in to with what `network_sign_in` gave, or was not.
Future<void> networkSignedIn(String id, bool went) => _turn(1373, (o) {
      o.text(id);
      o.flag(went);
    }, (i) {});

/// What the person last said of each plugin.
Stream<List<PluginSaid>> pluginsSaid() => _watch(1374, (o) {}, (i) => i.list(() => _readPluginSaid(i)));

/// Begins or stops taking tasks on this computer alone.
Future<void> assistantLocalStart(bool on) => _turn(1385, (o) => o.flag(on), (i) {});

/// The local model answered, or the question was cancelled.
Future<void> assistantLocalOver({required int number, required String answer, required bool failed}) => _turn(1386, (o) {
      o.u32(number);
      o.text(answer);
      o.flag(failed);
    }, (i) {});

/// Takes this browser's rows, alongside those of the regular chats.
Future<void> assistantsStore() => _turn(1387, (o) {}, (i) {});

/// Opens one chat. An account's rows belong to that account alone.
Future<void> assistantBegin(Assistant who, String owner) => _turn(1388, (o) {
      o.u8(who.index);
      o.text(owner);
    }, (i) {});

/// Writes a task or a message in its thread, and returns the new message's id.
Future<String> assistantWrite(Assistant who, AssistantDraft draft) => _turn(1389, (o) {
      o.u8(who.index);
      _putAssistantDraft(o, draft);
    }, (i) => i.text());

/// A message or a task's state from another of the account's devices.
Future<void> assistantHeard(Assistant who, String body) => _turn(1390, (o) {
      o.u8(who.index);
      o.text(body);
    }, (i) {});

/// A task's state here, or only its live line.
Future<void> assistantSay({required Assistant who, required String state, required bool live}) => _turn(1391, (o) {
      o.u8(who.index);
      o.text(state);
      o.flag(live);
    }, (i) {});

/// Puts a task away or brings it back.
Future<void> assistantArchive({required Assistant who, required String task, required bool away}) => _turn(1392, (o) {
      o.u8(who.index);
      o.text(task);
      o.flag(away);
    }, (i) {});

/// Stops a task on every device.
Future<void> assistantStop(Assistant who, String task) => _turn(1393, (o) {
      o.u8(who.index);
      o.text(task);
    }, (i) {});

/// Tells other devices whether this computer can take tasks.
Future<void> assistantHere(Assistant who, String? device) => _turn(1394, (o) {
      o.u8(who.index);
      o.maybe(device, (v) => o.text(v));
    }, (i) {});

/// Tells other devices how each running task stands now.
Future<void> assistantRunning(Assistant who) => _turn(1395, (o) => o.u8(who.index), (i) {});

/// Asks the other devices for what they have.
Future<void> assistantAsk(Assistant who) => _turn(1396, (o) => o.u8(who.index), (i) {});

/// Tries what could not go before.
Future<void> assistantRetry(Assistant who) => _turn(1397, (o) => o.u8(who.index), (i) {});

/// The chat is open on this device.
Future<void> assistantMark(Assistant who) => _turn(1398, (o) => o.u8(who.index), (i) {});

/// Replies to a message in a task's thread.
Future<void> assistantReply({required Assistant who, required String at, required String text, required String model, required String effort}) => _turn(1399, (o) {
      o.u8(who.index);
      o.text(at);
      o.text(text);
      o.text(model);
      o.text(effort);
    }, (i) {});

/// Clears this device's copy.
Future<void> assistantClear(Assistant who) => _turn(1400, (o) => o.u8(who.index), (i) {});

/// Keeps the version the previous release can read before the app is put away.
Future<void> assistantsKeep() => _turn(1401, (o) {}, (i) {});

/// Which computers can take a task.
Stream<AssistantPresence> assistantPresence(Assistant who) => _watch(1402, (o) => o.u8(who.index), (i) => _readAssistantPresence(i));

/// How many rows still have to go to the other devices.
Stream<int> assistantOwed(Assistant who) => _watch(1403, (o) => o.u8(who.index), (i) => i.u32());

/// The rows of a chat and what changed in them.
Stream<AssistantRows> assistantRows(Assistant who) => _watch(1404, (o) => o.u8(who.index), (i) => _readAssistantRows(i));

/// A single task with its own tools and conversation, isolated from the person's private chats.
Future<bool> assistantWork(Assistant who, TaskInput input) => _turn(1419, (o) {
      o.u8(who.index);
      _putTaskInput(o, input);
    }, (i) => i.flag());

/// New words or cancellation during a separate task.
Future<void> assistantPoke(TaskStepId id, bool stop) => _turn(1420, (o) {
      _putTaskStepId(o, id);
      o.flag(stop);
    }, (i) {});

/// What was written since the last step.
Future<void> assistantTold({required TaskStepId id, required List<String> words, required String pictures}) => _turn(1421, (o) {
      _putTaskStepId(o, id);
      o.list(words, (v) => o.text(v));
      o.text(pictures);
    }, (i) {});

/// This computer starts taking tasks, or has new settings.
Future<void> assistantDesk({required Assistant who, required String device, required String settings, required bool hasKey, required DeskTimes times}) => _turn(1422, (o) {
      o.u8(who.index);
      o.text(device);
      o.text(settings);
      o.flag(hasKey);
      _putDeskTimes(o, times);
    }, (i) {});

/// This computer no longer takes tasks.
Future<void> assistantLeave(Assistant who) => _turn(1423, (o) => o.u8(who.index), (i) {});

/// The task's history, notes and available tools.
Future<void> assistantHistory(TaskStepId id, TaskHistory history) => _turn(1424, (o) {
      _putTaskStepId(o, id);
      _putTaskHistory(o, history);
    }, (i) {});

/// Where the requested files were saved.
Future<void> assistantBrought(TaskStepId id, List<List<TaskFile>> files) => _turn(1425, (o) {
      _putTaskStepId(o, id);
      o.list(files, (v) => o.list(v, (v) => _putTaskFile(o, v)));
    }, (i) {});

/// A piece of a response. Only the first piece needs the status code.
Future<void> assistantAnswer({required TaskStepId id, int? status, required Uint8List bytes, required bool done, required bool lost, int? retry}) => _turn(1426, (o) {
      _putTaskStepId(o, id);
      o.maybe(status, (v) => o.u32(v));
      o.bytes(bytes);
      o.flag(done);
      o.flag(lost);
      o.maybe(retry, (v) => o.i64(v));
    }, (i) {});

/// A tool's result, in JSON, or the output of a shell command with its exit code.
/// With a command, error says if the shell was interrupted while it ran.
Future<void> assistantUsed({required TaskStepId id, required String content, required bool error, int? code}) => _turn(1427, (o) {
      _putTaskStepId(o, id);
      o.text(content);
      o.flag(error);
      o.maybe(code, (v) => o.i64(v));
    }, (i) {});

/// Everything for the task is closed and its conversation saved. These words go into its thread.
Future<void> assistantOver({required TaskStepId id, required String words, TaskEnd? refusal}) => _turn(1428, (o) {
      _putTaskStepId(o, id);
      o.text(words);
      o.maybe(refusal, (v) => o.u8(v.index));
    }, (i) {});

/// The service's sign-in page.
Future<String?> pictureLogin(int id, PictureService service) => _turn(1471, (o) {
      o.u32(id);
      _putPictureService(o, service);
    }, (i) => i.maybe(() => i.text()));

/// What to trade for a sign-in. Empty for a refusal and absent for a bad callback.
Future<String?> pictureCallback({required int id, required String method, required String host, required String target}) => _turn(1472, (o) {
      o.u32(id);
      o.text(method);
      o.text(host);
      o.text(target);
    }, (i) => i.maybe(() => i.text()));

/// A single picture, or only a check that this service is available.
Future<PictureStep> pictureStart({required int id, required PictureService service, PictureKind? kind, required String prompt, String? tools}) => _turn(1473, (o) {
      o.u32(id);
      _putPictureService(o, service);
      o.maybe(kind, (v) => o.u8(v.index));
      o.text(prompt);
      o.maybe(tools, (v) => o.text(v));
    }, (i) => _readPictureStep(i));

/// More of the service's answer. No more is needed once there is a next step.
Future<PictureStep?> pictureRead({required int id, required String contentType, String? session, required Uint8List bytes, required bool done}) => _turn(1474, (o) {
      o.u32(id);
      o.text(contentType);
      o.maybe(session, (v) => o.text(v));
      o.bytes(bytes);
      o.flag(done);
    }, (i) => i.maybe(() => _readPictureStep(i)));

/// What Codex brought, a notification sent or the end of a wait.
Future<PictureStep> pictureNext(int id, String? answer) => _turn(1475, (o) {
      o.u32(id);
      o.maybe(answer, (v) => o.text(v));
    }, (i) => _readPictureStep(i));

/// The sign-in or drawing ended.
Future<void> pictureClose(int id) => _turn(1476, (o) => o.u32(id), (i) {});

Future<void> lockBegin(String? record) => _turn(1501, (o) => o.maybe(record, (v) => o.text(v)), (i) {});

/// Whether the new settings reached the key store.
Future<void> lockChanged(bool kept) => _turn(1502, (o) => o.flag(kept), (i) {});

Future<void> lockNow() => _turn(1503, (o) {}, (i) {});

Future<void> lockLeave(bool behind) => _turn(1504, (o) => o.flag(behind), (i) {});

Future<void> lockBack() => _turn(1505, (o) {}, (i) {});

Future<void> lockTick() => _turn(1506, (o) {}, (i) {});

Future<LockStretch?> lockPin({required String pin, required bool set, required bool opens}) => _turn(1507, (o) {
      o.text(pin);
      o.flag(set);
      o.flag(opens);
    }, (i) => i.maybe(() => _readLockStretch(i)));

Future<bool> lockStretched(int number, Uint8List hash) => _turn(1508, (o) {
      o.u32(number);
      o.bytes(hash);
    }, (i) => i.flag());

Future<bool> lockFinger(bool unlock) => _turn(1509, (o) => o.flag(unlock), (i) => i.flag());

Future<bool> lockFingerGiven(bool unlock, bool given) => _turn(1510, (o) {
      o.flag(unlock);
      o.flag(given);
    }, (i) => i.flag());

Future<bool> lockCode(String typed) => _turn(1511, (o) => o.text(typed), (i) => i.flag());

Future<bool> lockUseCode(String? secret, String typed) => _turn(1512, (o) {
      o.maybe(secret, (v) => o.text(v));
      o.text(typed);
    }, (i) => i.flag());

Future<KeyPrompt?> lockKey(bool add) => _turn(1513, (o) => o.flag(add), (i) => i.maybe(() => _readKeyPrompt(i)));

/// Empty for success, none if cancelled, otherwise why the system refused.
Future<String?> lockKeyGiven(String? name, String? reply) => _turn(1514, (o) {
      o.maybe(name, (v) => o.text(v));
      o.maybe(reply, (v) => o.text(v));
    }, (i) => i.maybe(() => i.text()));

Future<void> lockNameKey(String id, String? name) => _turn(1515, (o) {
      o.text(id);
      o.maybe(name, (v) => o.text(v));
    }, (i) {});

Future<void> lockAfter(int seconds) => _turn(1516, (o) => o.i64(seconds), (i) {});

Future<void> lockBiometric(bool on) => _turn(1517, (o) => o.flag(on), (i) {});

Future<void> lockRemove() => _turn(1518, (o) {}, (i) {});

Stream<LockState> lockState() => _watch(1519, (o) {}, (i) => _readLockState(i));

/// No record and no file for a new vault. Either one on its own is an error.
Future<bool> vaultOpen({required String account, String? record, Uint8List? file}) => _turn(1529, (o) {
      o.text(account);
      o.maybe(record, (v) => o.text(v));
      o.maybe(file, (v) => o.bytes(v));
    }, (i) => i.flag());

Future<void> vaultTouch() => _turn(1530, (o) {}, (i) {});

Future<void> vaultClose() => _turn(1531, (o) {}, (i) {});

Future<int> vaultCollect(String name) => _turn(1532, (o) => o.text(name), (i) => i.i64());

Future<int> vaultSave({required String id, required String title, required String kind, required String user, required String value, String? folder}) => _turn(1533, (o) {
      o.text(id);
      o.text(title);
      o.text(kind);
      o.text(user);
      o.text(value);
      o.maybe(folder, (v) => o.text(v));
    }, (i) => i.i64());

Future<int> vaultDelete(String id) => _turn(1534, (o) => o.text(id), (i) => i.i64());

Future<int> vaultShare({required String target, required String friend, required int lasts, required bool collection, required bool once}) => _turn(1535, (o) {
      o.text(target);
      o.text(friend);
      o.i64(lasts);
      o.flag(collection);
      o.flag(once);
    }, (i) => i.i64());

Future<int> vaultRevoke(String id) => _turn(1536, (o) => o.text(id), (i) => i.i64());

/// The receipt from the key store. A missing record is different from a read that failed.
Future<void> vaultSaved({required bool went, required bool read, String? record}) => _turn(1537, (o) {
      o.flag(went);
      o.flag(read);
      o.maybe(record, (v) => o.text(v));
    }, (i) {});

/// Friends with a verified safety number and a route.
Future<void> vaultFriends(List<String> friends) => _turn(1538, (o) => o.list(friends, (v) => o.text(v)), (i) {});

Future<bool> vaultLook(String friend, String grant) => _turn(1539, (o) {
      o.text(friend);
      o.text(grant);
    }, (i) => i.flag());

Future<void> vaultHeard(String from, String packet) => _turn(1540, (o) {
      o.text(from);
      o.text(packet);
    }, (i) {});

/// What is on screen, after each successful write. Empty once closed.
Stream<String> vaultItems() => _watch(1541, (o) {}, (i) => i.text());

/// A share while it is being looked at. Empty while a change is being checked.
Stream<String> vaultHanded() => _watch(1542, (o) {}, (i) => i.text());

/// Begin with the public book. These agents want tokens from the device store.
Future<List<String>> agentsBegin() => _turn(1557, (o) {}, (i) => i.list(() => i.text()));

Future<void> agentToken(String agent, String token) => _turn(1558, (o) {
      o.text(agent);
      o.text(token);
    }, (i) {});

Future<String?> agentByToken(String token) => _turn(1559, (o) => o.text(token), (i) => i.maybe(() => i.text()));

/// The device has kept the agent's key and token.
Future<bool> agentAdd(String text, String token) => _turn(1560, (o) {
      o.text(text);
      o.text(token);
    }, (i) => i.flag());

Future<int?> agentRevoke(String agent) => _turn(1561, (o) => o.text(agent), (i) => i.maybe(() => i.i64()));

Future<bool> agentRemove(String agent) => _turn(1562, (o) => o.text(agent), (i) => i.flag());

Future<bool> agentHear(String text, bool mine) => _turn(1563, (o) {
      o.text(text);
      o.flag(mine);
    }, (i) => i.flag());

Future<List<String>> agentTold() => _turn(1564, (o) {}, (i) => i.list(() => i.text()));

Future<bool> agentMaySend(String agent) => _turn(1565, (o) => o.text(agent), (i) => i.flag());

Future<void> agentSent(String agent) => _turn(1566, (o) => o.text(agent), (i) {});

Stream<AgentBook> agentBook() => _watch(1567, (o) {}, (i) => _readAgentBook(i));

/// Holds what the relay says of a name to the chain: `name_compared` says how it stands. `moved`: the statement by
/// which whoever it names went on under this key, where there is one.
Future<void> nameCompare({required int number, required String name, required String id, required Uint8List key, String? moved}) => _turn(1569, (o) {
      o.u32(number);
      o.text(name);
      o.text(id);
      o.bytes(key);
      o.maybe(moved, (v) => o.text(v));
    }, (i) {});

/// Learns what name an identity holds on the chain: `name_holding_said` says it, or `money_did` why not.
Future<void> nameAskHolding(int number, String id) => _turn(1570, (o) {
      o.u32(number);
      o.text(id);
    }, (i) {});

/// Reads a name's record, and finds the transaction that made it: `name_proved` has them, or `money_did` why not.
Future<void> nameProve(int number, String name) => _turn(1571, (o) {
      o.u32(number);
      o.text(name);
    }, (i) {});

/// Reads something from a contract, straight from the chain: `money_did` has the answer in hex.
Future<void> chainRead({required int number, required String contract, required String data}) => _turn(1572, (o) {
      o.u32(number);
      o.text(contract);
      o.text(data);
    }, (i) {});

/// Looks up how far someone paid for a circle, and with their `wallet` what they have there to post with and what the
/// chain says that it asks, unless that is known already. `fresh`: whatever is known. `money_did` says when all of it
/// is known, or that it can't be.
Future<void> passLook({required int number, required String pay, required String id, String? wallet, required bool fresh}) => _turn(1575, (o) {
      o.u32(number);
      o.text(pay);
      o.text(id);
      o.maybe(wallet, (v) => o.text(v));
      o.flag(fresh);
    }, (i) {});

/// Puts what a circle is to ask on the chain, paid to this wallet; or `free`, takes it away there, so that nothing
/// more can be paid.
Future<void> passSetTerms({required int number, required String terms, required bool free}) => _turn(1576, (o) {
      o.u32(number);
      o.text(terms);
      o.flag(free);
    }, (i) {});

/// Buys so many times the time that a circle sells. The person agrees twice: that the circle's contract may take the
/// price, and to the payment. `money_did` says when that went, and `pass_confirmed` whether the chain has it.
Future<void> passBuy({required int number, required String seed, required int times}) => _turn(1577, (o) {
      o.u32(number);
      o.text(seed);
      o.u32(times);
    }, (i) {});

/// Puts in for so many posts, in the same way.
Future<void> passDeposit({required int number, required String seed, required int posts}) => _turn(1578, (o) {
      o.u32(number);
      o.text(seed);
      o.u32(posts);
    }, (i) {});

/// Asks for what is left there; or `take`, once it may be had, takes it.
Future<void> passLeave({required int number, required String seed, required bool take}) => _turn(1579, (o) {
      o.u32(number);
      o.text(seed);
      o.flag(take);
    }, (i) {});

/// Has the newest receipt of someone's posts paid out to this wallet, which the circle's payments go to.
Future<void> passCollect({required int number, required String seed, required String id, required String wallet}) => _turn(1580, (o) {
      o.u32(number);
      o.text(seed);
      o.text(id);
      o.text(wallet);
    }, (i) {});

/// Pays for this account's next post from its own wallet. `pass_receipt` has what goes with it, or nothing where it
/// may not be posted.
Future<void> passStamp({required int number, required String seed, required String post}) => _turn(1581, (o) {
      o.u32(number);
      o.text(seed);
      o.text(post);
    }, (i) {});

/// Whether what came with a post by someone pays for it: `post_paid` says so.
Future<void> passCheck({required int number, required String seed, required String from, required String post, String? receipt}) => _turn(1582, (o) {
      o.u32(number);
      o.text(seed);
      o.text(from);
      o.text(post);
      o.maybe(receipt, (v) => o.text(v));
    }, (i) {});

/// What the chain says of passes, and the receipts that may be collected: all of it first, and then what changed.
Stream<PassNews> passes() => _watch(1583, (o) {}, (i) => _readPassNews(i));

/// What the relay says of the account's Stardust, as JSON; empty where it counts that itself.
Future<void> stardustSaid(String said) => _turn(1589, (o) => o.text(said), (i) {});

/// The relay said by itself what became of a spend.
Future<void> stardustSpent(String said) => _turn(1590, (o) => o.text(said), (i) {});

/// Makes this device's wallet the account's: `stardust_linked` says when it is, and `money_did` why it isn't.
Future<void> stardustLink(int number) => _turn(1591, (o) => o.u32(number), (i) {});

/// Spends so much, the price that was shown. `money_did` has the hash.
Future<void> stardustSpend({required int number, required StardustFor what, required int count}) => _turn(1592, (o) {
      o.u32(number);
      _putStardustFor(o, what);
      o.i64(count);
    }, (i) {});

/// Takes Stardust out of the app where the relay counts it. The wallet claims it, once the person agreed.
Future<void> stardustWithdraw(int number, int count) => _turn(1593, (o) {
      o.u32(number);
      o.i64(count);
    }, (i) {});

/// Claims what left the app before.
Future<void> stardustClaim(int number, String voucher) => _turn(1594, (o) {
      o.u32(number);
      o.text(voucher);
    }, (i) {});

/// Puts Stardust from the wallet back into the app, once the person agreed.
Future<void> stardustDeposit(int number, int count) => _turn(1595, (o) {
      o.u32(number);
      o.i64(count);
    }, (i) {});

/// Asks the relay on what terms it takes tips and paid first messages, unless it said so before.
Future<void> stardustHold(int number) => _turn(1596, (o) => o.u32(number), (i) {});

Future<void> stardustStanding(int number) => _turn(1597, (o) => o.u32(number), (i) {});

/// All that the relay says of the account's Stardust and its pieces: `money_did` has it, as JSON.
Future<void> stardustAccount(int number) => _turn(1598, (o) => o.u32(number), (i) {});

/// What someone asks for a first message: `money_did` has it in digits.
Future<void> firstMessagePrice(int number, String of) => _turn(1599, (o) {
      o.u32(number);
      o.text(of);
    }, (i) {});

/// Asks the relay what this account asks for one.
Future<void> firstMessageOwnPrice(int number) => _turn(1600, (o) => o.u32(number), (i) {});

/// Asks so much for one from now on; 0 for nothing.
Future<void> firstMessageSetPrice(int number, int count) => _turn(1601, (o) {
      o.u32(number);
      o.i64(count);
    }, (i) {});

/// Looks whether what someone who asks says that they paid is held for this account.
Future<void> firstMessageLook({required int number, required String asker, required String payment}) => _turn(1602, (o) {
      o.u32(number);
      o.text(asker);
      o.text(payment);
    }, (i) {});

/// A chat shows these tips, and it isn't known yet whether they were paid.
Future<void> tipsShown(List<String> ids) => _turn(1603, (o) => o.list(ids, (v) => o.text(v)), (i) {});

Stream<StardustNow> stardust() => _watch(1604, (o) {}, (i) => _readStardustNow(i));

/// The tips that are known to be paid: all of them first, and then the new ones.
Stream<List<Paid>> tipsPaid() => _watch(1605, (o) {}, (i) => i.list(() => _readPaid(i)));

/// Begins the wallet of this device. `kept`: what the store of secrets has under `wallet`, empty where it has
/// nothing; none where it can't be read, and then nothing is written over it. `project` and `agent`: what
/// WalletConnect knows the app by, with the kind of its name on a phone and that name.
Future<void> walletBegin({String? kept, required String project, required String agent, required String appKind, required String app}) => _turn(1621, (o) {
      o.maybe(kept, (v) => o.text(v));
      o.text(project);
      o.text(agent);
      o.text(appKind);
      o.text(app);
    }, (i) {});

/// The address of the account's own wallet, whose key is at hand; none once the account was left.
Future<void> walletOwn(String? address) => _turn(1622, (o) => o.maybe(address, (v) => o.text(v)), (i) {});

/// Chooses the built-in wallet over the connected one, or that one again.
Future<void> walletUseOwn(bool yes) => _turn(1623, (o) => o.flag(yes), (i) {});

/// Waits for a wallet to connect. The link for it is in [`wallet`].
Future<void> walletConnect() => _turn(1624, (o) {}, (i) {});

Future<void> walletStopConnecting() => _turn(1625, (o) {}, (i) {});

Future<void> walletDisconnect() => _turn(1626, (o) {}, (i) {});

/// A page that shows the wallet opened, or closed: the line to it stays while one is open.
Future<void> walletShown(bool on) => _turn(1627, (o) => o.flag(on), (i) {});

/// The app is in front again: what the wallet said meanwhile is asked for.
Future<void> walletWake() => _turn(1628, (o) {}, (i) {});

/// Nobody waits any more for what the connected wallet is asked. A yes to it still counts.
Future<void> walletStopWaiting() => _turn(1629, (o) {}, (i) {});

/// Pays, once the person agreed: in the connected wallet, or to what `wallet_agree` shows them. `money_did` says
/// what came of it.
Future<void> walletPay(int number, PaymentOrder order) => _turn(1630, (o) {
      o.u32(number);
      _putPaymentOrder(o, order);
    }, (i) {});

/// What the person said to `wallet_agree`.
Future<void> walletAgreed(int number, bool yes) => _turn(1631, (o) {
      o.u32(number);
      o.flag(yes);
    }, (i) {});

/// Has a text signed by the wallet in use. `money_did` has the signature.
Future<void> walletSignText(int number, String text) => _turn(1632, (o) {
      o.u32(number);
      o.text(text);
    }, (i) {});

/// Asks what the wallet in use has of a coin: `money_did` has it, in digits.
Future<void> walletAskHeld(int number, String coin) => _turn(1633, (o) {
      o.u32(number);
      o.text(coin);
    }, (i) {});

/// A payment card came on a screen, or left it. While it is there it is held to the chain.
Future<void> cardShown(String words, bool on) => _turn(1634, (o) {
      o.text(words);
      o.flag(on);
    }, (i) {});

/// A friend shared an address in a message written at `at`.
Future<void> friendAddress({required String id, required String words, required int at}) => _turn(1635, (o) {
      o.text(id);
      o.text(words);
      o.i64(at);
    }, (i) {});

/// This account shared an address as its own.
Future<void> ownAddressShared(String address) => _turn(1636, (o) => o.text(address), (i) {});

/// The line that `wallet_dial` asked for is open.
Future<void> walletOpened(int line) => _turn(1637, (o) => o.u32(line), (i) {});

/// It is closed, or never opened; with `turned_away` the other end wouldn't have it.
Future<void> walletClosed({required int line, int? code, required bool turnedAway}) => _turn(1638, (o) {
      o.u32(line);
      o.maybe(code, (v) => o.u32(v));
      o.flag(turnedAway);
    }, (i) {});

Future<void> walletHeard(int line, String words) => _turn(1639, (o) {
      o.u32(line);
      o.text(words);
    }, (i) {});

Stream<WalletNow> wallet() => _watch(1640, (o) {}, (i) => _readWalletNow(i));

/// All of it first, and then what changed.
Stream<WalletNews> walletNews() => _watch(1641, (o) {}, (i) => _readWalletNews(i));

/// Begins the network of an account, on this device. `replaced`: the device whose place this one took, and when. The
/// links, the routes and the keys are told after it. What was on its way is said not to have gone.
Future<bool> netBegin({required String me, required String device, String? replaced, required int replacedAt}) => _turn(1643, (o) {
      o.text(me);
      o.text(device);
      o.maybe(replaced, (v) => o.text(v));
      o.i64(replacedAt);
    }, (i) => i.flag());

/// What the system's store has under `fs_prekeys`, empty where it has nothing. Never told while the store can't be
/// read: new keys would be written over those it has.
Future<void> netUnlock(String secrets) => _turn(1644, (o) => o.text(secrets), (i) {});

/// Keeps now what would be kept in a while: the app is put away.
Future<void> netSave() => _turn(1645, (o) {}, (i) {});

/// Forgets all that is kept, for signing out.
Future<void> netForget() => _turn(1646, (o) {}, (i) {});

/// Whether this device is set to use post-quantum packets.
Future<void> netPostQuantum(bool on) => _turn(1647, (o) => o.flag(on), (i) {});

/// The keys that changed of the people this account knows, itself among them; with `whole` all there are.
Future<void> netKeys(bool whole, List<NetKey> keys) => _turn(1648, (o) {
      o.flag(whole);
      o.list(keys, (v) => _putNetKey(o, v));
    }, (i) {});

/// Adds a route, or tells what it is now.
Future<void> routeIs(RouteIs route) => _turn(1649, (o) => _putRouteIs(o, route), (i) {});

Future<void> routeGone(String id) => _turn(1650, (o) => o.text(id), (i) {});

/// The order the routes are tried in, and those that are turned off.
Future<void> routesAre(List<String> order, List<String> off) => _turn(1651, (o) {
      o.list(order, (v) => o.text(v));
      o.list(off, (v) => o.text(v));
    }, (i) {});

/// Something came by a route that is not a link's.
Future<void> routeCame(RouteCame it) => _turn(1652, (o) => _putRouteCame(o, it), (i) {});

/// What everyone was last reached by, from the last run, the one longest quiet first.
Future<void> routesUsedBefore(List<RouteUsed> kept) => _turn(1653, (o) => o.list(kept, (v) => _putRouteUsed(o, v)), (i) {});

Future<void> routesUsedForget() => _turn(1654, (o) {}, (i) {});

/// Sends an envelope by the first route that brings it to them.
Future<void> netSend(NetSend it) => _turn(1655, (o) => _putNetSend(o, it), (i) {});

/// An envelope to someone that they haven't answered, as JSON, while it may still be sent again.
Future<Uint8List?> netUnanswered(String who, String id) => _turn(1656, (o) {
      o.text(who);
      o.text(id);
    }, (i) => i.maybe(() => i.bytes()));

/// It is known by another way that they have it.
Future<void> netHas(String who, String id) => _turn(1657, (o) {
      o.text(who);
      o.text(id);
    }, (i) {});

/// Whether someone keeps a ledger of what goes and comes: `net_logged` tells of it.
Future<void> netLog(bool on) => _turn(1658, (o) => o.flag(on), (i) {});

/// Lets go of all that is held for someone, who is no friend any more.
Future<void> netLetGo(String who) => _turn(1659, (o) => o.text(who), (i) {});

/// What everyone was last reached by, the one longest quiet first.
Stream<RoutesUsed> routesUsed() => _watch(1660, (o) {}, (i) => _readRoutesUsed(i));

/// The account's other devices that something is sealed for.
Stream<List<NetDevice>> netDevices() => _watch(1661, (o) {}, (i) => i.list(() => _readNetDevice(i)));

/// Begins Direct for this account, after the board and its keys.
Future<void> directBegin(DirectStart it) => _turn(1666, (o) => _putDirectStart(o, it), (i) {});

/// The app is leaving this account or has switched Direct off.
Future<void> directEnd() => _turn(1667, (o) {}, (i) {});

/// A change of routes, visibility, or use of the app.
Future<void> directSet({required bool wanted, required bool invisible, required bool away}) => _turn(1668, (o) {
      o.flag(wanted);
      o.flag(invisible);
      o.flag(away);
    }, (i) {});

/// A new network can try addresses that failed on the old one.
Future<void> directChanged() => _turn(1669, (o) {}, (i) {});

Future<void> directHelpersOnly(bool only) => _turn(1670, (o) => o.flag(only), (i) {});

/// This node has a new address.
Future<void> directHere(int generation, String hint) => _turn(1671, (o) {
      o.u32(generation);
      o.text(hint);
    }, (i) {});

/// A packet stream opened from another device.
Future<void> directOpened({required int generation, required int line, required String node}) => _turn(1672, (o) {
      o.u32(generation);
      o.u32(line);
      o.text(node);
    }, (i) {});

Future<void> directClosed(int line) => _turn(1673, (o) => o.u32(line), (i) {});

/// One whole frame, in the order in which it came.
Future<void> directFrame(int line, Uint8List frame) => _turn(1674, (o) {
      o.u32(line);
      o.bytes(frame);
    }, (i) {});

/// The node went down after it started.
Future<void> directDown(int generation) => _turn(1675, (o) => o.u32(generation), (i) {});

/// The node is needed for a connection outside the packet route.
/// A host with a packet already prepared can submit it to the same route as the board.
Future<void> directPacket({required int number, required String to, required Uint8List packet, required RouteBy by, required int line}) => _turn(1676, (o) {
      o.u32(number);
      o.text(to);
      o.bytes(packet);
      o.u8(by.index);
      o.u32(line);
    }, (i) {});

Future<void> directNeeded() => _turn(1677, (o) {}, (i) {});

Future<void> directBusy(bool busy) => _turn(1678, (o) => o.flag(busy), (i) {});

Future<void> directRefresh() => _turn(1679, (o) {}, (i) {});

Future<void> directHelpers(List<String> said) => _turn(1680, (o) => o.list(said, (v) => o.text(v)), (i) {});

Stream<DirectNow> directNow() => _watch(1681, (o) {}, (i) => _readDirectNow(i));

/// Begins with the contents of the files on this device.
Future<void> ledgerBegin(String device, List<Kept> files) => _turn(1683, (o) {
      o.text(device);
      o.list(files, (v) => _putKept(o, v));
    }, (i) {});

/// Ends the comparison. While paused the app goes on without keeping a list.
Future<void> ledgerEnd(bool paused) => _turn(1684, (o) => o.flag(paused), (i) {});

/// Tries a comparison now. How many friends it dials.
Future<int> ledgerCheck() => _turn(1685, (o) {}, (i) => i.u32());

Stream<LedgerNow> ledgerNow() => _watch(1686, (o) {}, (i) => _readLedgerNow(i));

/// The phone can open the routes before either address book has started.
/// A failed read keeps the last good list from that source for this account.
Future<List<String>> networkContacts(String? names, List<NumberPeer>? numbers) => _turn(1696, (o) {
      o.maybe(names, (v) => o.text(v));
      o.maybe(numbers, (v) => o.list(v, (v) => _putNumberPeer(o, v)));
    }, (i) => i.list(() => i.text()));

/// A saved node id without its local key marks a restore. None for a store that could not be read.
Future<DeviceName> networkDevice(String? nodeKey) => _turn(1697, (o) => o.maybe(nodeKey, (v) => o.text(v)), (i) => _readDeviceName(i));

/// Whether another part needs the relay while there are no peers.
Future<bool> networkWant(String who, bool yes) => _turn(1698, (o) {
      o.text(who);
      o.flag(yes);
    }, (i) => i.flag());

/// Routes to run, in order, after the keys are available.
Future<RoutePlan> networkPlan({required bool on, required bool hosting, required bool direct, required List<String> routes, required List<String> disabled, required List<String> peers, required List<String> watch}) => _turn(1699, (o) {
      o.flag(on);
      o.flag(hosting);
      o.flag(direct);
      o.list(routes, (v) => o.text(v));
      o.list(disabled, (v) => o.text(v));
      o.list(peers, (v) => o.text(v));
      o.list(watch, (v) => o.text(v));
    }, (i) => _readRoutePlan(i));

/// The file of recently used routes, outside backups.
Future<void> routesRead(String text) => _turn(1700, (o) => o.text(text), (i) {});

Future<void> routesWipe() => _turn(1701, (o) {}, (i) {});

/// Makes a short-lived room for a pairing code. The link is shown only after joining.
Future<void> pairRoomOpen(int number) => _turn(1702, (o) => o.u32(number), (i) {});

Future<void> pairRoomShow(int number, String url) => _turn(1703, (o) {
      o.u32(number);
      o.text(url);
    }, (i) {});

Future<void> pairRoomDone(int number) => _turn(1704, (o) => o.u32(number), (i) {});

Future<void> pairRoomClose(int number) => _turn(1705, (o) => o.u32(number), (i) {});

/// Follows the relays of circles while the map is visible.
Future<void> circlePlacesFollow(bool on) => _turn(1706, (o) => o.flag(on), (i) {});

Future<void> circlePlacesRefresh() => _turn(1707, (o) {}, (i) {});

Stream<List<CirclePlace>> circlePlaces() => _watch(1708, (o) {}, (i) => i.list(() => _readCirclePlace(i)));

/// Begins, from where the app was when it last ran.
Future<void> fallbackBegin() => _turn(1710, (o) {}, (i) {});

/// The person was asked whether someone may see this device's address (`circle_ask`). None: nobody could be asked.
Future<void> fallbackSaid(bool? yes) => _turn(1711, (o) => o.maybe(yes, (v) => o.flag(v)), (i) {});

Stream<FallbackNow> fallback() => _watch(1712, (o) {}, (i) => _readFallbackNow(i));

/// Begins with what was kept of where an account lives.
Future<void> homesBegin({required String me, required Uint8List key, HomesPace? pace}) => _turn(1713, (o) {
      o.text(me);
      o.bytes(key);
      o.maybe(pace, (v) => _putHomesPace(o, v));
    }, (i) {});

/// The link to the relay the account uses; none where it lets go of it.
Future<void> homesAt(int? link) => _turn(1714, (o) => o.maybe(link, (v) => o.u32(v)), (i) {});

/// Sees to it that there is a record that names the relay in use, and is new enough. `homes_done` says under `number`
/// that it was seen to.
Future<void> homesEnsure(int number) => _turn(1715, (o) => o.u32(number), (i) {});

/// The account is about to move to the relay with this address, dialled at `url` with this pass phrase. That relay is
/// given the record first, then the one that is left, and then the friends whose relay that is. `homes_done` says
/// under `number` that the move can be made.
Future<void> homesMove({required int number, required String address, required String url, String? pass}) => _turn(1716, (o) {
      o.u32(number);
      o.text(address);
      o.text(url);
      o.maybe(pass, (v) => o.text(v));
    }, (i) {});

Stream<HomesNow> homes() => _watch(1717, (o) {}, (i) => _readHomesNow(i));

/// Applies the person's choice, how they are shown, and whether the app is away.
Future<void> lanStart({required bool wanted, required bool computer, required bool invisible, required bool away}) => _turn(1718, (o) {
      o.flag(wanted);
      o.flag(computer);
      o.flag(invisible);
      o.flag(away);
    }, (i) {});

/// The device changed networks.
Future<void> lanChanged() => _turn(1719, (o) {}, (i) {});

/// The listener was closed by the system.
Future<void> lanLost(int session) => _turn(1720, (o) => o.u32(session), (i) {});

/// The list of friends or the keys they use changed.
Future<void> lanRefresh() => _turn(1721, (o) {}, (i) {});

/// A datagram and the source address the socket gave it.
Future<void> lanHeard({required int session, required String address, required Uint8List bytes}) => _turn(1722, (o) {
      o.u32(session);
      o.text(address);
      o.bytes(bytes);
    }, (i) {});

/// An incoming TCP connection. Zero means to close it without reading.
Future<int> lanAccept(int session, String address) => _turn(1723, (o) {
      o.u32(session);
      o.text(address);
    }, (i) => i.u32());

/// A chunk of a connection's byte stream.
Future<void> lanBytes({required int session, required int line, required Uint8List bytes}) => _turn(1724, (o) {
      o.u32(session);
      o.u32(line);
      o.bytes(bytes);
    }, (i) {});

Future<void> lanClosed(int session, int line) => _turn(1725, (o) {
      o.u32(session);
      o.u32(line);
    }, (i) {});

Stream<LanNow> lanNow() => _watch(1726, (o) {}, (i) => _readLanNow(i));

/// Makes a link. It dials once it is started.
Future<void> linkMake(LinkAbout about) => _turn(1728, (o) => _putLinkAbout(o, about), (i) {});

/// Ends a link, and forgets it.
Future<void> linkDrop(int link) => _turn(1729, (o) => o.u32(link), (i) {});

Future<void> linkStart(int link) => _turn(1730, (o) => o.u32(link), (i) {});

Future<void> linkStop(int link) => _turn(1731, (o) => o.u32(link), (i) {});

/// The app is in use again, after `away` milliseconds. A dial that waits is made now, and a connection held for long
/// is asked whether it is there.
Future<void> linkNudge(int link, int away) => _turn(1732, (o) {
      o.u32(link);
      o.i64(away);
    }, (i) {});

/// Dials anew: the way out is another now.
Future<void> linkDialAgain(int link) => _turn(1733, (o) => o.u32(link), (i) {});

/// The pass phrase for its relay. A link that is down for want of one dials.
Future<void> linkPass(int link, String phrase) => _turn(1734, (o) {
      o.u32(link);
      o.text(phrase);
    }, (i) {});

/// Whether the app is put away.
Future<void> linkAway(int link, bool away) => _turn(1735, (o) {
      o.u32(link);
      o.flag(away);
    }, (i) {});

Future<void> linkMode(int link, LinkMode mode) => _turn(1736, (o) {
      o.u32(link);
      o.u8(mode.index);
    }, (i) {});

/// How the relay wakes this app when it is closed, as JSON.
Future<void> linkPush(int link, String? push) => _turn(1737, (o) {
      o.u32(link);
      o.maybe(push, (v) => o.text(v));
    }, (i) {});

/// Asks to be told when these come and go, now and on every connection to come.
Future<void> linkWatch(int link, List<String> ids) => _turn(1738, (o) {
      o.u32(link);
      o.list(ids, (v) => o.text(v));
    }, (i) {});

/// Says something to the relay's keeper of names, as JSON. False where the link is not up.
Future<bool> linkTell(int link, String what) => _turn(1739, (o) {
      o.u32(link);
      o.text(what);
    }, (i) => i.flag());

/// Asks whether the connection is there, and with `rooms` the relay that keeps the rooms: `link_yes` answers under
/// `number`, within so many milliseconds.
Future<void> linkAsk({required int link, required int number, required int within, required bool rooms}) => _turn(1740, (o) {
      o.u32(link);
      o.u32(number);
      o.i64(within);
      o.flag(rooms);
    }, (i) {});

/// Sends a packet to a name: `link_sent` says under `number` what became of it. A quiet one wakes no app that is closed.
Future<void> linkSend({required int link, required int number, required String to, required Uint8List packet, required bool quiet}) => _turn(1741, (o) {
      o.u32(link);
      o.u32(number);
      o.text(to);
      o.bytes(packet);
      o.flag(quiet);
    }, (i) {});

/// The connection with this number is there. For a relay in someone's app, `node` is the device it was found on, as
/// the way there proved.
Future<void> linkOpened({required int link, required int line, String? node}) => _turn(1742, (o) {
      o.u32(link);
      o.u32(line);
      o.maybe(node, (v) => o.text(v));
    }, (i) {});

/// What came on it, in order. Much that came at once is best told at once.
Future<void> linkHeard({required int link, required int line, required List<LinkHeard> all}) => _turn(1743, (o) {
      o.u32(link);
      o.u32(line);
      o.list(all, (v) => _putLinkHeard(o, v));
    }, (i) {});

/// A connection ended, with the code the relay closed it with.
Future<void> linkClosed({required int link, required int line, int? code}) => _turn(1744, (o) {
      o.u32(link);
      o.u32(line);
      o.maybe(code, (v) => o.u16(v));
    }, (i) {});

/// A dial failed, and why in the words of the way there.
Future<void> linkFailed({required int link, required int line, required String why}) => _turn(1745, (o) {
      o.u32(link);
      o.u32(line);
      o.text(why);
    }, (i) {});

/// Joins a room, now and on every connection to come, until it is left.
Future<void> linkJoin(int link, LinkJoin join) => _turn(1746, (o) {
      o.u32(link);
      _putLinkJoin(o, join);
    }, (i) {});

Future<void> linkLeave(int link, String room) => _turn(1747, (o) {
      o.u32(link);
      o.text(room);
    }, (i) {});

/// The newer list of who may write in a room that is read only, as JSON.
Future<void> linkAnchor({required int link, required String room, required String grants}) => _turn(1748, (o) {
      o.u32(link);
      o.text(room);
      o.text(grants);
    }, (i) {});

/// Sends a packet to a room, or with `ToOne` to one who is there. False where it can't be sent now.
Future<bool> linkRoomSend({required int link, required String room, required Uint8List packet, required RoomHow how, String? to}) => _turn(1749, (o) {
      o.u32(link);
      o.text(room);
      o.bytes(packet);
      o.u8(how.index);
      o.maybe(to, (v) => o.text(v));
    }, (i) => i.flag());

/// Sends a packet for a room to keep. `link_yes` says under `number`, within so many milliseconds, whether it does.
Future<void> linkRoomKeep({required int link, required int number, required String room, required Uint8List packet, required int within}) => _turn(1750, (o) {
      o.u32(link);
      o.u32(number);
      o.text(room);
      o.bytes(packet);
      o.i64(within);
    }, (i) {});

/// All that a room handed over up to `CaughtUp` with this number is written down.
Future<void> linkRoomKept({required int link, required String room, required int tag}) => _turn(1751, (o) {
      o.u32(link);
      o.text(room);
      o.u32(tag);
    }, (i) {});

/// Has the next join of a room hand over all it keeps: what came before is here no more.
Future<void> linkRoomAfresh(int link, String room) => _turn(1752, (o) {
      o.u32(link);
      o.text(room);
    }, (i) {});

/// Asks who is in a room without being in it, now and on every connection to come.
Future<void> linkLook({required int link, required String room, required String token}) => _turn(1753, (o) {
      o.u32(link);
      o.text(room);
      o.text(token);
    }, (i) {});

Future<void> linkUnlook(int link, String room) => _turn(1754, (o) {
      o.u32(link);
      o.text(room);
    }, (i) {});

/// Every link there is.
Stream<List<LinkNow>> links() => _watch(1755, (o) {}, (i) => i.list(() => _readLinkNow(i)));

/// Everyone a relay was asked about, or something was sent to.
Stream<List<LinkPerson>> linkPeople() => _watch(1756, (o) {}, (i) => i.list(() => _readLinkPerson(i)));

/// Begins or ends a link to the selected board.
Future<void> loraStart(bool wanted) => _turn(1759, (o) => o.flag(wanted), (i) {});

Future<void> loraLost(int session) => _turn(1760, (o) => o.u32(session), (i) {});

/// A chunk of serial or TCP bytes. Board log lines can come between frames.
Future<void> loraHeard(int session, Uint8List bytes) => _turn(1761, (o) {
      o.u32(session);
      o.bytes(bytes);
    }, (i) {});

Stream<RadioNow> loraNow() => _watch(1762, (o) {}, (i) => _readRadioNow(i));

/// Begins with the moves that were kept.
Future<void> movesBegin() => _turn(1763, (o) {}, (i) {});

/// Moves were heard together, as JSON, from anywhere: each is known before anything is done about one. `old`: whose
/// they are, where whoever passed them on said that. `checked`: when they were made has been looked at before, and
/// may be ahead of the clock now.
Future<List<MoveTook>> movesHeard({required List<String> said, String? old, required bool checked}) => _turn(1764, (o) {
      o.list(said, (v) => o.text(v));
      o.maybe(old, (v) => o.text(v));
      o.flag(checked);
    }, (i) => i.list(() => MoveTook.values[i.u8()]));

/// The person says that `old` went to `to`, having compared a number with them. False where no such move was heard.
Future<bool> moveChosen(String old, String to) => _turn(1765, (o) {
      o.text(old);
      o.text(to);
    }, (i) => i.flag());

/// Everyone who moved.
Stream<AllMoved> moved() => _watch(1766, (o) {}, (i) => _readAllMoved(i));

/// Goes into the room of the account whose devices share this key, over a link, as the device with this name; or with
/// no link leaves the one there is. Its two routes are there after it.
Future<void> ownBegin({int? link, required Uint8List key, required String device, OwnPace? pace}) => _turn(1767, (o) {
      o.maybe(link, (v) => o.u32(v));
      o.bytes(key);
      o.text(device);
      o.maybe(pace, (v) => _putOwnPace(o, v));
    }, (i) {});

/// Sends something to the account's other devices.
Future<void> ownSend(OwnSend it) => _turn(1768, (o) => _putOwnSend(o, it), (i) {});

Stream<OwnRoomNow> ownRoom() => _watch(1769, (o) {}, (i) => _readOwnRoomNow(i));

/// Begins with the relays the person added. With `picks` the app looks for a nearer relay by itself from now on, as long
/// as it may.
Future<void> relaysBegin(bool picks) => _turn(1770, (o) => o.flag(picks), (i) {});

/// Which of them someone is looking at.
Future<void> relaysShown(Shown shown) => _turn(1771, (o) => o.u8(shown.index), (i) {});

/// The app came into sight, or went.
Future<void> relaysSight(bool inSight) => _turn(1772, (o) => o.flag(inSight), (i) {});

/// Asks the one in use now, where anyone sees how it stands: the way to it is another.
Future<void> relaysAsk() => _turn(1773, (o) {}, (i) {});

/// Looks for a nearer relay now, as the app does by itself from time to time.
Future<void> relaysLook() => _turn(1774, (o) {}, (i) {});

/// What came of measuring some of those that `relays_measure` named, each once.
Future<void> relaysMeasured(List<RelayMeasured> all) => _turn(1775, (o) => o.list(all, (v) => _putRelayMeasured(o, v)), (i) {});

/// Adds a relay at the address the person typed, once one answers there: `relay_added` says under `number` what came
/// of it.
Future<void> relayAdd(int number, String typed) => _turn(1776, (o) {
      o.u32(number);
      o.text(typed);
    }, (i) {});

Future<void> relayRemove(String address) => _turn(1777, (o) => o.text(address), (i) {});

/// Uplink's own relays, and those the person added.
Stream<RelaysNow> relays() => _watch(1778, (o) {}, (i) => _readRelaysNow(i));

/// Asks whether a relay is at this address, over the link with this number: `relay_met` says it. It is given nothing of
/// this account. `within`: how long it is given to be reached, and then to answer.
Future<void> relayVisit({required int link, required String address, required int within}) => _turn(1779, (o) {
      o.u32(link);
      o.text(address);
      o.i64(within);
    }, (i) {});

/// Records the way in use before Direct is allowed to start.
Future<bool> waysOpen(TunnelWay way, bool vpn) => _turn(1793, (o) {
      o.u8(way.index);
      o.flag(vpn);
    }, (i) => i.flag());

Future<void> waysChoose(TunnelWay way, String hop) => _turn(1794, (o) {
      o.u8(way.index);
      o.text(hop);
    }, (i) {});

Future<void> waysTwoHops(bool on) => _turn(1795, (o) => o.flag(on), (i) {});

Future<void> waysOnion(String host, String onion) => _turn(1796, (o) {
      o.text(host);
      o.text(onion);
    }, (i) {});

/// The device's vault item under vpn, read again after any restart.
Future<void> vpnBegin({required String authority, required bool offered, required String kept, required int interval}) => _turn(1800, (o) {
      o.text(authority);
      o.flag(offered);
      o.text(kept);
      o.i64(interval);
    }, (i) {});

Future<void> vpnNodes(int number) => _turn(1801, (o) => o.u32(number), (i) {});

Future<void> vpnUsage(int number, bool poll) => _turn(1802, (o) {
      o.u32(number);
      o.flag(poll);
    }, (i) {});

Future<void> vpnChoose(int number, String code) => _turn(1803, (o) {
      o.u32(number);
      o.text(code);
    }, (i) {});

Future<void> vpnOn(int number) => _turn(1804, (o) => o.u32(number), (i) {});

/// An answer from a wallet is for one attempt only.
Future<void> vpnSigned(int ticket, VpnSigned reply) => _turn(1805, (o) {
      o.u32(ticket);
      _putVpnSigned(o, reply);
    }, (i) {});

Future<void> vpnSpent(String id, VpnProblem? problem) => _turn(1806, (o) {
      o.text(id);
      o.maybe(problem, (v) => _putVpnProblem(o, v));
    }, (i) {});

Future<void> vpnOff(int number, VpnProblem? why) => _turn(1807, (o) {
      o.u32(number);
      o.maybe(why, (v) => _putVpnProblem(o, v));
    }, (i) {});

/// A resume never asks for a new lease.
Future<void> vpnResume(int number, bool up) => _turn(1808, (o) {
      o.u32(number);
      o.flag(up);
    }, (i) {});

Future<void> vpnDropped() => _turn(1809, (o) {}, (i) {});

/// The price is the one the person saw, even if the list changed meanwhile.
Future<void> vpnBuy({required int number, required int gb, required int price, required bool chain}) => _turn(1810, (o) {
      o.u32(number);
      o.i64(gb);
      o.i64(price);
      o.flag(chain);
    }, (i) {});

Stream<VpnNow> vpnNow() => _watch(1811, (o) {}, (i) => _readVpnNow(i));

/// Begins as the account `me`, with the list of friends as it was kept, and before anything else here is asked.
Future<void> peopleBegin(AccountKey me, String list) => _turn(1831, (o) {
      _putAccountKey(o, me);
      o.text(list);
    }, (i) {});

/// Has what waits be said, in a moment and then every few minutes: the app runs with this account from now on.
Future<void> peopleStart() => _turn(1832, (o) {}, (i) {});

/// Lets go of everyone, and of all that was to be done.
Future<void> peopleEnd() => _turn(1833, (o) {}, (i) {});

/// What this account says of itself, whenever something of it changed.
Future<void> peopleMine(MyProfile mine) => _turn(1834, (o) => _putMyProfile(o, mine), (i) {});

/// A part of the profile was changed by the person on this device, after [`people_mine`] was told so: `words`,
/// `picture`, `banner` or `callsign`. The account's other devices are told.
Future<void> peopleChangedMine(String part) => _turn(1835, (o) => o.text(part), (i) {});

/// Finds out who has a username, which [`outside::friend_did`] answers with their account, or why it has none.
Future<void> friendFind(int number, String username) => _turn(1836, (o) {
      o.u32(number);
      o.text(username);
    }, (i) {});

/// Asks someone to be friends, or says yes where they asked already. A link says how the name of their account has
/// to begin (`key`); `pay` is what was paid to ask, empty for nothing.
Future<void> friendAdd({required int number, required String username, String? key, required String pay}) => _turn(1837, (o) {
      o.u32(number);
      o.text(username);
      o.maybe(key, (v) => o.text(v));
      o.text(pay);
    }, (i) {});

Future<void> friendAccept(int number, String id) => _turn(1838, (o) {
      o.u32(number);
      o.text(id);
    }, (i) {});

Future<void> friendDecline(int number, String id) => _turn(1839, (o) {
      o.u32(number);
      o.text(id);
    }, (i) {});

/// Lets go of a friend, who is told.
Future<void> friendRemove(int number, String id) => _turn(1840, (o) {
      o.u32(number);
      o.text(id);
    }, (i) {});

/// Blocks an account. Its key and username are for one that is not in the list.
Future<void> friendBlock({required int number, required String id, required String key, required String username}) => _turn(1841, (o) {
      o.u32(number);
      o.text(id);
      o.text(key);
      o.text(username);
    }, (i) {});

Future<void> friendUnblock(String id) => _turn(1842, (o) => o.text(id), (i) {});

/// Says which of the accounts that claim to be a friend is the friend. The others are blocked.
Future<void> friendChoose(String id, String to) => _turn(1843, (o) {
      o.text(id);
      o.text(to);
    }, (i) {});

/// Vouches for a friend, or takes it back.
Future<void> friendVouch({required int number, required String id, required bool on}) => _turn(1844, (o) {
      o.u32(number);
      o.text(id);
      o.flag(on);
    }, (i) {});

/// Whether friends are told who vouches for this account.
Future<void> vouchesHide(bool hide) => _turn(1845, (o) => o.flag(hide), (i) {});

/// Tells every friend the profile as it is now.
Future<void> friendsTell() => _turn(1846, (o) {}, (i) {});

/// Tells a friend in the clear that this account goes on under new keys, whose signed word is `statement`: nothing they
/// seal can be opened there yet.
Future<void> friendTellMove({required int number, required String id, required String statement}) => _turn(1847, (o) {
      o.u32(number);
      o.text(id);
      o.text(statement);
    }, (i) {});

/// Tells every friend what this person plays or listens to, as a JSON object; nothing, where it is empty.
Future<void> friendsTellPlaying(String playing) => _turn(1848, (o) => o.text(playing), (i) {});

/// Joins a list of friends that another device or a copy of the account held, and `gone`, whom it let go of and
/// when, to the one here. How many friends are new.
Future<int> friendsJoin(String list, String gone) => _turn(1849, (o) {
      o.text(list);
      o.text(gone);
    }, (i) => i.u32());

/// Puts a question to friends: whether they know somebody for it.
Future<void> introductionAsk({required int number, required String question, required List<String> friends}) => _turn(1850, (o) {
      o.u32(number);
      o.text(question);
      o.list(friends, (v) => o.text(v));
    }, (i) {});

/// Offers the friend `candidate` for the question of an introduction, with a word about them.
Future<void> introductionOffer({required int number, required String id, required String candidate, required String note}) => _turn(1851, (o) {
      o.u32(number);
      o.text(id);
      o.text(candidate);
      o.text(note);
    }, (i) {});

Future<void> introductionAccept(int number, String id) => _turn(1852, (o) {
      o.u32(number);
      o.text(id);
    }, (i) {});

Future<void> introductionClose(String id) => _turn(1853, (o) => o.text(id), (i) {});

/// Lets go of what is only this account's own: its introductions and what the watch on names found.
Future<void> peopleForget() => _turn(1854, (o) {}, (i) {});

/// Who vouches for someone; for this account, where `id` is empty.
Stream<FriendVouches> friendVouches(String id) => _watch(1855, (o) => o.text(id), (i) => _readFriendVouches(i));

/// Whether friends are not told who vouches for this account.
Stream<bool> vouchesHidden() => _watch(1856, (o) {}, (i) => i.flag());

Stream<Introductions> introductions() => _watch(1857, (o) {}, (i) => _readIntroductions(i));

/// The friends who can be asked for an introduction, or introduced.
Stream<List<String>> introducible() => _watch(1858, (o) {}, (i) => i.list(() => i.text()));

Stream<NamesWatched> namesWatched() => _watch(1859, (o) {}, (i) => _readNamesWatched(i));

/// When new devices of a friend's were heard from, the oldest first.
Stream<List<NewDevices>> friendDevices(String id) => _watch(1860, (o) => o.text(id), (i) => i.list(() => _readNewDevices(i)));

/// Everyone in the list of friends, in the order they came to it.
Stream<FriendList> friendList() => _watch(1861, (o) {}, (i) => _readFriendList(i));

/// Begins an exchange for a single feature.
Future<void> dropBegin({required int wire, required String account, required String device, required bool location}) => _turn(1891, (o) {
      o.u32(wire);
      o.text(account);
      o.text(device);
      o.flag(location);
    }, (i) {});

/// Ends all its sessions, including any requests for the clipboard.
Future<void> dropClose(int wire) => _turn(1892, (o) => o.u32(wire), (i) {});

/// Makes an offer, or asks for what is on the clipboard where there is no body.
Future<String?> dropOffer({required int wire, required String peer, String? body}) => _turn(1893, (o) {
      o.u32(wire);
      o.text(peer);
      o.maybe(body, (v) => o.text(v));
    }, (i) => i.maybe(() => i.text()));

/// A packet from a verified device on a sealed route.
Future<DropReply?> dropReceive({required int wire, required String peer, required String packet}) => _turn(1894, (o) {
      o.u32(wire);
      o.text(peer);
      o.text(packet);
    }, (i) => i.maybe(() => _readDropReply(i)));

/// The result of a single clipboard request. The host checks the grant again before answering.
Future<String?> dropClipboard({required int wire, required int number, String? words}) => _turn(1895, (o) {
      o.u32(wire);
      o.u32(number);
      o.maybe(words, (v) => o.text(v));
    }, (i) => i.maybe(() => i.text()));

/// The offers or incoming sessions that no longer have the person's permission.
Future<void> dropCancel(int wire, List<String> slots) => _turn(1896, (o) {
      o.u32(wire);
      o.list(slots, (v) => o.text(v));
    }, (i) {});

/// Reads only the pieces needed to decide if a player may open the file.
Future<MediaRead> mediaRead({required int probe, required int offset, required Uint8List piece}) => _turn(1897, (o) {
      o.u32(probe);
      o.i64(offset);
      o.bytes(piece);
    }, (i) => _readMediaRead(i));

/// The file could not be read.
Future<void> mediaStop(int probe) => _turn(1898, (o) => o.u32(probe), (i) {});

/// Restore a long log in order before the first command for the space.
Future<bool> filesRestore({required int space, required String seed, required int from, required List<String> entries}) => _turn(1922, (o) {
      o.u32(space);
      o.text(seed);
      o.u32(from);
      o.list(entries, (v) => o.text(v));
    }, (i) => i.flag());

/// Begins with the signed log this device has already shown.
Future<bool> filesBegin({required int space, required FileRoom room, required String held, required int restored, FileStamp? stamp}) => _turn(1923, (o) {
      o.u32(space);
      _putFileRoom(o, room);
      o.text(held);
      o.u32(restored);
      o.maybe(stamp, (v) => _putFileStamp(o, v));
    }, (i) => i.flag());

/// Leaves this space. Late answers can no longer reach it.
Future<void> filesEnd(int space) => _turn(1924, (o) => o.u32(space), (i) {});

/// The room has a different roster now.
Future<void> filesRoster({required int space, required String owner, String? roster}) => _turn(1925, (o) {
      o.u32(space);
      o.text(owner);
      o.maybe(roster, (v) => o.text(v));
    }, (i) {});

/// Finds or creates the room before asking for space for an upload.
Future<void> filesOpen({required int space, required int task, required bool again}) => _turn(1926, (o) {
      o.u32(space);
      o.u32(task);
      o.flag(again);
    }, (i) {});

/// Brings the list up to date.
Future<void> filesRead(int space, int task) => _turn(1927, (o) {
      o.u32(space);
      o.u32(task);
    }, (i) {});

/// Check the entire change before the first entry is written.
Future<List<FileEdit>> filesPlan({required int space, required FileCommand command, required String target, String? value}) => _turn(1928, (o) {
      o.u32(space);
      o.u8(command.index);
      o.text(target);
      o.maybe(value, (v) => o.text(v));
    }, (i) => i.list(() => _readFileEdit(i)));

/// Adds an entry, or just the newest roster.
Future<bool> filesWrite({required int space, required int task, String? entry}) => _turn(1929, (o) {
      o.u32(space);
      o.u32(task);
      o.maybe(entry, (v) => o.text(v));
    }, (i) => i.flag());

/// The host already has the log it supplied. Send only what changes.
Stream<FileChanges> filesShown(int space) => _watch(1930, (o) => o.u32(space), (i) => _readFileChanges(i));

/// Which ids appear on a page, in order, from the book the core already holds.
Future<FilesPage?> filesPage(int space, FilesLook look) => _turn(1946, (o) {
      o.u32(space);
      _putFilesLook(o, look);
    }, (i) => i.maybe(() => _readFilesPage(i)));

/// The actions for this file or folder, and the files a link to it would contain.
Future<FilesMenu?> filesMenu({required int space, required String target, required bool isFolder, required FilesDevice device}) => _turn(1947, (o) {
      o.u32(space);
      o.text(target);
      o.flag(isFolder);
      _putFilesDevice(o, device);
    }, (i) => i.maybe(() => _readFilesMenu(i)));

/// The transfers only the relay knows of, with their authors and removal rights.
Future<List<FilesUnfinished>> filesUnfinished(int space, List<String> going) => _turn(1948, (o) {
      o.u32(space);
      o.list(going, (v) => o.text(v));
    }, (i) => i.list(() => _readFilesUnfinished(i)));

/// A single pass may begin. As long as removals are held nothing is sent for removal.
Future<FolderDecision?> filesSyncStart(int handle) => _turn(1949, (o) => o.u32(handle), (i) => i.maybe(() => _readFolderDecision(i)));

/// A completed scan or a stopped one. Pending choices apply to this pass alone.
Future<void> filesSyncOver({required int handle, required List<String> here, required List<String> there, required bool stopped}) => _turn(1950, (o) {
      o.u32(handle);
      o.list(here, (v) => o.text(v));
      o.list(there, (v) => o.text(v));
      o.flag(stopped);
    }, (i) {});

/// A folder changed on this device or elsewhere.
Future<void> filesSyncChanged(int handle) => _turn(1951, (o) => o.u32(handle), (i) {});

/// A response to the exact list on screen. Old confirmations cannot release new removals.
Future<bool> filesSyncDecide({required int handle, required List<String> here, required List<String> there, required bool remove}) => _turn(1952, (o) {
      o.u32(handle);
      o.list(here, (v) => o.text(v));
      o.list(there, (v) => o.text(v));
      o.flag(remove);
    }, (i) => i.flag());

/// The chosen folder or account is no longer in use.
Future<void> filesSyncLeave(int handle) => _turn(1953, (o) => o.u32(handle), (i) {});

/// A delivery still permitted after its last device check.
Future<void> dropArrived({required String peer, required String body, required bool location}) => _turn(1954, (o) {
      o.text(peer);
      o.text(body);
      o.flag(location);
    }, (i) {});

/// Forget expired and revoked deliveries. An empty set revokes them all.
Future<void> dropClean({required List<String> peers, required List<String> pins, required bool locked}) => _turn(1955, (o) {
      o.list(peers, (v) => o.text(v));
      o.list(pins, (v) => o.text(v));
      o.flag(locked);
    }, (i) {});

/// Removes a single parcel from the in-memory inbox.
Future<void> dropForget(bool location, DropItem item) => _turn(1956, (o) {
      o.flag(location);
      _putDropItem(o, item);
    }, (i) {});

/// Allows one visible foreground clipboard request for two minutes, or disarms it.
Future<int?> dropArm(bool visible) => _turn(1957, (o) => o.flag(visible), (i) => i.maybe(() => i.u32()));

/// Call before and after the clipboard read. A stale answer never disarms a later grant.
Future<bool> dropArmed({required int token, required bool visible, required bool resumed, required bool done}) => _turn(1958, (o) {
      o.u32(token);
      o.flag(visible);
      o.flag(resumed);
      o.flag(done);
    }, (i) => i.flag());

/// The removals still awaiting a confirmation, and the time of the next pass.
Stream<FolderReview?> filesSyncReview(int handle) => _watch(1959, (o) => o.u32(handle), (i) => i.maybe(() => _readFolderReview(i)));

/// The newest 32 deliveries, for as long as access remains granted.
Stream<List<DropItem>> dropInbox(bool location) => _watch(1960, (o) => o.flag(location), (i) => i.list(() => _readDropItem(i)));

/// Adds local files, including any recovered from the kept queue, before the first one starts.
Future<void> uploadAdd({required int queue, required List<UploadInput> files, required int chunks}) => _turn(1969, (o) {
      o.u32(queue);
      o.list(files, (v) => _putUploadInput(o, v));
      o.u32(chunks);
    }, (i) {});

/// Stops this device's queue without removing its files.
Future<void> uploadEnd(int queue) => _turn(1970, (o) => o.u32(queue), (i) {});

/// Cancels the file, including any pieces the host prepared for it.
Future<void> uploadCancel(int queue, int handle) => _turn(1971, (o) {
      o.u32(queue);
      o.u32(handle);
    }, (i) {});

/// Tries again at the person's request.
Future<void> uploadRetry(int queue, int handle) => _turn(1972, (o) {
      o.u32(queue);
      o.u32(handle);
    }, (i) {});

/// The relay is reachable again.
Future<void> uploadBack(int queue) => _turn(1973, (o) => o.u32(queue), (i) {});

/// The device has signed out.
Future<void> uploadLeave(int queue, String seed) => _turn(1974, (o) {
      o.u32(queue);
      o.text(seed);
    }, (i) {});

/// The file's size and stamp, if it is still there.
Future<void> uploadLooked({required int queue, required int handle, int? size, int? modified}) => _turn(1975, (o) {
      o.u32(queue);
      o.u32(handle);
      o.maybe(size, (v) => o.i64(v));
      o.maybe(modified, (v) => o.i64(v));
    }, (i) {});

/// Its checksum. A resumed transfer is checked before its next piece.
Future<void> uploadHashed({required int queue, required int handle, String? sha}) => _turn(1976, (o) {
      o.u32(queue);
      o.u32(handle);
      o.maybe(sha, (v) => o.text(v));
    }, (i) {});

/// Its small picture, where there is one.
Future<void> uploadDrawn({required int queue, required int handle, Uint8List? png, required int width, required int height}) => _turn(1977, (o) {
      o.u32(queue);
      o.u32(handle);
      o.maybe(png, (v) => o.bytes(v));
      o.i64(width);
      o.i64(height);
    }, (i) {});

/// What the sealed piece consists of. The bytes stay with the host until the request.
Future<void> uploadSealed({required int queue, required int number, String? sha, required int length}) => _turn(1978, (o) {
      o.u32(queue);
      o.i64(number);
      o.maybe(sha, (v) => o.text(v));
      o.i64(length);
    }, (i) {});

/// An answer to a request, which can take longer than a minute on a slow connection.
Future<void> uploadAnswered({required int queue, required int number, required FileAnswer answer}) => _turn(1979, (o) {
      o.u32(queue);
      o.i64(number);
      _putFileAnswer(o, answer);
    }, (i) {});

/// The write has finished. A file waits for its key to be on disk before anything goes out.
Future<void> uploadKept({required int queue, required int number, required bool written}) => _turn(1980, (o) {
      o.u32(queue);
      o.i64(number);
      o.flag(written);
    }, (i) {});

/// Continue at the last whole chunk already on the device.
Future<bool> downloadBegin({required int handle, required String file, required int length, required int ways}) => _turn(1982, (o) {
      o.u32(handle);
      o.text(file);
      o.i64(length);
      o.u32(ways);
    }, (i) => i.flag());

/// Stop without publishing any bytes still on their way.
Future<void> downloadEnd(int handle) => _turn(1983, (o) => o.u32(handle), (i) {});

/// How much of the requested range has arrived.
Future<void> downloadReading({required int handle, required int number, required int got}) => _turn(1984, (o) {
      o.u32(handle);
      o.i64(number);
      o.i64(got);
    }, (i) {});

/// The host has opened a lot or reports why it couldn't.
Future<void> downloadCame({required int handle, required int number, required int status, int? pause}) => _turn(1985, (o) {
      o.u32(handle);
      o.i64(number);
      o.i64(status);
      o.maybe(pause, (v) => o.i64(v));
    }, (i) {});

/// Finish one ordered write.
Future<void> downloadWritten({required int handle, required int number, required bool done}) => _turn(1986, (o) {
      o.u32(handle);
      o.i64(number);
      o.flag(done);
    }, (i) {});

/// Check the contents before publishing.
Future<void> downloadHashed(int handle, String? sha) => _turn(1987, (o) {
      o.u32(handle);
      o.maybe(sha, (v) => o.text(v));
    }, (i) {});

/// The checked file has its final name.
Future<void> downloadPlaced(int handle, bool done) => _turn(1988, (o) {
      o.u32(handle);
      o.flag(done);
    }, (i) {});

Future<FolderJob> folderBegin(int handle, FolderInput input) => _turn(1991, (o) {
      o.u32(handle);
      _putFolderInput(o, input);
    }, (i) => _readFolderJob(i));

Future<FolderJob?> folderNext(int handle, FolderResult answer) => _turn(1992, (o) {
      o.u32(handle);
      _putFolderResult(o, answer);
    }, (i) => i.maybe(() => _readFolderJob(i)));

/// A failed journal is replaced by the complete state, before continuing.
Future<RecordWrite?> folderWhole(int handle) => _turn(1993, (o) => o.u32(handle), (i) => i.maybe(() => _readRecordWrite(i)));

Future<void> folderEnd(int handle) => _turn(1994, (o) => o.u32(handle), (i) {});

/// Begins from the folders of this device and the choices it kept.
Future<void> packsBegin(PackStart start) => _turn(2013, (o) => _putPackStart(o, start), (i) {});

/// Checks a reviewed copy and returns the files to put in place, or the first reason to refuse.
Future<PackWrite> packWant(PackWanted wanted, List<String> team) => _turn(2014, (o) {
      _putPackWanted(o, wanted);
      o.list(team, (v) => o.text(v));
    }, (i) => _readPackWrite(i));

/// Whether every file was written. None when the pack is running.
Future<String?> packWritten(bool written) => _turn(2015, (o) => o.flag(written), (i) => i.maybe(() => i.text()));

/// Removes one installed copy and clears its switches.
Future<bool> packRemove(String id, bool forget) => _turn(2016, (o) {
      o.text(id);
      o.flag(forget);
    }, (i) => i.flag());

/// Developer mode was switched on or off.
Future<void> packDevelop(bool on) => _turn(2017, (o) => o.flag(on), (i) {});

/// A new development copy and the permission lines shown here.
Future<String?> packLoad({required Uint8List package, required String source, required bool on, List<String>? shown}) => _turn(2018, (o) {
      o.bytes(package);
      o.text(source);
      o.flag(on);
      o.maybe(shown, (v) => o.list(v, (v) => o.text(v)));
    }, (i) => i.maybe(() => i.text()));

/// The person has agreed to this exact copy.
Future<String?> packAgree(String id, String sha256) => _turn(2019, (o) {
      o.text(id);
      o.text(sha256);
    }, (i) => i.maybe(() => i.text()));

/// Removes a development copy, including its old switches.
Future<bool> packDrop(String id) => _turn(2020, (o) => o.text(id), (i) => i.flag());

/// Pauses a slow pack, or lets it run again.
Future<void> packPause(String id, bool paused) => _turn(2021, (o) {
      o.text(id);
      o.flag(paused);
    }, (i) {});

/// Takes the signed withdrawals and retirements. How many packs stopped running.
Future<int> packsWithdraw(String list, List<String> team) => _turn(2022, (o) {
      o.text(list);
      o.list(team, (v) => o.text(v));
    }, (i) => i.u32());

/// The plugin registry, with only new withdrawals after the first view.
Stream<PacksShown> packsShown() => _watch(2023, (o) {}, (i) => _readPacksShown(i));

/// After startup, and again every six hours, ask the host to fetch the marketplace.
Future<void> marketFollow(bool enabled) => _turn(2052, (o) => o.flag(enabled), (i) {});

/// Checks approvals, skipping only signatures this device has checked itself.
Future<MarketPlan> marketLook({required String catalog, required List<String> verified, required List<String> team}) => _turn(2053, (o) {
      o.text(catalog);
      o.list(verified, (v) => o.text(v));
      o.list(team, (v) => o.text(v));
    }, (i) => _readMarketPlan(i));

/// Whether this package belongs on the shelf and in the cache.
Future<bool> marketTake(String sha256, Uint8List? package) => _turn(2054, (o) {
      o.text(sha256);
      o.maybe(package, (v) => o.bytes(v));
    }, (i) => i.flag());

/// Only listings whose package was checked. The app draws them from the same bytes.
Future<List<MarketListing>> marketListings(String app) => _turn(2055, (o) => o.text(app), (i) => i.list(() => _readMarketListing(i)));

/// Start a new account and take over previously received answers.
Future<void> recapOpen({required int session, required String owner, required bool desktop, required RecapConfig config, required String inbox}) => _turn(2068, (o) {
      o.u32(session);
      o.text(owner);
      o.flag(desktop);
      _putRecapConfig(o, config);
      o.text(inbox);
    }, (i) {});

Future<void> recapClose(int session) => _turn(2069, (o) => o.u32(session), (i) {});

Future<void> recapChoose(int session, RecapConfig config) => _turn(2070, (o) {
      o.u32(session);
      _putRecapConfig(o, config);
    }, (i) {});

/// A request stays live until its caller leaves or an answer arrives.
Future<void> recapWant(RecapTask request) => _turn(2071, (o) => _putRecapTask(o, request), (i) {});

Future<void> recapCancel(int session, int id) => _turn(2072, (o) {
      o.u32(session);
      o.u32(id);
    }, (i) {});

Future<void> recapAnswer({required int session, required int ticket, String? answer, int? delay}) => _turn(2073, (o) {
      o.u32(session);
      o.i64(ticket);
      o.maybe(answer, (v) => o.text(v));
      o.maybe(delay, (v) => o.i64(v));
    }, (i) {});

Future<void> recapSave({required int session, required String kind, required String name, required String answer}) => _turn(2074, (o) {
      o.u32(session);
      o.text(kind);
      o.text(name);
      o.text(answer);
    }, (i) {});

Future<void> recapHeard({required int session, required String from, String? body}) => _turn(2075, (o) {
      o.u32(session);
      o.text(from);
      o.maybe(body, (v) => o.text(v));
    }, (i) {});

Future<void> recapFlush(int session) => _turn(2076, (o) => o.u32(session), (i) {});

/// Answers on this device for the current account.
Stream<RecapRows> recapRows() => _watch(2077, (o) {}, (i) => _readRecapRows(i));

Future<void> cloneBegin(int run, CloneRequest choice) => _turn(2109, (o) {
      o.u32(run);
      _putCloneRequest(o, choice);
    }, (i) {});

Future<void> cloneResult({required int run, required int number, String? value, String? error, required int at}) => _turn(2110, (o) {
      o.u32(run);
      o.u32(number);
      o.maybe(value, (v) => o.text(v));
      o.maybe(error, (v) => o.text(v));
      o.i64(at);
    }, (i) {});

Future<void> cloneWait({required int run, required String channel, double? seconds}) => _turn(2111, (o) {
      o.u32(run);
      o.text(channel);
      o.maybe(seconds, (v) => o.f64(v));
    }, (i) {});

Future<void> cloneCancel(int run) => _turn(2112, (o) => o.u32(run), (i) {});

Future<void> cloneForget(int run) => _turn(2113, (o) => o.u32(run), (i) {});

Stream<CloneProgress?> cloneProgress(int run) => _watch(2114, (o) => o.u32(run), (i) => i.maybe(() => _readCloneProgress(i)));

/// The host reads the index and the length of its data file under the same file lock.
Future<StreamOpened?> streamBegin({required int handle, required int size, required int chunk, required int lot, required int ahead, required Uint8List index, required int data}) => _turn(2187, (o) {
      o.u32(handle);
      o.i64(size);
      o.i64(chunk);
      o.i64(lot);
      o.i64(ahead);
      o.bytes(index);
      o.i64(data);
    }, (i) => i.maybe(() => _readStreamOpened(i)));

/// An existing request gains a foreground reader before a seek can cancel it.
Future<StreamRequest?> streamNeed({required int handle, required int first, required int through}) => _turn(2188, (o) {
      o.u32(handle);
      o.i64(first);
      o.i64(through);
    }, (i) => i.maybe(() => _readStreamRequest(i)));

/// The first read after a seek speculates less than sustained playback.
Future<List<StreamFetch>> streamAhead({required int handle, required int from, int? probe}) => _turn(2189, (o) {
      o.u32(handle);
      o.i64(from);
      o.maybe(probe, (v) => o.i64(v));
    }, (i) => i.list(() => _readStreamFetch(i)));

Future<List<int>> streamSeek({required int handle, required int target, required bool saving}) => _turn(2190, (o) {
      o.u32(handle);
      o.i64(target);
      o.flag(saving);
    }, (i) => i.i64s());

/// The host serializes writes, writes the data before the index, then acknowledges both.
Future<StreamWrite?> streamWrite(int handle, int number) => _turn(2191, (o) {
      o.u32(handle);
      o.i64(number);
    }, (i) => i.maybe(() => _readStreamWrite(i)));

Future<StreamProgress?> streamStored(int handle, int slot) => _turn(2192, (o) {
      o.u32(handle);
      o.i32(slot);
    }, (i) => i.maybe(() => _readStreamProgress(i)));

Future<void> streamFinished(int handle, int number) => _turn(2193, (o) {
      o.u32(handle);
      o.i64(number);
    }, (i) {});

Future<void> streamEnd(int handle) => _turn(2194, (o) => o.u32(handle), (i) {});
}

/// What a core that is running asks of whoever runs it. What throws an [Exception] could not be done.
abstract interface class Host {
/// Run a local summary model and return the result by ticket.
void recapModel(RecapJob job);

void recapStop(int session, int ticket);

void recapResult({required int session, required int id, String? answer});

Future<bool> recapSend(int session, String body);

/// Write one lock record, in order. Report a settings change with lock_changed after it was kept.
void lockWrite(String text, bool change);

/// Write the slot, then the key store record. Tell vault_saved once the record has been read back.
void vaultWrite({required int slot, required Uint8List sealed, required String record});

void vaultDeleteFile(int slot);

/// A vault message for a verified friend.
Future<bool> vaultSend({required String to, required String kind, required String body});

void vaultDone({required int number, required bool went, String? made});

void vaultShut(String why);

void agentForget(String agent);

void agentTell(String notice);

/// A Discord helper or file operation. Its number comes back in clone_result.
void cloneJob(int run, CloneTask task);

/// A task for a local model. None ends the pending request.
void assistantLocal(int number, String? body);

/// Work for a task on this computer. A command's answer carries its number, even where it took minutes.
void assistantJob(Assistant who, TaskJob job);

/// A sealed message for the other devices of this account.
Future<bool> assistantSend({required Assistant who, required String kind, required String body, required TaskWay way});

/// A request to the relay of a space, or the signature of the next entry in its log.
Future<FileAnswer> fileRequest(int space, FileRequest request);

Future<Uint8List> fileSign(int space, Uint8List words);

/// A change or a reading is over.
void fileDone({required int space, required int task, FileFailure? failure});

/// The people in the space should read on.
void fileTell(int space, int seq);

/// A circle key is missing.
void fileLocked(int space);

/// Local uploads, by the handles of their queue and file.
void downloadDo(int handle, DownloadJob job);

void uploadShow({required int queue, required List<UploadView> changed, required List<int> gone});

void uploadLook(int queue, int handle);

void uploadHash({required int queue, required int handle, required bool check});

void uploadDraw(int queue, int handle);

void uploadKeep({required int queue, required int number, required String text});

void uploadSeal(int queue, UploadPiece piece);

void uploadSend({required int queue, required int space, required int number, required FileRequest request, int? piece});

void uploadForget(int queue, int number);

void uploadRelease(int queue, String path);

void uploadUp({required int queue, required int handle, required String file, required String author, required int at});

/// An offer was answered, cancelled or expired.
void dropFinished({required int wire, required String id, required bool taken});

/// A change to a call's microphone, camera or relay connection.
void callMedia(int call, MediaStep step);

void remoteSend(String packet, bool live);

void remoteChange(RemoteCommand command, int value);

void ringLeave(String room);

void ringSend(String? to, String body);

void ringPlay(bool incoming, bool on);

void ringNote({required String friend, required CallLine line, required bool video});

void ringTake(CallChannel channel);

void callSound(int call, CallSound sound);

void callOver(int call, CallEnded why);

/// Commands for a connection run one after another, including closing it before making the next one.
void callPeer({required int call, required int line, required PeerStep step, required String words});

void callSend({required int call, String? to, required Uint8List sealed});

void callHeard({required int call, required String from, required String packet});

Future<Uint8List> whisperSign(int call, Uint8List words);

Future<bool> whisperGate(int call, WhisperGate gate);

Future<bool> whisperPlayer(int call, bool listen);

Future<Uint8List> whisperRead(int call);

Future<bool> whisperPlay({required int call, required String from, required Uint8List pcm});

/// What a change of packs asks of the device, in order.
void packWrite(String path, Uint8List bytes);

void packDelete(String folder);

void packKeep(String name, String value);

void packClear(String prefix, bool onlyOn);

void packSwitch(String id, bool on);

void packTell(String what, String id);

void packSort();

void marketDue();

/// The local VPN service and the vault of this device.
Future<String> vpnPrepare();

Future<bool> vpnUp(String config);

Future<bool> vpnDown();

Future<bool> vpnSave(String value);

Future<Uint8List> vpnSign(Uint8List words);

Future<VpnResponse> vpnHttp({required String url, String? body, required int time, required Uint8List signature});

Future<VpnSigned> vpnWallet();

/// A wallet can wait for the person. The reply comes through vpn_signed.
void vpnWalletSign(int ticket, String words);

void vpnStopWaiting();

/// vpn_spent says how it ended, under the same id.
void vpnSpend({required int gb, required int price, required String id});

void vpnBalance(int? left);

void vpnDone(int number, bool ok);

/// Has `words` signed in a space's room by whoever goes by the id `by`: the room's own person, or by a key they had
/// before. None where they can't, or the person let ten seconds go by.
Future<Uint8List> roomSign({required int room, required String by, required Uint8List words});

/// Seals `packet`, in JSON, with the key named, and sends it to the room, or to one person there. What is to be kept has
/// gone once the relay says it has it, or where it never says so.
Future<RoomSent> roomSend({required int room, required String packet, required RoomKey key, String? to, required RoomWay way});

/// Goes into the room on the relay, or asks in again: with `all` to be handed everything it keeps, and else what came since
/// the last mark ([`room_kept`]). Who is there. None where it can't be reached: once it can, the turn `room_joined` says so.
Future<List<String>> roomJoin(int room, bool all);

void roomLeave(int room);

/// Which of these messages may stand by the circle: whether an agent has its person's word for it, whether a plugin's card
/// is by one who may post it, whether it was paid for. `past`: they were said a while ago.
Future<List<bool>> roomAdmits({required int room, required List<RoomMessage> messages, required bool past});

/// Someone said something in the room that is for another part of the app, in JSON: that they are typing, their picture or
/// that they ask for one, what a blend's circles tell one another, that an agent may write for nobody any more. `sync?` is
/// said where this device hands over what they missed, and may tell them which agents those are.
void roomPass({required int room, required String from, required String packet});

/// Whether all that the relay handed over up to `mark` is kept, and need not be asked for again.
void roomKept({required int room, required int mark, required bool all});

/// Whether what a turn began with this `task` was done.
void roomDone({required int room, required int task, required bool went});

/// Signs `words` with the key of the account `by`: the one that is signed in to, or the one it goes on from.
Future<Uint8List> sign(String by, Uint8List words);

/// Keeps the circles' keys in the system's key store.
void keepCircleKeys(String text);

/// Goes into a circle's room on the relay, which `token` lets into. What happens there is told by `circle_room_in` and
/// the turns beside it, also of a room that was open already.
void circleRoomOpen({required String seed, required String room, required String token});

void circleRoomClose(String seed);

/// Sends to everyone in a circle's room; `keep`: the relay keeps it for who is not there.
void circleRoomSend({required String seed, required Uint8List sealed, required bool keep});

/// Has everything that the relay keeps of a circle's room come once more, and then goes in again.
void circleRoomAgain(String seed);

/// A key of a circle came: what of its spaces could not be opened before may be now.
void circleKey(String seed);

/// Tells the computer or phone this one is paired with, where there is one: a JSON object with its `op`.
void tellPair(String what);

/// Asks any relay about an invite word. Both ways a JSON object.
Future<String> askInviteWord(String ask);

/// Someone came into a circle just now, and the person may be told.
void circleJoined({required String seed, required String id, required String name});

/// The person was put out of the circle of this name.
void circlePutOut(String name);

/// How something came out that was asked for as `work`. `said`: what was made of it, where the call says so.
void circleDone({required int work, required CircleDid did, required String said});

/// Dials the relay at `url` for a link, as the connection with this number. `link_opened` or `link_closed` says how it went.
void linkDial({required int link, required int line, required String url});

void linkSay({required int link, required int line, required String words});

void linkSayBytes({required int link, required int line, required Uint8List bytes});

/// Closes a connection. What still comes on it until it ends is told all the same.
void linkClose(int link, int line);

/// How long a dial to a relay, and then its answer, is given where that would be `within` with nothing in between.
Future<int> linkGiven(String url, int within);

/// Signs this with the key of the account whose link it is.
Future<Uint8List> linkSign(int link, Uint8List message);

/// A packet came on a link that is no route.
void linkPacket({required int link, required String from, String? device, required Uint8List packet});

/// What became of a packet, by the number it was sent under (`link_send`).
void linkSent(int number, LinkSent how);

/// The answer to `link_ask` and `link_room_keep`.
void linkYes(int number, bool yes);

/// What the relay said of names and accounts: as it said it, for whoever asked.
void linkNames(int link, String said);

void linkRoomNews({required int link, required String room, required RoomNews news});

void linkRoomPacket({required int link, required String room, required String from, required bool reaction, required Uint8List packet});

/// Who is in a room that is only looked at.
void linkLooked({required int link, required String room, required List<String> members});

/// Measures how far these relays of Uplink's are, by their hubs: `relays_measured` says it of each.
void relaysMeasure(List<String> hubs);

/// What came of `relay_add`; with `NoAnswer` why nothing answered, and why it was not reached in the words of the way
/// there.
void relayAdded({required int number, RelayNotAdded? no, RelayWhy? why, String? said});

Future<MayMove> mayMove();

/// Moves to this relay; `circle` is the name of the one whose relay it is. Whether the app is on it now.
Future<bool> relayUse({required String hub, required RelayUse why, required String circle});

/// The circles of the account that have relays.
Future<CirclesReach> circleRelays();

/// Asks the person whether whoever keeps the relays of the circle with this name may see this device's address:
/// `fallback_said` answers.
void circleAsk(String circle);

/// The one address that is dialled over another relay from now on; none for no address any more.
void circleHop(CircleHop? hop);

/// What became of a talk with a relay, over the link it was begun with (`relay_visit`).
void relayMet(int link, RelayMet how);

/// What was asked for under this number is seen to (`homes_ensure`, `homes_move`).
void homesDone(int number);

void networkApply();

void pairResult(int number, String? link);

void pairCame(int number);

/// Writes these network files outside backups, in order with other writes on this device.
void netWrite(List<Kept> files);

/// Starts the node, or stops it without freeing it. Stream numbers are unique within the running core.
Future<bool> directStart({required int generation, required Uint8List secret, required List<String> helpers, required bool helpersOnly});

void directStop();

void directSent(int number, bool passed);

void directNetwork();

void directAllow(String node, bool allow);

/// Opens a packet stream. Answers with the stream number, or zero if it failed.
Future<int> directDial({required int generation, required String node, String? hint, required int within});

void directListen(int line);

Future<bool> directPut(int line, Uint8List frame);

void directClose(int line);

/// Which of the routes that are not a link's reach someone.
Future<List<RouteTo>> routeReaches(String who);

/// Has such a route carry a packet to someone; `line` is the connection to answer by.
Future<RouteTook> routeSend({required String route, required String to, required Uint8List packet, required RouteBy by, required int line});

/// Opens the local network listener. Its TCP port, or zero on failure.
Future<int> lanListen(int session, int port);

Future<List<String>> lanInterfaces(int session);

Future<bool> lanAnnounce(int session, List<LanBeacon> beacons);

Future<bool> lanConnect({required int session, required int line, required String address, required int port, required int within});

void lanWrite({required int session, required int line, required Uint8List bytes});

/// Closes one connection, or the listener and all connections for line zero.
void lanClose(int session, int line);

/// The Meshtastic board's byte stream.
Future<bool> radioOpen(int session);

Future<bool> radioWrite(int session, Uint8List bytes);

void radioClose(int session);

/// Keeps something in the system's store for secrets. Whether it is there.
Future<bool> keepSecret(String name, String value);

/// What became of an envelope, by the number it was sent under (`net_send`).
void netSent(int number, NetWent how);

/// What the switchboard saw of an envelope that is to be answered, while someone keeps a ledger of it ([`net_log`]).
/// [`net_log`]: crate::net::net_log
void netLogged({required Logged what, required String who, required String id, required String route});

/// Something came that is new, of a kind that no part of the core takes.
void netCame(NetCame it);

/// Has the key of `who` told (`net_keys`), who was not known a moment ago or is this account itself: something is to be
/// sealed for them. Whether there is one.
Future<bool> netKey(String who);

/// Who has the username `name` in the directory of this account's own relay.
Future<WhoHere> whoisHere(String name);

/// What the relay has as the hash of this account's username; empty where it has none.
Future<String> heldName();

/// A part of the person's own profile, as its other devices are told of it: in pieces, JSON objects, that each fit in a
/// packet.
Future<List<String>> myPart(String part);

/// Another device changed a part of the profile at `at`; `said` has what its pieces said.
void takeMyPart({required String part, required int at, required String said});

/// It is time to look whether the words of the profile are the same in the account's sealed copy.
void myWordsDue();

/// Something happened between this account and another: `what` has the payment, or what they play.
void friendNews({required String id, required FriendNews news, required String what});

/// Something is wrong with this account's username, which the person is to be told.
void nameNotice(NameChange change);

/// What the person did came out so. `number` is the one it was begun with.
void friendDid(int number, Did did);

/// Everyone encryption is on or meant to be on with, and the list of friends by username.
Future<FriendRecords> friendRecords();

/// Keeps where this device stands with someone.
void friendSet(String address, Stands stands);

/// Sends this phone's key to a number by text, which turns encryption on or asks for it. Whether it went.
Future<bool> friendOfferKeys(String address);

/// Looks whether a relay answers where the app would look for one.
Future<bool> relayAnswers();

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

/// How the account stands on this device now.
Future<AccountHere> accountHere();

/// Asks the relay something of what it keeps for the account, a JSON object, and gives its answer; it has `within`
/// milliseconds for that.
Future<RelayWords> relayAsk(String ask, int within);

/// Keeps the key of the lists, with the one before it. `good`: it is known to open them. `taken`: it is another device's, and
/// they may be read at last.
void listsKey({required String own, required String before, required bool good, required bool taken});

/// Whether the relay has nothing for the account where this device has seen something: then nothing is written there.
void keptLost(bool lost);

/// How the parts of a record that the app keeps itself stand now; or, `carried`, the one part of what is carried in it for
/// whoever asks for that.
Future<RecordHere> recordHere(int slot, bool carried);

/// Puts the account's lines where the parts are, unless anything in them is not as that look at them found it; and how
/// they stand then.
Future<RecordHere> recordPut({required int slot, required bool carried, required int look, required List<RecordLines> parts});

/// Joins a satellite's copy of the lists, a JSON object, with the lists. Whether that went.
Future<bool> listsRecover(String copy);

Future<OwnWordsAt> ownWordsAt();

/// What came of what was asked as `work`: what it gave, or why it could not be done.
void accountSaid({required int work, String? said, KeptNot? not});

/// How the plugins stand here.
Future<SwitchesHere> switchesHere();

/// Switches a plugin, as the person did on another device; `plugin_done` says when it is. A network that has yet to fetch
/// what it runs on is left off: a sign-in that comes for it has it fetched.
void pluginTurn(String id, bool on);

/// Fetches a pack from the marketplace at this version or a newer one and switches it on; `plugin_done` says when.
void packFetch(String id, String? version);

/// How the networks stand here.
Future<NetworksHere> networksHere();

/// Tells the phone this computer follows of the sign-ins here, by the network, and gives those there.
Future<String?> phoneAsk(String held);

/// Switches a network on, fetches what it runs on where it isn't here and starts it; `network_started` says when.
void networkStart(String id);

/// The network has all it needs but its passcode, which its screen asks the person for.
void passcodeAsk(String id);

/// Signs in to a network with this sign-in, a JSON object; `network_signed_in` says whether that went.
void networkSignIn(String id, String signIn);

/// A line for the helper of an account at another app.
void linkedSay(LinkedService network, String line);

/// A line of that helper that the app has a part in: a call in a voice channel, or a server that is being copied.
void linkedSaid({required LinkedService network, required String ev, required String line});

/// The account's connection to its service came, or went.
void linkedUp(LinkedService network, bool up);

/// What the helper says of its service, under the number that was given to [`linked_ping`]. None where it said nothing.
void linkedPinged({required LinkedService network, required int number, LinkedAnswer? answer});

/// Someone was blocked at the network itself by any of the account's devices, or no longer is.
void linkedBlocks({required LinkedService network, required String who, required String name, required bool on});

/// The answer to what the app asked it by a number, as JSON. None where there is none: `words` has the helper's own for
/// why not, or nothing where it ended.
void linkedAnswered({required LinkedService network, required int number, String? said, required String words});

/// What came of something a person did in such an account.
void linkedDid(LinkedService network, LinkedEnd end);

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

/// Posts a question to a chain's server: `straight` from this device, or through the relay, which the server then sees
/// in its place.
Future<WebSaid> chainAsk({required String server, required bool straight, required String body});

/// The relay that keeps the account's Stardust.
Future<MoneyRelay> moneyRelay();

/// Asks a relay over https: posts `body` where there is one, and else only reads.
Future<WebSaid> webAsk({required String url, required List<WebHeader> headers, String? body});

/// Signs a hash with the key of the account's own wallet, which has this address.
Future<Uint8List> walletSign(String address, Uint8List hash);

/// Shows the person what their own wallet will sign: `wallet_agreed` has what they say to it.
void walletAgree(int number, PaymentAsked asked);

/// What came of what was asked for under this number: what there is to say of it, or why it didn't happen.
void moneyDid({required int number, MoneyNo? no, required String said});

/// Dials WalletConnect's relay, as the line with this number. `wallet_opened` or `wallet_closed` says how it went.
void walletDial(int line, String url);

void walletSay(int line, String words);

void walletHangUp(int line);

/// Puts a payment's card in a chat. Whether it is there.
Future<bool> walletWrite(String chat, String card);

/// The account's Stardust isn't as the relay last said: it is to be asked for.
void stardustDue();

/// This device's wallet is the account's: since then or, in milliseconds, from when on Stardust may leave the app for
/// it; and how much moved to it at once.
void stardustLinked({required int number, required int ready, required int moved});

/// Whether the chain has what was paid for a circle, once `money_did` said that it went.
void passConfirmed(int number, bool there);

/// What goes with a post that is paid for, as JSON (`pass_stamp`); none where it may not be posted.
void passReceipt(int number, String? receipt);

/// Whether a post was paid for (`pass_check`).
void postPaid(int number, bool paid);

void nameCompared({required int number, required NameStands stands, NameHolder? holder});

/// The hash of the name that an identity holds on the chain, and how many acts its key signed there.
void nameHoldingSaid({required int number, String? name, required int nonce});

/// Who holds a name on the chain, if anyone does, and the transaction by which they claimed it, where that was found.
void nameProved({required int number, NameHolder? holder, String? claim});

/// The time of a message has come that was to go later: it is sent, and the core told how that went
/// ([`crate::open_chat::later::schedule_went`]).
void plannedDue(ScheduledMessage message);

/// A chat that was put away is back, or the message `id` of it with its words. The person is told.
void snoozeOver({required String chat, String? id, required String title, required String words});

/// Someone searches, or a saved search runs. The app tells its places if they are others now (`search_places`), hands over
/// the last messages of those chats that the core does not have (`search_hand`), with `anew` all and else what is another than
/// it was, and asks again what is asked with its rows as they are now. With `deep` it hands over more of each chat, as it does
/// of the one at `scope`, and with `files` the person's own files too. Whether its list of chats is whole.
Future<bool> searchFill({required bool anew, required bool deep, String? scope, required bool files});

/// All messages of a chat that the core does not have. `near`: only those that are on this device already.
Future<List<SearchMessage>> searchThread(String place, bool near);

/// So many reminders have come due.
void searchDue(int count);
}

Future<void> _ask(Host host, int question, In i, Out o) async {
  switch (question) {
    case 0:
      host.recapModel(_readRecapJob(i));
    case 1:
      host.recapStop(i.u32(), i.i64());
    case 2:
      host.recapResult(session: i.u32(), id: i.u32(), answer: i.maybe(() => i.text()));
    case 3:
      o.flag((await host.recapSend(i.u32(), i.text())));
    case 4:
      host.lockWrite(i.text(), i.flag());
    case 5:
      host.vaultWrite(slot: i.u8(), sealed: i.bytes(), record: i.text());
    case 6:
      host.vaultDeleteFile(i.u8());
    case 7:
      o.flag((await host.vaultSend(to: i.text(), kind: i.text(), body: i.text())));
    case 8:
      host.vaultDone(number: i.i64(), went: i.flag(), made: i.maybe(() => i.text()));
    case 9:
      host.vaultShut(i.text());
    case 10:
      host.agentForget(i.text());
    case 11:
      host.agentTell(i.text());
    case 12:
      host.cloneJob(i.u32(), _readCloneTask(i));
    case 13:
      host.assistantLocal(i.u32(), i.maybe(() => i.text()));
    case 14:
      host.assistantJob(Assistant.values[i.u8()], _readTaskJob(i));
    case 15:
      o.flag((await host.assistantSend(who: Assistant.values[i.u8()], kind: i.text(), body: i.text(), way: TaskWay.values[i.u8()])));
    case 16:
      _putFileAnswer(o, (await host.fileRequest(i.u32(), _readFileRequest(i))));
    case 17:
      o.bytes((await host.fileSign(i.u32(), i.bytes())));
    case 18:
      host.fileDone(space: i.u32(), task: i.u32(), failure: i.maybe(() => _readFileFailure(i)));
    case 19:
      host.fileTell(i.u32(), i.i64());
    case 20:
      host.fileLocked(i.u32());
    case 21:
      host.downloadDo(i.u32(), _readDownloadJob(i));
    case 22:
      host.uploadShow(queue: i.u32(), changed: i.list(() => _readUploadView(i)), gone: i.u32s());
    case 23:
      host.uploadLook(i.u32(), i.u32());
    case 24:
      host.uploadHash(queue: i.u32(), handle: i.u32(), check: i.flag());
    case 25:
      host.uploadDraw(i.u32(), i.u32());
    case 26:
      host.uploadKeep(queue: i.u32(), number: i.i64(), text: i.text());
    case 27:
      host.uploadSeal(i.u32(), _readUploadPiece(i));
    case 28:
      host.uploadSend(queue: i.u32(), space: i.u32(), number: i.i64(), request: _readFileRequest(i), piece: i.maybe(() => i.i64()));
    case 29:
      host.uploadForget(i.u32(), i.i64());
    case 30:
      host.uploadRelease(i.u32(), i.text());
    case 31:
      host.uploadUp(queue: i.u32(), handle: i.u32(), file: i.text(), author: i.text(), at: i.i64());
    case 32:
      host.dropFinished(wire: i.u32(), id: i.text(), taken: i.flag());
    case 33:
      host.callMedia(i.u32(), MediaStep.values[i.u8()]);
    case 34:
      host.remoteSend(i.text(), i.flag());
    case 35:
      host.remoteChange(RemoteCommand.values[i.u8()], i.i64());
    case 36:
      host.ringLeave(i.text());
    case 37:
      host.ringSend(i.maybe(() => i.text()), i.text());
    case 38:
      host.ringPlay(i.flag(), i.flag());
    case 39:
      host.ringNote(friend: i.text(), line: CallLine.values[i.u8()], video: i.flag());
    case 40:
      host.ringTake(_readCallChannel(i));
    case 41:
      host.callSound(i.u32(), CallSound.values[i.u8()]);
    case 42:
      host.callOver(i.u32(), CallEnded.values[i.u8()]);
    case 43:
      host.callPeer(call: i.u32(), line: i.u32(), step: PeerStep.values[i.u8()], words: i.text());
    case 44:
      host.callSend(call: i.u32(), to: i.maybe(() => i.text()), sealed: i.bytes());
    case 45:
      host.callHeard(call: i.u32(), from: i.text(), packet: i.text());
    case 46:
      o.bytes((await host.whisperSign(i.u32(), i.bytes())));
    case 47:
      o.flag((await host.whisperGate(i.u32(), WhisperGate.values[i.u8()])));
    case 48:
      o.flag((await host.whisperPlayer(i.u32(), i.flag())));
    case 49:
      o.bytes((await host.whisperRead(i.u32())));
    case 50:
      o.flag((await host.whisperPlay(call: i.u32(), from: i.text(), pcm: i.bytes())));
    case 51:
      host.packWrite(i.text(), i.bytes());
    case 52:
      host.packDelete(i.text());
    case 53:
      host.packKeep(i.text(), i.text());
    case 54:
      host.packClear(i.text(), i.flag());
    case 55:
      host.packSwitch(i.text(), i.flag());
    case 56:
      host.packTell(i.text(), i.text());
    case 57:
      host.packSort();
    case 58:
      host.marketDue();
    case 59:
      o.text((await host.vpnPrepare()));
    case 60:
      o.flag((await host.vpnUp(i.text())));
    case 61:
      o.flag((await host.vpnDown()));
    case 62:
      o.flag((await host.vpnSave(i.text())));
    case 63:
      o.bytes((await host.vpnSign(i.bytes())));
    case 64:
      _putVpnResponse(o, (await host.vpnHttp(url: i.text(), body: i.maybe(() => i.text()), time: i.i64(), signature: i.bytes())));
    case 65:
      _putVpnSigned(o, (await host.vpnWallet()));
    case 66:
      host.vpnWalletSign(i.u32(), i.text());
    case 67:
      host.vpnStopWaiting();
    case 68:
      host.vpnSpend(gb: i.i64(), price: i.i64(), id: i.text());
    case 69:
      host.vpnBalance(i.maybe(() => i.i64()));
    case 70:
      host.vpnDone(i.u32(), i.flag());
    case 71:
      o.bytes((await host.roomSign(room: i.u32(), by: i.text(), words: i.bytes())));
    case 72:
      o.u8((await host.roomSend(room: i.u32(), packet: i.text(), key: RoomKey.values[i.u8()], to: i.maybe(() => i.text()), way: RoomWay.values[i.u8()])).index);
    case 73:
      o.list((await host.roomJoin(i.u32(), i.flag())), (v) => o.text(v));
    case 74:
      host.roomLeave(i.u32());
    case 75:
      o.list((await host.roomAdmits(room: i.u32(), messages: i.list(() => _readRoomMessage(i)), past: i.flag())), (v) => o.flag(v));
    case 76:
      host.roomPass(room: i.u32(), from: i.text(), packet: i.text());
    case 77:
      host.roomKept(room: i.u32(), mark: i.i64(), all: i.flag());
    case 78:
      host.roomDone(room: i.u32(), task: i.u32(), went: i.flag());
    case 79:
      o.bytes((await host.sign(i.text(), i.bytes())));
    case 80:
      host.keepCircleKeys(i.text());
    case 81:
      host.circleRoomOpen(seed: i.text(), room: i.text(), token: i.text());
    case 82:
      host.circleRoomClose(i.text());
    case 83:
      host.circleRoomSend(seed: i.text(), sealed: i.bytes(), keep: i.flag());
    case 84:
      host.circleRoomAgain(i.text());
    case 85:
      host.circleKey(i.text());
    case 86:
      host.tellPair(i.text());
    case 87:
      o.text((await host.askInviteWord(i.text())));
    case 88:
      host.circleJoined(seed: i.text(), id: i.text(), name: i.text());
    case 89:
      host.circlePutOut(i.text());
    case 90:
      host.circleDone(work: i.u32(), did: CircleDid.values[i.u8()], said: i.text());
    case 91:
      host.linkDial(link: i.u32(), line: i.u32(), url: i.text());
    case 92:
      host.linkSay(link: i.u32(), line: i.u32(), words: i.text());
    case 93:
      host.linkSayBytes(link: i.u32(), line: i.u32(), bytes: i.bytes());
    case 94:
      host.linkClose(i.u32(), i.u32());
    case 95:
      o.i64((await host.linkGiven(i.text(), i.i64())));
    case 96:
      o.bytes((await host.linkSign(i.u32(), i.bytes())));
    case 97:
      host.linkPacket(link: i.u32(), from: i.text(), device: i.maybe(() => i.text()), packet: i.bytes());
    case 98:
      host.linkSent(i.u32(), _readLinkSent(i));
    case 99:
      host.linkYes(i.u32(), i.flag());
    case 100:
      host.linkNames(i.u32(), i.text());
    case 101:
      host.linkRoomNews(link: i.u32(), room: i.text(), news: _readRoomNews(i));
    case 102:
      host.linkRoomPacket(link: i.u32(), room: i.text(), from: i.text(), reaction: i.flag(), packet: i.bytes());
    case 103:
      host.linkLooked(link: i.u32(), room: i.text(), members: i.list(() => i.text()));
    case 104:
      host.relaysMeasure(i.list(() => i.text()));
    case 105:
      host.relayAdded(number: i.u32(), no: i.maybe(() => RelayNotAdded.values[i.u8()]), why: i.maybe(() => RelayWhy.values[i.u8()]), said: i.maybe(() => i.text()));
    case 106:
      _putMayMove(o, (await host.mayMove()));
    case 107:
      o.flag((await host.relayUse(hub: i.text(), why: RelayUse.values[i.u8()], circle: i.text())));
    case 108:
      _putCirclesReach(o, (await host.circleRelays()));
    case 109:
      host.circleAsk(i.text());
    case 110:
      host.circleHop(i.maybe(() => _readCircleHop(i)));
    case 111:
      host.relayMet(i.u32(), _readRelayMet(i));
    case 112:
      host.homesDone(i.u32());
    case 113:
      host.networkApply();
    case 114:
      host.pairResult(i.u32(), i.maybe(() => i.text()));
    case 115:
      host.pairCame(i.u32());
    case 116:
      host.netWrite(i.list(() => _readKept(i)));
    case 117:
      o.flag((await host.directStart(generation: i.u32(), secret: i.bytes(), helpers: i.list(() => i.text()), helpersOnly: i.flag())));
    case 118:
      host.directStop();
    case 119:
      host.directSent(i.u32(), i.flag());
    case 120:
      host.directNetwork();
    case 121:
      host.directAllow(i.text(), i.flag());
    case 122:
      o.u32((await host.directDial(generation: i.u32(), node: i.text(), hint: i.maybe(() => i.text()), within: i.i64())));
    case 123:
      host.directListen(i.u32());
    case 124:
      o.flag((await host.directPut(i.u32(), i.bytes())));
    case 125:
      host.directClose(i.u32());
    case 126:
      o.list((await host.routeReaches(i.text())), (v) => _putRouteTo(o, v));
    case 127:
      _putRouteTook(o, (await host.routeSend(route: i.text(), to: i.text(), packet: i.bytes(), by: RouteBy.values[i.u8()], line: i.u32())));
    case 128:
      o.u32((await host.lanListen(i.u32(), i.u32())));
    case 129:
      o.list((await host.lanInterfaces(i.u32())), (v) => o.text(v));
    case 130:
      o.flag((await host.lanAnnounce(i.u32(), i.list(() => _readLanBeacon(i)))));
    case 131:
      o.flag((await host.lanConnect(session: i.u32(), line: i.u32(), address: i.text(), port: i.u32(), within: i.i64())));
    case 132:
      host.lanWrite(session: i.u32(), line: i.u32(), bytes: i.bytes());
    case 133:
      host.lanClose(i.u32(), i.u32());
    case 134:
      o.flag((await host.radioOpen(i.u32())));
    case 135:
      o.flag((await host.radioWrite(i.u32(), i.bytes())));
    case 136:
      host.radioClose(i.u32());
    case 137:
      o.flag((await host.keepSecret(i.text(), i.text())));
    case 138:
      host.netSent(i.u32(), _readNetWent(i));
    case 139:
      host.netLogged(what: Logged.values[i.u8()], who: i.text(), id: i.text(), route: i.text());
    case 140:
      host.netCame(_readNetCame(i));
    case 141:
      o.flag((await host.netKey(i.text())));
    case 142:
      _putWhoHere(o, (await host.whoisHere(i.text())));
    case 143:
      o.text((await host.heldName()));
    case 144:
      o.list((await host.myPart(i.text())), (v) => o.text(v));
    case 145:
      host.takeMyPart(part: i.text(), at: i.i64(), said: i.text());
    case 146:
      host.myWordsDue();
    case 147:
      host.friendNews(id: i.text(), news: FriendNews.values[i.u8()], what: i.text());
    case 148:
      host.nameNotice(_readNameChange(i));
    case 149:
      host.friendDid(i.u32(), _readDid(i));
    case 150:
      _putFriendRecords(o, (await host.friendRecords()));
    case 151:
      host.friendSet(i.text(), Stands.values[i.u8()]);
    case 152:
      o.flag((await host.friendOfferKeys(i.text())));
    case 153:
      o.flag((await host.relayAnswers()));
    case 154:
      host.friendWake(i.text(), i.text());
    case 155:
      o.maybe((await host.deviceVouch(i.text(), i.text())), (v) => o.text(v));
    case 156:
      o.maybe((await host.devicesListed()), (v) => o.list(v, (v) => o.text(v)));
    case 157:
      host.historySent(i.text());
    case 158:
      o.list((await host.spacesReadMarks()), (v) => _putSpaceRead(o, v));
    case 159:
      o.flag((await host.spaceRead(i.text(), i.i64())));
    case 160:
      o.i64((await host.phoneTextOut(address: i.text(), words: i.text(), at: i.i64(), id: i.text())));
    case 161:
      host.phoneTextState(i.i64(), ChatState.values[i.u8()]);
    case 162:
      host.phoneTextDrop(i.i64());
    case 163:
      o.flag((await host.phoneTextIn(address: i.text(), words: i.text(), at: i.i64(), id: i.text(), tune: i.maybe(() => i.text()))));
    case 164:
      host.friendNotice(thread: i.i64(), words: i.text(), tune: i.maybe(() => i.text()));
    case 165:
      host.friendNoticeGone(i.i64());
    case 166:
      host.friendSound();
    case 167:
      host.friendTyping(address: i.text(), id: i.text(), on: i.flag(), here: i.maybe(() => i.flag()), at: i.i64());
    case 168:
      host.friendsDid(ticket: i.u32(), went: i.flag(), said: i.maybe(() => i.text()));
    case 169:
      _putAccountHere(o, (await host.accountHere()));
    case 170:
      _putRelayWords(o, (await host.relayAsk(i.text(), i.i64())));
    case 171:
      host.listsKey(own: i.text(), before: i.text(), good: i.flag(), taken: i.flag());
    case 172:
      host.keptLost(i.flag());
    case 173:
      _putRecordHere(o, (await host.recordHere(i.u8(), i.flag())));
    case 174:
      _putRecordHere(o, (await host.recordPut(slot: i.u8(), carried: i.flag(), look: i.u32(), parts: i.list(() => _readRecordLines(i)))));
    case 175:
      o.flag((await host.listsRecover(i.text())));
    case 176:
      _putOwnWordsAt(o, (await host.ownWordsAt()));
    case 177:
      host.accountSaid(work: i.u32(), said: i.maybe(() => i.text()), not: i.maybe(() => KeptNot.values[i.u8()]));
    case 178:
      _putSwitchesHere(o, (await host.switchesHere()));
    case 179:
      host.pluginTurn(i.text(), i.flag());
    case 180:
      host.packFetch(i.text(), i.maybe(() => i.text()));
    case 181:
      _putNetworksHere(o, (await host.networksHere()));
    case 182:
      o.maybe((await host.phoneAsk(i.text())), (v) => o.text(v));
    case 183:
      host.networkStart(i.text());
    case 184:
      host.passcodeAsk(i.text());
    case 185:
      host.networkSignIn(i.text(), i.text());
    case 186:
      host.linkedSay(LinkedService.values[i.u8()], i.text());
    case 187:
      host.linkedSaid(network: LinkedService.values[i.u8()], ev: i.text(), line: i.text());
    case 188:
      host.linkedUp(LinkedService.values[i.u8()], i.flag());
    case 189:
      host.linkedPinged(network: LinkedService.values[i.u8()], number: i.u32(), answer: i.maybe(() => _readLinkedAnswer(i)));
    case 190:
      host.linkedBlocks(network: LinkedService.values[i.u8()], who: i.text(), name: i.text(), on: i.flag());
    case 191:
      host.linkedAnswered(network: LinkedService.values[i.u8()], number: i.i64(), said: i.maybe(() => i.text()), words: i.text());
    case 192:
      host.linkedDid(LinkedService.values[i.u8()], _readLinkedEnd(i));
    case 193:
      o.list((await host.groupsKept()), (v) => _putGroupRecord(o, v));
    case 194:
      _putGroupRecord(o, (await host.groupDraft(id: i.text(), name: i.text(), addresses: i.list(() => i.text()))));
    case 195:
      _putGroupMember(o, (await host.groupMember(i.text())));
    case 196:
      _putGroupRecord(o, (await host.groupSave(_readGroupRecord(i))));
    case 197:
      o.i64((await host.groupTextOut(group: i.text(), words: i.text(), id: i.text())));
    case 198:
      host.groupTextState(i.i64(), ChatState.values[i.u8()]);
    case 199:
      host.groupTextIn(group: i.text(), from: i.text(), words: i.text(), at: i.i64());
    case 200:
      host.groupNote(i.text(), i.text());
    case 201:
      host.groupTyping(group: i.text(), id: i.text(), on: i.flag(), at: i.i64());
    case 202:
      _putWebSaid(o, (await host.chainAsk(server: i.text(), straight: i.flag(), body: i.text())));
    case 203:
      _putMoneyRelay(o, (await host.moneyRelay()));
    case 204:
      _putWebSaid(o, (await host.webAsk(url: i.text(), headers: i.list(() => _readWebHeader(i)), body: i.maybe(() => i.text()))));
    case 205:
      o.bytes((await host.walletSign(i.text(), i.bytes())));
    case 206:
      host.walletAgree(i.u32(), _readPaymentAsked(i));
    case 207:
      host.moneyDid(number: i.u32(), no: i.maybe(() => MoneyNo.values[i.u8()]), said: i.text());
    case 208:
      host.walletDial(i.u32(), i.text());
    case 209:
      host.walletSay(i.u32(), i.text());
    case 210:
      host.walletHangUp(i.u32());
    case 211:
      o.flag((await host.walletWrite(i.text(), i.text())));
    case 212:
      host.stardustDue();
    case 213:
      host.stardustLinked(number: i.u32(), ready: i.i64(), moved: i.i64());
    case 214:
      host.passConfirmed(i.u32(), i.flag());
    case 215:
      host.passReceipt(i.u32(), i.maybe(() => i.text()));
    case 216:
      host.postPaid(i.u32(), i.flag());
    case 217:
      host.nameCompared(number: i.u32(), stands: NameStands.values[i.u8()], holder: i.maybe(() => _readNameHolder(i)));
    case 218:
      host.nameHoldingSaid(number: i.u32(), name: i.maybe(() => i.text()), nonce: i.i64());
    case 219:
      host.nameProved(number: i.u32(), holder: i.maybe(() => _readNameHolder(i)), claim: i.maybe(() => i.text()));
    case 220:
      host.plannedDue(_readScheduledMessage(i));
    case 221:
      host.snoozeOver(chat: i.text(), id: i.maybe(() => i.text()), title: i.text(), words: i.text());
    case 222:
      o.flag((await host.searchFill(anew: i.flag(), deep: i.flag(), scope: i.maybe(() => i.text()), files: i.flag())));
    case 223:
      o.list((await host.searchThread(i.text(), i.flag())), (v) => _putSearchMessage(o, v));
    case 224:
      host.searchDue(i.u32());
  }
}
