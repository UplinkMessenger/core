// Written by `make`. Change it there.
// ignore_for_file: type=lint
part of '../uplink_core.dart';

/// What can be asked of a core that is running. Each is a turn of its own, in the order they are asked.
extension Turns on Core {
/// Restoring the vault invalidates every service response that was still in flight.
Future<WorkVault?> workOpen({required int seat, required String kept, required int version}) => _turn(29, (o) {
      o.u32(seat);
      o.text(kept);
      o.i64(version);
    }, (i) => i.maybe(() => _readWorkVault(i)));

Future<void> workClose(int seat) => _turn(30, (o) => o.u32(seat), (i) {});

/// Prepare what the device will write. The live accounts change only after a successful write.
Future<String?> workPrepare({required int seat, required String key, String? add}) => _turn(31, (o) {
      o.u32(seat);
      o.text(key);
      o.maybe(add, (v) => o.text(v));
    }, (i) => i.maybe(() => i.text()));

Future<WorkVault?> workSaved({required int seat, required String key, String? add}) => _turn(32, (o) {
      o.u32(seat);
      o.text(key);
      o.maybe(add, (v) => o.text(v));
    }, (i) => i.maybe(() => _readWorkVault(i)));

Future<void> workForget(int seat, String key) => _turn(33, (o) {
      o.u32(seat);
      o.text(key);
    }, (i) {});

Future<WorkRead?> workRead({required int seat, required String url, required bool fresh, required int at}) => _turn(34, (o) {
      o.u32(seat);
      o.text(url);
      o.flag(fresh);
      o.i64(at);
    }, (i) => i.maybe(() => _readWorkRead(i)));

/// The account tried, including attempts followed by another account for the same link.
Future<WorkAttempt?> workAnswered({required int seat, required String url, required int version, required int index, String? error, required List<int> remaining}) => _turn(35, (o) {
      o.u32(seat);
      o.text(url);
      o.i64(version);
      o.u32(index);
      o.maybe(error, (v) => o.text(v));
      o.u32s(remaining);
    }, (i) => i.maybe(() => _readWorkAttempt(i)));

Future<bool> workFinish({required int seat, required int ticket, required int version, required int at, required bool moving, String? error}) => _turn(36, (o) {
      o.u32(seat);
      o.u32(ticket);
      o.i64(version);
      o.i64(at);
      o.flag(moving);
      o.maybe(error, (v) => o.text(v));
    }, (i) => i.flag());

Future<int?> workEditor({required int seat, required String url, required String id}) => _turn(37, (o) {
      o.u32(seat);
      o.text(url);
      o.text(id);
    }, (i) => i.maybe(() => i.u32()));

/// Begins for an account, with what is kept of its searches. An app that is locked is nobody's, whose `profile` is
/// empty.
Future<void> searchBegin(String profile, List<Ahead> calendar) => _turn(133, (o) {
      o.text(profile);
      o.each(calendar.length, (n0) => _putAhead(o, calendar[n0]));
    }, (i) {});

/// The app is out of sight, or back: nothing runs on its own then.
Future<void> searchRest(bool on) => _turn(134, (o) => o.flag(on), (i) {});

/// Tells every place there is to look in, in place of those told before, what the person is called in them, and who is
/// blocked besides friends.
Future<void> searchPlaces({required String you, required List<SearchBlocked> blocked, required List<SearchPlace> places}) => _turn(135, (o) {
      o.text(you);
      o.each(blocked.length, (n0) => _putSearchBlocked(o, blocked[n0]));
      o.each(places.length, (n0) => _putSearchPlace(o, places[n0]));
    }, (i) {});

/// Hands over what the app has of these places, in place of what it handed over before.
Future<void> searchHand(List<SearchContent> all) => _turn(136, (o) => o.each(all.length, (n0) => _putSearchContent(o, all[n0])), (i) {});

/// Something that is searched is another now. It is asked for soon ([`search_fill`](crate::running::search_fill)).
Future<void> searchNews() => _turn(137, (o) {}, (i) {});

/// Asks something under a number, instead of what was asked before. `search_answer` has the answer, more than once
/// where not everything is here yet.
Future<void> searchAsk(int number, SearchAsk ask) => _turn(138, (o) {
      o.u32(number);
      _putSearchAsk(o, ask);
    }, (i) {});

/// Nobody searches any more.
Future<void> searchEnd() => _turn(139, (o) {}, (i) {});

/// Saves a search under a name.
Future<SearchNamed> searchSave(String name, SearchSpec spec) => _turn(140, (o) {
      o.text(name);
      _putSearchSpec(o, spec);
    }, (i) => SearchNamed.values[i.u8()]);

Future<void> searchDelete(String name) => _turn(141, (o) => o.text(name), (i) {});

/// Says what a saved search runs on and does. It is stopped until it is started again.
Future<void> searchSet({required String name, required SearchTrigger trigger, SearchEffect? effect}) => _turn(142, (o) {
      o.text(name);
      o.u8(trigger.index);
      o.maybe(effect, (v) => o.u8(v.index));
    }, (i) {});

/// Has a saved search run on its own from now on, or no more.
Future<void> searchStart(String name, bool on) => _turn(143, (o) {
      o.text(name);
      o.flag(on);
    }, (i) {});

/// Does what the saved search that is tried does to all that it finds, and says to how many that is.
Future<int> searchApply() => _turn(144, (o) {}, (i) => i.u32());

/// Takes back all that the last of these did.
Future<void> searchUndo() => _turn(145, (o) {}, (i) {});

/// Gives something that was found a tag of the person's own, or takes that away.
Future<void> searchTag({required String place, required String key, required String tag}) => _turn(146, (o) {
      o.text(place);
      o.text(key);
      o.text(tag);
    }, (i) {});

/// Reminds of something that was found, or puts it in the digest; or takes it out of there.
Future<void> searchMark({required String place, required String key, required SearchEffect effect, required bool on}) => _turn(147, (o) {
      o.text(place);
      o.text(key);
      o.u8(effect.index);
      o.flag(on);
    }, (i) {});

/// What was found.
Stream<SearchAnswer> searchAnswer() => _watch(148, (o) {}, (i) => _readSearchAnswer(i));

/// The person's searches.
Stream<SearchLibrary> searchLibrary() => _watch(149, (o) {}, (i) => _readSearchLibrary(i));

/// Reads one batch from the same store as the chat, without adding its messages to any screen's feed.
Future<void> searchLinked({required List<SearchLinked> chats, required String locked, required String file}) => _turn(164, (o) {
      o.each(chats.length, (n0) => _putSearchLinked(o, chats[n0]));
      o.text(locked);
      o.text(file);
    }, (i) {});

/// Begins or ends the current account's cache.
Future<void> shownBegin() => _turn(188, (o) {}, (i) {});

/// A changed or newly visible bubble. None if no rule should run.
Future<ShownRequest?> shownRequest({required String id, required String text, required String mark, required bool enabled, required int most}) => _turn(189, (o) {
      o.text(id);
      o.text(text);
      o.text(mark);
      o.flag(enabled);
      o.u32(most);
    }, (i) => i.maybe(() => _readShownRequest(i)));

/// Whether the answer still belongs to this bubble. Retry delays are in milliseconds.
Future<bool> shownAnswer({required String id, required int ticket, int? again}) => _turn(190, (o) {
      o.text(id);
      o.u32(ticket);
      o.maybe(again, (v) => o.i64(v));
    }, (i) => i.flag());

/// Ask again when drawn. None invalidates every answer, as when the paired device becomes available.
Future<void> shownAgain(String? id) => _turn(191, (o) => o.maybe(id, (v) => o.text(v)), (i) {});

/// Swap the translated and original text.
Future<void> shownFlip(String id) => _turn(192, (o) => o.text(id), (i) {});

/// Changes to visible translations.
Stream<List<ShownChange>> shownChanges() => _watch(193, (o) {}, (i) => [for (var n = i.u32(); n > 0; n--) _readShownChange(i)]);

/// Account exit can leave Android's conversations open. Retire all
/// outstanding offers and discard their undelivered words.
Future<void> noticeLeaveAccount() => _turn(341, (o) {}, (i) {});

/// Capture before any wait, including an attempt to reopen a shut store.
Future<ReplyTarget> noticeReplyTarget(int thread) => _turn(342, (o) => o.i64(thread), (i) => _readReplyTarget(i));

/// Resolve and read this exact conversation in the same turn.
Future<PreparedReply?> noticePrepareReply({required ReplyTarget target, required int tries, required int everyUs}) => _turn(343, (o) {
      _putReplyTarget(o, target);
      o.i64(tries);
      o.i64(everyUs);
    }, (i) => i.maybe(() => _readPreparedReply(i)));

/// Retain a failed notification reply in this process only. No delivery is scheduled.
Future<void> noticeHoldReply({required String store, required ReplyTarget target, required String words}) => _turn(344, (o) {
      o.text(store);
      _putReplyTarget(o, target);
      o.text(words);
    }, (i) {});

/// Return held words to the conversation for manual review, once.
Future<void> noticeRecoverReplies(String store) => _turn(345, (o) => o.text(store), (i) {});

/// A new desktop handler inherits no pending notifications.
Future<void> noticesBegin(int session) => _turn(346, (o) => o.i64(session), (i) {});

/// A burst waits at most 1.2 seconds, and normally 300 ms from the newest line.
Future<void> noticeSoon({required int session, required int thread, String? score, required int after, required int most}) => _turn(347, (o) {
      o.i64(session);
      o.i64(thread);
      o.maybe(score, (v) => o.text(v));
      o.i64(after);
      o.i64(most);
    }, (i) {});

Future<void> noticeCancel(int thread) => _turn(348, (o) => o.i64(thread), (i) {});

/// A burst delivered once. The host adds the local name and picture.
Stream<List<FriendNotice>> friendNotices() => _watch(349, (o) {}, (i) => [for (var n = i.u32(); n > 0; n--) _readFriendNotice(i)]);

/// One complete reading of a network's visible list, after the Human check. A missing reading means signed out.
Future<AlertChanges> inboxNotices({required String network, List<LinkedChat>? rows, required NoticeScreen screen, required List<AlertEvent> events, required List<String> quiet, required List<String> hidden}) => _turn(358, (o) {
      o.text(network);
      o.maybe(rows, (v) => o.each(v.length, (n0) => _putLinkedChat(o, v[n0])));
      _putNoticeScreen(o, screen);
      o.each(events.length, (n0) => _putAlertEvent(o, events[n0]));
      o.each(quiet.length, (n0) => o.text(quiet[n0]));
      o.each(hidden.length, (n0) => o.text(hidden[n0]));
    }, (i) => _readAlertChanges(i));

Future<void> inboxNoticeSeen({required String network, required String chat, required int unread}) => _turn(359, (o) {
      o.text(network);
      o.text(chat);
      o.u32(unread);
    }, (i) {});

/// Begin again with the record kept for this account, or turn the check off.
Future<void> guardNetwork(String network, bool on) => _turn(360, (o) {
      o.text(network);
      o.flag(on);
    }, (i) {});

Future<GuardWork> guardReview({required String network, required List<LinkedChat> chats, required GuardPolicy policy}) => _turn(361, (o) {
      o.text(network);
      o.each(chats.length, (n0) => _putLinkedChat(o, chats[n0]));
      _putGuardPolicy(o, policy);
    }, (i) => _readGuardWork(i));

/// The service answered, or did not answer in time. The chat may have changed meanwhile.
Future<String?> guardFetched({required String network, required LinkedChat chat, required GuardPolicy policy, List<GuardLine>? lines}) => _turn(362, (o) {
      o.text(network);
      _putLinkedChat(o, chat);
      _putGuardPolicy(o, policy);
      o.maybe(lines, (v) => o.each(v.length, (n0) => _putGuardLine(o, v[n0])));
    }, (i) => i.maybe(() => i.text()));

Future<void> guardSent({required String network, required String chat, required bool went}) => _turn(363, (o) {
      o.text(network);
      o.text(chat);
      o.flag(went);
    }, (i) {});

Future<void> guardDecide({required String network, required String chat, required bool release, required int unread}) => _turn(364, (o) {
      o.text(network);
      o.text(chat);
      o.flag(release);
      o.u32(unread);
    }, (i) {});

/// Held conversations, newest first.
Stream<List<GuardChat>> guardedChats(String network) => _watch(365, (o) => o.text(network), (i) => [for (var n = i.u32(); n > 0; n--) _readGuardChat(i)]);

/// A session replaced or closed. None closes it, and every previous grant goes with it.
Future<void> workspaceSession(String provider, String? saved) => _turn(425, (o) {
      o.text(provider);
      o.maybe(saved, (v) => o.text(v));
    }, (i) {});

/// A plugin's one opportunity, kept in memory until it is spent or revoked.
Future<int?> workspaceGrant({required String plugin, required WorkspaceAddress address, required WorkspaceEffect effect}) => _turn(426, (o) {
      o.text(plugin);
      _putWorkspaceAddress(o, address);
      o.u8(effect.index);
    }, (i) => i.maybe(() => i.u32()));

Future<void> workspaceRevoke(int id) => _turn(427, (o) => o.u32(id), (i) {});

/// Caller, operation and address are bound together. The last tap spends the grant even if the host cancels.
Future<WorkspaceOutcome> workspaceUse({required int id, required WorkspaceInvocation invocation, required WorkspaceAccess state, required WorkspaceMessageState found}) => _turn(428, (o) {
      o.u32(id);
      _putWorkspaceInvocation(o, invocation);
      _putWorkspaceAccess(o, state);
      _putWorkspaceMessageState(o, found);
    }, (i) => WorkspaceOutcome.values[i.u8()]);

/// Only a label and stable reference are kept, in the helper's private cache.
Future<WorkspaceOutcome> workspaceSave({required String plugin, required WorkspaceAddress address, required String label, required bool follow}) => _turn(429, (o) {
      o.text(plugin);
      _putWorkspaceAddress(o, address);
      o.text(label);
      o.flag(follow);
    }, (i) => WorkspaceOutcome.values[i.u8()]);

/// Remove one item, or purge the matching tool, chat or workspace at sign-out.
Future<bool> workspacePurge({required String provider, String? plugin, String? team, String? chat, String? handle}) => _turn(430, (o) {
      o.text(provider);
      o.maybe(plugin, (v) => o.text(v));
      o.maybe(team, (v) => o.text(v));
      o.maybe(chat, (v) => o.text(v));
      o.maybe(handle, (v) => o.text(v));
    }, (i) => i.flag());

/// An event on the helper's existing stream. A deletion is terminal. Remember only the last eight signatures.
Future<void> workspaceObserve(String provider, WorkspaceObservation input) => _turn(431, (o) {
      o.text(provider);
      _putWorkspaceObservation(o, input);
    }, (i) {});

/// A lost connection leaves a gap in what is known of a watched source.
Future<void> workspaceGap(String provider, String? team) => _turn(432, (o) {
      o.text(provider);
      o.maybe(team, (v) => o.text(v));
    }, (i) {});

/// The authenticated tool's own list, or the person's management page across tools.
Stream<List<WorkspaceSource>> workspaceSaved({required String provider, required String account, required String team, String? plugin}) => _watch(433, (o) {
      o.text(provider);
      o.text(account);
      o.text(team);
      o.maybe(plugin, (v) => o.text(v));
    }, (i) => [for (var n = i.u32(); n > 0; n--) _readWorkspaceSource(i)]);

/// The part of the account cache to keep. Access grants never go to disk.
Stream<String?> workspaceKept(String provider) => _watch(434, (o) => o.text(provider), (i) => i.maybe(() => i.text()));

/// A confirmation starts a single pass. No part of a pass is carried across a restart.
Future<CleanProgress?> cleanerStart(List<CleanThread> selection, bool confirmed) => _turn(475, (o) {
      o.each(selection.length, (n0) => _putCleanThread(o, selection[n0]));
      o.flag(confirmed);
    }, (i) => i.maybe(() => _readCleanProgress(i)));

/// The device tried one deletion. A stopped pass cannot start the next one.
Future<CleanProgress?> cleanerTried({required int job, required int thread, required bool success}) => _turn(476, (o) {
      o.u32(job);
      o.i64(thread);
      o.flag(success);
    }, (i) => i.maybe(() => _readCleanProgress(i)));

/// End a pass on Stop or if the sheet goes away.
Future<CleanProgress?> cleanerStop(int job) => _turn(477, (o) => o.u32(job), (i) => i.maybe(() => _readCleanProgress(i)));

/// Starts over. End the sockets belonging to the previous device before starting this one.
Future<void> pairBegin() => _turn(906, (o) {}, (i) {});

/// Makes a code to show on a computer. The private key stays in this core.
Future<String?> pairOffer({required String name, required String how, required String relay}) => _turn(907, (o) {
      o.text(name);
      o.text(how);
      o.text(relay);
    }, (i) => i.maybe(() => i.text()));

/// Adopt the same offer on a second connection attempt. A retry cannot extend its life.
Future<bool> pairShow(Uint8List own, String text) => _turn(908, (o) {
      o.bytes(own);
      o.text(text);
    }, (i) => i.flag());

/// A phone takes a code. The relay channel is temporary until both confirm.
Future<bool> pairScan(String text, String? how) => _turn(909, (o) {
      o.text(text);
      o.maybe(how, (v) => o.text(v));
    }, (i) => i.flag());

/// The QR code and the two ways to meet, until it expires.
Future<String?> pairPending() => _turn(910, (o) {}, (i) => i.maybe(() => i.text()));

/// Opens the computer's end. No saved key means this is the offer on screen.
Future<PairStep> pairDial({required int line, required PairEndpoint endpoint, Uint8List? key, Uint8List? link}) => _turn(911, (o) {
      o.u32(line);
      _putPairEndpoint(o, endpoint);
      o.maybe(key, (v) => o.bytes(v));
      o.maybe(link, (v) => o.bytes(v));
    }, (i) => _readPairStep(i));

/// A phone service that already holds a pending offer supplies the agreed key and its public half.
/// The service looks them up by the offer id. A saved connection still has to prove its own id.
Future<PairStep> pairAdmit({required int line, required PairEndpoint endpoint, required Uint8List frame, Uint8List? key, Uint8List? under, Uint8List? public}) => _turn(912, (o) {
      o.u32(line);
      _putPairEndpoint(o, endpoint);
      o.bytes(frame);
      o.maybe(key, (v) => o.bytes(v));
      o.maybe(under, (v) => o.bytes(v));
      o.maybe(public, (v) => o.bytes(v));
    }, (i) => _readPairStep(i));

/// The phone's key store recorded the matching code and stable id for this connection.
Future<PairStep> pairKept(int line, String who) => _turn(913, (o) {
      o.u32(line);
      o.text(who);
    }, (i) => _readPairStep(i));

/// A phone received a hello. Give the stored keys for the id named in it, if any.
Future<PairStep> pairAccept({required int line, required PairEndpoint endpoint, required Uint8List frame, Uint8List? key, Uint8List? link, Uint8List? next}) => _turn(914, (o) {
      o.u32(line);
      _putPairEndpoint(o, endpoint);
      o.bytes(frame);
      o.maybe(key, (v) => o.bytes(v));
      o.maybe(link, (v) => o.bytes(v));
      o.maybe(next, (v) => o.bytes(v));
    }, (i) => _readPairStep(i));

/// One complete frame arrived, without a TCP length. None for state means the socket closes.
Future<PairStep> pairFrame(int line, Uint8List frame) => _turn(915, (o) {
      o.u32(line);
      o.bytes(frame);
    }, (i) => _readPairStep(i));

/// The digits match here. No requests go through before both confirmations.
Future<PairStep> pairConfirm(int line) => _turn(916, (o) => o.u32(line), (i) => _readPairStep(i));

/// What must be saved by the key store, only for the pending write.
Future<Uint8List?> pairMaterial(int line) => _turn(917, (o) => o.u32(line), (i) => i.maybe(() => i.bytes()));

/// The device completed the requested key-store change.
Future<PairStep> pairStored(int line, bool ok) => _turn(918, (o) {
      o.u32(line);
      o.flag(ok);
    }, (i) => _readPairStep(i));

/// Called when the line's next deadline comes. Closes a silent phone or a handshake that did not finish.
Future<PairStep> pairDue(int line) => _turn(919, (o) => o.u32(line), (i) => _readPairStep(i));

/// Sends a request. Its assigned number is in message.
Future<PairStep> pairRequest({required int line, required String method, String? args, required int timeout}) => _turn(920, (o) {
      o.u32(line);
      o.text(method);
      o.maybe(args, (v) => o.text(v));
      o.i64(timeout);
    }, (i) => _readPairStep(i));

/// The phone's answer, or its existing refusal in words.
Future<PairStep> pairAnswer({required int line, required int number, required String result, String? error}) => _turn(921, (o) {
      o.u32(line);
      o.i64(number);
      o.text(result);
      o.maybe(error, (v) => o.text(v));
    }, (i) => _readPairStep(i));

/// Says what happened here. A local unpair waits for the key store before sending its last event.
Future<PairStep> pairEvent({required int line, required String name, String? args}) => _turn(922, (o) {
      o.u32(line);
      o.text(name);
      o.maybe(args, (v) => o.text(v));
    }, (i) => _readPairStep(i));

/// Releases one transport's keys, counters and pending calls.
Future<void> pairClose(int line) => _turn(923, (o) => o.u32(line), (i) {});

/// The code is no longer on screen.
Future<void> pairCancel() => _turn(924, (o) {}, (i) {});

/// What the two ends have confirmed on this connection.
Stream<PairState?> pairState(int line) => _watch(925, (o) => o.u32(line), (i) => i.maybe(() => _readPairState(i)));

/// Begins the paired computer's cache, with any reads it still owes this phone.
Future<void> pairTexts(String readWaiting) => _turn(947, (o) => o.text(readWaiting), (i) {});

/// Which device answers a call when this computer has its own account.
Future<String> pairRoute(String method, String args) => _turn(948, (o) {
      o.text(method);
      o.text(args);
    }, (i) => i.text());

/// Determine the owners in one turn, before the local deletion can
/// change membership. Only routing fields cross from the device.
Future<PairDeskCall?> pairDeskCall(String method, String args) => _turn(949, (o) {
      o.text(method);
      o.text(args);
    }, (i) => i.maybe(() => _readPairDeskCall(i)));

/// Phone notices use a negative thread for an unknown conversation.
Future<int?> pairRefreshTarget(int thread) => _turn(950, (o) => o.i64(thread), (i) => i.maybe(() => i.i64()));

/// A conversation is no longer current, or all of them after reconnecting.
Future<void> pairStale(int? thread) => _turn(951, (o) => o.maybe(thread, (v) => o.i64(v)), (i) {});

/// A local edit must be visible on the next read, even when old rows are resident.
Future<void> pairEdited(int? thread) => _turn(952, (o) => o.maybe(thread, (v) => o.i64(v)), (i) {});

/// A disk read is necessary only for missing conversations. Hits update disk-backed recency.
Future<bool> pairResident(int thread) => _turn(953, (o) => o.i64(thread), (i) => i.flag());

Future<PairIndex> pairIndex() => _turn(954, (o) {}, (i) => _readPairIndex(i));

Future<String> pairVisible(bool archived, int offset) => _turn(955, (o) {
      o.flag(archived);
      o.i64(offset);
    }, (i) => i.text());

Future<String?> pairCached(int thread) => _turn(956, (o) => o.i64(thread), (i) => i.maybe(() => i.text()));

/// A local-only conversation can be absent. Missing people must
/// still be requested, and an empty people list is a cache hit.
Future<PairLookup> pairLookup({required String method, int? thread, required bool local}) => _turn(957, (o) {
      o.text(method);
      o.maybe(thread, (v) => o.i64(v));
      o.flag(local);
    }, (i) => _readPairLookup(i));

/// Start a whole-list refresh with None. Do not publish a partial list as a complete one.
Future<PairTextPage?> pairPage(String? response) => _turn(958, (o) => o.maybe(response, (v) => o.text(v)), (i) => i.maybe(() => _readPairTextPage(i)));

/// Optimistically clear unread while a receipt is in flight. Keep the original message date.
Future<PairReadMark> pairMarkHere(int thread) => _turn(959, (o) => o.i64(thread), (i) => _readPairReadMark(i));

/// Settling an old read must never clear the unread bit of a newer message.
Future<String> pairReceipted(int thread) => _turn(960, (o) => o.i64(thread), (i) => i.text());

Future<List<int>> pairReadDebts() => _turn(961, (o) {}, (i) => i.i64s());

/// Empty the disk mirror without losing live drafts, pending sends or reads.
Future<void> pairClearCache() => _turn(962, (o) {}, (i) {});

/// Current order of the mirror. A partial list is for display only.
Future<List<int>> pairOrder() => _turn(963, (o) {}, (i) => i.i64s());

/// Pending messages only. The host already has the provider's rows.
Future<String> pairWaiting(int thread) => _turn(964, (o) => o.i64(thread), (i) => i.text());

Future<int> pairWaitCount() => _turn(965, (o) {}, (i) => i.u32());

/// A full list, or part of one. Only a full replacement removes missing conversations.
Future<List<int>> pairList(String items, bool whole) => _turn(966, (o) {
      o.text(items);
      o.flag(whole);
    }, (i) => i.i64s());

/// A single changed conversation. The answer is whether to signal a new message or clear its notice.
Future<String> pairChanged(int thread, String? row) => _turn(967, (o) {
      o.i64(thread);
      o.maybe(row, (v) => o.text(v));
    }, (i) => i.text());

/// The computer can keep this list without replacing a full one by one page.
Future<String?> pairKeepList() => _turn(968, (o) {}, (i) => i.maybe(() => i.text()));

/// The newest conversations to read ahead.
Future<List<int>> pairAhead() => _turn(969, (o) {}, (i) => i.i64s());

/// A local-only read omits pending sends. A missing or held conversation
/// waits even while offline. A stale existing one refreshes in the background.
Future<PairOpenRead> pairOpenRead({required int thread, int? limit, required bool local, required bool online}) => _turn(970, (o) {
      o.i64(thread);
      o.maybe(limit, (v) => o.u32(v));
      o.flag(local);
      o.flag(online);
    }, (i) => _readPairOpenRead(i));

/// What to fetch on opening a conversation, if anything.
Future<PairRead> pairRead({required int thread, required int limit, required bool local}) => _turn(971, (o) {
      o.i64(thread);
      o.u32(limit);
      o.flag(local);
    }, (i) => _readPairRead(i));

/// Messages from the phone or its cache. False for a window with no overlap means ask for all wanted.
Future<bool> pairRows({required int thread, required String items, required int want, required bool window, bool? kept}) => _turn(972, (o) {
      o.i64(thread);
      o.text(items);
      o.u32(want);
      o.flag(window);
      o.maybe(kept, (v) => o.flag(v));
    }, (i) => i.flag());

/// Fold a response against the revision asked for. An intervening notification stays pending.
Future<PairArrival> pairArrival({required int thread, required String items, required int want, required bool window, required int revision}) => _turn(973, (o) {
      o.i64(thread);
      o.text(items);
      o.u32(want);
      o.flag(window);
      o.u32(revision);
    }, (i) => _readPairArrival(i));

/// Fall back once to the full requested history. Keep the original
/// request revision so a newer notification stays pending across retries.
Future<PairFetched> pairFetched({required int thread, required PairRead read, required String items, required bool retried, required bool quiet}) => _turn(974, (o) {
      o.i64(thread);
      _putPairRead(o, read);
      o.text(items);
      o.flag(retried);
      o.flag(quiet);
    }, (i) => _readPairFetched(i));

/// Ignore a stale disk acknowledgement when a later response replaced those rows.
Future<bool> pairSaved(int thread, int revision) => _turn(975, (o) {
      o.i64(thread);
      o.u32(revision);
    }, (i) => i.flag());

/// The record for t<thread>.bin. Pending sends never go into this record.
Future<String?> pairKeepRows(int thread) => _turn(976, (o) => o.i64(thread), (i) => i.maybe(() => i.text()));

/// What is available now. Topic discovery reads kept rows alone.
Future<String> pairMessages(int thread, int? localLimit) => _turn(977, (o) {
      o.i64(thread);
      o.maybe(localLimit, (v) => o.u32(v));
    }, (i) => i.text());

/// Evicts only rows already safe on disk and not open or being read.
Future<List<int>> pairTrim({int? saved, required List<int> busy, required bool constrained}) => _turn(978, (o) {
      o.maybe(saved, (v) => o.i64(v));
      o.i64s(busy);
      o.flag(constrained);
    }, (i) => i.i64s());

/// Marks a conversation read here and returns the pending reads to keep as read_waiting.
Future<String> pairMark(int thread, bool told) => _turn(979, (o) {
      o.i64(thread);
      o.flag(told);
    }, (i) => i.text());

/// Whether the phone still needs an old mark. A newer unread message is left alone.
Future<bool> pairOweRead(int thread, String row) => _turn(980, (o) {
      o.i64(thread);
      o.text(row);
    }, (i) => i.flag());

/// A draft is available even while the phone is away.
Future<String?> pairDraft(int thread, String? text) => _turn(981, (o) {
      o.i64(thread);
      o.maybe(text, (v) => o.text(v));
    }, (i) => i.maybe(() => i.text()));

/// Holds a send under its original name when the phone disappears. It must be an existing conversation.
Future<int?> pairQueue({required String key, required List<String> addresses, required String body}) => _turn(982, (o) {
      o.text(key);
      o.each(addresses.length, (n0) => o.text(addresses[n0]));
      o.text(body);
    }, (i) => i.maybe(() => i.i64()));

/// The oldest send not yet taken, or the next one after the named send went or failed.
Future<String?> pairFlush(String? key, bool failed) => _turn(983, (o) {
      o.maybe(key, (v) => o.text(v));
      o.flag(failed);
    }, (i) => i.maybe(() => i.text()));

Future<PairQueued?> pairMirrorQueue({required int phone, required String key, required List<String> addresses, required String body}) => _turn(984, (o) {
      o.u32(phone);
      o.text(key);
      o.each(addresses.length, (n0) => o.text(addresses[n0]));
      o.text(body);
    }, (i) => i.maybe(() => _readPairQueued(i)));

Future<PairReadTicket> pairMirrorMark(int thread) => _turn(985, (o) => o.i64(thread), (i) => _readPairReadTicket(i));

/// Only a lost link adds a receipt to the retry queue. Refusals
/// leave the local row read and restore any earlier debt for this thread.
Future<String?> pairMirrorRefused(PairReadTicket ticket) => _turn(986, (o) => _putPairReadTicket(o, ticket), (i) => i.maybe(() => i.text()));

/// Persist the current set, never a snapshot taken before an async call.
Future<String?> pairMirrorSettle(PairReadTicket ticket, bool accepted) => _turn(987, (o) {
      _putPairReadTicket(o, ticket);
      o.flag(accepted);
    }, (i) => i.maybe(() => i.text()));

Future<PairReplayWork?> pairReplayBegin(PairReconnect phase, int phone) => _turn(988, (o) {
      o.u8(phase.index);
      o.u32(phone);
    }, (i) => i.maybe(() => _readPairReplayWork(i)));

Future<void> pairReplayAbort(int token) => _turn(989, (o) => o.u32(token), (i) {});

Future<PairReplayNext?> pairReplayNext({required int token, required PairReplayStatus status, String? row}) => _turn(990, (o) {
      o.u32(token);
      o.u8(status.index);
      o.maybe(row, (v) => o.text(v));
    }, (i) => i.maybe(() => _readPairReplayNext(i)));

Future<PairEpoch> pairMirrorStart(String readWaiting) => _turn(991, (o) => o.text(readWaiting), (i) => _readPairEpoch(i));

Future<PairEpoch> pairMirrorClear(bool forget) => _turn(992, (o) => o.flag(forget), (i) => _readPairEpoch(i));

/// Protect a conversation for the whole opening read, including any
/// disk wait. Prefetch and notification probes need no such lease.
Future<bool?> pairMirrorResident({required PairEpoch epoch, required int thread, required bool opening}) => _turn(993, (o) {
      _putPairEpoch(o, epoch);
      o.i64(thread);
      o.flag(opening);
    }, (i) => i.maybe(() => i.flag()));

Future<void> pairMirrorFocus(int? thread) => _turn(994, (o) => o.maybe(thread, (v) => o.i64(v)), (i) {});

Future<bool> pairMirrorRecall({required PairEpoch epoch, required int thread, required PairCachedThread kept}) => _turn(995, (o) {
      _putPairEpoch(o, epoch);
      o.i64(thread);
      _putPairCachedThread(o, kept);
    }, (i) => i.flag());

/// Release the reader or acknowledge a save in the same turn that
/// selects evictions. Pending hosts supply only their active futures.
Future<List<int>> pairMirrorTrim({required PairEpoch epoch, required List<int> pending, required bool constrained, int? release, PairCacheStamp? saved}) => _turn(996, (o) {
      _putPairEpoch(o, epoch);
      o.i64s(pending);
      o.flag(constrained);
      o.maybe(release, (v) => o.i64(v));
      o.maybe(saved, (v) => _putPairCacheStamp(o, v));
    }, (i) => i.i64s());

/// The original revision and notification choice travel with the
/// fetch. Only the count changes when a window needs a full retry.
Future<PairFetchJob?> pairMirrorFetch({required PairEpoch epoch, required int thread, required int limit, required bool quiet}) => _turn(997, (o) {
      _putPairEpoch(o, epoch);
      o.i64(thread);
      o.u32(limit);
      o.flag(quiet);
    }, (i) => i.maybe(() => _readPairFetchJob(i)));

Future<PairFetchNext?> pairMirrorFetched(PairFetchJob job, String items) => _turn(998, (o) {
      _putPairFetchJob(o, job);
      o.text(items);
    }, (i) => i.maybe(() => _readPairFetchNext(i)));

/// A disk snapshot cannot replace even a partial list already read
/// from this phone. Check and merge atomically.
Future<void> pairMirrorList({required PairEpoch epoch, required String items, required bool disk}) => _turn(999, (o) {
      _putPairEpoch(o, epoch);
      o.text(items);
      o.flag(disk);
    }, (i) {});

Future<PairListBatch?> pairMirrorPage({required PairEpoch epoch, String? reply, required bool quiet}) => _turn(1000, (o) {
      _putPairEpoch(o, epoch);
      o.maybe(reply, (v) => o.text(v));
      o.flag(quiet);
    }, (i) => i.maybe(() => _readPairListBatch(i)));

Future<PairRowEvent?> pairMirrorChanged({required PairEpoch epoch, required int thread, String? row}) => _turn(1001, (o) {
      _putPairEpoch(o, epoch);
      o.i64(thread);
      o.maybe(row, (v) => o.text(v));
    }, (i) => i.maybe(() => PairRowEvent.values[i.u8()]));

/// A phone handles one authenticated request. It returns r, e, wait for a send already under way, or a device method with its arguments.
Future<String> pairPhone({required String owner, required String method, required String args, int? receipt}) => _turn(1020, (o) {
      o.text(owner);
      o.text(method);
      o.text(args);
      o.maybe(receipt, (v) => o.i64(v));
    }, (i) => i.text());

/// Takes a completed upload once for the Android sender.
Future<Uint8List?> pairTake(String owner, String upload) => _turn(1021, (o) {
      o.text(owner);
      o.text(upload);
    }, (i) => i.maybe(() => i.bytes()));

/// A named send ended. Write its receipt before releasing anyone waiting on it.
Future<void> pairSent(String key) => _turn(1022, (o) => o.text(key), (i) {});

/// A picture or video from the device, in the format this computer asked for.
Future<String?> pairPiece(String args, Uint8List bytes) => _turn(1023, (o) {
      o.text(args);
      o.bytes(bytes);
    }, (i) => i.maybe(() => i.text()));

/// Start the lifetime when the computer shows the code, even if
/// it takes several attempts before a socket reaches the phone.
Future<PairDesktopOffer?> pairDesktopOffer({required String name, required String how, required String relay}) => _turn(1079, (o) {
      o.text(name);
      o.text(how);
      o.text(relay);
    }, (i) => i.maybe(() => _readPairDesktopOffer(i)));

/// A late cancellation can only remove the code that was on screen.
Future<void> pairDiscardOffer(String text) => _turn(1080, (o) => o.text(text), (i) {});

Future<PairSessionPlan?> pairSessionStart({required int line, required PairEndpoint endpoint, Uint8List? own, String? offer, Uint8List? key, Uint8List? link}) => _turn(1081, (o) {
      o.u32(line);
      _putPairEndpoint(o, endpoint);
      o.maybe(own, (v) => o.bytes(v));
      o.maybe(offer, (v) => o.text(v));
      o.maybe(key, (v) => o.bytes(v));
      o.maybe(link, (v) => o.bytes(v));
    }, (i) => i.maybe(() => _readPairSessionPlan(i)));

Future<PairSessionPlan> pairSessionFrame(int line, Uint8List frame) => _turn(1082, (o) {
      o.u32(line);
      o.bytes(frame);
    }, (i) => _readPairSessionPlan(i));

Future<PairSessionPlan> pairSessionRequest({required int line, required String method, String? args, required int timeout}) => _turn(1083, (o) {
      o.u32(line);
      o.text(method);
      o.maybe(args, (v) => o.text(v));
      o.i64(timeout);
    }, (i) => _readPairSessionPlan(i));

Future<PairSessionPlan> pairSessionEvent({required int line, required String name, String? args}) => _turn(1084, (o) {
      o.u32(line);
      o.text(name);
      o.maybe(args, (v) => o.text(v));
    }, (i) => _readPairSessionPlan(i));

Future<PairSessionPlan> pairSessionStored(int line, bool ok) => _turn(1085, (o) {
      o.u32(line);
      o.flag(ok);
    }, (i) => _readPairSessionPlan(i));

Future<PairSessionPlan> pairSessionDue(int line) => _turn(1086, (o) => o.u32(line), (i) => _readPairSessionPlan(i));

/// Begins, with nothing in it yet.
Future<void> _begin() => _turn(1425, (o) {}, (i) {});

/// What was kept by a part of it that begins next.
Future<void> _know(List<Kept> kept, List<Block> blocks) => _turn(1426, (o) {
      o.each(kept.length, (n0) => _putKept(o, kept[n0]));
      o.each(blocks.length, (n0) => _putBlock(o, blocks[n0]));
    }, (i) {});

/// Ends, and lets go of the files it had open. The next that comes for it is a new beginning.
Future<void> _end() => _turn(1427, (o) {}, (i) {});

/// Fails, for a test of what comes after.
Future<void> _fail() => _turn(1428, (o) {}, (i) {});

/// Nothing but the time.
Future<void> _wake() => _turn(1429, (o) {}, (i) {});

/// The answer to a question; none where it could not be done.
Future<void> _said(int ticket, Uint8List? said) => _turn(1430, (o) {
      o.u32(ticket);
      o.maybe(said, (v) => o.bytes(v));
    }, (i) {});

/// A watch nobody looks at any more.
Future<void> _unwatch(int watch) => _turn(1431, (o) => o.u32(watch), (i) {});

/// Whose account is signed in to.
Future<void> signedIn(String me) => _turn(1432, (o) => o.text(me), (i) {});

/// Begins after the host supplied the kept names. A full disk leaves this device unopened.
Future<ChatsBegun> start(StartDevice device) => _turn(1437, (o) => _putStartDevice(o, device), (i) => _readChatsBegun(i));

/// Reopening a profile replaces its conversations and the rooms in the same database.
Future<ChatsBegun> startChats(StartChats store) => _turn(1438, (o) => _putStartChats(o, store), (i) => _readChatsBegun(i));

/// Empty for an absent secret, none when the store cannot answer.
Future<void> startReadBack(int number, String? value) => _turn(1439, (o) {
      o.u32(number);
      o.maybe(value, (v) => o.text(v));
    }, (i) {});

/// The app left the screen.
Future<void> away() => _turn(1440, (o) {}, (i) {});

/// The app is in front again. The host may know a longer interval than the core saw.
Future<void> seen(int awayMs) => _turn(1441, (o) => o.i64(awayMs), (i) {});

/// The app was woken for a moment, as by the phone's look or a notification's button, and nobody is in front of it:
/// its connection is looked at, and friends are still told that it is put away.
Future<void> woken(int awayMs) => _turn(1442, (o) => o.i64(awayMs), (i) {});

Future<void> networkChanged() => _turn(1443, (o) {}, (i) {});

/// A computer's periodic look, or the window being shown.
Future<int?> computerAwake(WakeLink link) => _turn(1444, (o) => o.u8(link.index), (i) => i.maybe(() => i.i64()));

/// A tab reports each completed step. It stops accepting new work before yielding the profile.
Future<TabStep> tabHandOver(bool forced) => _turn(1445, (o) => o.flag(forced), (i) => TabStep.values[i.u8()]);

/// What the host should read next, if anything.
Stream<StartRead?> startRead() => _watch(1446, (o) {}, (i) => i.maybe(() => _readStartRead(i)));

/// Whether this device is ready for its account.
Stream<Footing> footing() => _watch(1447, (o) {}, (i) => Footing.values[i.u8()]);

/// Missing files start clean. Put malformed records aside and try the older blocks
/// before any save, keeping the host's last good data intact on an I/O error.
Future<StandaloneOpened> standaloneOpen({String? text, String? marks, String? activity}) => _turn(1597, (o) {
      o.maybe(text, (v) => o.text(v));
      o.maybe(marks, (v) => o.text(v));
      o.maybe(activity, (v) => o.text(v));
    }, (i) => _readStandaloneOpened(i));

Future<StandaloneRead?> standaloneRead({String? text, String? marks, String? activity}) => _turn(1598, (o) {
      o.maybe(text, (v) => o.text(v));
      o.maybe(marks, (v) => o.text(v));
      o.maybe(activity, (v) => o.text(v));
    }, (i) => i.maybe(() => _readStandaloneRead(i)));

/// A lost turn asks for the entire host snapshot once. Never replace a good
/// record with just the choices that happened to change since the restart.
Future<StandaloneWrite?> standaloneSave({required bool folder, required List<Kept> changes, String? buddies, required bool restore, required List<ChoiceUnits> halves}) => _turn(1599, (o) {
      o.flag(folder);
      o.each(changes.length, (n0) => _putKept(o, changes[n0]));
      o.maybe(buddies, (v) => o.text(v));
      o.flag(restore);
      o.each(halves.length, (n0) => _putChoiceUnits(o, halves[n0]));
    }, (i) => i.maybe(() => _readStandaloneWrite(i)));

Future<void> standaloneFailed() => _turn(1600, (o) {}, (i) {});

Future<void> standaloneForget() => _turn(1601, (o) {}, (i) {});

/// Only confirmed friends can receive messages, but a pending name can still be an old conversation label.
Future<bool> usernameFriends(List<UsernameFriend> directory) => _turn(1619, (o) => o.each(directory.length, (n0) => _putUsernameFriend(o, directory[n0])), (i) => i.flag());

/// Split before removing anything. A just-deleted id must not become
/// a request to delete a second conversation on the phone.
Future<List<int>> usernameDelete(List<int> ids) => _turn(1620, (o) => o.i64s(ids), (i) => i.i64s());

Future<void> usernameFlag({required String name, required int thread, required bool on}) => _turn(1621, (o) {
      o.text(name);
      o.i64(thread);
      o.flag(on);
    }, (i) {});

/// Read the existing heads directly. No message bodies make a round trip to sort the list.
Future<UsernamePage> usernamePage({required bool archived, required int offset, required int limit, required bool pinned}) => _turn(1622, (o) {
      o.flag(archived);
      o.i64(offset);
      o.i64(limit);
      o.flag(pinned);
    }, (i) => _readUsernamePage(i));

/// Count from the same heads as the archived page without sorting them or sending every id.
Future<int> usernameArchived(int? phone) => _turn(1623, (o) => o.maybe(phone, (v) => o.i64(v)), (i) => i.i64());

/// The rail begins, in the order it was kept in.
Future<void> railBegin() => _turn(1635, (o) {}, (i) {});

/// Puts a thing or a folder before or after another on the rail, or at its end; a thing into a folder, there.
Future<void> railPlace({required List<String> present, required String id, String? folder, String? before, String? after}) => _turn(1636, (o) {
      o.each(present.length, (n0) => o.text(present[n0]));
      o.text(id);
      o.maybe(folder, (v) => o.text(v));
      o.maybe(before, (v) => o.text(v));
      o.maybe(after, (v) => o.text(v));
    }, (i) {});

/// A thing dropped onto another: a new folder of both in the other's place, or into the folder the other is in,
/// after it. The folder's id, or none where one of the two is not there any more.
Future<String?> railCombine({required List<String> present, required String key, required String onto}) => _turn(1637, (o) {
      o.each(present.length, (n0) => o.text(present[n0]));
      o.text(key);
      o.text(onto);
    }, (i) => i.maybe(() => i.text()));

/// Moves a thing or a folder up (-1) or down (1) by one among what is drawn beside it.
Future<void> railMove({required List<String> present, required String id, required int by}) => _turn(1638, (o) {
      o.each(present.length, (n0) => o.text(present[n0]));
      o.text(id);
      o.i32(by);
    }, (i) {});

/// Takes a thing out of its folder, to just after the folder.
Future<void> railTakeOut(List<String> present, String key) => _turn(1639, (o) {
      o.each(present.length, (n0) => o.text(present[n0]));
      o.text(key);
    }, (i) {});

/// Opens or closes a folder, on this device alone.
Future<void> railToggle(String folder) => _turn(1640, (o) => o.text(folder), (i) {});

Future<void> railRename(String folder, String name) => _turn(1641, (o) {
      o.text(folder);
      o.text(name);
    }, (i) {});

Future<void> railRecolor(String folder, String hue) => _turn(1642, (o) {
      o.text(folder);
      o.text(hue);
    }, (i) {});

/// Takes a folder away and leaves its things in its place.
Future<void> railDissolve(String folder) => _turn(1643, (o) => o.text(folder), (i) {});

/// Says the order to the account's other devices, and from now on each change of it: kept for them where it has one
/// they were not told of, or else to those that are there, which answer where theirs is newer.
Future<void> railSay() => _turn(1644, (o) {}, (i) {});

/// The rail as another device of the account has it, and whether that asked for a newer one.
Future<void> railHeard({required int at, required String order, required bool ask}) => _turn(1645, (o) {
      o.i64(at);
      o.text(order);
      o.flag(ask);
    }, (i) {});

/// The rail's order.
Stream<String> rail() => _watch(1646, (o) {}, (i) => i.text());

/// Begins a call. The host sees a job only where a method needs the device. Nothing about
/// an open job is written to choices. Its method, parameters and client id stay bound together.
Future<ApiStep> apiStart({required String verb, required String path, required String body, required String registry, required bool agent, required String via}) => _turn(1661, (o) {
      o.text(verb);
      o.text(path);
      o.text(body);
      o.text(registry);
      o.flag(agent);
      o.text(via);
    }, (i) => _readApiStep(i));

/// Complete only the original call, even when clients used the same id and answers came out of order.
Future<ApiRoute> apiFinish({required int number, required String raw, String? code, required String message}) => _turn(1662, (o) {
      o.u32(number);
      o.text(raw);
      o.maybe(code, (v) => o.text(v));
      o.text(message);
    }, (i) => _readApiRoute(i));

/// No arguments, messages, credentials or provider errors are kept in the log.
Future<void> apiLogged({required String method, required String via, required int at, String? error}) => _turn(1663, (o) {
      o.text(method);
      o.text(via);
      o.i64(at);
      o.maybe(error, (v) => o.text(v));
    }, (i) {});

Stream<List<ApiLog>> apiLog() => _watch(1664, (o) {}, (i) => [for (var n = i.u32(); n > 0; n--) _readApiLog(i)]);

/// Apply the current choice, closing any previous line and cancelling a waiting retry.
Future<void> apiRemote(String base, String? connection) => _turn(1689, (o) {
      o.text(base);
      o.maybe(connection, (v) => o.text(v));
    }, (i) {});

/// The URL for this dial and the authentication line to give once open.
Future<List<String>?> apiDial(int line) => _turn(1690, (o) => o.u32(line), (i) => i.maybe(() => [for (var n = i.u32(); n > 0; n--) i.text()]));

Future<void> apiControl(int line, String text) => _turn(1691, (o) {
      o.u32(line);
      o.text(text);
    }, (i) {});

Future<void> apiLost(int line, String why) => _turn(1692, (o) {
      o.u32(line);
      o.text(why);
    }, (i) {});

Future<String?> apiReceived(int line, Uint8List sealed) => _turn(1693, (o) {
      o.u32(line);
      o.bytes(sealed);
    }, (i) => i.maybe(() => i.text()));

Future<Uint8List?> apiReply(int line, String answer) => _turn(1694, (o) {
      o.u32(line);
      o.text(answer);
    }, (i) => i.maybe(() => i.bytes()));

Stream<ApiLink> apiLink() => _watch(1695, (o) {}, (i) => _readApiLink(i));

/// Begins after the conversations have opened the database. A supplied copy wins, including
/// deletions made by another version. Without one the database supplies the last choices.
Future<void> settingsBegin(List<Kept>? prefs) => _turn(1741, (o) => o.maybe(prefs, (v) => o.each(v.length, (n0) => _putKept(o, v[n0]))), (i) {});

/// A batch of changes, in the order chosen. Unchanged choices do not wake a screen.
Future<void> settingsChange(List<ChoiceUpdate> changes) => _turn(1742, (o) => o.each(changes.length, (n0) => _putChoiceUpdate(o, changes[n0])), (i) {});

/// Settings of reviewed packs that may be shared across devices.
Stream<List<SharedPackChoice>> settingsPacks(String account) => _watch(1743, (o) => o.text(account), (i) => [for (var n = i.u32(); n > 0; n--) _readSharedPackChoice(i)]);

/// A complete copy to begin with, then just the changes made in a turn.
Stream<ChoiceBatch> settingsChanges() => _watch(1744, (o) {}, (i) => _readChoiceBatch(i));

/// Opens the conversations kept in the database at `file`; without one, those in the blocks the core began with,
/// and what changes is handed over as such. Their numbers start from `base`. A database that is damaged is put
/// aside beside its place, and a new one begun. `again`: a turn failed since they were opened.
///
/// Before the core had them they were one JSON text, and an older version of the app that is put back reads and
/// writes them so. The file `old_form` has that ([`chats_keep_old_form`]), or in a browser the block `old`; it is
/// where a new database begins from, and what another has written there is taken in. So is `record`, which such a
/// version left somewhere else, in the file `record_file` where there are files: once they are open, all that was in
/// it is in the old form too, and it is needed no more. One that can't be read in its own place is put aside.
Future<ChatsBegun> chatsBegin({String? file, String? oldForm, required int base, Uint8List? record, String? recordFile, required bool again}) => _turn(1835, (o) {
      o.maybe(file, (v) => o.text(v));
      o.maybe(oldForm, (v) => o.text(v));
      o.i64(base);
      o.maybe(record, (v) => o.bytes(v));
      o.maybe(recordFile, (v) => o.text(v));
      o.flag(again);
    }, (i) => _readChatsBegun(i));

/// Lets go of them and of the file they are in, and so of all else that is in it.
Future<void> chatsEnd() => _turn(1836, (o) {}, (i) {});

/// All of them in the form they had before.
Future<Uint8List> chatsExport() => _turn(1837, (o) {}, (i) => i.bytes());

/// The host notifies the core of its lifecycle even if there is no friends account.
Future<void> chatsVisible(bool visible) => _turn(1838, (o) => o.flag(visible), (i) {});

/// Before a quit or a change of database, even a large pending copy must be written.
Future<void> chatsFinish() => _turn(1839, (o) {}, (i) {});

/// Save changes. Only a large repeated write waits for the remaining interval.
Future<void> chatsKeepOldForm(int after) => _turn(1840, (o) => o.i64(after), (i) {});

/// Tells who the friends are: the usernames of those who said yes, and all that are in the list for any reason.
/// Whether two conversations became one, where a friend was known by another name for a while.
Future<bool> chatsFriends(List<String> yes, List<String> all) => _turn(1841, (o) {
      o.each(yes.length, (n0) => o.text(yes[n0]));
      o.each(all.length, (n0) => o.text(all[n0]));
    }, (i) => i.flag());

/// Tells whether the person's notes to themself are kept here.
Future<void> chatsNotes(bool here) => _turn(1842, (o) => o.flag(here), (i) {});

/// Something a friend wrote. `fresh`: it comes from the friend, and is news whatever its time says; else it is
/// a copy another device of the account passed on. `mid` is its own name, and one that is here is not kept again.
Future<ChatKept> chatIn({required String address, required String body, required int at, required bool fresh, String? mid}) => _turn(1843, (o) {
      o.text(address);
      o.text(body);
      o.i64(at);
      o.flag(fresh);
      o.maybe(mid, (v) => o.text(v));
    }, (i) => _readChatKept(i));

/// Something the person wrote; the row it is. `at`: when, for one written on another device of the account, whose
/// `state` it then has.
Future<int> chatOut({required String address, required String body, int? at, String? mid, ChatState? state}) => _turn(1844, (o) {
      o.text(address);
      o.text(body);
      o.maybe(at, (v) => o.i64(v));
      o.maybe(mid, (v) => o.text(v));
      o.maybe(state, (v) => o.u8(v.index));
    }, (i) => i.i64());

/// Resolve the conversation before the first send, just like the original adapter.
Future<UsernameOffer?> chatOffer({required String address, required bool empty, int? tries, int? everyUs}) => _turn(1845, (o) {
      o.text(address);
      o.flag(empty);
      o.maybe(tries, (v) => o.i64(v));
      o.maybe(everyUs, (v) => o.i64(v));
    }, (i) => i.maybe(() => _readUsernameOffer(i)));

/// A retry is another offer to send. Resolve its handle again after every
/// wait, including an account switch that did not close the phone store.
Future<bool> chatOfferCurrent(UsernameOffer offer) => _turn(1846, (o) => _putUsernameOffer(o, offer), (i) => i.flag());

/// A late send failure belongs only to the original conversation. Its numeric
/// id may already have been reused after deletion.
Future<bool> chatNotSent(UsernameOffer offer, String body) => _turn(1847, (o) {
      _putUsernameOffer(o, offer);
      o.text(body);
    }, (i) => i.flag());

/// What became of a message of the person's. That it was sent is news only of one on its way: another device
/// that passes it back knows no more than that it went.
Future<void> chatState(int id, ChatState state) => _turn(1848, (o) {
      o.i64(id);
      o.u8(state.index);
    }, (i) {});

/// Takes back a message that is still on its way.
Future<void> chatTakeBack(int id) => _turn(1849, (o) => o.i64(id), (i) {});

/// Takes a message away, whatever became of it. Whether it was here.
Future<bool> chatDeleteRow(int id) => _turn(1850, (o) => o.i64(id), (i) => i.flag());

/// A line about a call. One that was missed is unread.
Future<void> chatCall({required String address, required String body, required int at, required bool out}) => _turn(1851, (o) {
      o.text(address);
      o.text(body);
      o.i64(at);
      o.flag(out);
    }, (i) {});

/// The conversation with `address`, made where there is none.
Future<int> chatWith(String address) => _turn(1852, (o) => o.text(address), (i) => i.i64());

/// The newest `most` rows, the newest first; all of them where that is 0.
Future<List<ChatRow>> chatRows(int thread, int most) => _turn(1853, (o) {
      o.i64(thread);
      o.u32(most);
    }, (i) => [for (var n = i.u32(); n > 0; n--) _readChatRow(i)]);

/// What the friend wrote that nobody has read yet, and the newest `most` of it.
Future<ChatUnread> chatUnread(int thread, int most) => _turn(1854, (o) {
      o.i64(thread);
      o.u32(most);
    }, (i) => _readChatUnread(i));

/// The conversation in front of the person, what comes into it being read as it comes; none, or another's number.
Future<void> chatOpen(int thread) => _turn(1855, (o) => o.i64(thread), (i) {});

/// The person has read a conversation up to its newest message. The account's other devices are told.
Future<void> chatRead(int thread) => _turn(1856, (o) => o.i64(thread), (i) {});

/// Another device of the account has read a conversation up to `at`. Whether that is news here.
Future<bool> chatReadUpTo(String address, int at) => _turn(1857, (o) {
      o.text(address);
      o.i64(at);
    }, (i) => i.flag());

/// Puts a conversation in the archive, pins it or mutes it, or no longer.
Future<void> chatMark({required int thread, required ChatMark mark, required bool on}) => _turn(1858, (o) {
      o.i64(thread);
      o.u8(mark.index);
      o.flag(on);
    }, (i) {});

/// Notes how the conversations stood before the person's words on them were kept.
Future<void> chatsFindMarks() => _turn(1859, (o) {}, (i) {});

/// Keeps what is half written in a conversation; nothing, where it is empty.
Future<void> chatDraft(int thread, String text) => _turn(1860, (o) {
      o.i64(thread);
      o.text(text);
    }, (i) {});

Future<void> chatsDelete(List<int> threads) => _turn(1861, (o) => o.i64s(threads), (i) {});

/// What is held here of the conversations with friends, for another device of the account: the newest `most` of
/// each, of those this device kept at or after `since` and before `before`. All of them where nothing is said.
Future<List<PastChat>> chatsHistory({int? most, int? since, int? before}) => _turn(1862, (o) {
      o.maybe(most, (v) => o.u32(v));
      o.maybe(since, (v) => o.i64(v));
      o.maybe(before, (v) => o.i64(v));
    }, (i) => [for (var n = i.u32(); n > 0; n--) _readPastChat(i)]);

/// Keeps what another device of the account holds of a conversation, [`HANDED`] rows at most, each in its place
/// and none twice. `read_at` is how far that device has read it, where it says. How many were new.
Future<int> chatKeepHistory({required String address, required List<PastRow> rows, int? readAt}) => _turn(1863, (o) {
      o.text(address);
      o.each(rows.length, (n0) => _putPastRow(o, rows[n0]));
      o.maybe(readAt, (v) => o.i64(v));
    }, (i) => i.u32());

/// Every conversation there is.
Stream<ChatList> chats() => _watch(1864, (o) {}, (i) => _readChatList(i));

/// Each lot of the phone's list. A single updated row begins a reading that does not remove other rows.
Future<PhonePage> listPage({required int view, required List<PhoneLine> lot, required List<int> gone, required bool start, required bool last, int? floor}) => _turn(1883, (o) {
      o.u32(view);
      o.each(lot.length, (n0) => _putPhoneLine(o, lot[n0]));
      o.i64s(gone);
      o.flag(start);
      o.flag(last);
      o.maybe(floor, (v) => o.i64(v));
    }, (i) => _readPhonePage(i));

Future<void> listPagesEnd(int view) => _turn(1884, (o) => o.u32(view), (i) {});

/// All the rows on the first turn and then those that changed. None for a choice or links that stayed as they were.
Future<void> listShow(ListUpdate update) => _turn(1885, (o) => _putListUpdate(o, update), (i) {});

/// The list is gone.
Future<void> listEnd(int view) => _turn(1886, (o) => o.u32(view), (i) {});

Future<void> listMotion(int view, ListMotion motion) => _turn(1887, (o) {
      o.u32(view);
      o.u8(motion.index);
    }, (i) {});

/// A press that will read this row, including where the phone answers a little later.
Future<void> listPress(int view, String key) => _turn(1888, (o) {
      o.u32(view);
      o.text(key);
    }, (i) {});

/// Every unread row of the tab, including what has not yet been drawn. The same rule as its badge.
Future<List<String>> listReadAll(int view, String chosen) => _turn(1889, (o) {
      o.u32(view);
      o.text(chosen);
    }, (i) => [for (var n = i.u32(); n > 0; n--) i.text()]);

/// The screen may not have drawn a given person before marking the whole tab read.
Future<List<ListReadRow>> listReadRows(int view, String chosen) => _turn(1890, (o) {
      o.u32(view);
      o.text(chosen);
    }, (i) => [for (var n = i.u32(); n > 0; n--) _readListReadRow(i)]);

/// Conversations that can be selected as a group in this tab, regardless of its search.
Future<List<int>> listSelect(int view, String chosen) => _turn(1891, (o) {
      o.u32(view);
      o.text(chosen);
    }, (i) => i.i64s());

/// The new value of the pin, or none if the row has gone.
Future<bool?> listPin(int view, String key) => _turn(1892, (o) {
      o.u32(view);
      o.text(key);
    }, (i) => i.maybe(() => i.flag()));

/// The new value of the mute, or none if the row has gone.
Future<bool?> listMute(int view, String key) => _turn(1893, (o) {
      o.u32(view);
      o.text(key);
    }, (i) => i.maybe(() => i.flag()));

/// The new archive state of the row.
Future<bool?> listArchive(int view, String key) => _turn(1894, (o) {
      o.u32(view);
      o.text(key);
    }, (i) => i.maybe(() => i.flag()));

/// The sizes of the tabs and what Mark all read would read, in each.
Stream<List<ListBadge>> badges(int view) => _watch(1895, (o) => o.u32(view), (i) => [for (var n = i.u32(); n > 0; n--) _readListBadge(i)]);

/// The chosen tab and search of one open list, in order. Remove the changed and gone keys, then insert in the places given.
Stream<ListNews> chatList(int view) => _watch(1896, (o) => o.u32(view), (i) => _readListNews(i));

/// Opens a chat under a number of the caller's. `own` is its conversation where the core has that, whose newest `most`
/// messages are read; those of any other come by [`open_chat_put`].
Future<void> openChat({required int chat, int? own, required ChatKind kind, required bool folds, required int most, required List<Ahead> calendar}) => _turn(1955, (o) {
      o.u32(chat);
      o.maybe(own, (v) => o.i64(v));
      o.u8(kind.index);
      o.flag(folds);
      o.u32(most);
      o.each(calendar.length, (n0) => _putAhead(o, calendar[n0]));
    }, (i) {});

/// It is found to be of another kind, or its reactions are put on their messages now, or no longer.
Future<void> openChatAs({required int chat, required ChatKind kind, required bool folds}) => _turn(1956, (o) {
      o.u32(chat);
      o.u8(kind.index);
      o.flag(folds);
    }, (i) {});

/// Messages that came or are not as they were, the oldest first, and the keys of those that are gone. `older`: whether
/// there are older ones than those here, which is said as they are read.
Future<void> openChatPut({required int chat, required List<Said> put, required List<String> gone, bool? older}) => _turn(1957, (o) {
      o.u32(chat);
      o.each(put.length, (n0) => _putSaid(o, put[n0]));
      o.each(gone.length, (n0) => o.text(gone[n0]));
      o.maybe(older, (v) => o.flag(v));
    }, (i) {});

/// The animation has ended. Keep the source row until the device confirms
/// deletion, so a refusal needs no second phone read or rollback.
Future<OpenDelete> openChatDelete({required int chat, required String key, required int at, required String words}) => _turn(1958, (o) {
      o.u32(chat);
      o.text(key);
      o.i64(at);
      o.text(words);
    }, (i) => _readOpenDelete(i));

/// A later edit or a replacement page belongs to a different request.
/// Never drop its row on an old completion, even when the id matches.
Future<bool> openChatDeleted({required int chat, required int ticket, required bool accepted}) => _turn(1959, (o) {
      o.u32(chat);
      o.u32(ticket);
      o.flag(accepted);
    }, (i) => i.flag());

/// The names in the words of a handed-over message. An empty list takes off those it had.
Future<void> openChatNames(int chat, List<RowNames> named) => _turn(1960, (o) {
      o.u32(chat);
      o.each(named.length, (n0) => _putRowNames(o, named[n0]));
    }, (i) {});

/// The lines that stand among its messages and are none, all of them. One is shown once the messages of its time are.
Future<void> openChatLines(int chat, List<Said> lines) => _turn(1961, (o) {
      o.u32(chat);
      o.each(lines.length, (n0) => _putSaid(o, lines[n0]));
    }, (i) {});

/// Reads the `most` messages before those that are here, where the core has them.
Future<void> openChatOlder(int chat, int most) => _turn(1962, (o) {
      o.u32(chat);
      o.u32(most);
    }, (i) {});

/// Shows a message as on its way, until it comes as sent or was not heard of for too long. One that failed is taken away as
/// any other.
Future<void> openChatSends(int chat, Said said) => _turn(1963, (o) {
      o.u32(chat);
      _putSaid(o, said);
    }, (i) {});

/// The chat is in front of the person: whether there is anything in it to be told read.
Future<bool> openChatRead(int chat) => _turn(1964, (o) => o.u32(chat), (i) => i.flag());

Future<void> openChatEnd(int chat) => _turn(1965, (o) => o.u32(chat), (i) {});

/// What is in an open chat, once that is known.
Stream<OpenNews> openChatRows(int chat) => _watch(1966, (o) => o.u32(chat), (i) => _readOpenNews(i));

/// Someone began or stopped typing, or said again that they still are.
Future<void> typingHeard({required String chat, required String who, required bool on, int? at}) => _turn(2053, (o) {
      o.text(chat);
      o.text(who);
      o.flag(on);
      o.maybe(at, (v) => o.i64(v));
    }, (i) {});

/// The account or device changed.
Future<void> typingClear() => _turn(2054, (o) {}, (i) {});

/// Those whose indication has not expired.
Stream<List<String>> typingIn(String chat) => _watch(2055, (o) => o.text(chat), (i) => [for (var n = i.u32(); n > 0; n--) i.text()]);

/// Begins with what was kept, and does what became due meanwhile.
Future<void> laterBegin() => _turn(2108, (o) {}, (i) {});

/// Keeps a message to go at a time, and answers what it is known by.
Future<String> schedule({required String kind, required String target, required String who, required String text, required int at}) => _turn(2109, (o) {
      o.text(kind);
      o.text(target);
      o.text(who);
      o.text(text);
      o.i64(at);
    }, (i) => i.text());

Future<void> scheduleCancel(String id) => _turn(2110, (o) => o.text(id), (i) {});

/// Only change the exact entry that opened the picker. A failed send replaces the entry even
/// if it fails with the same reason and the same number of tries.
Future<bool> scheduleMove({required String id, required int revision, required int at}) => _turn(2111, (o) {
      o.text(id);
      o.u32(revision);
      o.i64(at);
    }, (i) => i.flag());

/// Sends one now, however often it failed, where it is still there and not on its way.
Future<void> scheduleNow(String id) => _turn(2112, (o) => o.text(id), (i) {});

/// One that was asked to be sent ([`planned_due`]) went, or `failed` says why it did not.
Future<void> scheduleWent(String id, String? failed) => _turn(2113, (o) {
      o.text(id);
      o.maybe(failed, (v) => o.text(v));
    }, (i) {});

/// Puts a chat away until a time, or one of its messages with its words. `title` is what the chat is called.
Future<void> snooze({required String key, required int until, required String title, required String words}) => _turn(2114, (o) {
      o.text(key);
      o.i64(until);
      o.text(title);
      o.text(words);
    }, (i) {});

/// Brings one back now, and nobody is told.
Future<void> unsnooze(String key) => _turn(2115, (o) => o.text(key), (i) {});

/// A chat was opened: it goes back to its place.
Future<void> snoozeOpened(String chat) => _turn(2116, (o) => o.text(chat), (i) {});

/// A message that is back was shown, or put away for good.
Future<void> snoozeDismiss(String key) => _turn(2117, (o) => o.text(key), (i) {});

/// Takes over what another device of the account has put away in spaces, and until when: all of it, so what it had before
/// and no longer has is back.
Future<void> snoozeMirror(List<PutAway> away) => _turn(2118, (o) => o.each(away.length, (n0) => _putPutAway(o, away[n0])), (i) {});

/// The messages that wait, the soonest first.
Stream<List<ScheduledMessage>> scheduled() => _watch(2119, (o) {}, (i) => [for (var n = i.u32(); n > 0; n--) _readScheduledMessage(i)]);

Stream<Away> snoozed() => _watch(2120, (o) {}, (i) => _readAway(i));

Future<void> personalSpacesBegin() => _turn(2131, (o) {}, (i) {});

Future<void> personalSpacesEnd() => _turn(2132, (o) {}, (i) {});

/// The seeds currently on the device, including those that came with circles.
Future<void> spacesPresent(List<String> seeds) => _turn(2133, (o) => o.each(seeds.length, (n0) => o.text(seeds[n0])), (i) {});

Future<CallChannel> spaceMake({required String name, required String owner, required SpaceKind kind}) => _turn(2134, (o) {
      o.text(name);
      o.text(owner);
      o.u8(kind.index);
    }, (i) => _readCallChannel(i));

Future<bool> spaceTake(CallChannel space, bool fromPhone) => _turn(2135, (o) {
      _putCallChannel(o, space);
      o.flag(fromPhone);
    }, (i) => i.flag());

Future<void> spaceForget(String seed, bool mine) => _turn(2136, (o) {
      o.text(seed);
      o.flag(mine);
    }, (i) {});

/// Removes first, then takes only spaces newer than their last removal.
Future<List<String>> spacesTakeStandings(List<SpaceTime> left, List<SpaceHeld> held) => _turn(2137, (o) {
      o.each(left.length, (n0) => _putSpaceTime(o, left[n0]));
      o.each(held.length, (n0) => _putSpaceHeld(o, held[n0]));
    }, (i) => [for (var n = i.u32(); n > 0; n--) i.text()]);

Future<void> spaceArchive(String seed, bool on) => _turn(2138, (o) {
      o.text(seed);
      o.flag(on);
    }, (i) {});

Future<double> spaceVolume(String id, double volume) => _turn(2139, (o) {
      o.text(id);
      o.f64(volume);
    }, (i) => i.f64());

Future<void> spaceSilence(String id, bool on) => _turn(2140, (o) {
      o.text(id);
      o.flag(on);
    }, (i) {});

Future<void> spaceSeen(String room) => _turn(2141, (o) => o.text(room), (i) {});

Future<void> spaceListen(String seed, int? newest) => _turn(2142, (o) {
      o.text(seed);
      o.maybe(newest, (v) => o.i64(v));
    }, (i) {});

Future<bool> spaceMarkRead({required String seed, int? newest, required bool local}) => _turn(2143, (o) {
      o.text(seed);
      o.maybe(newest, (v) => o.i64(v));
      o.flag(local);
    }, (i) => i.flag());

Stream<PersonalSpaces> personalSpaces() => _watch(2144, (o) {}, (i) => _readPersonalSpaces(i));

/// Forget the run's key and outstanding requests across account changes.
Future<void> spaceTextEnd() => _turn(2311, (o) {}, (i) {});

Future<TextActions?> spaceTextAdd({required TextSpace space, required String name, required String number, String? member}) => _turn(2312, (o) {
      _putTextSpace(o, space);
      o.text(name);
      o.text(number);
      o.maybe(member, (v) => o.text(v));
    }, (i) => i.maybe(() => _readTextActions(i)));

Future<TextActions> spaceTextRemove({required TextSpace space, required String number, required bool tell}) => _turn(2313, (o) {
      _putTextSpace(o, space);
      o.text(number);
      o.flag(tell);
    }, (i) => _readTextActions(i));

Future<List<String>> spaceTextAsk(TextSpace space, List<String> present) => _turn(2314, (o) {
      _putTextSpace(o, space);
      o.each(present.length, (n0) => o.text(present[n0]));
    }, (i) => [for (var n = i.u32(); n > 0; n--) i.text()]);

/// Only the named phone may ask; only a person asked in this space may give it a number, once per run.
Future<TextActions?> spaceTextSignal(TextSignalInput input) => _turn(2315, (o) => _putTextSignalInput(o, input), (i) => i.maybe(() => _readTextActions(i)));

/// Start one independent phone send for each fresh line in order.
/// The recipients of each line are texted one after the other.
Future<List<TextStep>> spaceTextForward(TextSpace space, List<TextLine> fresh) => _turn(2316, (o) {
      _putTextSpace(o, space);
      o.each(fresh.length, (n0) => _putTextLine(o, fresh[n0]));
    }, (i) => [for (var n = i.u32(); n > 0; n--) _readTextStep(i)]);

Future<TextActions?> spaceTextReceive({required TextSpace space, required String number, required List<ReceivedText> got}) => _turn(2317, (o) {
      _putTextSpace(o, space);
      o.text(number);
      o.each(got.length, (n0) => _putReceivedText(o, got[n0]));
    }, (i) => i.maybe(() => _readTextActions(i)));

/// Begins with what is kept of spaces in the device's database, which is at `file` where nothing else opened it yet;
/// without one, in the blocks the core began with.
Future<void> roomsBegin(String? file) => _turn(2406, (o) => o.maybe(file, (v) => o.text(v)), (i) {});

/// Tells which ids people had before, each with the one it is now; and what someone is called whose name is unfit to
/// show, with `{id}` for the start of their id.
Future<void> roomsNames({required List<String> was, required List<String> now, required String standIn}) => _turn(2407, (o) {
      o.each(was.length, (n0) => o.text(was[n0]));
      o.each(now.length, (n0) => o.text(now[n0]));
      o.text(standIn);
    }, (i) {});

/// Takes in what an earlier version kept of a space, or wrote since: the file with its messages, the one beside it,
/// and the app's choices about it, as they are. That is done before anything of the space is heard.
Future<void> roomTakeOld({required String space, Uint8List? file, Uint8List? tail, required List<Kept> choices}) => _turn(2408, (o) {
      o.text(space);
      o.maybe(file, (v) => o.bytes(v));
      o.maybe(tail, (v) => o.bytes(v));
      o.each(choices.length, (n0) => _putKept(o, choices[n0]));
    }, (i) {});

/// Reads of an actual snapshot and tail distinguish an unavailable
/// file from a missing one. Other room choices are independent.
Future<void> roomTakeFiles({required String space, required bool readable, Uint8List? file, Uint8List? tail, required List<Kept> choices}) => _turn(2409, (o) {
      o.text(space);
      o.flag(readable);
      o.maybe(file, (v) => o.bytes(v));
      o.maybe(tail, (v) => o.bytes(v));
      o.each(choices.length, (n0) => _putKept(o, choices[n0]));
    }, (i) {});

/// After a restart the device must check the files again before exporting.
Future<bool> roomFilesChecked(String space) => _turn(2410, (o) => o.text(space), (i) => i.flag());

/// No export mark may survive a failed write. Read again before retry.
Future<void> roomFileWriteFailed(String space) => _turn(2411, (o) => o.text(space), (i) {});

/// What an earlier version would not find of a space as it is now, as choices of the app. The one that is named
/// `hangout_<space>_m` is the file with its messages, written whole before the one beside it is deleted.
Future<List<Kept>> roomGiveOld(String space) => _turn(2412, (o) => o.text(space), (i) => [for (var n = i.u32(); n > 0; n--) _readKept(i)]);

/// The newest messages kept of a space, whether it has a room now or not. The oldest first.
Future<List<RoomMessage>> roomMessages(String space, int most) => _turn(2413, (o) {
      o.text(space);
      o.u32(most);
    }, (i) => [for (var n = i.u32(); n > 0; n--) _readRoomMessage(i)]);

/// Lets go of all that is kept of every space, and of their rooms.
Future<void> roomsForget() => _turn(2414, (o) {}, (i) {});

/// Begins a room, which goes by the number `room` from now on: the app's choice, and the same when the core is opened
/// anew, so that whatever watches the room goes on.
Future<void> roomBegin({required int room, required RoomSeat seat, required RoomSpace space, required RoomFacts facts, required RoomWho who}) => _turn(2415, (o) {
      o.u32(room);
      _putRoomSeat(o, seat);
      _putRoomSpace(o, space);
      _putRoomFacts(o, facts);
      _putRoomWho(o, who);
    }, (i) {});

/// Leaves a room and lets go of it. What it kept stays.
Future<void> roomEnd(int room) => _turn(2416, (o) => o.u32(room), (i) {});

/// Tells what became of the space: it is of another kind, or open to websites, or no longer.
Future<void> roomSpace(int room, RoomSpace space) => _turn(2417, (o) {
      o.u32(room);
      _putRoomSpace(o, space);
    }, (i) {});

/// Tells what the circles know of the space, whenever that changes.
Future<void> roomFacts(int room, RoomFacts facts) => _turn(2418, (o) {
      o.u32(room);
      _putRoomFacts(o, facts);
    }, (i) {});

/// Tells whether the newest key of the space is missing here: what is said there waits for it. It is told too when
/// any key came.
Future<void> roomLocked(int room, bool locked) => _turn(2419, (o) {
      o.u32(room);
      o.flag(locked);
    }, (i) {});

/// Tells the room who this device's person is now. It is said again each time, for it is taken as true for a while.
Future<void> roomWho(int room, RoomWho who) => _turn(2420, (o) {
      o.u32(room);
      _putRoomWho(o, who);
    }, (i) {});

/// Goes into the room on the relay, and stays there until it is closed.
Future<void> roomOpen(int room) => _turn(2421, (o) => o.u32(room), (i) {});

Future<void> roomClose(int room) => _turn(2422, (o) => o.u32(room), (i) {});

/// This device is in the room on the relay, though that was not waited for any more: with these.
Future<void> roomJoined(int room, List<String> there) => _turn(2423, (o) {
      o.u32(room);
      o.each(there.length, (n0) => o.text(there[n0]));
    }, (i) {});

/// The relay is gone, and the room with it.
Future<void> roomDropped(int room) => _turn(2424, (o) => o.u32(room), (i) {});

Future<void> roomCame(int room, String id) => _turn(2425, (o) {
      o.u32(room);
      o.text(id);
    }, (i) {});

Future<void> roomWent(int room, String id) => _turn(2426, (o) {
      o.u32(room);
      o.text(id);
    }, (i) {});

/// What was said in the room, in the order it came. What the relay kept comes a few hundred at a time: each is checked, and
/// everything else waits for the turn to end.
Future<void> roomHeard(int room, List<RoomPacket> packets) => _turn(2427, (o) {
      o.u32(room);
      o.each(packets.length, (n0) => _putRoomPacket(o, packets[n0]));
    }, (i) {});

/// The relay handed over all it had kept of the room up to `mark`. `room_kept` says whether all of that is kept here too,
/// once that is known.
Future<void> roomCaughtUp(int room, int mark) => _turn(2428, (o) {
      o.u32(room);
      o.i64(mark);
    }, (i) {});

/// Asks the relay and those who are there for everything again. `room_done` says whether all of it came.
Future<void> roomAgain(int room, int task) => _turn(2429, (o) {
      o.u32(room);
      o.u32(task);
    }, (i) {});

/// Says again what this person said in a blend in the last month, for its key was another than the others had.
/// Whether that was done.
Future<bool> roomSayAgain(int room) => _turn(2430, (o) => o.u32(room), (i) => i.flag());

/// Says a message, given as it is said in the room: a poll, a file and an agent's word are messages too. What `draft`
/// lacks of its id, its time, its writer's name and what it answers is filled in. Of an agent's the app has found out
/// that it may, and to one that is paid for, or that pages read, it has added what shows so (`pr` and `im`). Whether it
/// is said.
Future<bool> roomSay(int room, String draft) => _turn(2431, (o) {
      o.u32(room);
      o.text(draft);
    }, (i) => i.flag());

/// Whether `room_say` would say it, for one that is to be paid for first.
Future<bool> roomMaySay(int room, String draft) => _turn(2432, (o) {
      o.u32(room);
      o.text(draft);
    }, (i) => i.flag());

/// Changes the words of a message, with whom they mention as a message has it.
Future<bool> roomEdit({required int room, required String id, required String words, required String mentions}) => _turn(2433, (o) {
      o.u32(room);
      o.text(id);
      o.text(words);
      o.text(mentions);
    }, (i) => i.flag());

/// Takes a message away, out of the chat or from among those that wait for a moderator.
Future<bool> roomDelete(int room, String id) => _turn(2434, (o) {
      o.u32(room);
      o.text(id);
    }, (i) => i.flag());

Future<bool> roomVote({required int room, required String poll, required List<int> choices}) => _turn(2435, (o) {
      o.u32(room);
      o.text(poll);
      o.i64s(choices);
    }, (i) => i.flag());

/// Puts an emoji on a message, or takes it off again.
Future<bool> roomReact({required int room, required String id, required String emoji}) => _turn(2436, (o) {
      o.u32(room);
      o.text(id);
      o.text(emoji);
    }, (i) => i.flag());

/// Tells the others of a tip this person gave.
Future<void> roomTip({required int room, required String id, required String tip, required int amount}) => _turn(2437, (o) {
      o.u32(room);
      o.text(id);
      o.text(tip);
      o.i64(amount);
    }, (i) {});

/// Says something another part of the app has to say there, as a packet in JSON: that somebody is typing, a picture,
/// what a blend's circles tell one another. `keep`: for those who come later too.
Future<void> roomTell({required int room, required String packet, required bool keep}) => _turn(2438, (o) {
      o.u32(room);
      o.text(packet);
      o.flag(keep);
    }, (i) {});

/// In a space open to websites, has a message that is to be said be the circle's alone.
Future<void> roomKeepInside(int room, String id) => _turn(2439, (o) {
      o.u32(room);
      o.text(id);
    }, (i) {});

/// Describes the space, or puts a message on top of it; without words neither. As with all that follow, `room_done`
/// says with the `task`'s number whether it was done.
Future<void> roomSetAbout({required int room, required int task, required String words}) => _turn(2440, (o) {
      o.u32(room);
      o.u32(task);
      o.text(words);
    }, (i) {});

Future<void> roomSetPin({required int room, required int task, required String id}) => _turn(2441, (o) {
      o.u32(room);
      o.u32(task);
      o.text(id);
    }, (i) {});

/// Gives somebody a role.
Future<void> roomSetRole({required int room, required int task, required String id, required String role}) => _turn(2442, (o) {
      o.u32(room);
      o.u32(task);
      o.text(id);
      o.text(role);
    }, (i) {});

/// Has the space's `owner`, by the key they had before, make `id` an admin.
Future<void> roomGrant({required int room, required int task, required Uint8List owner, required String id}) => _turn(2443, (o) {
      o.u32(room);
      o.u32(task);
      o.bytes(owner);
      o.text(id);
    }, (i) {});

Future<void> roomMute({required int room, required int task, required String id, required bool on}) => _turn(2444, (o) {
      o.u32(room);
      o.u32(task);
      o.text(id);
      o.flag(on);
    }, (i) {});

/// Puts somebody out of the space, who may come in again.
Future<bool> roomRemove(int room, String id) => _turn(2445, (o) {
      o.u32(room);
      o.text(id);
    }, (i) => i.flag());

Future<void> roomBan({required int room, required int task, required String id, required bool on}) => _turn(2446, (o) {
      o.u32(room);
      o.u32(task);
      o.text(id);
      o.flag(on);
    }, (i) {});

/// Makes a role, given in JSON as a roster has it, or changes the one with its id.
Future<void> roomSaveRole({required int room, required int task, required String role}) => _turn(2447, (o) {
      o.u32(room);
      o.u32(task);
      o.text(role);
    }, (i) {});

Future<void> roomDeleteRole({required int room, required int task, required String id}) => _turn(2448, (o) {
      o.u32(room);
      o.u32(task);
      o.text(id);
    }, (i) {});

/// Has only some speak in the space and the rest listen, or everyone speak again.
Future<void> roomSetStage({required int room, required int task, required bool on}) => _turn(2449, (o) {
      o.u32(room);
      o.u32(task);
      o.flag(on);
    }, (i) {});

/// The role of whoever is given none.
Future<void> roomSetNewcomer({required int room, required int task, required String role}) => _turn(2450, (o) {
      o.u32(room);
      o.u32(task);
      o.text(role);
    }, (i) {});

/// Sets the automod's rules, given in JSON.
Future<void> roomSetAutomod({required int room, required int task, required String rules}) => _turn(2451, (o) {
      o.u32(room);
      o.u32(task);
      o.text(rules);
    }, (i) {});

/// Lets a message through that waits for a moderator.
Future<void> roomApprove({required int room, required int task, required String id}) => _turn(2452, (o) {
      o.u32(room);
      o.u32(task);
      o.text(id);
    }, (i) {});

/// What a room has to show.
Stream<RoomShows> room(int number) => _watch(2453, (o) => o.u32(number), (i) => _readRoomShows(i));

/// Takes a call in before the microphone starts.
Future<void> callBegin({required int call, required CallChannel channel, required CallSeat seat}) => _turn(2464, (o) {
      o.u32(call);
      _putCallChannel(o, channel);
      _putCallSeat(o, seat);
    }, (i) {});

/// The keys the chat of this one blend holds, with the time its newest came.
Future<void> callBlend({required int call, required List<int> epochs, required List<Uint8List> keys, required int newestAt}) => _turn(2465, (o) {
      o.u32(call);
      o.i64s(epochs);
      o.each(keys.length, (n0) => o.bytes(keys[n0]));
      o.i64(newestAt);
    }, (i) {});

Future<void> callRights(int call, CallRights rights) => _turn(2466, (o) {
      o.u32(call);
      _putCallRights(o, rights);
    }, (i) {});

Future<void> callEnter({required int call, required bool video, required bool moving}) => _turn(2467, (o) {
      o.u32(call);
      o.flag(video);
      o.flag(moving);
    }, (i) {});

Future<void> callStarted(int call) => _turn(2468, (o) => o.u32(call), (i) {});

Future<void> callEntered(int call, List<String> there) => _turn(2469, (o) {
      o.u32(call);
      o.each(there.length, (n0) => o.text(there[n0]));
    }, (i) {});

Future<void> callLeave(int call, bool quiet) => _turn(2470, (o) {
      o.u32(call);
      o.flag(quiet);
    }, (i) {});

Future<void> callEvent({required int call, required CallEvent event, required String person, required List<String> there}) => _turn(2471, (o) {
      o.u32(call);
      o.u8(event.index);
      o.text(person);
      o.each(there.length, (n0) => o.text(there[n0]));
    }, (i) {});

/// A packet from the room, still sealed.
Future<void> callPacket({required int call, required String from, required Uint8List sealed}) => _turn(2472, (o) {
      o.u32(call);
      o.text(from);
      o.bytes(sealed);
    }, (i) {});

Future<void> callDescribed({required int call, required int line, required String words}) => _turn(2473, (o) {
      o.u32(call);
      o.u32(line);
      o.text(words);
    }, (i) {});

Future<void> callCandidate({required int call, required int line, required String candidate}) => _turn(2474, (o) {
      o.u32(call);
      o.u32(line);
      o.text(candidate);
    }, (i) {});

/// A scheduled check also answers when none of the paths changed. An update from
/// an individual connection in the meantime does not complete that check.
Future<void> callPaths({required int call, required List<CallPath> paths, required bool checked}) => _turn(2475, (o) {
      o.u32(call);
      o.each(paths.length, (n0) => _putCallPath(o, paths[n0]));
      o.flag(checked);
    }, (i) {});

Future<void> callChange({required int call, required CallAction action, required bool on}) => _turn(2476, (o) {
      o.u32(call);
      o.u8(action.index);
      o.flag(on);
    }, (i) {});

Future<bool> callShare(int call, bool sound) => _turn(2477, (o) {
      o.u32(call);
      o.flag(sound);
    }, (i) => i.flag());

Future<void> callSharing({required int call, required bool on, required bool sound}) => _turn(2478, (o) {
      o.u32(call);
      o.flag(on);
      o.flag(sound);
    }, (i) {});

Future<void> callRecord(int call, CallRecording? recording) => _turn(2479, (o) {
      o.u32(call);
      o.maybe(recording, (v) => _putCallRecording(o, v));
    }, (i) {});

Future<void> callConsent({required int call, required String id, required bool yes}) => _turn(2480, (o) {
      o.u32(call);
      o.text(id);
      o.flag(yes);
    }, (i) {});

Future<void> callCaption({required int call, required String words, required bool done}) => _turn(2481, (o) {
      o.u32(call);
      o.text(words);
      o.flag(done);
    }, (i) {});

Future<void> callAudioSignal(int call, AudioSignal signal) => _turn(2482, (o) {
      o.u32(call);
      _putAudioSignal(o, signal);
    }, (i) {});

Future<void> callSay(int call, String packet) => _turn(2483, (o) {
      o.u32(call);
      o.text(packet);
    }, (i) {});

/// A gesture. Its number follows the finger even if another one comes down before it is lifted.
Future<void> callWhisper({required int call, required int gesture, required WhisperAction action, required String person, required bool able}) => _turn(2484, (o) {
      o.u32(call);
      o.u32(gesture);
      o.u8(action.index);
      o.text(person);
      o.flag(able);
    }, (i) {});

/// What changed in the call. Nothing crosses for another caption or frame of audio.
Stream<CallNews> callNews(int call) => _watch(2485, (o) => o.u32(call), (i) => _readCallNews(i));

/// Starts watching for calls elsewhere. A device that is not watching can still send a command.
Future<void> remoteBegin({required String device, required String name, required bool watch, required bool probe}) => _turn(2489, (o) {
      o.text(device);
      o.text(name);
      o.flag(watch);
      o.flag(probe);
    }, (i) {});

Future<void> remoteEnd() => _turn(2490, (o) {}, (i) {});

Future<void> remoteHere(RemoteVoice? here) => _turn(2491, (o) => o.maybe(here, (v) => _putRemoteVoice(o, v)), (i) {});

Future<void> remoteBack() => _turn(2492, (o) {}, (i) {});

Future<void> remoteHeard({required bool mine, required int time, required String packet}) => _turn(2493, (o) {
      o.flag(mine);
      o.i64(time);
      o.text(packet);
    }, (i) {});

Future<void> remoteAsk({required String device, required RemoteCommand command, required int value}) => _turn(2494, (o) {
      o.text(device);
      o.u8(command.index);
      o.i64(value);
    }, (i) {});

Future<void> remoteMoved(String device, String room) => _turn(2495, (o) {
      o.text(device);
      o.text(room);
    }, (i) {});

Future<void> remoteHide(String device) => _turn(2496, (o) => o.text(device), (i) {});

Stream<RemoteCalls?> remoteCalls() => _watch(2497, (o) {}, (i) => i.maybe(() => _readRemoteCalls(i)));

Future<void> ringsBegin(String me, List<String> own) => _turn(2501, (o) {
      o.text(me);
      o.each(own.length, (n0) => o.text(own[n0]));
    }, (i) {});

Future<void> ringMoved(CallChannel channel) => _turn(2502, (o) => _putCallChannel(o, channel), (i) {});

Future<void> ringNoted(String? empty) => _turn(2503, (o) => o.maybe(empty, (v) => o.text(v)), (i) {});

Future<void> ringOffer(CallChannel channel, String from) => _turn(2504, (o) {
      _putCallChannel(o, channel);
      o.text(from);
    }, (i) {});

Future<void> ringTaken(String seed) => _turn(2505, (o) => o.text(seed), (i) {});

Future<void> ringDismiss(String seed) => _turn(2506, (o) => o.text(seed), (i) {});

/// The room this device must come into before it can ring a friend.
Future<RingStart> ringFriend({required String me, required CallFriend friend, required bool video}) => _turn(2507, (o) {
      o.text(me);
      _putCallFriend(o, friend);
      o.flag(video);
    }, (i) => _readRingStart(i));

Future<List<RingSend>> ringGroup({required String me, required String id, required List<String> members, required String name}) => _turn(2508, (o) {
      o.text(me);
      o.text(id);
      o.each(members.length, (n0) => o.text(members[n0]));
      o.text(name);
    }, (i) => [for (var n = i.u32(); n > 0; n--) _readRingSend(i)]);

Future<void> ringGroupSent(String id, int reached) => _turn(2509, (o) {
      o.text(id);
      o.u32(reached);
    }, (i) {});

Future<void> ringJoining(CallChannel channel) => _turn(2510, (o) => _putCallChannel(o, channel), (i) {});

Future<RingSend?> ringCameIn(String room, String name) => _turn(2511, (o) {
      o.text(room);
      o.text(name);
    }, (i) => i.maybe(() => _readRingSend(i)));

/// A late answer for a previous ring is of no use for this one.
Future<void> ringSent(String number, bool reached) => _turn(2512, (o) {
      o.text(number);
      o.flag(reached);
    }, (i) {});

Future<void> ringMet(String room) => _turn(2513, (o) => o.text(room), (i) {});

Future<void> ringLeft(String room) => _turn(2514, (o) => o.text(room), (i) {});

/// An answer from the system call screen can arrive after the ring has gone.
Future<void> ringAnswered(CallRing ring) => _turn(2515, (o) => _putCallRing(o, ring), (i) {});

Future<void> ringHeard(IncomingRing incoming) => _turn(2516, (o) => _putIncomingRing(o, incoming), (i) {});

Stream<String?> movedRoom() => _watch(2517, (o) {}, (i) => i.maybe(() => i.text()));

Stream<CallRings> callRings() => _watch(2518, (o) {}, (i) => _readCallRings(i));

Future<void> deckBegin({required int call, required String me, required bool opens}) => _turn(2533, (o) {
      o.u32(call);
      o.text(me);
      o.flag(opens);
    }, (i) {});

Future<void> deckEnd(int call) => _turn(2534, (o) => o.u32(call), (i) {});

Future<DeckChange?> deckHeard({required int call, SongHeard? heard, required int now}) => _turn(2535, (o) {
      o.u32(call);
      o.maybe(heard, (v) => _putSongHeard(o, v));
      o.i64(now);
    }, (i) => i.maybe(() => _readDeckChange(i)));

Future<DeckChange?> deckAsk({required int call, required String from, required String data, required int now}) => _turn(2536, (o) {
      o.u32(call);
      o.text(from);
      o.text(data);
      o.i64(now);
    }, (i) => i.maybe(() => _readDeckChange(i)));

Future<DeckChange?> deckAdd({required int call, required String by, required SongInfo song, required int now}) => _turn(2537, (o) {
      o.u32(call);
      o.text(by);
      _putSongInfo(o, song);
      o.i64(now);
    }, (i) => i.maybe(() => _readDeckChange(i)));

Future<DeckChange?> deckKnown({required int call, required int id, required SongInfo song, required int now}) => _turn(2538, (o) {
      o.u32(call);
      o.i64(id);
      _putSongInfo(o, song);
      o.i64(now);
    }, (i) => i.maybe(() => _readDeckChange(i)));

/// Begins with what was kept: the texts, copies and read marks that nobody said they have, and the askings of the
/// account's other devices that are open. What is of the conversations waits until those are open. `phone`: this device
/// keeps the records for numbers and acts on them. Any other goes by usernames alone.
Future<void> friendsBegin(bool phone, Routes routes) => _turn(2773, (o) {
      o.flag(phone);
      _putRoutes(o, routes);
    }, (i) {});

Future<void> friendsEnd() => _turn(2774, (o) {}, (i) {});

/// The account is signed out of: what is left of its copies, its marks and its catching up is nobody's.
Future<void> friendsForget() => _turn(2775, (o) {}, (i) {});

/// Something about the routes or the people changed, and the routes are as they say now.
Future<void> friendsRoutes(Routes routes) => _turn(2776, (o) => _putRoutes(o, routes), (i) {});

/// What went to an install and is still waiting for its answer, as it went. It said that it never came.
Future<Uint8List?> friendsHeldFor(String to, String id) => _turn(2777, (o) {
      o.text(to);
      o.text(id);
    }, (i) => i.maybe(() => i.bytes()));

/// Looks whether a relay answers, where that is not known. The person sees something that friends could be offered in.
Future<void> friendsLook() => _turn(2778, (o) {}, (i) {});

/// Asks someone to be friends. Where no key of theirs is here this phone's goes first, and the asking waits for
/// theirs. [`friends_did`] says when it is done, as for all that has a ticket.
Future<void> contactAdd(int ticket, String address) => _turn(2779, (o) {
      o.u32(ticket);
      o.text(address);
    }, (i) {});

Future<void> contactAccept(String address) => _turn(2780, (o) => o.text(address), (i) {});

Future<void> contactDecline(String address) => _turn(2781, (o) => o.text(address), (i) {});

/// Stops being friends, or takes the asking back.
Future<void> contactRemove(String address) => _turn(2782, (o) => o.text(address), (i) {});

/// Sends words to a friend, or keeps them with the person's notes. It did not go where this is no friend, where no route
/// is up that costs nothing, or where every route refused it, one of them maybe saying why. `tune`: the person's own.
Future<void> friendSend({required int ticket, required String address, required String words, String? tune}) => _turn(2783, (o) {
      o.u32(ticket);
      o.text(address);
      o.text(words);
      o.maybe(tune, (v) => o.text(v));
    }, (i) {});

/// Tells a friend who is using the app now that the person is typing to them, or has stopped; and whether they have the
/// conversation open, where that is to be said.
Future<void> friendTypes({required String address, required bool on, bool? here}) => _turn(2784, (o) {
      o.text(address);
      o.flag(on);
      o.maybe(here, (v) => o.flag(v));
    }, (i) {});

/// The person has read a conversation up to `at`, or a space, which is `s:` and its seed.
Future<void> friendsRead(String key, int at) => _turn(2785, (o) {
      o.text(key);
      o.i64(at);
    }, (i) {});

/// Friends were taken in from the account's kept copy. What they said was passed over while they were nobody here, so
/// all of it is asked for again.
Future<void> friendsCatchUpAgain() => _turn(2786, (o) {}, (i) {});

/// This device has just become one of an account's: it asks for all that the others hold.
Future<void> friendsNowOfAccount() => _turn(2787, (o) {}, (i) {});

/// A complete display snapshot from the very same records that select
/// the owners of installs. A phone only attaches names and photos to it.
Stream<FriendsDirectory> friendsDirectory() => _watch(2788, (o) {}, (i) => _readFriendsDirectory(i));

/// Where everyone stands, once the records have been read, and again each time they are.
Stream<FriendsNow> friends() => _watch(2789, (o) {}, (i) => _readFriendsNow(i));

/// Signs in with the cookies of a browser, that calls itself `agent` and was at `site`. X wants a passcode too. False
/// where one that it can't do without is missing, and nothing was begun.
Future<bool> linkedSignIn({required LinkedService network, required List<Cookie> cookies, required String passcode, required String agent, required String site}) => _turn(2819, (o) {
      o.u8(network.index);
      o.each(cookies.length, (n0) => _putCookie(o, cookies[n0]));
      o.text(passcode);
      o.text(agent);
      o.text(site);
    }, (i) => i.flag());

/// Has a code made that another device signs this one in by.
Future<void> linkedSignInByCode(LinkedService network) => _turn(2820, (o) => o.u8(network.index), (i) {});

/// Signs in with a phone number: WhatsApp gives a code to type there, and Telegram sends one.
Future<void> linkedSignInByPhone(LinkedService network, String number) => _turn(2821, (o) {
      o.u8(network.index);
      o.text(number);
    }, (i) {});

/// Signs in on a server of Matrix, by its name, its address or a whole id. `plain`: the person was asked, and goes on
/// though anyone on the way there can read it.
Future<void> linkedSignInAt({required String server, required String user, required String password, required bool plain}) => _turn(2822, (o) {
      o.text(server);
      o.text(user);
      o.text(password);
      o.flag(plain);
    }, (i) {});

/// The same in the browser, which comes back to `redirect` with what [`linked_came_back`] takes.
Future<void> linkedSignInByBrowser({required String server, required String redirect, required bool plain}) => _turn(2823, (o) {
      o.text(server);
      o.text(redirect);
      o.flag(plain);
    }, (i) {});

Future<void> linkedCameBack(String token) => _turn(2824, (o) => o.text(token), (i) {});

/// The code that Telegram sent, and the password the person set for their account there.
Future<void> linkedSendCode(String code) => _turn(2825, (o) => o.text(code), (i) {});

Future<void> linkedSendPassword(String password) => _turn(2826, (o) => o.text(password), (i) {});

/// The person begins to sign in to Telegram, or begins again from the number.
Future<void> linkedSignInThere(bool again) => _turn(2827, (o) => o.flag(again), (i) {});

/// The person left the sign-in.
Future<void> linkedLeaveSigning(LinkedService network) => _turn(2828, (o) => o.u8(network.index), (i) {});

/// Has the recovery key of the person's Matrix account sign this device.
Future<void> linkedUnlock(int number, String key) => _turn(2829, (o) {
      o.i64(number);
      o.text(key);
    }, (i) {});

/// Lets another device of the person's in to Telegram, by the link that it shows.
Future<void> linkedApprove(int number, String link) => _turn(2830, (o) {
      o.i64(number);
      o.text(link);
    }, (i) {});

/// Telegram is to look to its connection: the network under the device is another, or it was asleep.
Future<void> linkedLookToIt() => _turn(2831, (o) {}, (i) {});

/// Pins a chat on Telegram itself, or puts it away in the archive there.
Future<void> linkedPinChat({required int number, required String chat, required bool on}) => _turn(2832, (o) {
      o.i64(number);
      o.text(chat);
      o.flag(on);
    }, (i) {});

Future<void> linkedArchive({required int number, required String chat, required bool on}) => _turn(2833, (o) {
      o.i64(number);
      o.text(chat);
      o.flag(on);
    }, (i) {});

/// The person is in this app, or no longer.
Future<void> linkedIsHere(LinkedService network, bool on) => _turn(2834, (o) {
      o.u8(network.index);
      o.flag(on);
    }, (i) {});

/// Asks the helper of an account for something the account has no part in: `args` is a JSON object.
/// [`linked_answered`](crate::running::linked_answered) has the answer under `number`.
Future<void> linkedAsk({required LinkedService network, required int number, required String op, required String args}) => _turn(2835, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(op);
      o.text(args);
    }, (i) {});

/// The names the service knows for the people on one reaction.
Future<void> linkedReactors({required LinkedService network, required int number, required String chat, required String message, required String key, required List<String> users}) => _turn(2836, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(chat);
      o.text(message);
      o.text(key);
      o.each(users.length, (n0) => o.text(users[n0]));
    }, (i) {});

/// Looks up people in the network's own directory.
Future<void> linkedLookUp({required LinkedService network, required int number, required String query}) => _turn(2837, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(query);
    }, (i) {});

/// Blocks someone at the network itself, or no longer.
Future<void> linkedBlock({required LinkedService network, required int number, required String who, required bool on}) => _turn(2838, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(who);
      o.flag(on);
    }, (i) {});

Future<void> linkedBlocked(LinkedService network, int number) => _turn(2839, (o) {
      o.u8(network.index);
      o.i64(number);
    }, (i) {});

Future<void> linkedGroup({required LinkedService network, required int number, required String chat}) => _turn(2840, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(chat);
    }, (i) {});

Future<void> linkedChangeGroup({required LinkedService network, required int number, required String chat, required LinkedGroupChange change}) => _turn(2841, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(chat);
      _putLinkedGroupChange(o, change);
    }, (i) {});

/// Checks the helper named by this build each time it is to start.
Future<HelperWork> helperWant({required String name, required HelperFilePin pin, int? size}) => _turn(2859, (o) {
      o.text(name);
      _putHelperFilePin(o, pin);
      o.maybe(size, (v) => o.i64(v));
    }, (i) => _readHelperWork(i));

/// A file operation finished. Neither a partial file nor an unchecked one is ever handed back to run.
Future<HelperWork> helperDid({required String name, required HelperTask task, required int size, required String sha}) => _turn(2860, (o) {
      o.text(name);
      o.u8(task.index);
      o.i64(size);
      o.text(sha);
    }, (i) => _readHelperWork(i));

/// The caller stopped waiting or could not finish a file operation.
Future<void> helperCancel(String name) => _turn(2861, (o) => o.text(name), (i) {});

/// Begins an account with what is kept of it in the device's database. The file `old_form` has it as an older version of
/// the app keeps it, and is taken in where such a version wrote it. `off` and `hidden` are the workspaces the person
/// switched off, and took off the rail. `leaving`: it was signed out of, and no helper was told of that. `client` is for
/// Telegram alone. What the app keeps of messages that were chosen comes back, as it was last given to [`linked_keep_chosen`].
Future<String?> linkedBegin({required LinkedService network, String? oldForm, required List<String> off, required List<String> hidden, required bool leaving, LinkedClient? client}) => _turn(3030, (o) {
      o.u8(network.index);
      o.maybe(oldForm, (v) => o.text(v));
      o.each(off.length, (n0) => o.text(off[n0]));
      o.each(hidden.length, (n0) => o.text(hidden[n0]));
      o.flag(leaving);
      o.maybe(client, (v) => _putLinkedClient(o, v));
    }, (i) => i.maybe(() => i.text()));

/// Lets go of an account, which stays kept.
Future<void> linkedEnd(LinkedService network) => _turn(3031, (o) => o.u8(network.index), (i) {});

/// Keep changes for an older version. Erasure and a memory-only account cannot wait.
Future<void> linkedKeepOldForm(int after) => _turn(3032, (o) => o.i64(after), (i) {});

/// Keeps what the app holds of messages that were chosen; none for nothing.
Future<void> linkedKeepChosen(LinkedService network, String? said) => _turn(3033, (o) {
      o.u8(network.index);
      o.maybe(said, (v) => o.text(v));
    }, (i) {});

/// The account's helper runs, and hears what [`linked_say`] gives. It is told first of a sign-out that is still untold.
Future<void> linkedStarted(LinkedService network) => _turn(3034, (o) => o.u8(network.index), (i) {});

/// A line the helper said. Whether it said something new: a message that was held already is none.
Future<bool> linkedCame(LinkedService network, String line) => _turn(3035, (o) {
      o.u8(network.index);
      o.text(line);
    }, (i) => i.flag());

/// The same line, with the changes a workspace plugin subscribed to, evaluated in this turn.
Future<List<WorkspaceNotice>> linkedFollowed(LinkedService network, String line) => _turn(3036, (o) {
      o.u8(network.index);
      o.text(line);
    }, (i) => [for (var n = i.u32(); n > 0; n--) _readWorkspaceNotice(i)]);

/// The helper ended. Nothing it was asked will be answered.
Future<void> linkedLost(LinkedService network) => _turn(3037, (o) => o.u8(network.index), (i) {});

/// The person signed out: all that is held and kept of the account goes, and the helper is told as soon as one hears it.
/// It is done once one was told; refused where none is there to be, which the next one is.
Future<void> linkedSignOut(LinkedService network, int number) => _turn(3038, (o) {
      o.u8(network.index);
      o.i64(number);
    }, (i) {});

/// Asks the helper whether its service still answers. [`linked_pinged`] has what it says, under `number`.
Future<void> linkedPing({required LinkedService network, required int number, required bool byHand}) => _turn(3039, (o) {
      o.u8(network.index);
      o.u32(number);
      o.flag(byHand);
    }, (i) {});

/// Whether something is on its way to the helper that is not to be cut short.
Future<bool> linkedIsBusy(LinkedService network) => _turn(3040, (o) => o.u8(network.index), (i) => i.flag());

/// The chat that is on screen: what comes in it is not counted as unread.
Future<void> linkedWatch(LinkedService network, String? chat) => _turn(3041, (o) {
      o.u8(network.index);
      o.maybe(chat, (v) => o.text(v));
    }, (i) {});

/// Has the feed give these chats' messages from now on.
Future<void> linkedOpen(LinkedService network, List<String> chats) => _turn(3042, (o) {
      o.u8(network.index);
      o.each(chats.length, (n0) => o.text(chats[n0]));
    }, (i) {});

/// The newest messages of a chat, for this once.
Future<List<LinkedMessage>> linkedMessages({required LinkedService network, required String chat, required int newest}) => _turn(3043, (o) {
      o.u8(network.index);
      o.text(chat);
      o.u32(newest);
    }, (i) => [for (var n = i.u32(); n > 0; n--) _readLinkedMessage(i)]);

/// Read one quiet history page without changing the sidebar or any read mark.
Future<SnapshotPage?> linkedSnapshot({required LinkedService network, required SnapshotPlan plan, required String line, required List<String> deleted}) => _turn(3044, (o) {
      o.u8(network.index);
      _putSnapshotPlan(o, plan);
      o.text(line);
      o.each(deleted.length, (n0) => o.text(deleted[n0]));
    }, (i) => i.maybe(() => _readSnapshotPage(i)));

/// The workspaces the person switched off, and those they took off the rail.
Future<void> linkedChosen({required LinkedService network, required List<String> off, required List<String> hidden}) => _turn(3045, (o) {
      o.u8(network.index);
      o.each(off.length, (n0) => o.text(off[n0]));
      o.each(hidden.length, (n0) => o.text(hidden[n0]));
    }, (i) {});

/// Sends words. They show at once as on their way.
Future<void> linkedSend({required LinkedService network, required int number, required String chat, required LinkedWords words}) => _turn(3046, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(chat);
      _putLinkedWords(o, words);
    }, (i) {});

/// Sends a file, with the words that go with it.
Future<void> linkedSendFile({required LinkedService network, required int number, required String chat, required LinkedFile file, required LinkedWords words, required bool sticker}) => _turn(3047, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(chat);
      _putLinkedFile(o, file);
      _putLinkedWords(o, words);
      o.flag(sticker);
    }, (i) {});

Future<void> linkedReact({required LinkedService network, required int number, required String chat, required String id, required String emoji, required bool takes}) => _turn(3048, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(chat);
      o.text(id);
      o.text(emoji);
      o.flag(takes);
    }, (i) {});

Future<void> linkedReword({required LinkedService network, required int number, required String chat, required String id, required String text, required List<LinkedMention> mentions}) => _turn(3049, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(chat);
      o.text(id);
      o.text(text);
      o.each(mentions.length, (n0) => _putLinkedMention(o, mentions[n0]));
    }, (i) {});

/// Takes a message back for everyone, or lets go of it here alone.
Future<void> linkedDelete({required LinkedService network, required int number, required String chat, required String id, required bool everyone}) => _turn(3050, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(chat);
      o.text(id);
      o.flag(everyone);
    }, (i) {});

/// Lets go of a chat with its messages, for the account alone.
Future<void> linkedDeleteChat({required LinkedService network, required int number, required String chat}) => _turn(3051, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(chat);
    }, (i) {});

/// The person writes in a chat.
Future<void> linkedTyping(LinkedService network, String chat) => _turn(3052, (o) {
      o.u8(network.index);
      o.text(chat);
    }, (i) {});

/// Has a chat's messages brought where few are held, or those before the oldest of them.
Future<void> linkedLoad({required LinkedService network, required int number, required String chat, required bool older}) => _turn(3053, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(chat);
      o.flag(older);
    }, (i) {});

/// Has a page of a thread brought, from where the one before it ended, or the messages around one.
Future<void> linkedLoadThread({required LinkedService network, required int number, required String chat, required String root, required String cursor, required String around}) => _turn(3054, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(chat);
      o.text(root);
      o.text(cursor);
      o.text(around);
    }, (i) {});

Future<void> linkedRead({required LinkedService network, required List<String> chats, required LinkedReading how}) => _turn(3055, (o) {
      o.u8(network.index);
      o.each(chats.length, (n0) => o.text(chats[n0]));
      o.u8(how.index);
    }, (i) {});

/// Replies in a thread were read up to one.
Future<void> linkedReadThread({required LinkedService network, required String chat, required String root, required String upto}) => _turn(3056, (o) {
      o.u8(network.index);
      o.text(chat);
      o.text(root);
      o.text(upto);
    }, (i) {});

/// Has the channels of a workspace listed, where that was a while ago: those the account is in, or with `all` every one.
Future<void> linkedChannels({required LinkedService network, required int number, required String workspace, required bool all}) => _turn(3057, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(workspace);
      o.flag(all);
    }, (i) {});

/// Finds the chat with someone, or has the service open one. Nothing is written in it.
Future<void> linkedOpenDirect({required LinkedService network, required int number, String? workspace, required String who, required String name}) => _turn(3058, (o) {
      o.u8(network.index);
      o.i64(number);
      o.maybe(workspace, (v) => o.text(v));
      o.text(who);
      o.text(name);
    }, (i) {});

Future<void> linkedJoin({required LinkedService network, required int number, required String chat}) => _turn(3059, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(chat);
    }, (i) {});

Future<void> linkedLeave({required LinkedService network, required int number, required String chat}) => _turn(3060, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(chat);
    }, (i) {});

Future<void> linkedMakeChannel({required LinkedService network, required int number, required String workspace, required String name, required bool private}) => _turn(3061, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(workspace);
      o.text(name);
      o.flag(private);
    }, (i) {});

Future<void> linkedSetTopic({required LinkedService network, required int number, required String chat, required String topic}) => _turn(3062, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(chat);
      o.text(topic);
    }, (i) {});

Future<void> linkedSetPurpose({required LinkedService network, required int number, required String chat, required String purpose}) => _turn(3063, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(chat);
      o.text(purpose);
    }, (i) {});

/// The messages pinned in a chat, the newest first.
Future<void> linkedPins({required LinkedService network, required int number, required String chat}) => _turn(3064, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(chat);
    }, (i) {});

Future<void> linkedPin({required LinkedService network, required int number, required String chat, required String id, required bool takes}) => _turn(3065, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(chat);
      o.text(id);
      o.flag(takes);
    }, (i) {});

/// Messages with these words in them, the newest first.
Future<void> linkedSearch({required LinkedService network, required int number, required String workspace, required String words}) => _turn(3066, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(workspace);
      o.text(words);
    }, (i) {});

/// The people of a workspace with these letters in their name; everyone for none.
Future<void> linkedMembers({required LinkedService network, required int number, required String workspace, required String letters}) => _turn(3067, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(workspace);
      o.text(letters);
    }, (i) {});

/// Who is in a channel, a page at a time.
Future<void> linkedChannelMembers({required LinkedService network, required int number, required String chat, required String cursor}) => _turn(3068, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(chat);
      o.text(cursor);
    }, (i) {});

/// Who someone is, for a card of them. `workspace`: where they are a member. `username` is for one known by that alone.
Future<void> linkedProfile({required LinkedService network, required int number, required String workspace, required String who, required String username}) => _turn(3069, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(workspace);
      o.text(who);
      o.text(username);
    }, (i) {});

/// Has the service asked who of these is active.
Future<void> linkedAskPresence({required LinkedService network, required int number, required String workspace, required List<String> who}) => _turn(3070, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(workspace);
      o.each(who.length, (n0) => o.text(who[n0]));
    }, (i) {});

/// Signs out of one workspace of several.
Future<void> linkedSignOutOf({required LinkedService network, required int number, required String workspace}) => _turn(3071, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(workspace);
    }, (i) {});

/// Starts a thread in a channel on Discord, or on a `message` of it.
Future<void> linkedStartThread({required LinkedService network, required int number, required String parent, required String name, String? message, required bool private}) => _turn(3072, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(parent);
      o.text(name);
      o.maybe(message, (v) => o.text(v));
      o.flag(private);
    }, (i) {});

/// Opens an archived thread again.
Future<void> linkedReopenThread({required LinkedService network, required int number, required String parent, required String thread}) => _turn(3073, (o) {
      o.u8(network.index);
      o.i64(number);
      o.text(parent);
      o.text(thread);
    }, (i) {});

/// Where a file that was shown may be. None for one that wasn't.
Future<LinkedPlace?> linkedFile(LinkedService network, int file) => _turn(3074, (o) {
      o.u8(network.index);
      o.u32(file);
    }, (i) => i.maybe(() => _readLinkedPlace(i)));

/// The host failed to keep its copy. Repoint only the matching attachment(s) in this chat.
Future<void> linkedCopyFailed({required LinkedService network, required String chat, required LinkedFile file}) => _turn(3075, (o) {
      o.u8(network.index);
      o.text(chat);
      _putLinkedFile(o, file);
    }, (i) {});

/// Redraw every open chat displaying a download whose status changed.
Future<List<String>> linkedFileChats(LinkedService network, int file) => _turn(3076, (o) {
      o.u8(network.index);
      o.u32(file);
    }, (i) => [for (var n = i.u32(); n > 0; n--) i.text()]);

/// A file is on this device, at `path`.
Future<void> linkedFileHere({required LinkedService network, required int file, required String path}) => _turn(3077, (o) {
      o.u8(network.index);
      o.u32(file);
      o.text(path);
    }, (i) {});

/// Has a file brought down to `path`. It is there once [`linked_file_here`] says so.
Future<void> linkedBring({required LinkedService network, required int number, required int file, required String path}) => _turn(3078, (o) {
      o.u8(network.index);
      o.i64(number);
      o.u32(file);
      o.text(path);
    }, (i) {});

/// The pictures of these are wanted, as they are on screen. The service is asked for a few at a time.
Future<void> linkedWantFaces({required LinkedService network, required List<String> who, String? workspace}) => _turn(3079, (o) {
      o.u8(network.index);
      o.each(who.length, (n0) => o.text(who[n0]));
      o.maybe(workspace, (v) => o.text(v));
    }, (i) {});

/// People's names or pictures came with something the account has no part in. An empty one says nothing.
Future<void> linkedMeet(LinkedService network, List<LinkedFace> people) => _turn(3080, (o) {
      o.u8(network.index);
      o.each(people.length, (n0) => _putLinkedFace(o, people[n0]));
    }, (i) {});

/// An account, once it has begun.
Stream<LinkedNews> linked(LinkedService network) => _watch(3081, (o) => o.u8(network.index), (i) => _readLinkedNews(i));

/// Begins with the groups the phone keeps, and what members are still owed. Before friends are begun nobody is one.
Future<void> groupsBegin() => _turn(3123, (o) {}, (i) {});

Future<void> groupsEnd() => _turn(3124, (o) {}, (i) {});

/// Makes a group out of friends, with the person as its admin. [`friends_did`] says which it is.
Future<void> groupMake({required int ticket, required String name, required List<String> addresses}) => _turn(3125, (o) {
      o.u32(ticket);
      o.text(name);
      o.each(addresses.length, (n0) => o.text(addresses[n0]));
    }, (i) {});

Future<void> groupRename({required int ticket, required String id, required String name}) => _turn(3126, (o) {
      o.u32(ticket);
      o.text(id);
      o.text(name);
    }, (i) {});

/// Adds a friend to a group.
Future<void> groupAdd({required int ticket, required String id, required String address}) => _turn(3127, (o) {
      o.u32(ticket);
      o.text(id);
      o.text(address);
    }, (i) {});

/// Takes a member out of a group.
Future<void> groupRemove({required int ticket, required String id, required String member}) => _turn(3128, (o) {
      o.u32(ticket);
      o.text(id);
      o.text(member);
    }, (i) {});

/// Makes a member an admin, or no longer one.
Future<void> groupSetAdmin({required int ticket, required String id, required String member, required bool admin}) => _turn(3129, (o) {
      o.u32(ticket);
      o.text(id);
      o.text(member);
      o.flag(admin);
    }, (i) {});

/// Leaves a group. Its conversation is kept.
Future<void> groupLeave(int ticket, String id) => _turn(3130, (o) {
      o.u32(ticket);
      o.text(id);
    }, (i) {});

/// Sends words to everyone in a group. They did not go where the person is not in it or no route is up. Else they are
/// kept in its conversation, as sent where a route took them for anyone.
Future<void> groupSend({required int ticket, required String id, required String words}) => _turn(3131, (o) {
      o.u32(ticket);
      o.text(id);
      o.text(words);
    }, (i) {});

/// Tells those of a group who are using the app now that the person is typing there, or has stopped.
Future<void> groupTypes(String id, bool on) => _turn(3132, (o) {
      o.text(id);
      o.flag(on);
    }, (i) {});

Future<void> inviteQuestion({required int number, required int link, required String text, int? within}) => _turn(3143, (o) {
      o.u32(number);
      o.u32(link);
      o.text(text);
      o.maybe(within, (v) => o.i64(v));
    }, (i) {});

Future<void> inviteFinished(int number) => _turn(3144, (o) => o.u32(number), (i) {});

/// Called when circles and spaces have been read and whenever the phone's verification changes.
Future<void> invitesCheck({String? verified, required bool ready, required bool paired}) => _turn(3145, (o) {
      o.maybe(verified, (v) => o.text(v));
      o.flag(ready);
      o.flag(paired);
    }, (i) {});

Future<void> invitesEnd() => _turn(3146, (o) {}, (i) {});

Future<void> invitesHeard(int ticket, String? answer) => _turn(3147, (o) {
      o.u32(ticket);
      o.maybe(answer, (v) => o.text(v));
    }, (i) {});

Future<void> invitesOpened(int ticket, List<InviteOpened> all) => _turn(3148, (o) {
      o.u32(ticket);
      o.each(all.length, (n0) => _putInviteOpened(o, all[n0]));
    }, (i) {});

Future<void> invitesConfirmed(int ticket, List<String> held) => _turn(3149, (o) {
      o.u32(ticket);
      o.each(held.length, (n0) => o.text(held[n0]));
    }, (i) {});

Stream<InviteReply?> inviteReply(int number) => _watch(3150, (o) => o.u32(number), (i) => i.maybe(() => _readInviteReply(i)));

Stream<InviteJob> inviteJobs() => _watch(3151, (o) {}, (i) => _readInviteJob(i));

/// Begins with what was kept. `keys`: what `keep_circle_keys` had kept last, empty where nothing was, and none where
/// the key store could not be read. `quantum`: keys are handed to this device safe from a quantum computer too.
Future<void> circlesBegin({String? keys, required String device, required bool quantum}) => _turn(3171, (o) {
      o.maybe(keys, (v) => o.text(v));
      o.text(device);
      o.flag(quantum);
    }, (i) {});

/// Lets go of every circle's key, and of this device's inbox for them: the person signed out.
Future<void> circlesForgetKeys() => _turn(3172, (o) {}, (i) {});

/// Whether keys are handed to this device safe from a quantum computer too, from the next time it says how.
Future<void> circlesQuantum(bool on) => _turn(3173, (o) => o.flag(on), (i) {});

/// Whose circles they are, by their public key, and the name they go by. From then on `sign` is asked for that
/// account, and every circle's room is opened. Without a key, all are closed.
Future<void> circlesSignIn(Uint8List? key, String name) => _turn(3174, (o) {
      o.maybe(key, (v) => o.bytes(v));
      o.text(name);
    }, (i) {});

/// Keeps at once what past words changed: before the place reached in the room of `seed` is noted, for what came
/// before that place does not come again; or in any, as the app is put away.
Future<void> circlesKeep(String? seed) => _turn(3175, (o) => o.maybe(seed, (v) => o.text(v)), (i) {});

/// The carrier may deliver the roster both with its join answer and as an event.
Future<void> circleRouteEvent({required String seed, required bool closed, List<String>? members, String? came, String? went}) => _turn(3176, (o) {
      o.text(seed);
      o.flag(closed);
      o.maybe(members, (v) => o.each(v.length, (n0) => o.text(v[n0])));
      o.maybe(came, (v) => o.text(v));
      o.maybe(went, (v) => o.text(v));
    }, (i) {});

/// This device is in a circle's room, or in it again, with who else is.
Future<void> circleRoomIn(String seed, List<String> here) => _turn(3177, (o) {
      o.text(seed);
      o.each(here.length, (n0) => o.text(here[n0]));
    }, (i) {});

Future<void> circleRoomOut(String seed) => _turn(3178, (o) => o.text(seed), (i) {});

/// Someone else came into it, or went.
Future<void> circleRoomMoved({required String seed, required String id, required bool here}) => _turn(3179, (o) {
      o.text(seed);
      o.text(id);
      o.flag(here);
    }, (i) {});

/// A packet from the holder of `from` in a circle's room.
Future<void> circleHeard({required String seed, required String from, required Uint8List sealed}) => _turn(3180, (o) {
      o.text(seed);
      o.text(from);
      o.bytes(sealed);
    }, (i) {});

/// Asks for a circle's newest record, with all the relay still has of its room.
Future<void> circleAgain(int work, String seed) => _turn(3181, (o) {
      o.u32(work);
      o.text(seed);
    }, (i) {});

/// People who were heard of in a circle's spaces. `all`: nobody is missing among those heard of so far.
Future<void> circlePeople({required String seed, required List<SeenPerson> people, required bool all}) => _turn(3182, (o) {
      o.text(seed);
      o.each(people.length, (n0) => _putSeenPerson(o, people[n0]));
      o.flag(all);
    }, (i) {});

/// People that a circle turned out not to have.
Future<void> circleForgetPeople(String seed, List<String> ids) => _turn(3183, (o) {
      o.text(seed);
      o.each(ids.length, (n0) => o.text(ids[n0]));
    }, (i) {});

/// Makes a circle. Its seed is what is said of the work.
Future<void> circleMake(int work, NewCircle circle) => _turn(3184, (o) {
      o.u32(work);
      _putNewCircle(o, circle);
    }, (i) {});

/// Comes into the circle of a link, with what an invite to it says where one waits. The circle's seed.
Future<String?> circleJoin(String link) => _turn(3185, (o) => o.text(link), (i) => i.maybe(() => i.text()));

/// Holds the circle of a link for the person to say whether they come in. `from`: who sent it, empty where nobody
/// did. Its seed, of one they are in too.
Future<String?> circleOffer(String link, String from) => _turn(3186, (o) {
      o.text(link);
      o.text(from);
    }, (i) => i.maybe(() => i.text()));

/// Whether there was such an invite.
Future<bool> circleAnswer(String seed, InviteAnswer answer) => _turn(3187, (o) {
      o.text(seed);
      o.u8(answer.index);
    }, (i) => i.flag());

/// Ends the hosted blends, then publishes a single empty record before leaving.
Future<void> circleDelete({required int work, required String seed, required String record}) => _turn(3188, (o) {
      o.u32(work);
      o.text(seed);
      o.text(record);
    }, (i) {});

Future<void> circleLeave(String seed) => _turn(3189, (o) => o.text(seed), (i) {});

/// The invite to a circle for a friend, a JSON object. `by`: the name the person goes by.
Future<String?> circleInvite(String seed, String by) => _turn(3190, (o) {
      o.text(seed);
      o.text(by);
    }, (i) => i.maybe(() => i.text()));

/// Tries the smaller stand-in once if the first would not go.
Future<void> circlePicture({required int work, required String seed, required bool banner, required String small, String? lighter, String? file}) => _turn(3191, (o) {
      o.u32(work);
      o.text(seed);
      o.flag(banner);
      o.text(small);
      o.maybe(lighter, (v) => o.text(v));
      o.maybe(file, (v) => o.text(v));
    }, (i) {});

/// Gives a circle another name, colour, icon or picture.
Future<void> circleLook({required int work, required String seed, required CircleLook look}) => _turn(3192, (o) {
      o.u32(work);
      o.text(seed);
      _putCircleLook(o, look);
    }, (i) {});

/// Has a circle found by a word, or by none. `relay`: the host its link has to name, if any. Where a relay will not
/// have the word, what is said of the work is why.
Future<void> circleWord({required int work, required String seed, String? word, String? relay}) => _turn(3193, (o) {
      o.u32(work);
      o.text(seed);
      o.maybe(word, (v) => o.text(v));
      o.maybe(relay, (v) => o.text(v));
    }, (i) {});

/// Claims the words of the person's circles again: a relay lets go of one that is not.
Future<void> circleWordsAgain(String? relay) => _turn(3194, (o) => o.maybe(relay, (v) => o.text(v)), (i) {});

/// Looks up the link a word stands for, which is what is said of the work: nothing where no circle has it.
Future<void> circleWordFind(int work, String word) => _turn(3195, (o) {
      o.u32(work);
      o.text(word);
    }, (i) {});

/// `rules`: the automod's, as a JSON object.
Future<void> circleAutomod({required int work, required String seed, required String rules}) => _turn(3196, (o) {
      o.u32(work);
      o.text(seed);
      o.text(rules);
    }, (i) {});

/// The words who comes in is greeted with, and the space they land in.
Future<void> circleWelcome({required int work, required String seed, required String text, String? space}) => _turn(3197, (o) {
      o.u32(work);
      o.text(seed);
      o.text(text);
      o.maybe(space, (v) => o.text(v));
    }, (i) {});

/// Where newcomers are greeted, and where the circle's own news is told; none for nowhere.
Future<void> circleGreetSpace({required int work, required String seed, String? space}) => _turn(3198, (o) {
      o.u32(work);
      o.text(seed);
      o.maybe(space, (v) => o.text(v));
    }, (i) {});

Future<void> circleSystemSpace({required int work, required String seed, String? space}) => _turn(3199, (o) {
      o.u32(work);
      o.text(seed);
      o.maybe(space, (v) => o.text(v));
    }, (i) {});

/// `choices`: what else is set of the plugin, as a JSON object.
Future<void> circlePlugin({required int work, required String seed, required String id, required bool on, required String choices}) => _turn(3200, (o) {
      o.u32(work);
      o.text(seed);
      o.text(id);
      o.flag(on);
      o.text(choices);
    }, (i) {});

/// Adds a space. Its seed is what is said of the work.
Future<void> circleAddSpace({required int work, required String seed, required NewCircleSpace space}) => _turn(3201, (o) {
      o.u32(work);
      o.text(seed);
      _putNewCircleSpace(o, space);
    }, (i) {});

/// Each none where it stays. `grouping`: the heading the space stands under, empty for none.
Future<void> circleEditSpace({required int work, required String seed, required String space, String? name, SpaceKind? kind, String? grouping}) => _turn(3202, (o) {
      o.u32(work);
      o.text(seed);
      o.text(space);
      o.maybe(name, (v) => o.text(v));
      o.maybe(kind, (v) => o.u8(v.index));
      o.maybe(grouping, (v) => o.text(v));
    }, (i) {});

Future<void> circleSlowMode({required int work, required String seed, required String space, required int seconds}) => _turn(3203, (o) {
      o.u32(work);
      o.text(seed);
      o.text(space);
      o.i64(seconds);
    }, (i) {});

Future<void> circleReadOnly({required int work, required String seed, required String space, required bool on}) => _turn(3204, (o) {
      o.u32(work);
      o.text(seed);
      o.text(space);
      o.flag(on);
    }, (i) {});

Future<void> circleAdminsOnly({required int work, required String seed, required String space, required bool on}) => _turn(3205, (o) {
      o.u32(work);
      o.text(seed);
      o.text(space);
      o.flag(on);
    }, (i) {});

Future<void> circleWriters({required int work, required String seed, required String space, required SpaceWriters who}) => _turn(3206, (o) {
      o.u32(work);
      o.text(seed);
      o.text(space);
      o.u8(who.index);
    }, (i) {});

/// Opens a space to the web, or closes it. It opens under a fresh seed, which is what is said of the work.
Future<void> circleWeb({required int work, required String seed, required String space, required bool on}) => _turn(3207, (o) {
      o.u32(work);
      o.text(seed);
      o.text(space);
      o.flag(on);
    }, (i) {});

/// Takes a space away; a blend it hosts is ended first.
Future<void> circleRemoveSpace({required int work, required String seed, required String space}) => _turn(3208, (o) {
      o.u32(work);
      o.text(seed);
      o.text(space);
    }, (i) {});

/// Moves a space to a place among all of them.
Future<void> circleMoveSpace({required int work, required String seed, required String space, required int to}) => _turn(3209, (o) {
      o.u32(work);
      o.text(seed);
      o.text(space);
      o.i64(to);
    }, (i) {});

/// Puts a space under a heading or none, before another there or last.
Future<void> circlePlaceSpace({required int work, required String seed, required String space, String? grouping, String? before}) => _turn(3210, (o) {
      o.u32(work);
      o.text(seed);
      o.text(space);
      o.maybe(grouping, (v) => o.text(v));
      o.maybe(before, (v) => o.text(v));
    }, (i) {});

Future<void> circleAddGrouping({required int work, required String seed, required String name}) => _turn(3211, (o) {
      o.u32(work);
      o.text(seed);
      o.text(name);
    }, (i) {});

Future<void> circleRenameGrouping({required int work, required String seed, required String from, required String to}) => _turn(3212, (o) {
      o.u32(work);
      o.text(seed);
      o.text(from);
      o.text(to);
    }, (i) {});

Future<void> circleRemoveGrouping({required int work, required String seed, required String name}) => _turn(3213, (o) {
      o.u32(work);
      o.text(seed);
      o.text(name);
    }, (i) {});

Future<void> circleMoveGrouping({required int work, required String seed, required String name, required int to}) => _turn(3214, (o) {
      o.u32(work);
      o.text(seed);
      o.text(name);
      o.i64(to);
    }, (i) {});

/// Opens a space to other circles, or ends that.
Future<void> circleBlend({required int work, required String seed, required String space, required bool on}) => _turn(3215, (o) {
      o.u32(work);
      o.text(seed);
      o.text(space);
      o.flag(on);
    }, (i) {});

/// Makes an invite for one more circle, whose link is what is said of the work. `to`: whom it is for.
Future<void> circleBlendInvite({required int work, required String seed, required String space, required String to}) => _turn(3216, (o) {
      o.u32(work);
      o.text(seed);
      o.text(space);
      o.text(to);
    }, (i) {});

/// Takes a circle out of a blend, by its id there; `unsent`: only an invite that never went out.
Future<void> circleBlendRemove({required int work, required String seed, required String space, required String id, required bool unsent}) => _turn(3217, (o) {
      o.u32(work);
      o.text(seed);
      o.text(space);
      o.text(id);
      o.flag(unsent);
    }, (i) {});

/// Takes back the invites that nobody took up in time.
Future<void> circleBlendSweep(String seed, String space) => _turn(3218, (o) {
      o.text(seed);
      o.text(space);
    }, (i) {});

/// Takes another circle's blend, by the link of its invite, into this one.
Future<void> circleBlendJoin({required int work, required String seed, required String link, String? grouping}) => _turn(3219, (o) {
      o.u32(work);
      o.text(seed);
      o.text(link);
      o.maybe(grouping, (v) => o.text(v));
    }, (i) {});

/// What a guest circle said in the room of a blend that is hosted here: `hi` or `bye`, with what it sealed.
Future<void> circleBlendHeard({required String space, required String id, required String what, required String sealed}) => _turn(3220, (o) {
      o.text(space);
      o.text(id);
      o.text(what);
      o.text(sealed);
    }, (i) {});

/// An entire role, or a new one, as it was reviewed.
Future<void> circleReviewedRole({required int work, required String seed, required String record, required NewCircleRole role}) => _turn(3221, (o) {
      o.u32(work);
      o.text(seed);
      o.text(record);
      _putNewCircleRole(o, role);
    }, (i) {});

/// The assignment or administrator change that the owner saw.
Future<void> circleReviewedMember({required int work, required String seed, required String record, required String id, List<String>? roles, bool? admin}) => _turn(3222, (o) {
      o.u32(work);
      o.text(seed);
      o.text(record);
      o.text(id);
      o.maybe(roles, (v) => o.each(v.length, (n0) => o.text(v[n0])));
      o.maybe(admin, (v) => o.flag(v));
    }, (i) {});

/// Changes a role, or everyone's rights, exactly as reviewed in the table.
Future<void> circleReviewedGrant({required int work, required String seed, required String record, String? role, required CircleRight right}) => _turn(3223, (o) {
      o.u32(work);
      o.text(seed);
      o.text(record);
      o.maybe(role, (v) => o.text(v));
      o.u8(right.index);
    }, (i) {});

Future<void> circleSaveRole({required int work, required String seed, required NewCircleRole role}) => _turn(3224, (o) {
      o.u32(work);
      o.text(seed);
      _putNewCircleRole(o, role);
    }, (i) {});

Future<void> circleDeleteRole({required int work, required String seed, required String role}) => _turn(3225, (o) {
      o.u32(work);
      o.text(seed);
      o.text(role);
    }, (i) {});

Future<void> circleMoveRole({required int work, required String seed, required String role, required int to}) => _turn(3226, (o) {
      o.u32(work);
      o.text(seed);
      o.text(role);
      o.i64(to);
    }, (i) {});

/// What everyone may do, as bits.
Future<void> circleEveryone({required int work, required String seed, required int rights}) => _turn(3227, (o) {
      o.u32(work);
      o.text(seed);
      o.u32(rights);
    }, (i) {});

/// What a space says of one right for a role, or `@` for everyone: allowed, refused, or nothing of its own.
Future<void> circleExcept({required int work, required String seed, required String space, required String role, required CircleRight right, bool? state}) => _turn(3228, (o) {
      o.u32(work);
      o.text(seed);
      o.text(space);
      o.text(role);
      o.u8(right.index);
      o.maybe(state, (v) => o.flag(v));
    }, (i) {});

Future<void> circleClearExceptions({required int work, required String seed, required String space, required String role}) => _turn(3229, (o) {
      o.u32(work);
      o.text(seed);
      o.text(space);
      o.text(role);
    }, (i) {});

/// Gives someone these roles and no others.
Future<void> circleRolesOf({required int work, required String seed, required String id, required List<String> roles}) => _turn(3230, (o) {
      o.u32(work);
      o.text(seed);
      o.text(id);
      o.each(roles.length, (n0) => o.text(roles[n0]));
    }, (i) {});

/// Changes what was reviewed only if all the people and the reviewed record still qualify.
Future<void> circleReviewedRoles({required int work, required String seed, required String record, required List<String> ids, required RoleStep step, required String role}) => _turn(3231, (o) {
      o.u32(work);
      o.text(seed);
      o.text(record);
      o.each(ids.length, (n0) => o.text(ids[n0]));
      o.u8(step.index);
      o.text(role);
    }, (i) {});

Future<void> circleReviewedRight(ReviewedCircleRight input) => _turn(3232, (o) => _putReviewedCircleRight(o, input), (i) {});

/// One step with a role for several people, for all of them or none.
Future<void> circleStepRole({required int work, required String seed, required List<String> ids, required RoleStep step, required String role}) => _turn(3233, (o) {
      o.u32(work);
      o.text(seed);
      o.each(ids.length, (n0) => o.text(ids[n0]));
      o.u8(step.index);
      o.text(role);
    }, (i) {});

/// Allows someone one thing in one space by name, or no longer.
Future<void> circleDirect({required int work, required String seed, required String id, required String space, required CircleRight right, required bool on}) => _turn(3234, (o) {
      o.u32(work);
      o.text(seed);
      o.text(id);
      o.text(space);
      o.u8(right.index);
      o.flag(on);
    }, (i) {});

/// Makes someone an admin with the owner's word, or no longer.
Future<void> circleAdmin({required int work, required String seed, required String id, required bool on}) => _turn(3235, (o) {
      o.u32(work);
      o.text(seed);
      o.text(id);
      o.flag(on);
    }, (i) {});

/// An admin who went on under another key is made one again, or not.
Future<void> circleAdminAgain({required int work, required String seed, required String old, required String now, required bool yes}) => _turn(3236, (o) {
      o.u32(work);
      o.text(seed);
      o.text(old);
      o.text(now);
      o.flag(yes);
    }, (i) {});

/// Puts someone out, with another key for everyone else, or lets them back in.
Future<void> circleMember({required int work, required String seed, required String id, required MemberStep step}) => _turn(3237, (o) {
      o.u32(work);
      o.text(seed);
      o.text(id);
      o.u8(step.index);
    }, (i) {});

/// What the owner asks for being in the circle, a JSON object that is not signed yet, or nothing any more.
Future<void> circlePay({required int work, required String seed, String? terms}) => _turn(3238, (o) {
      o.u32(work);
      o.text(seed);
      o.maybe(terms, (v) => o.text(v));
    }, (i) {});

/// Lets someone in for nothing, or no longer.
Future<void> circleComped({required int work, required String seed, required String id, required bool on}) => _turn(3239, (o) {
      o.u32(work);
      o.text(seed);
      o.text(id);
      o.flag(on);
    }, (i) {});

/// Changes a circle's key for everyone in it.
Future<void> circleNewKey(int work, String seed) => _turn(3240, (o) {
      o.u32(work);
      o.text(seed);
    }, (i) {});

/// Asks for a circle's newest key where this device lacks it; again at once where the person said so.
Future<void> circleAskKey(String seed, bool again) => _turn(3241, (o) {
      o.text(seed);
      o.flag(again);
    }, (i) {});

/// Something was said in a circle: its key is changed the sooner the more was said under it.
Future<void> circleSaid(String seed) => _turn(3242, (o) => o.text(seed), (i) {});

/// Says in a circle what the person's own relay is to be there: offered, or granted where they may, with what it
/// gives; or, where `chosen` is not so, no longer.
Future<void> circleHostRelay({required int work, required String seed, required OwnRelay own, required bool chosen}) => _turn(3243, (o) {
      o.u32(work);
      o.text(seed);
      _putOwnRelay(o, own);
      o.flag(chosen);
    }, (i) {});

/// Accepts a relay someone offered; or ends one, as who offered it or who may sign the circle's record.
Future<void> circleAnswerRelay({required int work, required String seed, required String relay, required bool yes}) => _turn(3244, (o) {
      o.u32(work);
      o.text(seed);
      o.text(relay);
      o.flag(yes);
    }, (i) {});

/// Signs that a relay is the person's own, to be paid for what it keeps, unless the card there is (`had`) will do.
/// With no supplied card, return the current one, reusing the one remembered for this relay.
Future<void> circleKeeperCard({required int work, required String relay, String? had}) => _turn(3245, (o) {
      o.u32(work);
      o.text(relay);
      o.maybe(had, (v) => o.text(v));
    }, (i) {});

/// The account goes on under the key that was last signed in with, and `sign` is asked for the `old` one too.
/// `statement`: the move as both signed it, where the whole account started over; then the circles the old one owned
/// go under the new. It is said in every circle but those in `done`, and what is said of the work is where it was, the
/// seeds with a space between them.
Future<void> circlesGoOn({required int work, required Uint8List old, String? statement, required List<String> done}) => _turn(3246, (o) {
      o.u32(work);
      o.bytes(old);
      o.maybe(statement, (v) => o.text(v));
      o.each(done.length, (n0) => o.text(done[n0]));
    }, (i) {});

/// The person says who the owner of a circle is that more than one claim, by the key. Whether that can be.
Future<bool> circleChooseOwner(String seed, String key) => _turn(3247, (o) {
      o.text(seed);
      o.text(key);
    }, (i) => i.flag());

/// The circles another device of the account has, a list as JSON. How many are new here.
Future<int> circlesShared(String circles) => _turn(3248, (o) => o.text(circles), (i) => i.u32());

/// All there is to tell the paired computer, a JSON object with `circles` and `circles_gone`.
Future<String> circlesForPair() => _turn(3249, (o) {}, (i) => i.text());

/// What the paired computer says with one of `circle`, `circle-join` and `circle-forget` as its `op`, and what it is
/// answered; both JSON objects.
Future<String> circlesPairSays(String what) => _turn(3250, (o) => o.text(what), (i) => i.text());

/// The same of the paired phone, whose list this computer takes over: what it lacks goes back to it by `tell_pair`.
Future<void> circlesPairHas(String all) => _turn(3251, (o) => o.text(all), (i) {});

/// The same changes as the separate feeds, including a turn that changes only members or only blends.
Stream<CircleUpdates> circleUpdates() => _watch(3252, (o) {}, (i) => _readCircleUpdates(i));

/// The circles, for as long as they are looked at.
Stream<CirclesShown> circles() => _watch(3253, (o) {}, (i) => _readCirclesShown(i));

/// Starts again with this account's circles.
Future<void> circlePagesBegin() => _turn(3267, (o) {}, (i) {});

/// Places known to the host that are outside the chat rooms.
Future<void> circleCompany({required List<CircleCompany> spaces, required List<CircleAuthor> names, required String status, required String plate, required String me}) => _turn(3268, (o) {
      o.each(spaces.length, (n0) => _putCircleCompany(o, spaces[n0]));
      o.each(names.length, (n0) => _putCircleAuthor(o, names[n0]));
      o.text(status);
      o.text(plate);
      o.text(me);
    }, (i) {});

/// People by rank and then name, for every circle. A second reader starts with all rows too.
Stream<List<CircleMembers>> circleMembers() => _watch(3269, (o) {}, (i) => [for (var n = i.u32(); n > 0; n--) _readCircleMembers(i)]);

/// Send the snapshot sequentially. Report failed positions, so repeated addressees remain distinct.
Future<void> circleShare({required int work, required String seed, required String by, required List<String> friends}) => _turn(3298, (o) {
      o.u32(work);
      o.text(seed);
      o.text(by);
      o.each(friends.length, (n0) => o.text(friends[n0]));
    }, (i) {});

/// A room owned by a different running core reports its packet here.
Future<void> blendPacket(String seed, String packet) => _turn(3346, (o) {
      o.text(seed);
      o.text(packet);
    }, (i) {});

/// A list handed over by a room running on a separate core.
Future<void> blendList(String seed, String list) => _turn(3347, (o) {
      o.text(seed);
      o.text(list);
    }, (i) {});

/// A friend's offer on the direct connection.
Future<void> blendIncoming({String? state, required String by, required String envelope}) => _turn(3348, (o) {
      o.maybe(state, (v) => o.text(v));
      o.text(by);
      o.text(envelope);
    }, (i) {});

/// A link opened here or received from a friend.
Future<String?> blendOffer(String link, String from) => _turn(3349, (o) {
      o.text(link);
      o.text(from);
    }, (i) => i.maybe(() => i.text()));

Future<void> blendAnswer(String id, InviteAnswer answer) => _turn(3350, (o) {
      o.text(id);
      o.u8(answer.index);
    }, (i) {});

Future<void> blendSpeak(String seed, String circle) => _turn(3351, (o) {
      o.text(seed);
      o.text(circle);
    }, (i) {});

Future<void> blendOpened(String seed) => _turn(3352, (o) => o.text(seed), (i) {});

Future<void> blendAsk(String seed) => _turn(3353, (o) => o.text(seed), (i) {});

Future<void> blendSettled(String seed) => _turn(3354, (o) => o.text(seed), (i) {});

Future<void> blendBring({required int work, required String circle, required String seed, required String guest}) => _turn(3355, (o) {
      o.u32(work);
      o.text(circle);
      o.text(seed);
      o.text(guest);
    }, (i) {});

Future<void> blendLeave({required int work, required String circle, required String seed}) => _turn(3356, (o) {
      o.u32(work);
      o.text(circle);
      o.text(seed);
    }, (i) {});

Stream<BlendView> blendsShown() => _watch(3357, (o) {}, (i) => _readBlendView(i));

/// The relay is connected anew or no more, or another account is signed in to: what was read of the account's before is of
/// no use, and whoever waits for it is told so.
Future<void> accountAfresh() => _turn(3439, (o) {}, (i) {});

/// Reads what the relay keeps for the account, by its number there: 0 the lists, 1 the blob, and from 2 on the records. None
/// where nothing is kept.
Future<void> keptRead(int work, int index) => _turn(3440, (o) {
      o.u32(work);
      o.i64(index);
    }, (i) {});

/// Writes the lists (0) or the blob (1). `from_read`: over the one read last, and not where another device wrote since.
Future<void> keptWrite({required int work, required int index, required String whole, required bool fromRead}) => _turn(3441, (o) {
      o.u32(work);
      o.i64(index);
      o.text(whole);
      o.flag(fromRead);
    }, (i) {});

/// Another device of the account opens the lists with this key.
Future<void> listsKeyTake(String key) => _turn(3442, (o) => o.text(key), (i) {});

/// The records with these numbers are kept the same from now on, and nothing of them is before.
Future<void> recordsBegin(List<int> slots) => _turn(3443, (o) => o.i64s(slots), (i) {});

Future<void> recordsEnd() => _turn(3444, (o) {}, (i) {});

/// Something that is in them may have changed here.
Future<void> recordsTouched() => _turn(3445, (o) {}, (i) {});

/// They may have changed at the relay, or it is reached again.
Future<void> recordsSoon() => _turn(3446, (o) {}, (i) {});

/// Reads them now. No `not` in the answer: what is here is the account's as it stands, or there is none.
Future<void> recordsRead(int work) => _turn(3447, (o) => o.u32(work), (i) {});

/// What the devices of `account` carry to each other for whoever asks for it is kept the same from now on; an empty one is
/// none.
Future<void> carryBegin(String account) => _turn(3448, (o) => o.text(account), (i) {});

/// The person wants a topic carried on this device, or no more: 0 for the chats of other apps, 1 choices, 2 reminders,
/// 3 filters, 4 unfinished messages, 5 the settings of packs.
Future<void> carry(int slot, bool on) => _turn(3449, (o) {
      o.u8(slot);
      o.flag(on);
    }, (i) {});

/// Something that is carried may have changed here.
Future<void> carryTouched() => _turn(3450, (o) {}, (i) {});

/// It may have changed at the relay, or the relay is reached again.
Future<void> carrySoon() => _turn(3451, (o) {}, (i) {});

/// The person asks for what a relay lost to be mended.
Future<void> carryMend() => _turn(3452, (o) {}, (i) {});

Future<void> connectionFirst(String name) => _turn(3453, (o) => o.text(name), (i) {});

Future<void> connectionRename(String name, String label) => _turn(3454, (o) {
      o.text(name);
      o.text(label);
    }, (i) {});

/// Has a connection forgotten on every device, or told of again where it is here.
Future<void> connectionList(String name, bool on) => _turn(3455, (o) {
      o.text(name);
      o.flag(on);
    }, (i) {});

/// Hides a connection on this device alone.
Future<void> connectionHide(String name, bool yes) => _turn(3456, (o) {
      o.text(name);
      o.flag(yes);
    }, (i) {});

/// Keeps what is being written in a chat, or that it was sent or emptied. `from`: the one that was loaded there. What is
/// kept now, if anything.
Future<CarriedDraft?> draftWrite({required String chat, required String text, CarriedDraft? from}) => _turn(3457, (o) {
      o.text(chat);
      o.text(text);
      o.maybe(from, (v) => _putCarriedDraft(o, v));
    }, (i) => i.maybe(() => _readCarriedDraft(i)));

/// How carrying goes.
Stream<CarriedNow> carriedNow() => _watch(3458, (o) {}, (i) => _readCarriedNow(i));

/// The accounts at other apps of all the account's devices.
Stream<List<CarriedConnection>> carriedConnections() => _watch(3459, (o) {}, (i) => [for (var n = i.u32(); n > 0; n--) _readCarriedConnection(i)]);

/// The unfinished messages of them, the one that was changed last first.
Stream<List<CarriedDraft>> carriedDrafts() => _watch(3460, (o) {}, (i) => [for (var n = i.u32(); n > 0; n--) _readCarriedDraft(i)]);

Future<List<EntryStep>> accountMake({required int work, required EntryDevice device, required String words, Uint8List? identity, required String profile, required String key}) => _turn(3472, (o) {
      o.u32(work);
      _putEntryDevice(o, device);
      o.text(words);
      o.maybe(identity, (v) => o.bytes(v));
      o.text(profile);
      o.text(key);
    }, (i) => [for (var n = i.u32(); n > 0; n--) _readEntryStep(i)]);

Future<List<EntryStep>> accountPassword({required int work, required EntryDevice device, required String username, required EntryVerification verification}) => _turn(3473, (o) {
      o.u32(work);
      _putEntryDevice(o, device);
      o.text(username);
      _putEntryVerification(o, verification);
    }, (i) => [for (var n = i.u32(); n > 0; n--) _readEntryStep(i)]);

Future<List<EntryStep>> accountWords({required int work, required EntryDevice device, required String words}) => _turn(3474, (o) {
      o.u32(work);
      _putEntryDevice(o, device);
      o.text(words);
    }, (i) => [for (var n = i.u32(); n > 0; n--) _readEntryStep(i)]);

Future<List<EntryStep>> accountJoin({required int work, required EntryDevice device, required EntryBackup copy, Uint8List? was, required EntryPrevious previous}) => _turn(3475, (o) {
      o.u32(work);
      _putEntryDevice(o, device);
      _putEntryBackup(o, copy);
      o.maybe(was, (v) => o.bytes(v));
      _putEntryPrevious(o, previous);
    }, (i) => [for (var n = i.u32(); n > 0; n--) _readEntryStep(i)]);

Future<List<EntryStep>> accountResume({required int work, required String words, required String device, required Uint8List identity, required String by}) => _turn(3476, (o) {
      o.u32(work);
      o.text(words);
      o.text(device);
      o.bytes(identity);
      o.text(by);
    }, (i) => [for (var n = i.u32(); n > 0; n--) _readEntryStep(i)]);

/// Seals this device's profile under a new password, or joins it with the relay's copy.
Future<List<EntryStep>> accountRenew({required int work, required EntryDevice device, required String address, required String backup, required String key, required EntryRenewal renewal}) => _turn(3477, (o) {
      o.u32(work);
      _putEntryDevice(o, device);
      o.text(address);
      o.text(backup);
      o.text(key);
      _putEntryRenewal(o, renewal);
    }, (i) => [for (var n = i.u32(); n > 0; n--) _readEntryStep(i)]);

/// The reply to a relay question. No answer is different from a refusal.
Future<List<EntryStep>> entryHeard(int work, String? answer) => _turn(3478, (o) {
      o.u32(work);
      o.maybe(answer, (v) => o.text(v));
    }, (i) => [for (var n = i.u32(); n > 0; n--) _readEntryStep(i)]);

Future<List<EntryStep>> entryStretched(int work, String key) => _turn(3479, (o) {
      o.u32(work);
      o.text(key);
    }, (i) => [for (var n = i.u32(); n > 0; n--) _readEntryStep(i)]);

Future<List<EntryStep>> entryAwake(int work) => _turn(3480, (o) => o.u32(work), (i) => [for (var n = i.u32(); n > 0; n--) _readEntryStep(i)]);

/// Abandons an unfinished operation, including its keys.
Future<void> entryCancel(int work) => _turn(3481, (o) => o.u32(work), (i) {});

Future<List<EntryStep>> recoveryMake({required int work, required RecoveryHere here, required Uint8List identity, required String words, required String next, required String key}) => _turn(3482, (o) {
      o.u32(work);
      _putRecoveryHere(o, here);
      o.bytes(identity);
      o.text(words);
      o.text(next);
      o.text(key);
    }, (i) => [for (var n = i.u32(); n > 0; n--) _readEntryStep(i)]);

Future<List<EntryStep>> recoveryContinue({required int work, required RecoveryHere here, required String kept, required bool start}) => _turn(3483, (o) {
      o.u32(work);
      _putRecoveryHere(o, here);
      o.text(kept);
      o.flag(start);
    }, (i) => [for (var n = i.u32(); n > 0; n--) _readEntryStep(i)]);

Future<List<EntryStep>> recoverySwitch({required int work, required EntryDevice device, required String profile}) => _turn(3484, (o) {
      o.u32(work);
      _putEntryDevice(o, device);
      o.text(profile);
    }, (i) => [for (var n = i.u32(); n > 0; n--) _readEntryStep(i)]);

/// A turn that cannot reach friends and circles yet waits for the next run of the account.
Future<RecoveryDelivery?> recoveryDelivery(int work, bool ready) => _turn(3485, (o) {
      o.u32(work);
      o.flag(ready);
    }, (i) => i.maybe(() => _readRecoveryDelivery(i)));

Future<List<EntryStep>> recoveryTold({required int work, required RecoveryTold friends, required RecoveryTold circles, required bool computers, required String files, required bool copied}) => _turn(3486, (o) {
      o.u32(work);
      _putRecoveryTold(o, friends);
      _putRecoveryTold(o, circles);
      o.flag(computers);
      o.text(files);
      o.flag(copied);
    }, (i) => [for (var n = i.u32(); n > 0; n--) _readEntryStep(i)]);

Future<void> linksStarted() => _turn(3612, (o) {}, (i) {});

/// Which plugins are on is the same on every device of the account from now on, where the person has not switched that
/// off.
Future<void> switchesBegin() => _turn(3613, (o) {}, (i) {});

/// Brings this device and the account's others into step now; `account_said` once that is done.
Future<void> switchesSync(int work) => _turn(3614, (o) => o.u32(work), (i) {});

/// The app came to the front.
Future<void> switchesFront() => _turn(3615, (o) {}, (i) {});

/// The person switched a plugin, at its version where it is a pack.
Future<void> pluginSwitched({required String id, required bool on, String? version}) => _turn(3616, (o) {
      o.text(id);
      o.flag(on);
      o.maybe(version, (v) => o.text(v));
    }, (i) {});

/// The person has them kept the same from now on, or no more.
Future<void> switchesSet(bool on) => _turn(3617, (o) => o.flag(on), (i) {});

/// What one waited for may be there now, as the marketplace's list of packs.
Future<void> switchesLookAgain() => _turn(3618, (o) {}, (i) {});

/// What was asked of a plugin with `plugin_turn` or `pack_fetch` is `done`, or to be tried again later.
Future<void> pluginDone(String id, bool done) => _turn(3619, (o) {
      o.text(id);
      o.flag(done);
    }, (i) {});

/// The account's sign-ins to other networks are the same on every device from now on.
Future<void> signInsBegin() => _turn(3620, (o) {}, (i) {});

Future<void> signInsEnd() => _turn(3621, (o) {}, (i) {});

/// Brings this device and the account's others into step now; `account_said` once that is done.
Future<void> signInsPull(int work) => _turn(3622, (o) => o.u32(work), (i) {});

/// The person signed in to a network here, with `made` where the network can't say with what: a JSON object.
Future<void> signInShare(String id, String made) => _turn(3623, (o) {
      o.text(id);
      o.text(made);
    }, (i) {});

/// The person signed out of a network here.
Future<void> signInUnshare(String id) => _turn(3624, (o) => o.text(id), (i) {});

/// The person signed in with `one`, a sign-in that the account keeps.
Future<void> signInTook(String id, String one) => _turn(3625, (o) {
      o.text(id);
      o.text(one);
    }, (i) {});

/// The sign-in that the account keeps for a network, a JSON object.
Future<void> signInKept(int work, String id) => _turn(3626, (o) {
      o.u32(work);
      o.text(id);
    }, (i) {});

/// On a phone: a computer that follows it asks for the sign-ins here, and says which it has itself. `account_said` has
/// the answer.
Future<void> signInsAsked(int work, String question) => _turn(3627, (o) {
      o.u32(work);
      o.text(question);
    }, (i) {});

/// The network that was to be started was, or can't be.
Future<void> networkStarted(String id) => _turn(3628, (o) => o.text(id), (i) {});

/// How the networks stand has changed.
Future<void> networksChanged() => _turn(3629, (o) {}, (i) {});

/// The network was signed in to with what `network_sign_in` gave, or was not.
Future<void> networkSignedIn(String id, bool went) => _turn(3630, (o) {
      o.text(id);
      o.flag(went);
    }, (i) {});

/// What the person last said of each plugin.
Stream<List<PluginSaid>> pluginsSaid() => _watch(3631, (o) {}, (i) => [for (var n = i.u32(); n > 0; n--) _readPluginSaid(i)]);

/// Begins or stops taking tasks on this computer alone.
Future<void> assistantLocalStart(bool on) => _turn(3641, (o) => o.flag(on), (i) {});

/// The local model answered, or the question was cancelled.
Future<void> assistantLocalOver({required int number, required String answer, required bool failed}) => _turn(3642, (o) {
      o.u32(number);
      o.text(answer);
      o.flag(failed);
    }, (i) {});

/// Takes this browser's rows, alongside those of the regular chats.
Future<void> assistantsStore() => _turn(3643, (o) {}, (i) {});

/// Opens one chat. An account's rows belong to that account alone.
Future<void> assistantBegin(Assistant who, String owner) => _turn(3644, (o) {
      o.u8(who.index);
      o.text(owner);
    }, (i) {});

/// Writes a task or a message in its thread, and returns the new message's id.
Future<String> assistantWrite(Assistant who, AssistantDraft draft) => _turn(3645, (o) {
      o.u8(who.index);
      _putAssistantDraft(o, draft);
    }, (i) => i.text());

/// A message or a task's state from another of the account's devices.
Future<void> assistantHeard(Assistant who, String body) => _turn(3646, (o) {
      o.u8(who.index);
      o.text(body);
    }, (i) {});

/// A task's state here, or only its live line.
Future<void> assistantSay({required Assistant who, required String state, required bool live}) => _turn(3647, (o) {
      o.u8(who.index);
      o.text(state);
      o.flag(live);
    }, (i) {});

/// Puts a task away or brings it back.
Future<void> assistantArchive({required Assistant who, required String task, required bool away}) => _turn(3648, (o) {
      o.u8(who.index);
      o.text(task);
      o.flag(away);
    }, (i) {});

/// Stops a task on every device.
Future<void> assistantStop(Assistant who, String task) => _turn(3649, (o) {
      o.u8(who.index);
      o.text(task);
    }, (i) {});

/// Tells other devices whether this computer can take tasks.
Future<void> assistantHere(Assistant who, String? device) => _turn(3650, (o) {
      o.u8(who.index);
      o.maybe(device, (v) => o.text(v));
    }, (i) {});

/// Tells other devices how each running task stands now.
Future<void> assistantRunning(Assistant who) => _turn(3651, (o) => o.u8(who.index), (i) {});

/// Asks the other devices for what they have.
Future<void> assistantAsk(Assistant who) => _turn(3652, (o) => o.u8(who.index), (i) {});

/// Tries what could not go before.
Future<void> assistantRetry(Assistant who) => _turn(3653, (o) => o.u8(who.index), (i) {});

/// The chat is open on this device.
Future<void> assistantMark(Assistant who) => _turn(3654, (o) => o.u8(who.index), (i) {});

/// Replies to a message in a task's thread.
Future<void> assistantReply({required Assistant who, required String at, required String text, required String model, required String effort}) => _turn(3655, (o) {
      o.u8(who.index);
      o.text(at);
      o.text(text);
      o.text(model);
      o.text(effort);
    }, (i) {});

/// Clears this device's copy.
Future<void> assistantClear(Assistant who) => _turn(3656, (o) => o.u8(who.index), (i) {});

/// Keeps the version the previous release can read before the app is put away.
Future<void> assistantsKeep() => _turn(3657, (o) {}, (i) {});

/// Which computers can take a task.
Stream<AssistantPresence> assistantPresence(Assistant who) => _watch(3658, (o) => o.u8(who.index), (i) => _readAssistantPresence(i));

/// How many rows still have to go to the other devices.
Stream<int> assistantOwed(Assistant who) => _watch(3659, (o) => o.u8(who.index), (i) => i.u32());

/// The rows of a chat and what changed in them.
Stream<AssistantRows> assistantRows(Assistant who) => _watch(3660, (o) => o.u8(who.index), (i) => _readAssistantRows(i));

/// A single task with its own tools and conversation, isolated from the person's private chats.
Future<bool> assistantWork(Assistant who, TaskInput input) => _turn(3728, (o) {
      o.u8(who.index);
      _putTaskInput(o, input);
    }, (i) => i.flag());

/// New words or cancellation during a separate task.
Future<void> assistantPoke(TaskStepId id, bool stop) => _turn(3729, (o) {
      _putTaskStepId(o, id);
      o.flag(stop);
    }, (i) {});

/// What was written since the last step.
Future<void> assistantTold({required TaskStepId id, required List<String> words, required String pictures}) => _turn(3730, (o) {
      _putTaskStepId(o, id);
      o.each(words.length, (n0) => o.text(words[n0]));
      o.text(pictures);
    }, (i) {});

/// This computer starts taking tasks, or has new settings.
Future<void> assistantDesk({required Assistant who, required String device, required String settings, required bool hasKey, required DeskTimes times}) => _turn(3731, (o) {
      o.u8(who.index);
      o.text(device);
      o.text(settings);
      o.flag(hasKey);
      _putDeskTimes(o, times);
    }, (i) {});

/// This computer no longer takes tasks.
Future<void> assistantLeave(Assistant who) => _turn(3732, (o) => o.u8(who.index), (i) {});

/// The task's history, notes and available tools.
Future<void> assistantHistory(TaskStepId id, TaskHistory history) => _turn(3733, (o) {
      _putTaskStepId(o, id);
      _putTaskHistory(o, history);
    }, (i) {});

/// Where the requested files were saved.
Future<void> assistantBrought(TaskStepId id, List<List<TaskFile>> files) => _turn(3734, (o) {
      _putTaskStepId(o, id);
      o.each(files.length, (n0) => o.each(files[n0].length, (n1) => _putTaskFile(o, files[n0][n1])));
    }, (i) {});

/// A piece of a response. Only the first piece needs the status code.
Future<void> assistantAnswer({required TaskStepId id, int? status, required Uint8List bytes, required bool done, required bool lost, int? retry}) => _turn(3735, (o) {
      _putTaskStepId(o, id);
      o.maybe(status, (v) => o.u32(v));
      o.bytes(bytes);
      o.flag(done);
      o.flag(lost);
      o.maybe(retry, (v) => o.i64(v));
    }, (i) {});

/// A tool's result, in JSON, or the output of a shell command with its exit code.
/// With a command, error says if the shell was interrupted while it ran.
Future<void> assistantUsed({required TaskStepId id, required String content, required bool error, int? code}) => _turn(3736, (o) {
      _putTaskStepId(o, id);
      o.text(content);
      o.flag(error);
      o.maybe(code, (v) => o.i64(v));
    }, (i) {});

/// Everything for the task is closed and its conversation saved. These words go into its thread.
Future<void> assistantOver({required TaskStepId id, required String words, TaskEnd? refusal}) => _turn(3737, (o) {
      _putTaskStepId(o, id);
      o.text(words);
      o.maybe(refusal, (v) => o.u8(v.index));
    }, (i) {});

/// Start a request without handing the host any policy.
Future<FixStep> circleFixStart(FixInput input) => _turn(3829, (o) => _putFixInput(o, input), (i) => _readFixStep(i));

/// A completed device operation or a host exception.
Future<FixStep> circleFixNext({required int id, required FixRun reply, required bool stopped, String? exception}) => _turn(3830, (o) {
      o.u32(id);
      _putFixRun(o, reply);
      o.flag(stopped);
      o.maybe(exception, (v) => o.text(v));
    }, (i) => _readFixStep(i));

/// Drop an interrupted request.
Future<void> circleFixClose(int id) => _turn(3831, (o) => o.u32(id), (i) {});

/// The service's sign-in page.
Future<String?> pictureLogin(int id, PictureService service) => _turn(3843, (o) {
      o.u32(id);
      _putPictureService(o, service);
    }, (i) => i.maybe(() => i.text()));

/// What to trade for a sign-in. Empty for a refusal and absent for a bad callback.
Future<String?> pictureCallback({required int id, required String method, required String host, required String target}) => _turn(3844, (o) {
      o.u32(id);
      o.text(method);
      o.text(host);
      o.text(target);
    }, (i) => i.maybe(() => i.text()));

/// A single picture, or only a check that this service is available.
Future<PictureStep> pictureStart({required int id, required PictureService service, PictureKind? kind, required String prompt, String? tools}) => _turn(3845, (o) {
      o.u32(id);
      _putPictureService(o, service);
      o.maybe(kind, (v) => o.u8(v.index));
      o.text(prompt);
      o.maybe(tools, (v) => o.text(v));
    }, (i) => _readPictureStep(i));

/// More of the service's answer. No more is needed once there is a next step.
Future<PictureStep?> pictureRead({required int id, required String contentType, String? session, required Uint8List bytes, required bool done}) => _turn(3846, (o) {
      o.u32(id);
      o.text(contentType);
      o.maybe(session, (v) => o.text(v));
      o.bytes(bytes);
      o.flag(done);
    }, (i) => i.maybe(() => _readPictureStep(i)));

/// What Codex brought, a notification sent or the end of a wait.
Future<PictureStep> pictureNext(int id, String? answer) => _turn(3847, (o) {
      o.u32(id);
      o.maybe(answer, (v) => o.text(v));
    }, (i) => _readPictureStep(i));

/// The sign-in or drawing ended.
Future<void> pictureClose(int id) => _turn(3848, (o) => o.u32(id), (i) {});

Future<void> lockBegin(String? record) => _turn(3904, (o) => o.maybe(record, (v) => o.text(v)), (i) {});

/// Whether the new settings reached the key store.
Future<void> lockChanged(bool kept) => _turn(3905, (o) => o.flag(kept), (i) {});

Future<void> lockNow() => _turn(3906, (o) {}, (i) {});

Future<void> lockLeave(bool behind) => _turn(3907, (o) => o.flag(behind), (i) {});

Future<void> lockBack() => _turn(3908, (o) {}, (i) {});

Future<void> lockTick() => _turn(3909, (o) {}, (i) {});

Future<LockStretch?> lockPin({required String pin, required bool set, required bool opens}) => _turn(3910, (o) {
      o.text(pin);
      o.flag(set);
      o.flag(opens);
    }, (i) => i.maybe(() => _readLockStretch(i)));

Future<bool> lockStretched(int number, Uint8List hash) => _turn(3911, (o) {
      o.u32(number);
      o.bytes(hash);
    }, (i) => i.flag());

Future<bool> lockFinger(bool unlock) => _turn(3912, (o) => o.flag(unlock), (i) => i.flag());

Future<bool> lockFingerGiven(bool unlock, bool given) => _turn(3913, (o) {
      o.flag(unlock);
      o.flag(given);
    }, (i) => i.flag());

Future<bool> lockCode(String typed) => _turn(3914, (o) => o.text(typed), (i) => i.flag());

Future<bool> lockUseCode(String? secret, String typed) => _turn(3915, (o) {
      o.maybe(secret, (v) => o.text(v));
      o.text(typed);
    }, (i) => i.flag());

Future<KeyPrompt?> lockKey(bool add) => _turn(3916, (o) => o.flag(add), (i) => i.maybe(() => _readKeyPrompt(i)));

/// Empty for success, none if cancelled, otherwise why the system refused.
Future<String?> lockKeyGiven(String? name, String? reply) => _turn(3917, (o) {
      o.maybe(name, (v) => o.text(v));
      o.maybe(reply, (v) => o.text(v));
    }, (i) => i.maybe(() => i.text()));

Future<void> lockNameKey(String id, String? name) => _turn(3918, (o) {
      o.text(id);
      o.maybe(name, (v) => o.text(v));
    }, (i) {});

Future<void> lockAfter(int seconds) => _turn(3919, (o) => o.i64(seconds), (i) {});

Future<void> lockBiometric(bool on) => _turn(3920, (o) => o.flag(on), (i) {});

Future<void> lockRemove() => _turn(3921, (o) {}, (i) {});

Stream<LockState> lockState() => _watch(3922, (o) {}, (i) => _readLockState(i));

/// No record and no file for a new vault. Either one on its own is an error.
Future<bool> vaultOpen({required String account, String? record, Uint8List? file}) => _turn(3941, (o) {
      o.text(account);
      o.maybe(record, (v) => o.text(v));
      o.maybe(file, (v) => o.bytes(v));
    }, (i) => i.flag());

Future<void> vaultTouch() => _turn(3942, (o) {}, (i) {});

Future<void> vaultClose() => _turn(3943, (o) {}, (i) {});

/// Reserve the identifier with the request. A later collection can be committed before the host
/// resumes, so the last key in a view is not a receipt for a particular request.
Future<VaultCollection> vaultCollect(String name) => _turn(3944, (o) => o.text(name), (i) => _readVaultCollection(i));

Future<int> vaultSave({required String id, required String title, required String kind, required String user, required String value, String? folder}) => _turn(3945, (o) {
      o.text(id);
      o.text(title);
      o.text(kind);
      o.text(user);
      o.text(value);
      o.maybe(folder, (v) => o.text(v));
    }, (i) => i.i64());

Future<int> vaultDelete(String id) => _turn(3946, (o) => o.text(id), (i) => i.i64());

Future<int> vaultShare({required String target, required String friend, required int lasts, required bool collection, required bool once}) => _turn(3947, (o) {
      o.text(target);
      o.text(friend);
      o.i64(lasts);
      o.flag(collection);
      o.flag(once);
    }, (i) => i.i64());

Future<int> vaultRevoke(String id) => _turn(3948, (o) => o.text(id), (i) => i.i64());

/// The receipt from the key store. A missing record is different from a read that failed.
Future<void> vaultSaved({required bool went, required bool read, String? record}) => _turn(3949, (o) {
      o.flag(went);
      o.flag(read);
      o.maybe(record, (v) => o.text(v));
    }, (i) {});

/// Friends with a verified safety number and a route.
Future<void> vaultFriends(List<String> friends) => _turn(3950, (o) => o.each(friends.length, (n0) => o.text(friends[n0])), (i) {});

Future<bool> vaultLook(String friend, String grant) => _turn(3951, (o) {
      o.text(friend);
      o.text(grant);
    }, (i) => i.flag());

Future<void> vaultHeard(String from, String packet) => _turn(3952, (o) {
      o.text(from);
      o.text(packet);
    }, (i) {});

/// What is on screen, after each successful write. Empty once closed.
Stream<String> vaultItems() => _watch(3953, (o) {}, (i) => i.text());

/// A share while it is being looked at. Empty while a change is being checked.
Stream<String> vaultHanded() => _watch(3954, (o) {}, (i) => i.text());

/// Begin with the public book. These agents want tokens from the device store.
Future<List<String>> agentsBegin() => _turn(4003, (o) {}, (i) => [for (var n = i.u32(); n > 0; n--) i.text()]);

Future<void> agentToken(String agent, String token) => _turn(4004, (o) {
      o.text(agent);
      o.text(token);
    }, (i) {});

Future<String?> agentByToken(String token) => _turn(4005, (o) => o.text(token), (i) => i.maybe(() => i.text()));

/// The device has kept the agent's key and token.
Future<bool> agentAdd(String text, String token) => _turn(4006, (o) {
      o.text(text);
      o.text(token);
    }, (i) => i.flag());

Future<int?> agentRevoke(String agent) => _turn(4007, (o) => o.text(agent), (i) => i.maybe(() => i.i64()));

Future<bool> agentRemove(String agent) => _turn(4008, (o) => o.text(agent), (i) => i.flag());

Future<bool> agentHear(String text, bool mine) => _turn(4009, (o) {
      o.text(text);
      o.flag(mine);
    }, (i) => i.flag());

Future<List<String>> agentTold() => _turn(4010, (o) {}, (i) => [for (var n = i.u32(); n > 0; n--) i.text()]);

Future<bool> agentMaySend(String agent) => _turn(4011, (o) => o.text(agent), (i) => i.flag());

Future<void> agentSent(String agent) => _turn(4012, (o) => o.text(agent), (i) {});

Stream<AgentBook> agentBook() => _watch(4013, (o) {}, (i) => _readAgentBook(i));

/// Holds what the relay says of a name to the chain: `name_compared` says how it stands. `moved`: the statement by
/// which whoever it names went on under this key, where there is one.
Future<void> nameCompare({required int number, required String name, required String id, required Uint8List key, String? moved}) => _turn(4015, (o) {
      o.u32(number);
      o.text(name);
      o.text(id);
      o.bytes(key);
      o.maybe(moved, (v) => o.text(v));
    }, (i) {});

/// Learns what name an identity holds on the chain: `name_holding_said` says it, or `money_did` why not.
Future<void> nameAskHolding(int number, String id) => _turn(4016, (o) {
      o.u32(number);
      o.text(id);
    }, (i) {});

/// Reads a name's record, and finds the transaction that made it: `name_proved` has them, or `money_did` why not.
Future<void> nameProve(int number, String name) => _turn(4017, (o) {
      o.u32(number);
      o.text(name);
    }, (i) {});

/// Reads something from a contract, straight from the chain: `money_did` has the answer in hex.
Future<void> chainRead({required int number, required String contract, required String data}) => _turn(4018, (o) {
      o.u32(number);
      o.text(contract);
      o.text(data);
    }, (i) {});

/// Compares the account, recipient and wallet again after confirmation. On success money_did carries
/// the card to put in this chat, also when signed and still on its way.
Future<void> giftSend({required int number, required GiftReview shown, required GiftReview current, required String note}) => _turn(4035, (o) {
      o.u32(number);
      _putGiftReview(o, shown);
      _putGiftReview(o, current);
      o.text(note);
    }, (i) {});

/// Asks about a card once. A silent relay can be asked again after a minute.
Future<void> giftCheck({required String id, required int count, required String from, required String to}) => _turn(4036, (o) {
      o.text(id);
      o.i64(count);
      o.text(from);
      o.text(to);
    }, (i) {});

Stream<GiftStatus> giftStatus({required String id, required int count, required String from, required String to}) => _watch(4037, (o) {
      o.text(id);
      o.i64(count);
      o.text(from);
      o.text(to);
    }, (i) => _readGiftStatus(i));

Stream<GiftState> giftState({required String id, required int count, required String from, required String to}) => _watch(4038, (o) {
      o.text(id);
      o.i64(count);
      o.text(from);
      o.text(to);
    }, (i) => GiftState.values[i.u8()]);

/// Begins with the balance, receipts and gifts in doubt kept for this account.
Future<void> shopBegin({required bool store, required bool spends, required String hub}) => _turn(4050, (o) {
      o.flag(store);
      o.flag(spends);
      o.text(hub);
    }, (i) {});

/// What was said on the hub. On another official relay, the first relay alone counts the account's Stardust.
Future<void> shopHeard(String hub, String frame) => _turn(4051, (o) {
      o.text(hub);
      o.text(frame);
    }, (i) {});

Future<void> shopAccount(String owner) => _turn(4052, (o) => o.text(owner), (i) {});

Future<void> shopRefresh(String hub) => _turn(4053, (o) => o.text(hub), (i) {});

Future<List<ShopGift>> shopTakeGifts() => _turn(4054, (o) {}, (i) => [for (var n = i.u32(); n > 0; n--) _readShopGift(i)]);

Future<void> shopShowcase(int number, String badge) => _turn(4055, (o) {
      o.u32(number);
      o.text(badge);
    }, (i) {});

/// Buys just the item and level the person agreed to, at the price they saw.
Future<void> shopBuy({required int number, required String item, required int price, required String owner, String? own, required bool chain}) => _turn(4056, (o) {
      o.u32(number);
      o.text(item);
      o.i64(price);
      o.text(owner);
      o.maybe(own, (v) => o.text(v));
      o.flag(chain);
    }, (i) {});

Stream<ShopBalance> shopBalance() => _watch(4057, (o) {}, (i) => _readShopBalance(i));

/// The device has attached the pass screen to this core, including after a restart.
Future<void> passViewsBegin() => _turn(4109, (o) {}, (i) {});

/// Looks up how far someone paid for a circle, and with their `wallet` what they have there to post with and what the
/// chain says that it asks, unless that is known already. `fresh`: whatever is known. `money_did` says when all of it
/// is known, or that it can't be.
Future<void> passLook({required int number, required String pay, required String id, String? wallet, required bool fresh}) => _turn(4110, (o) {
      o.u32(number);
      o.text(pay);
      o.text(id);
      o.maybe(wallet, (v) => o.text(v));
      o.flag(fresh);
    }, (i) {});

/// Puts what a circle is to ask on the chain, paid to this wallet; or `free`, takes it away there, so that nothing
/// more can be paid.
Future<void> passSetTerms({required int number, required String terms, required bool free}) => _turn(4111, (o) {
      o.u32(number);
      o.text(terms);
      o.flag(free);
    }, (i) {});

/// Buys so many times the time that a circle sells. The person agrees twice: that the circle's contract may take the
/// price, and to the payment. `money_did` says when that went, and `pass_confirmed` whether the chain has it.
Future<void> passBuy({required int number, required String seed, required int times, String? shown, String? wallet}) => _turn(4112, (o) {
      o.u32(number);
      o.text(seed);
      o.u32(times);
      o.maybe(shown, (v) => o.text(v));
      o.maybe(wallet, (v) => o.text(v));
    }, (i) {});

/// Puts in for so many posts, in the same way.
Future<void> passDeposit({required int number, required String seed, required int posts, String? shown, String? wallet}) => _turn(4113, (o) {
      o.u32(number);
      o.text(seed);
      o.u32(posts);
      o.maybe(shown, (v) => o.text(v));
      o.maybe(wallet, (v) => o.text(v));
    }, (i) {});

/// Asks for what is left there; or `take`, once it may be had, takes it.
Future<void> passLeave({required int number, required String seed, required bool take}) => _turn(4114, (o) {
      o.u32(number);
      o.text(seed);
      o.flag(take);
    }, (i) {});

/// Has the newest receipt of someone's posts paid out to this wallet, which the circle's payments go to.
Future<void> passCollect({required int number, required String seed, required String id, required String wallet}) => _turn(4115, (o) {
      o.u32(number);
      o.text(seed);
      o.text(id);
      o.text(wallet);
    }, (i) {});

/// Pays for this account's next post from its own wallet. `pass_receipt` has what goes with it, or nothing where it
/// may not be posted.
Future<void> passStamp({required int number, required String seed, required String post}) => _turn(4116, (o) {
      o.u32(number);
      o.text(seed);
      o.text(post);
    }, (i) {});

/// Whether what came with a post by someone pays for it: `post_paid` says so.
Future<void> passCheck({required int number, required String seed, required String from, required String post, String? receipt}) => _turn(4117, (o) {
      o.u32(number);
      o.text(seed);
      o.text(from);
      o.text(post);
      o.maybe(receipt, (v) => o.text(v));
    }, (i) {});

/// What the chain says of passes, and the receipts that may be collected: all of it first, and then what changed.
Stream<PassNews> passes() => _watch(4118, (o) {}, (i) => _readPassNews(i));

/// The friend request and its payment must use the same reference.
Future<SpendReference> firstMessageOrder({required String to, required int price, required String proposed}) => _turn(4130, (o) {
      o.text(to);
      o.i64(price);
      o.text(proposed);
    }, (i) => _readSpendReference(i));

/// A used receipt can go on the request. The host reports success only after keeping the request.
Future<bool> firstMessageResult(SpendReference order, String? problem) => _turn(4131, (o) {
      _putSpendReference(o, order);
      o.maybe(problem, (v) => o.text(v));
    }, (i) => i.flag());

/// What the relay says of the account's Stardust, as JSON; empty where it counts that itself.
Future<void> stardustSaid(String said) => _turn(4132, (o) => o.text(said), (i) {});

/// The relay said by itself what became of a spend.
Future<void> stardustSpent(String said) => _turn(4133, (o) => o.text(said), (i) {});

/// Makes this device's wallet the account's: `stardust_linked` says when it is, and `money_did` why it isn't.
Future<void> stardustLink(int number) => _turn(4134, (o) => o.u32(number), (i) {});

/// Spends so much, the price that was shown. `money_did` has the hash.
Future<void> stardustSpend({required int number, required StardustFor what, required int count}) => _turn(4135, (o) {
      o.u32(number);
      _putStardustFor(o, what);
      o.i64(count);
    }, (i) {});

/// Takes Stardust out of the app where the relay counts it. The wallet claims it, once the person agreed.
Future<void> stardustWithdraw(int number, int count) => _turn(4136, (o) {
      o.u32(number);
      o.i64(count);
    }, (i) {});

/// Claims what left the app before.
Future<void> stardustClaim(int number, String voucher) => _turn(4137, (o) {
      o.u32(number);
      o.text(voucher);
    }, (i) {});

/// Puts Stardust from the wallet back into the app, once the person agreed.
Future<void> stardustDeposit(int number, int count) => _turn(4138, (o) {
      o.u32(number);
      o.i64(count);
    }, (i) {});

/// Asks the relay on what terms it takes tips and paid first messages, unless it said so before.
Future<void> stardustHold(int number) => _turn(4139, (o) => o.u32(number), (i) {});

Future<void> stardustStanding(int number) => _turn(4140, (o) => o.u32(number), (i) {});

/// All that the relay says of the account's Stardust and its pieces: `money_did` has it, as JSON.
Future<void> stardustAccount(int number) => _turn(4141, (o) => o.u32(number), (i) {});

/// A signed launch request never accepts a caller-provided amount, wallet or account.
Future<void> stardustLaunch(int number, bool claim) => _turn(4142, (o) {
      o.u32(number);
      o.flag(claim);
    }, (i) {});

/// What someone asks for a first message: `money_did` has it in digits.
Future<void> firstMessagePrice(int number, String of) => _turn(4143, (o) {
      o.u32(number);
      o.text(of);
    }, (i) {});

/// Asks the relay what this account asks for one.
Future<void> firstMessageOwnPrice(int number) => _turn(4144, (o) => o.u32(number), (i) {});

/// Asks so much for one from now on; 0 for nothing.
Future<void> firstMessageSetPrice(int number, int count) => _turn(4145, (o) {
      o.u32(number);
      o.i64(count);
    }, (i) {});

/// Looks whether what someone who asks says that they paid is held for this account.
Future<void> firstMessageLook({required int number, required String asker, required String payment}) => _turn(4146, (o) {
      o.u32(number);
      o.text(asker);
      o.text(payment);
    }, (i) {});

/// A chat shows these tips, and it isn't known yet whether they were paid.
Future<void> tipsShown(List<String> ids) => _turn(4147, (o) => o.each(ids.length, (n0) => o.text(ids[n0])), (i) {});

Stream<StardustNow> stardust() => _watch(4148, (o) {}, (i) => _readStardustNow(i));

/// The tips that are known to be paid: all of them first, and then the new ones.
Stream<List<Paid>> tipsPaid() => _watch(4149, (o) {}, (i) => [for (var n = i.u32(); n > 0; n--) _readPaid(i)]);

/// Begins the wallet of this device. `kept`: what the store of secrets has under `wallet`, empty where it has
/// nothing; none where it can't be read, and then nothing is written over it. `project` and `agent`: what
/// WalletConnect knows the app by, with the kind of its name on a phone and that name.
Future<void> walletBegin({String? kept, required String project, required String agent, required String appKind, required String app}) => _turn(4195, (o) {
      o.maybe(kept, (v) => o.text(v));
      o.text(project);
      o.text(agent);
      o.text(appKind);
      o.text(app);
    }, (i) {});

/// Reattach local handles after a running core starts over.
Future<void> walletRestoreView(String? address, int holds) => _turn(4196, (o) {
      o.maybe(address, (v) => o.text(v));
      o.u32(holds);
    }, (i) {});

/// The address of the account's own wallet, whose key is at hand; none once the account was left.
Future<void> walletOwn(String? address) => _turn(4197, (o) => o.maybe(address, (v) => o.text(v)), (i) {});

/// Chooses the built-in wallet over the connected one, or that one again.
Future<void> walletUseOwn(bool yes) => _turn(4198, (o) => o.flag(yes), (i) {});

/// Waits for a wallet to connect. The link for it is in [`wallet`].
Future<void> walletConnect() => _turn(4199, (o) {}, (i) {});

Future<void> walletStopConnecting() => _turn(4200, (o) {}, (i) {});

Future<void> walletDisconnect() => _turn(4201, (o) {}, (i) {});

/// A page that shows the wallet opened, or closed: the line to it stays while one is open.
Future<void> walletShown(bool on) => _turn(4202, (o) => o.flag(on), (i) {});

/// The app is in front again: what the wallet said meanwhile is asked for.
Future<void> walletWake() => _turn(4203, (o) {}, (i) {});

/// Nobody waits any more for what the connected wallet is asked. A yes to it still counts.
Future<void> walletStopWaiting() => _turn(4204, (o) {}, (i) {});

/// Pays, once the person agreed: in the connected wallet, or to what `wallet_agree` shows them. `money_did` says
/// what came of it.
Future<void> walletPay(int number, PaymentOrder order) => _turn(4205, (o) {
      o.u32(number);
      _putPaymentOrder(o, order);
    }, (i) {});

/// Native MON only, from the named built-in wallet on chain 143.
/// A fee review is required in the same way as for wallet_pay.
Future<void> walletMainnetMon({required int number, required String from, required String to, required String amount}) => _turn(4206, (o) {
      o.u32(number);
      o.text(from);
      o.text(to);
      o.text(amount);
    }, (i) {});

/// What the person said to `wallet_agree`.
Future<void> walletAgreed(int number, bool yes) => _turn(4207, (o) {
      o.u32(number);
      o.flag(yes);
    }, (i) {});

/// Has a text signed by the wallet in use. `wallet_message_result` has the reply, `money_did` any error.
Future<void> walletSignText(int number, String text) => _turn(4208, (o) {
      o.u32(number);
      o.text(text);
    }, (i) {});

/// Asks what the wallet in use has of a coin: `money_did` has it, in digits.
Future<void> walletAskHeld(int number, String coin) => _turn(4209, (o) {
      o.u32(number);
      o.text(coin);
    }, (i) {});

/// A payment card came on a screen, or left it. While it is there it is held to the chain.
Future<void> cardShown(String words, bool on) => _turn(4210, (o) {
      o.text(words);
      o.flag(on);
    }, (i) {});

/// A friend shared an address in a message written at `at`.
Future<void> friendAddress({required String id, required String words, required int at}) => _turn(4211, (o) {
      o.text(id);
      o.text(words);
      o.i64(at);
    }, (i) {});

/// This account shared an address as its own.
Future<void> ownAddressShared(String address) => _turn(4212, (o) => o.text(address), (i) {});

/// The line that `wallet_dial` asked for is open.
Future<void> walletOpened(int line) => _turn(4213, (o) => o.u32(line), (i) {});

/// It is closed, or never opened; with `turned_away` the other end wouldn't have it.
Future<void> walletClosed({required int line, int? code, required bool turnedAway}) => _turn(4214, (o) {
      o.u32(line);
      o.maybe(code, (v) => o.u32(v));
      o.flag(turnedAway);
    }, (i) {});

Future<void> walletHeard(int line, String words) => _turn(4215, (o) {
      o.u32(line);
      o.text(words);
    }, (i) {});

/// Request an approved Monad username registration or link from the selected external wallet.
Future<void> walletUsername({required int number, required String topic, required CollectiblePayment payment}) => _turn(4216, (o) {
      o.u32(number);
      o.text(topic);
      _putCollectiblePayment(o, payment);
    }, (i) {});

Stream<WalletNow> wallet() => _watch(4217, (o) {}, (i) => _readWalletNow(i));

/// All of it first, and then what changed.
Stream<WalletNews> walletNews() => _watch(4218, (o) {}, (i) => _readWalletNews(i));

/// Begins the network of an account, on this device. `replaced`: the device whose place this one took, and when. The
/// links, the routes and the keys are told after it. What was on its way is said not to have gone.
Future<bool> netBegin({required String me, required String device, String? replaced, required int replacedAt}) => _turn(4220, (o) {
      o.text(me);
      o.text(device);
      o.maybe(replaced, (v) => o.text(v));
      o.i64(replacedAt);
    }, (i) => i.flag());

/// What the system's store has under `fs_prekeys`, empty where it has nothing. Never told while the store can't be
/// read: new keys would be written over those it has.
Future<void> netUnlock(String secrets) => _turn(4221, (o) => o.text(secrets), (i) {});

/// Keeps now what would be kept in a while: the app is put away.
Future<void> netSave() => _turn(4222, (o) {}, (i) {});

/// Forgets the device's keys and all that is kept, for signing out. The network goes on where the app does: a device
/// that is off its account's list still talks to its friends, with new keys.
Future<void> netForget() => _turn(4223, (o) {}, (i) {});

/// Whether this device is set to use post-quantum packets.
Future<void> netPostQuantum(bool on) => _turn(4224, (o) => o.flag(on), (i) {});

/// A host address book is a snapshot. Rows without keys are absent,
/// not tombstones for an earlier key of the same account. Avoid refreshing
/// every Direct card and LAN connection when nothing changed.
Future<void> netBook(List<NetKey> peers) => _turn(4225, (o) => o.each(peers.length, (n0) => _putNetKey(o, peers[n0])), (i) {});

/// The keys that changed of the people this account knows, itself among them; with `whole` all there are.
Future<void> netKeys(bool whole, List<NetKey> keys) => _turn(4226, (o) {
      o.flag(whole);
      o.each(keys.length, (n0) => _putNetKey(o, keys[n0]));
    }, (i) {});

/// Adds a route, or tells what it is now.
Future<void> routeIs(RouteIs route) => _turn(4227, (o) => _putRouteIs(o, route), (i) {});

Future<void> routeGone(String id) => _turn(4228, (o) => o.text(id), (i) {});

/// The order the routes are tried in, and those that are turned off.
Future<void> routesAre(List<String> order, List<String> off) => _turn(4229, (o) {
      o.each(order.length, (n0) => o.text(order[n0]));
      o.each(off.length, (n0) => o.text(off[n0]));
    }, (i) {});

/// Something came by a route that is not a link's.
Future<void> routeCame(RouteCame it) => _turn(4230, (o) => _putRouteCame(o, it), (i) {});

/// What everyone was last reached by, from the last run, the one longest quiet first.
Future<void> routesUsedBefore(List<RouteUsed> kept) => _turn(4231, (o) => o.each(kept.length, (n0) => _putRouteUsed(o, kept[n0])), (i) {});

Future<void> routesUsedForget() => _turn(4232, (o) {}, (i) {});

/// Sends an envelope by the first route that brings it to them.
Future<void> netSend(NetSend it) => _turn(4233, (o) => _putNetSend(o, it), (i) {});

/// An envelope to someone that they haven't answered, as JSON, while it may still be sent again.
Future<Uint8List?> netUnanswered(String who, String id) => _turn(4234, (o) {
      o.text(who);
      o.text(id);
    }, (i) => i.maybe(() => i.bytes()));

/// It is known by another way that they have it.
Future<void> netHas(String who, String id) => _turn(4235, (o) {
      o.text(who);
      o.text(id);
    }, (i) {});

/// Whether someone keeps a ledger of what goes and comes: `net_logged` tells of it.
Future<void> netLog(bool on) => _turn(4236, (o) => o.flag(on), (i) {});

/// Lets go of all that is held for someone, who is no friend any more.
Future<void> netLetGo(String who) => _turn(4237, (o) => o.text(who), (i) {});

/// What everyone was last reached by, the one longest quiet first.
Stream<RoutesUsed> routesUsed() => _watch(4238, (o) {}, (i) => _readRoutesUsed(i));

/// The account's other devices that something is sealed for.
Stream<List<NetDevice>> netDevices() => _watch(4239, (o) {}, (i) => [for (var n = i.u32(); n > 0; n--) _readNetDevice(i)]);

/// Begins Direct for this account, after the board and its keys.
Future<void> directBegin(DirectStart it) => _turn(4262, (o) => _putDirectStart(o, it), (i) {});

/// The app is leaving this account or has switched Direct off.
Future<void> directEnd() => _turn(4263, (o) {}, (i) {});

/// A change of routes, visibility, or use of the app.
Future<void> directSet({required bool wanted, required bool invisible, required bool away}) => _turn(4264, (o) {
      o.flag(wanted);
      o.flag(invisible);
      o.flag(away);
    }, (i) {});

/// A new network can try addresses that failed on the old one.
Future<void> directChanged() => _turn(4265, (o) {}, (i) {});

Future<void> directHelpersOnly(bool only) => _turn(4266, (o) => o.flag(only), (i) {});

/// This node has a new address.
Future<void> directHere(int generation, String hint) => _turn(4267, (o) {
      o.u32(generation);
      o.text(hint);
    }, (i) {});

/// A packet stream opened from another device.
Future<void> directOpened({required int generation, required int line, required String node}) => _turn(4268, (o) {
      o.u32(generation);
      o.u32(line);
      o.text(node);
    }, (i) {});

Future<void> directClosed(int line) => _turn(4269, (o) => o.u32(line), (i) {});

/// One whole frame, in the order in which it came.
Future<void> directFrame(int line, Uint8List frame) => _turn(4270, (o) {
      o.u32(line);
      o.bytes(frame);
    }, (i) {});

/// The node went down after it started.
Future<void> directDown(int generation) => _turn(4271, (o) => o.u32(generation), (i) {});

/// The node is needed for a connection outside the packet route.
/// A host with a packet already prepared can submit it to the same route as the board.
Future<void> directPacket({required int number, required String to, required Uint8List packet, required RouteBy by, required int line}) => _turn(4272, (o) {
      o.u32(number);
      o.text(to);
      o.bytes(packet);
      o.u8(by.index);
      o.u32(line);
    }, (i) {});

Future<void> directNeeded() => _turn(4273, (o) {}, (i) {});

Future<void> directBusy(bool busy) => _turn(4274, (o) => o.flag(busy), (i) {});

Future<void> directRefresh() => _turn(4275, (o) {}, (i) {});

Future<void> directHelpers(List<String> said) => _turn(4276, (o) => o.each(said.length, (n0) => o.text(said[n0])), (i) {});

Stream<DirectNow> directNow() => _watch(4277, (o) {}, (i) => _readDirectNow(i));

/// Begins with the contents of the files on this device.
Future<void> ledgerBegin(String device, List<Kept> files) => _turn(4339, (o) {
      o.text(device);
      o.each(files.length, (n0) => _putKept(o, files[n0]));
    }, (i) {});

/// Ends the comparison. While paused the app goes on without keeping a list.
Future<void> ledgerEnd(bool paused) => _turn(4340, (o) => o.flag(paused), (i) {});

/// Tries a comparison now. How many friends it dials.
Future<int> ledgerCheck() => _turn(4341, (o) {}, (i) => i.u32());

Stream<LedgerNow> ledgerNow() => _watch(4342, (o) {}, (i) => _readLedgerNow(i));

/// The phone can open the routes before either address book has started.
/// A failed read keeps the last good list from that source for this account.
Future<List<String>> networkContacts(String? names, List<NumberPeer>? numbers) => _turn(4369, (o) {
      o.maybe(names, (v) => o.text(v));
      o.maybe(numbers, (v) => o.each(v.length, (n0) => _putNumberPeer(o, v[n0])));
    }, (i) => [for (var n = i.u32(); n > 0; n--) i.text()]);

/// A saved node id without its local key marks a restore. None for a store that could not be read.
Future<DeviceName> networkDevice(String? nodeKey) => _turn(4370, (o) => o.maybe(nodeKey, (v) => o.text(v)), (i) => _readDeviceName(i));

/// Routes to run, in order, after the keys are available.
Future<RoutePlan> networkPlan(NetworkPlanInput setup) => _turn(4371, (o) => _putNetworkPlanInput(o, setup), (i) => _readRoutePlan(i));

/// The file of recently used routes, outside backups.
Future<void> routesRead(String? text) => _turn(4372, (o) => o.maybe(text, (v) => o.text(v)), (i) {});

Future<void> routesWipe() => _turn(4373, (o) {}, (i) {});

/// Makes a short-lived room for a pairing code. The link is shown only after joining.
Future<void> pairRoomOpen(int number) => _turn(4374, (o) => o.u32(number), (i) {});

Future<void> pairRoomShow(int number, String url) => _turn(4375, (o) {
      o.u32(number);
      o.text(url);
    }, (i) {});

Future<void> pairRoomDone(int number) => _turn(4376, (o) => o.u32(number), (i) {});

Future<void> pairRoomClose(int number) => _turn(4377, (o) => o.u32(number), (i) {});

/// Follows the relays of circles while the map is visible.
Future<void> circlePlacesFollow(bool on) => _turn(4378, (o) => o.flag(on), (i) {});

Future<void> circlePlacesRefresh() => _turn(4379, (o) {}, (i) {});

Stream<List<CirclePlace>> circlePlaces() => _watch(4380, (o) {}, (i) => [for (var n = i.u32(); n > 0; n--) _readCirclePlace(i)]);

/// A phone's key store can be locked until the first unlock after a restart.
/// A successful read or dropping the route cancels the outstanding retry.
Future<void> networkLoaded(NetworkLoad which, bool ready) => _turn(4410, (o) {
      o.u8(which.index);
      o.flag(ready);
    }, (i) {});

Stream<List<NetworkLoad>> networkLoads() => _watch(4411, (o) {}, (i) => [for (var n = i.u32(); n > 0; n--) NetworkLoad.values[i.u8()]]);

/// Begins, from where the app was when it last ran.
Future<void> fallbackBegin() => _turn(4415, (o) {}, (i) {});

/// The person was asked whether someone may see this device's address (`circle_ask`). None: nobody could be asked.
Future<void> fallbackSaid(bool? yes) => _turn(4416, (o) => o.maybe(yes, (v) => o.flag(v)), (i) {});

Stream<FallbackNow> fallback() => _watch(4417, (o) {}, (i) => _readFallbackNow(i));

/// Begins with what was kept of where an account lives.
Future<void> homesBegin({required String me, required Uint8List key, HomesPace? pace}) => _turn(4419, (o) {
      o.text(me);
      o.bytes(key);
      o.maybe(pace, (v) => _putHomesPace(o, v));
    }, (i) {});

/// The link to the relay the account uses; none where it lets go of it.
Future<void> homesAt(int? link) => _turn(4420, (o) => o.maybe(link, (v) => o.u32(v)), (i) {});

/// Sees to it that there is a record that names the relay in use, and is new enough. `homes_done` says under `number`
/// that it was seen to.
Future<void> homesEnsure(int number) => _turn(4421, (o) => o.u32(number), (i) {});

/// The account is about to move to the relay with this address, dialled at `url` with this pass phrase. That relay is
/// given the record first, then the one that is left, and then the friends whose relay that is. `homes_done` says
/// under `number` that the move can be made.
Future<void> homesMove({required int number, required String address, required String url, String? pass}) => _turn(4422, (o) {
      o.u32(number);
      o.text(address);
      o.text(url);
      o.maybe(pass, (v) => o.text(v));
    }, (i) {});

Stream<HomesNow> homes() => _watch(4423, (o) {}, (i) => _readHomesNow(i));

/// Applies the person's choice, how they are shown, and whether the app is away.
Future<void> lanStart({required bool wanted, required bool computer, required bool invisible, required bool away}) => _turn(4425, (o) {
      o.flag(wanted);
      o.flag(computer);
      o.flag(invisible);
      o.flag(away);
    }, (i) {});

/// The device changed networks.
Future<void> lanChanged() => _turn(4426, (o) {}, (i) {});

/// The listener was closed by the system.
Future<void> lanLost(int session) => _turn(4427, (o) => o.u32(session), (i) {});

/// The list of friends or the keys they use changed.
Future<void> lanRefresh() => _turn(4428, (o) {}, (i) {});

/// A datagram and the source address the socket gave it.
Future<void> lanHeard({required int session, required String address, required Uint8List bytes}) => _turn(4429, (o) {
      o.u32(session);
      o.text(address);
      o.bytes(bytes);
    }, (i) {});

/// An incoming TCP connection. Zero means to close it without reading.
Future<int> lanAccept(int session, String address) => _turn(4430, (o) {
      o.u32(session);
      o.text(address);
    }, (i) => i.u32());

/// A chunk of a connection's byte stream.
Future<void> lanBytes({required int session, required int line, required Uint8List bytes}) => _turn(4431, (o) {
      o.u32(session);
      o.u32(line);
      o.bytes(bytes);
    }, (i) {});

/// The device has a framed socket already. The byte-oriented reader
/// and this entry share the same frame bounds and processing.
Future<void> lanFrame({required int session, required int line, required Uint8List frame}) => _turn(4432, (o) {
      o.u32(session);
      o.u32(line);
      o.bytes(frame);
    }, (i) {});

Future<void> lanClosed(int session, int line) => _turn(4433, (o) {
      o.u32(session);
      o.u32(line);
    }, (i) {});

Stream<LanNow> lanNow() => _watch(4434, (o) {}, (i) => _readLanNow(i));

/// Makes a link. It dials once it is started.
Future<void> linkMake(LinkAbout about) => _turn(4442, (o) => _putLinkAbout(o, about), (i) {});

/// Ends a link, and forgets it.
Future<void> linkDrop(int link) => _turn(4443, (o) => o.u32(link), (i) {});

Future<void> linkStart(int link) => _turn(4444, (o) => o.u32(link), (i) {});

Future<void> linkStop(int link) => _turn(4445, (o) => o.u32(link), (i) {});

/// The app is in use again, after `away` milliseconds. A dial that waits is made now, and a connection held for long
/// is asked whether it is there.
Future<void> linkNudge(int link, int away) => _turn(4446, (o) {
      o.u32(link);
      o.i64(away);
    }, (i) {});

/// Dials anew: the way out is another now.
Future<void> linkDialAgain(int link) => _turn(4447, (o) => o.u32(link), (i) {});

/// The pass phrase for its relay. A link that is down for want of one dials.
Future<void> linkPass(int link, String phrase) => _turn(4448, (o) {
      o.u32(link);
      o.text(phrase);
    }, (i) {});

/// A new phrase from the user is tried at once. A phrase from the store
/// goes through link_pass instead, so a dial in progress is left alone.
Future<void> linkPassAgain(int link, String phrase) => _turn(4449, (o) {
      o.u32(link);
      o.text(phrase);
    }, (i) {});

/// Whether the app is put away.
Future<void> linkAway(int link, bool away) => _turn(4450, (o) {
      o.u32(link);
      o.flag(away);
    }, (i) {});

Future<void> linkMode(int link, LinkMode mode) => _turn(4451, (o) {
      o.u32(link);
      o.u8(mode.index);
    }, (i) {});

/// How the relay wakes this app when it is closed, as JSON.
Future<void> linkPush(int link, String? push) => _turn(4452, (o) {
      o.u32(link);
      o.maybe(push, (v) => o.text(v));
    }, (i) {});

/// Asks to be told when these come and go, now and on every connection to come.
Future<void> linkWatch(int link, List<String> ids) => _turn(4453, (o) {
      o.u32(link);
      o.each(ids.length, (n0) => o.text(ids[n0]));
    }, (i) {});

/// Says something to the relay's keeper of names, as JSON. False where the link is not up.
Future<bool> linkTell(int link, String what) => _turn(4454, (o) {
      o.u32(link);
      o.text(what);
    }, (i) => i.flag());

/// Asks whether the connection is there, and with `rooms` the relay that keeps the rooms: `link_yes` answers under
/// `number`, within so many milliseconds.
Future<void> linkAsk({required int link, required int number, required int within, required bool rooms}) => _turn(4455, (o) {
      o.u32(link);
      o.u32(number);
      o.i64(within);
      o.flag(rooms);
    }, (i) {});

/// Sends a packet to a name: `link_sent` says under `number` what became of it. A quiet one wakes no app that is closed.
Future<void> linkSend({required int link, required int number, required String to, required Uint8List packet, required bool quiet}) => _turn(4456, (o) {
      o.u32(link);
      o.u32(number);
      o.text(to);
      o.bytes(packet);
      o.flag(quiet);
    }, (i) {});

/// The connection with this number is there. For a relay in someone's app, `node` is the device it was found on, as
/// the way there proved.
Future<void> linkOpened({required int link, required int line, String? node}) => _turn(4457, (o) {
      o.u32(link);
      o.u32(line);
      o.maybe(node, (v) => o.text(v));
    }, (i) {});

/// What came on it, in order. Much that came at once is best told at once.
Future<void> linkHeard({required int link, required int line, required List<LinkHeard> all}) => _turn(4458, (o) {
      o.u32(link);
      o.u32(line);
      o.each(all.length, (n0) => _putLinkHeard(o, all[n0]));
    }, (i) {});

/// A connection ended, with the code the relay closed it with.
Future<void> linkClosed({required int link, required int line, int? code}) => _turn(4459, (o) {
      o.u32(link);
      o.u32(line);
      o.maybe(code, (v) => o.u16(v));
    }, (i) {});

/// A dial failed, and why in the words of the way there.
Future<void> linkFailed({required int link, required int line, required String why}) => _turn(4460, (o) {
      o.u32(link);
      o.u32(line);
      o.text(why);
    }, (i) {});

/// Joins a room, now and on every connection to come, until it is left.
Future<void> linkJoin(int link, LinkJoin join) => _turn(4461, (o) {
      o.u32(link);
      _putLinkJoin(o, join);
    }, (i) {});

Future<void> linkLeave(int link, String room) => _turn(4462, (o) {
      o.u32(link);
      o.text(room);
    }, (i) {});

/// The newer list of who may write in a room that is read only, as JSON.
Future<void> linkAnchor({required int link, required String room, required String grants}) => _turn(4463, (o) {
      o.u32(link);
      o.text(room);
      o.text(grants);
    }, (i) {});

/// Sends a packet to a room, or with `ToOne` to one who is there. False where it can't be sent now.
Future<bool> linkRoomSend({required int link, required String room, required Uint8List packet, required RoomHow how, String? to}) => _turn(4464, (o) {
      o.u32(link);
      o.text(room);
      o.bytes(packet);
      o.u8(how.index);
      o.maybe(to, (v) => o.text(v));
    }, (i) => i.flag());

/// Sends a packet for a room to keep. `link_yes` says under `number`, within so many milliseconds, whether it does.
Future<void> linkRoomKeep({required int link, required int number, required String room, required Uint8List packet, required int within}) => _turn(4465, (o) {
      o.u32(link);
      o.u32(number);
      o.text(room);
      o.bytes(packet);
      o.i64(within);
    }, (i) {});

/// All that a room handed over up to `CaughtUp` with this number is written down.
Future<void> linkRoomKept({required int link, required String room, required int tag}) => _turn(4466, (o) {
      o.u32(link);
      o.text(room);
      o.u32(tag);
    }, (i) {});

/// Has the next join of a room hand over all it keeps: what came before is here no more.
Future<void> linkRoomAfresh(int link, String room) => _turn(4467, (o) {
      o.u32(link);
      o.text(room);
    }, (i) {});

/// Asks who is in a room without being in it, now and on every connection to come.
Future<void> linkLook({required int link, required String room, required String token}) => _turn(4468, (o) {
      o.u32(link);
      o.text(room);
      o.text(token);
    }, (i) {});

Future<void> linkUnlook(int link, String room) => _turn(4469, (o) {
      o.u32(link);
      o.text(room);
    }, (i) {});

/// Every link there is.
Stream<List<LinkNow>> links() => _watch(4470, (o) {}, (i) => [for (var n = i.u32(); n > 0; n--) _readLinkNow(i)]);

/// A send receipt alone must not notify the presence listeners.
Stream<List<LinkUpdate>> linkUpdates() => _watch(4471, (o) {}, (i) => [for (var n = i.u32(); n > 0; n--) _readLinkUpdate(i)]);

/// Everyone a relay was asked about, or something was sent to.
Stream<List<LinkPerson>> linkPeople() => _watch(4472, (o) {}, (i) => [for (var n = i.u32(); n > 0; n--) _readLinkPerson(i)]);

/// Begins or ends a link to the selected board.
Future<void> loraStart(bool wanted) => _turn(4477, (o) => o.flag(wanted), (i) {});

Future<void> loraLost(int session) => _turn(4478, (o) => o.u32(session), (i) {});

/// A chunk of serial or TCP bytes. Board log lines can come between frames.
Future<void> loraHeard(int session, Uint8List bytes) => _turn(4479, (o) {
      o.u32(session);
      o.bytes(bytes);
    }, (i) {});

Stream<RadioNow> loraNow() => _watch(4480, (o) {}, (i) => _readRadioNow(i));

/// Begins with the moves that were kept.
Future<void> movesBegin() => _turn(4481, (o) {}, (i) {});

/// Moves were heard together, as JSON, from anywhere: each is known before anything is done about one. `old`: whose
/// they are, where whoever passed them on said that. `checked`: when they were made has been looked at before, and
/// may be ahead of the clock now.
Future<List<MoveTook>> movesHeard({required List<String> said, String? old, required bool checked}) => _turn(4482, (o) {
      o.each(said.length, (n0) => o.text(said[n0]));
      o.maybe(old, (v) => o.text(v));
      o.flag(checked);
    }, (i) => [for (var n = i.u32(); n > 0; n--) MoveTook.values[i.u8()]]);

/// The person says that `old` went to `to`, having compared a number with them. False where no such move was heard.
Future<bool> moveChosen(String old, String to) => _turn(4483, (o) {
      o.text(old);
      o.text(to);
    }, (i) => i.flag());

/// Everyone who moved.
Stream<AllMoved> moved() => _watch(4484, (o) {}, (i) => _readAllMoved(i));

/// Goes into the room of the account whose devices share this key, over a link, as the device with this name; or with
/// no link leaves the one there is. Its two routes are there after it.
Future<void> ownBegin({int? link, required Uint8List key, required String device, OwnPace? pace}) => _turn(4485, (o) {
      o.maybe(link, (v) => o.u32(v));
      o.bytes(key);
      o.text(device);
      o.maybe(pace, (v) => _putOwnPace(o, v));
    }, (i) {});

/// Sends something to the account's other devices.
Future<void> ownSend(OwnSend it) => _turn(4486, (o) => _putOwnSend(o, it), (i) {});

Stream<OwnRoomNow> ownRoom() => _watch(4487, (o) {}, (i) => _readOwnRoomNow(i));

/// Begins with the relays the person added. With `picks` the app looks for a nearer relay by itself from now on, as long
/// as it may.
Future<void> relaysBegin(bool picks) => _turn(4498, (o) => o.flag(picks), (i) {});

/// Which of them someone is looking at.
Future<void> relaysShown(Shown shown) => _turn(4499, (o) => o.u8(shown.index), (i) {});

/// The app came into sight, or went.
Future<void> relaysSight(bool inSight) => _turn(4500, (o) => o.flag(inSight), (i) {});

/// Asks the one in use now, where anyone sees how it stands: the way to it is another.
Future<void> relaysAsk() => _turn(4501, (o) {}, (i) {});

/// Looks for a nearer relay now, as the app does by itself from time to time.
Future<void> relaysLook() => _turn(4502, (o) {}, (i) {});

/// Begin a group of concurrent probes. A late answer must never stand for a later round on the same relay.
Future<int> relayRoundBegin(List<String> hubs, String current) => _turn(4503, (o) {
      o.each(hubs.length, (n0) => o.text(hubs[n0]));
      o.text(current);
    }, (i) => i.u32());

/// One completed probe, or none when the transport stopped before reporting them all.
Future<bool> relayRoundSaid(int number, RelayMeasured? answer) => _turn(4504, (o) {
      o.u32(number);
      o.maybe(answer, (v) => _putRelayMeasured(o, v));
    }, (i) => i.flag());

/// What came of measuring some of those that `relays_measure` named, each once.
Future<void> relaysMeasured(List<RelayMeasured> all) => _turn(4505, (o) => o.each(all.length, (n0) => _putRelayMeasured(o, all[n0])), (i) {});

/// Adds a relay at the address the person typed, once one answers there: `relay_added` says under `number` what came
/// of it.
Future<void> relayAdd(int number, String typed) => _turn(4506, (o) {
      o.u32(number);
      o.text(typed);
    }, (i) {});

Future<void> relayRemove(String address) => _turn(4507, (o) => o.text(address), (i) {});

/// Uplink's own relays, and those the person added.
Stream<RelaysNow> relays() => _watch(4508, (o) {}, (i) => _readRelaysNow(i));

/// Asks whether a relay is at this address, over the link with this number: `relay_met` says it. It is given nothing of
/// this account. `within`: how long it is given to be reached, and then to answer.
Future<void> relayVisit({required int link, required String address, required int within}) => _turn(4509, (o) {
      o.u32(link);
      o.text(address);
      o.i64(within);
    }, (i) {});

/// Records the way in use before Direct is allowed to start.
Future<bool> waysOpen(TunnelWay way, bool vpn) => _turn(4544, (o) {
      o.u8(way.index);
      o.flag(vpn);
    }, (i) => i.flag());

/// Schedule only the next sample. The host reads the native library
/// on request, and reports whether it is still bootstrapping.
Future<void> waysTorWatch(bool poll) => _turn(4545, (o) => o.flag(poll), (i) {});

Future<void> waysChoose(TunnelWay way, String hop) => _turn(4546, (o) {
      o.u8(way.index);
      o.text(hop);
    }, (i) {});

Future<void> waysTwoHops(bool on) => _turn(4547, (o) => o.flag(on), (i) {});

Future<void> waysOnion(String host, String onion) => _turn(4548, (o) {
      o.text(host);
      o.text(onion);
    }, (i) {});

Stream<bool> waysTorDue() => _watch(4549, (o) {}, (i) => i.flag());

/// The device's vault item under vpn, read again after any restart.
Future<void> vpnBegin({required String authority, required bool offered, required String kept, required int interval}) => _turn(4577, (o) {
      o.text(authority);
      o.flag(offered);
      o.text(kept);
      o.i64(interval);
    }, (i) {});

Future<void> vpnNodes(int number) => _turn(4578, (o) => o.u32(number), (i) {});

Future<void> vpnUsage(int number, bool poll) => _turn(4579, (o) {
      o.u32(number);
      o.flag(poll);
    }, (i) {});

Future<void> vpnChoose(int number, String code) => _turn(4580, (o) {
      o.u32(number);
      o.text(code);
    }, (i) {});

Future<void> vpnOn(int number) => _turn(4581, (o) => o.u32(number), (i) {});

/// An answer from a wallet is for one attempt only.
Future<void> vpnSigned(int ticket, VpnSigned reply) => _turn(4582, (o) {
      o.u32(ticket);
      _putVpnSigned(o, reply);
    }, (i) {});

Future<void> vpnSpent(String id, VpnProblem? problem) => _turn(4583, (o) {
      o.text(id);
      o.maybe(problem, (v) => _putVpnProblem(o, v));
    }, (i) {});

Future<void> vpnOff(int number, VpnProblem? why) => _turn(4584, (o) {
      o.u32(number);
      o.maybe(why, (v) => _putVpnProblem(o, v));
    }, (i) {});

/// A resume never asks for a new lease.
Future<void> vpnResume(int number, bool up) => _turn(4585, (o) {
      o.u32(number);
      o.flag(up);
    }, (i) {});

Future<void> vpnStateChanged(VpnDeviceState state) => _turn(4586, (o) => o.u8(state.index), (i) {});

Future<void> vpnDropped() => _turn(4587, (o) {}, (i) {});

/// The price is the one the person saw, even if the list changed meanwhile.
Future<void> vpnBuy({required int number, required int gb, required int price, required bool chain}) => _turn(4588, (o) {
      o.u32(number);
      o.i64(gb);
      o.i64(price);
      o.flag(chain);
    }, (i) {});

Stream<VpnNow> vpnNow() => _watch(4589, (o) {}, (i) => _readVpnNow(i));

/// The account's key changed while the connection remained open.
Future<void> profileAfresh() => _turn(4616, (o) {}, (i) {});

/// Merge words and callsign, telling the caller once no further write is needed.
Future<void> profileSync(int number) => _turn(4617, (o) => o.u32(number), (i) {});

/// An answer supplied by a directory adapter in place of the current link.
Future<void> profileMessage(String text) => _turn(4618, (o) => o.text(text), (i) {});

/// An answer from the device. Only the field corresponding to the task is read.
Future<void> profileAnswer({required int ticket, bool? yes, String? said, ProfileReply? reply}) => _turn(4619, (o) {
      o.u32(ticket);
      o.maybe(yes, (v) => o.flag(v));
      o.maybe(said, (v) => o.text(v));
      o.maybe(reply, (v) => _putProfileReply(o, v));
    }, (i) {});

/// Begins with what was kept. The public key is the one that signs a claim on a username.
Future<void> profileBegin({required Uint8List key, required int device, required int devices, required bool paired}) => _turn(4620, (o) {
      o.bytes(key);
      o.u32(device);
      o.u32(devices);
      o.flag(paired);
    }, (i) {});

/// Ends outstanding requests before this device changes accounts.
Future<void> profileEnd() => _turn(4621, (o) {}, (i) {});

Future<void> profileDevices(int device, int devices) => _turn(4622, (o) {
      o.u32(device);
      o.u32(devices);
    }, (i) {});

Future<void> profileWake() => _turn(4623, (o) {}, (i) {});

Future<void> profilePresence(String mode) => _turn(4624, (o) => o.text(mode), (i) {});

Future<void> profileWords({String? name, String? bio, String? status, String? picture}) => _turn(4625, (o) {
      o.maybe(name, (v) => o.text(v));
      o.maybe(bio, (v) => o.text(v));
      o.maybe(status, (v) => o.text(v));
      o.maybe(picture, (v) => o.text(v));
    }, (i) {});

Future<void> profileShareLinks(bool on) => _turn(4626, (o) => o.flag(on), (i) {});

Future<void> profileSetLinks(String text) => _turn(4627, (o) => o.text(text), (i) {});

Future<void> profileSetWorn(String text) => _turn(4628, (o) => o.text(text), (i) {});

Future<void> profilePick({required String kind, required String id, required List<String> picked}) => _turn(4629, (o) {
      o.text(kind);
      o.text(id);
      o.each(picked.length, (n0) => o.text(picked[n0]));
    }, (i) {});

Future<void> profilePicture({required String sharp, required String small, required String large}) => _turn(4630, (o) {
      o.text(sharp);
      o.text(small);
      o.text(large);
    }, (i) {});

Future<void> profileForgetPast(String picture) => _turn(4631, (o) => o.text(picture), (i) {});

Future<void> profileBanner(String picture) => _turn(4632, (o) => o.text(picture), (i) {});

/// Signup can give the running profile an account after it already claimed a username.
Future<void> profileRefreshOwner() => _turn(4633, (o) {}, (i) {});

Future<void> profileSetNotes(String owner, String key) => _turn(4634, (o) {
      o.text(owner);
      o.text(key);
    }, (i) {});

Future<void> profileNotesSeen(String owner) => _turn(4635, (o) => o.text(owner), (i) {});

/// A sealed record the account opened. Only what has to go back is returned.
Future<String?> profileRecord(String? record) => _turn(4636, (o) => o.maybe(record, (v) => o.text(v)), (i) => i.maybe(() => i.text()));

Future<List<String>> profilePart(String part) => _turn(4637, (o) => o.text(part), (i) => [for (var n = i.u32(); n > 0; n--) i.text()]);

Future<bool> profileTake({required String part, required int at, required String said}) => _turn(4638, (o) {
      o.text(part);
      o.i64(at);
      o.text(said);
    }, (i) => i.flag());

Future<void> handleListed(bool on, bool shared) => _turn(4639, (o) {
      o.flag(on);
      o.flag(shared);
    }, (i) {});

Future<int> handleWatch(String network, List<String> handles) => _turn(4640, (o) {
      o.text(network);
      o.each(handles.length, (n0) => o.text(handles[n0]));
    }, (i) => i.u32());

Future<void> handleRemove(WatchedHandle who) => _turn(4641, (o) => _putWatchedHandle(o, who), (i) {});

Future<void> handleSeen() => _turn(4642, (o) {}, (i) {});

/// A batch of faces drawn together. Any answers come back on the feed.
Future<void> profileBadges(List<BadgeFace> faces) => _turn(4643, (o) => o.each(faces.length, (n0) => _putBadgeFace(o, faces[n0])), (i) {});

/// A reading of the shop or the account's holdings from its own service.
Future<void> profileHoldings(String said) => _turn(4644, (o) => o.text(said), (i) {});

Stream<ProfileNow?> profileNow() => _watch(4645, (o) {}, (i) => i.maybe(() => _readProfileNow(i)));

Stream<List<WornChoice>> profileChoices(String kind) => _watch(4646, (o) => o.text(kind), (i) => [for (var n = i.u32(); n > 0; n--) _readWornChoice(i)]);

Stream<HandlesNow> handlesNow() => _watch(4647, (o) {}, (i) => _readHandlesNow(i));

/// Subscribe once before profile_begin. Phone, browser and chain reads, and completed operations.
Stream<List<ProfileTask>> profileTasks() => _watch(4648, (o) {}, (i) => [for (var n = i.u32(); n > 0; n--) _readProfileTask(i)]);

Stream<ProfileHeld> profileHeld() => _watch(4649, (o) {}, (i) => _readProfileHeld(i));

Stream<ProfilePhotos> profilePhotos() => _watch(4650, (o) {}, (i) => _readProfilePhotos(i));

Stream<HandleRows> handleRows() => _watch(4651, (o) {}, (i) => _readHandleRows(i));

Stream<HandleChanges> handleChanges() => _watch(4652, (o) {}, (i) => _readHandleChanges(i));

Stream<BadgeChanges> faceBadges() => _watch(4653, (o) {}, (i) => _readBadgeChanges(i));

/// List, remember a newly linked spelling, or choose which one to show.
/// Selecting the empty spelling returns to the default username.
Future<void> profileDisplayAs({required int number, String? name, required bool select}) => _turn(4716, (o) {
      o.u32(number);
      o.maybe(name, (v) => o.text(v));
      o.flag(select);
    }, (i) {});

/// A question for one of the other account services on the same directory.
/// Session-specific request numbers take priority over the legacy matching key.
Future<void> profileAsk({required int number, required String frame, String? reply, int? within}) => _turn(4717, (o) {
      o.u32(number);
      o.text(frame);
      o.maybe(reply, (v) => o.text(v));
      o.maybe(within, (v) => o.i64(v));
    }, (i) {});

/// The direct link on an installation which starts before the room of its own account.
Future<void> profileHub(int? link) => _turn(4718, (o) => o.maybe(link, (v) => o.u32(v)), (i) {});

/// An isolated directory can use a signer supplied by its host. A live
/// relay always uses its own connection's identity and clock.
Future<void> profileStandIn({required Uint8List key, required int every, required int tries}) => _turn(4719, (o) {
      o.bytes(key);
      o.i64(every);
      o.u8(tries);
    }, (i) {});

Future<void> profileChain(int number) => _turn(4720, (o) => o.u32(number), (i) {});

Future<void> profileGreeted(String url, bool chain) => _turn(4721, (o) {
      o.text(url);
      o.flag(chain);
    }, (i) {});

Future<void> handleBadges({required int number, required List<String> ids, required List<String> names}) => _turn(4722, (o) {
      o.u32(number);
      o.each(ids.length, (n0) => o.text(ids[n0]));
      o.each(names.length, (n0) => o.text(names[n0]));
    }, (i) {});

/// How long to wait for an account to be linked after opening the browser.
Future<void> handleSignIn({required int number, required String network, required int within}) => _turn(4723, (o) {
      o.u32(number);
      o.text(network);
      o.i64(within);
    }, (i) {});

/// Begins one operation. The result goes to profile_done with its number.
Future<void> handleRequest({required int number, required String op, required String network, required String handle, required String code}) => _turn(4724, (o) {
      o.u32(number);
      o.text(op);
      o.text(network);
      o.text(handle);
      o.text(code);
    }, (i) {});

Stream<NameVerdict?> profileVerdict(String name) => _watch(4725, (o) => o.text(name), (i) => i.maybe(() => _readNameVerdict(i)));

/// Begins as the account `me`, with the list of friends as it was kept, and before anything else here is asked.
Future<void> peopleBegin(AccountKey me, String list) => _turn(4727, (o) {
      _putAccountKey(o, me);
      o.text(list);
    }, (i) {});

/// Has what waits be said, in a moment and then every few minutes: the app runs with this account from now on.
Future<void> peopleStart() => _turn(4728, (o) {}, (i) {});

/// Lets go of everyone, and of all that was to be done.
Future<void> peopleEnd() => _turn(4729, (o) {}, (i) {});

/// What this account says of itself, whenever something of it changed.
Future<void> peopleMine(MyProfile mine) => _turn(4730, (o) => _putMyProfile(o, mine), (i) {});

/// A part of the profile was changed by the person on this device, after [`people_mine`] was told so: `words`,
/// `picture`, `banner` or `callsign`. The account's other devices are told.
Future<void> peopleChangedMine(String part) => _turn(4731, (o) => o.text(part), (i) {});

/// Finds out who has a username, which [`outside::friend_did`] answers with their account, or why it has none.
Future<void> friendFind(int number, String username) => _turn(4732, (o) {
      o.u32(number);
      o.text(username);
    }, (i) {});

/// Asks someone to be friends, or says yes where they asked already. A link says how the name of their account has
/// to begin (`key`); `pay` is what was paid to ask, empty for nothing.
Future<void> friendAdd({required int number, required String username, String? key, required String pay}) => _turn(4733, (o) {
      o.u32(number);
      o.text(username);
      o.maybe(key, (v) => o.text(v));
      o.text(pay);
    }, (i) {});

Future<void> friendAccept(int number, String id) => _turn(4734, (o) {
      o.u32(number);
      o.text(id);
    }, (i) {});

Future<void> friendDecline(int number, String id) => _turn(4735, (o) {
      o.u32(number);
      o.text(id);
    }, (i) {});

/// Lets go of a friend, who is told.
Future<void> friendRemove(int number, String id) => _turn(4736, (o) {
      o.u32(number);
      o.text(id);
    }, (i) {});

/// Blocks an account. Its key and username are for one that is not in the list.
Future<void> friendBlock({required int number, required String id, required String key, required String username}) => _turn(4737, (o) {
      o.u32(number);
      o.text(id);
      o.text(key);
      o.text(username);
    }, (i) {});

Future<void> friendUnblock(String id) => _turn(4738, (o) => o.text(id), (i) {});

/// Says which of the accounts that claim to be a friend is the friend. The others are blocked.
Future<void> friendChoose(String id, String to) => _turn(4739, (o) {
      o.text(id);
      o.text(to);
    }, (i) {});

/// Vouches for a friend, or takes it back.
Future<void> friendVouch({required int number, required String id, required bool on}) => _turn(4740, (o) {
      o.u32(number);
      o.text(id);
      o.flag(on);
    }, (i) {});

/// Whether friends are told who vouches for this account.
Future<void> vouchesHide(bool hide) => _turn(4741, (o) => o.flag(hide), (i) {});

/// Tells every friend the profile as it is now.
Future<void> friendsTell() => _turn(4742, (o) {}, (i) {});

/// Tells a friend in the clear that this account goes on under new keys, whose signed word is `statement`: nothing they
/// seal can be opened there yet.
Future<void> friendTellMove({required int number, required String id, required String statement}) => _turn(4743, (o) {
      o.u32(number);
      o.text(id);
      o.text(statement);
    }, (i) {});

/// Announces the move to everyone eligible when this request starts. Already delivered ids survive retries.
Future<void> friendTellMoves({required int number, required String statement, required List<String> done}) => _turn(4744, (o) {
      o.u32(number);
      o.text(statement);
      o.each(done.length, (n0) => o.text(done[n0]));
    }, (i) {});

/// Tells every friend what this person plays or listens to, as a JSON object; nothing, where it is empty.
Future<void> friendsTellPlaying(String playing) => _turn(4745, (o) => o.text(playing), (i) {});

/// Joins a list of friends that another device or a copy of the account held, and `gone`, whom it let go of and
/// when, to the one here. How many friends are new.
Future<int> friendsJoin(String list, String gone) => _turn(4746, (o) {
      o.text(list);
      o.text(gone);
    }, (i) => i.u32());

/// Puts a question to friends: whether they know somebody for it.
Future<void> introductionAsk({required int number, required String question, required List<String> friends}) => _turn(4747, (o) {
      o.u32(number);
      o.text(question);
      o.each(friends.length, (n0) => o.text(friends[n0]));
    }, (i) {});

/// Offers the friend `candidate` for the question of an introduction, with a word about them.
Future<void> introductionOffer({required int number, required String id, required String candidate, required String note}) => _turn(4748, (o) {
      o.u32(number);
      o.text(id);
      o.text(candidate);
      o.text(note);
    }, (i) {});

Future<void> introductionAccept(int number, String id) => _turn(4749, (o) {
      o.u32(number);
      o.text(id);
    }, (i) {});

Future<void> introductionClose(String id) => _turn(4750, (o) => o.text(id), (i) {});

/// Lets go of what is only this account's own: its introductions and what the watch on names found.
Future<void> peopleForget() => _turn(4751, (o) {}, (i) {});

/// Who vouches for someone; for this account, where `id` is empty.
Stream<FriendVouches> friendVouches(String id) => _watch(4752, (o) => o.text(id), (i) => _readFriendVouches(i));

/// Whether friends are not told who vouches for this account.
Stream<bool> vouchesHidden() => _watch(4753, (o) {}, (i) => i.flag());

Stream<Introductions> introductions() => _watch(4754, (o) {}, (i) => _readIntroductions(i));

/// The friends who can be asked for an introduction, or introduced.
Stream<List<String>> introducible() => _watch(4755, (o) {}, (i) => [for (var n = i.u32(); n > 0; n--) i.text()]);

Stream<NamesWatched> namesWatched() => _watch(4756, (o) {}, (i) => _readNamesWatched(i));

/// When new devices of a friend's were heard from, the oldest first.
Stream<List<NewDevices>> friendDevices(String id) => _watch(4757, (o) => o.text(id), (i) => [for (var n = i.u32(); n > 0; n--) _readNewDevices(i)]);

/// Everyone in the list of friends, in the order they came to it.
Stream<FriendList> friendList() => _watch(4758, (o) {}, (i) => _readFriendList(i));

Stream<bool> friendOutdated(String id, int at) => _watch(4781, (o) {
      o.text(id);
      o.i64(at);
    }, (i) => i.flag());

/// The phone still reads this exact JSON while the app is closed. Changes solely to
/// reachability, claims or other temporary state do not rewrite the list.
Stream<String> friendsKept() => _watch(4782, (o) {}, (i) => i.text());

/// Start once the initial list has arrived. Stop when the paired view closes.
/// Device changes affect directory lookup sharing. An unchanged share
/// must not republish this profile on every contact lookup.
Future<void> buddyProfileDevices(int index, int count) => _turn(4811, (o) {
      o.u32(index);
      o.u32(count);
    }, (i) {});

Future<void> desktopFriendsPoll(bool open) => _turn(4812, (o) => o.flag(open), (i) {});

Stream<bool> desktopFriendsDue() => _watch(4813, (o) {}, (i) => i.flag());

/// Starts a page. A fresh session makes late answers for a closed screen harmless.
Future<EntryPageStep> entryBegin({required int session, required EntryPage page, required bool referral, required bool password, required bool made}) => _turn(4865, (o) {
      o.u32(session);
      o.u8(page.index);
      o.flag(referral);
      o.flag(password);
      o.flag(made);
    }, (i) => _readEntryPageStep(i));

/// The outcome for the page that asked. None for stale or out-of-order answers.
Future<EntryPageStep?> entryAdvance({required int session, required int ticket, required EntryEvent event}) => _turn(4866, (o) {
      o.u32(session);
      o.u32(ticket);
      o.u8(event.index);
    }, (i) => i.maybe(() => _readEntryPageStep(i)));

Future<void> entryClosed(int session) => _turn(4867, (o) => o.u32(session), (i) {});

Stream<EntryPageStep?> entryPage(int session) => _watch(4868, (o) => o.u32(session), (i) => i.maybe(() => _readEntryPageStep(i)));

/// As a new device without a scan, or as the phone that read it. A fresh session
/// number is required whenever either side begins again.
Future<bool> transferStart({required int session, required String relay, String? scan}) => _turn(4888, (o) {
      o.u32(session);
      o.text(relay);
      o.maybe(scan, (v) => o.text(v));
    }, (i) => i.flag());

/// The short-lived picture shown on the device that asked to join.
Future<String?> transferPicture(int session) => _turn(4889, (o) => o.u32(session), (i) => i.maybe(() => i.text()));

/// The socket finished joining the room. A late answer is ignored.
Future<void> transferJoined(int session, bool joined) => _turn(4890, (o) {
      o.u32(session);
      o.flag(joined);
    }, (i) {});

/// A room packet from the socket.
Future<void> transferPacket(int session, Uint8List packet) => _turn(4891, (o) {
      o.u32(session);
      o.bytes(packet);
    }, (i) {});

/// The person compared the digits and passed this phone's lock.
Future<bool> transferConfirm(int session, String words) => _turn(4892, (o) {
      o.u32(session);
      o.text(words);
    }, (i) => i.flag());

/// Gives the words to sign-in exactly once after a successful transfer.
Future<String?> transferTake(int session) => _turn(4893, (o) => o.u32(session), (i) => i.maybe(() => i.text()));

/// The page went away or the person said no.
Future<void> transferClose(int session) => _turn(4894, (o) => o.u32(session), (i) {});

/// What this sign-in page shows, or none when another took its place.
Stream<TransferView?> transferView(int session) => _watch(4895, (o) => o.u32(session), (i) => i.maybe(() => _readTransferView(i)));

/// Listen before starting this session. Preserve packet order, including a last packet before leaving.
Stream<List<TransferOrder>> transferOrders(int session) => _watch(4896, (o) => o.u32(session), (i) => [for (var n = i.u32(); n > 0; n--) _readTransferOrder(i)]);

/// Begins an exchange for a single feature.
Future<void> dropBegin({required int wire, required String account, required String device, required bool location}) => _turn(4940, (o) {
      o.u32(wire);
      o.text(account);
      o.text(device);
      o.flag(location);
    }, (i) {});

/// Ends all its sessions, including any requests for the clipboard.
Future<void> dropClose(int wire) => _turn(4941, (o) => o.u32(wire), (i) {});

/// Makes an offer, or asks for what is on the clipboard where there is no body.
Future<DropReply?> dropOffer({required int wire, required String peer, String? body}) => _turn(4942, (o) {
      o.u32(wire);
      o.text(peer);
      o.maybe(body, (v) => o.text(v));
    }, (i) => i.maybe(() => _readDropReply(i)));

/// A packet from a verified device on a sealed route.
Future<DropReply?> dropReceive({required int wire, required String peer, required String packet}) => _turn(4943, (o) {
      o.u32(wire);
      o.text(peer);
      o.text(packet);
    }, (i) => i.maybe(() => _readDropReply(i)));

/// The result of a single clipboard request. The host checks the grant again before answering.
Future<String?> dropClipboard({required int wire, required int number, String? words}) => _turn(4944, (o) {
      o.u32(wire);
      o.u32(number);
      o.maybe(words, (v) => o.text(v));
    }, (i) => i.maybe(() => i.text()));

/// The offers or incoming sessions that no longer have the person's permission.
Future<void> dropCancel(int wire, List<String> slots) => _turn(4945, (o) {
      o.u32(wire);
      o.each(slots.length, (n0) => o.text(slots[n0]));
    }, (i) {});

/// Reads only the pieces needed to decide if a player may open the file.
Future<MediaRead> mediaRead({required int probe, required int offset, required Uint8List piece}) => _turn(4946, (o) {
      o.u32(probe);
      o.i64(offset);
      o.bytes(piece);
    }, (i) => _readMediaRead(i));

/// The file could not be read.
Future<void> mediaStop(int probe) => _turn(4947, (o) => o.u32(probe), (i) {});

/// Restore a long log in order before the first command for the space.
Future<bool> filesRestore({required int space, required String seed, required int from, required List<String> entries}) => _turn(4982, (o) {
      o.u32(space);
      o.text(seed);
      o.u32(from);
      o.each(entries.length, (n0) => o.text(entries[n0]));
    }, (i) => i.flag());

/// Begins with the signed log this device has already shown.
Future<bool> filesBegin({required int space, required FileRoom room, required String held, required int restored, FileStamp? stamp}) => _turn(4983, (o) {
      o.u32(space);
      _putFileRoom(o, room);
      o.text(held);
      o.u32(restored);
      o.maybe(stamp, (v) => _putFileStamp(o, v));
    }, (i) => i.flag());

/// Leaves this space. Late answers can no longer reach it.
Future<void> filesEnd(int space) => _turn(4984, (o) => o.u32(space), (i) {});

/// The room has a different roster now.
Future<void> filesRoster({required int space, required String owner, String? roster}) => _turn(4985, (o) {
      o.u32(space);
      o.text(owner);
      o.maybe(roster, (v) => o.text(v));
    }, (i) {});

/// Finds or creates the room before asking for space for an upload.
Future<void> filesOpen({required int space, required int task, required bool again}) => _turn(4986, (o) {
      o.u32(space);
      o.u32(task);
      o.flag(again);
    }, (i) {});

/// Brings the list up to date.
Future<void> filesRead(int space, int task) => _turn(4987, (o) {
      o.u32(space);
      o.u32(task);
    }, (i) {});

/// Check the entire change before the first entry is written.
Future<List<FileEdit>> filesPlan({required int space, required FileCommand command, required String target, String? value}) => _turn(4988, (o) {
      o.u32(space);
      o.u8(command.index);
      o.text(target);
      o.maybe(value, (v) => o.text(v));
    }, (i) => [for (var n = i.u32(); n > 0; n--) _readFileEdit(i)]);

/// Adds an entry, or just the newest roster.
Future<bool> filesWrite({required int space, required int task, String? entry}) => _turn(4989, (o) {
      o.u32(space);
      o.u32(task);
      o.maybe(entry, (v) => o.text(v));
    }, (i) => i.flag());

/// The host already has the log it supplied. Send only what changes.
Stream<FileChanges> filesShown(int space) => _watch(4990, (o) => o.u32(space), (i) => _readFileChanges(i));

/// A live relay change reports signed rosters in channel order. The
/// initial observation is passive. Only a newer version can be pushed.
Future<FileRelayWork> filesRelayWork(int account, List<FileRosterSeen> rosters) => _turn(5026, (o) {
      o.i64(account);
      o.each(rosters.length, (n0) => _putFileRosterSeen(o, rosters[n0]));
    }, (i) => _readFileRelayWork(i));

Future<void> filesDriveKept(int account) => _turn(5027, (o) => o.i64(account), (i) {});

/// Which ids appear on a page, in order, from the book the core already holds.
Future<FilesPage?> filesPage(int space, FilesLook look) => _turn(5178, (o) {
      o.u32(space);
      _putFilesLook(o, look);
    }, (i) => i.maybe(() => _readFilesPage(i)));

/// The actions for this file or folder, and the files a link to it would contain.
Future<FilesMenu?> filesMenu({required int space, required String target, required bool isFolder, required FilesDevice device}) => _turn(5179, (o) {
      o.u32(space);
      o.text(target);
      o.flag(isFolder);
      _putFilesDevice(o, device);
    }, (i) => i.maybe(() => _readFilesMenu(i)));

/// A single pass may begin. As long as removals are held nothing is sent for removal.
Future<FolderDecision?> filesSyncStart(int handle) => _turn(5180, (o) => o.u32(handle), (i) => i.maybe(() => _readFolderDecision(i)));

/// A completed scan or a stopped one. Pending choices apply to this pass alone.
Future<FolderReview?> filesSyncOver({required int handle, required List<String> here, required List<String> there, required bool stopped}) => _turn(5181, (o) {
      o.u32(handle);
      o.each(here.length, (n0) => o.text(here[n0]));
      o.each(there.length, (n0) => o.text(there[n0]));
      o.flag(stopped);
    }, (i) => i.maybe(() => _readFolderReview(i)));

/// A folder changed on this device or elsewhere.
Future<void> filesSyncChanged(int handle) => _turn(5182, (o) => o.u32(handle), (i) {});

/// A response to the exact list on screen. Old confirmations cannot release new removals.
Future<bool> filesSyncDecide({required int handle, required List<String> here, required List<String> there, required bool remove}) => _turn(5183, (o) {
      o.u32(handle);
      o.each(here.length, (n0) => o.text(here[n0]));
      o.each(there.length, (n0) => o.text(there[n0]));
      o.flag(remove);
    }, (i) => i.flag());

/// The chosen folder or account is no longer in use.
Future<void> filesSyncLeave(int handle) => _turn(5184, (o) => o.u32(handle), (i) {});

/// A delivery still permitted after its last device check.
Future<void> dropArrived({required String peer, required String body, required bool location}) => _turn(5185, (o) {
      o.text(peer);
      o.text(body);
      o.flag(location);
    }, (i) {});

/// Forget expired and revoked deliveries. An empty set revokes them all.
Future<void> dropClean({required List<String> peers, required List<String> pins, required bool locked}) => _turn(5186, (o) {
      o.each(peers.length, (n0) => o.text(peers[n0]));
      o.each(pins.length, (n0) => o.text(pins[n0]));
      o.flag(locked);
    }, (i) {});

/// Removes a single parcel from the in-memory inbox.
Future<void> dropForget(bool location, DropItem item) => _turn(5187, (o) {
      o.flag(location);
      _putDropItem(o, item);
    }, (i) {});

/// Allows one visible foreground clipboard request for two minutes, or disarms it.
Future<int?> dropArm(bool visible) => _turn(5188, (o) => o.flag(visible), (i) => i.maybe(() => i.u32()));

/// Call before and after the clipboard read. A stale answer never disarms a later grant.
Future<bool> dropArmed({required int token, required bool visible, required bool resumed, required bool done}) => _turn(5189, (o) {
      o.u32(token);
      o.flag(visible);
      o.flag(resumed);
      o.flag(done);
    }, (i) => i.flag());

/// The removals still awaiting a confirmation, and the time of the next pass.
Stream<FolderReview?> filesSyncReview(int handle) => _watch(5190, (o) => o.u32(handle), (i) => i.maybe(() => _readFolderReview(i)));

/// The newest 32 deliveries, for as long as access remains granted.
Stream<List<DropItem>> dropInbox(bool location) => _watch(5191, (o) => o.flag(location), (i) => [for (var n = i.u32(); n > 0; n--) _readDropItem(i)]);

/// Adds local files, including any recovered from the kept queue, before the first one starts.
Future<void> uploadAdd({required int queue, required List<UploadInput> files, required int chunks}) => _turn(5219, (o) {
      o.u32(queue);
      o.each(files.length, (n0) => _putUploadInput(o, files[n0]));
      o.u32(chunks);
    }, (i) {});

/// Stops this device's queue without removing its files.
Future<void> uploadEnd(int queue) => _turn(5220, (o) => o.u32(queue), (i) {});

/// Cancels the file, including any pieces the host prepared for it.
Future<void> uploadCancel(int queue, int handle) => _turn(5221, (o) {
      o.u32(queue);
      o.u32(handle);
    }, (i) {});

/// Tries again at the person's request.
Future<void> uploadRetry(int queue, int handle) => _turn(5222, (o) {
      o.u32(queue);
      o.u32(handle);
    }, (i) {});

/// The relay is reachable again.
Future<void> uploadBack(int queue) => _turn(5223, (o) => o.u32(queue), (i) {});

/// The device has signed out.
Future<void> uploadLeave(int queue, String seed) => _turn(5224, (o) {
      o.u32(queue);
      o.text(seed);
    }, (i) {});

/// The file's size and stamp, if it is still there.
Future<void> uploadLooked({required int queue, required int handle, int? size, int? modified}) => _turn(5225, (o) {
      o.u32(queue);
      o.u32(handle);
      o.maybe(size, (v) => o.i64(v));
      o.maybe(modified, (v) => o.i64(v));
    }, (i) {});

/// Its checksum. A resumed transfer is checked before its next piece.
Future<void> uploadHashed({required int queue, required int handle, String? sha}) => _turn(5226, (o) {
      o.u32(queue);
      o.u32(handle);
      o.maybe(sha, (v) => o.text(v));
    }, (i) {});

/// Its small picture, where there is one.
Future<void> uploadDrawn({required int queue, required int handle, Uint8List? png, required int width, required int height}) => _turn(5227, (o) {
      o.u32(queue);
      o.u32(handle);
      o.maybe(png, (v) => o.bytes(v));
      o.i64(width);
      o.i64(height);
    }, (i) {});

/// What the sealed piece consists of. The bytes stay with the host until the request.
Future<void> uploadSealed({required int queue, required int number, String? sha, required int length}) => _turn(5228, (o) {
      o.u32(queue);
      o.i64(number);
      o.maybe(sha, (v) => o.text(v));
      o.i64(length);
    }, (i) {});

/// An answer to a request, which can take longer than a minute on a slow connection.
Future<void> uploadAnswered({required int queue, required int number, required FileAnswer answer}) => _turn(5229, (o) {
      o.u32(queue);
      o.i64(number);
      _putFileAnswer(o, answer);
    }, (i) {});

/// The write has finished. A file waits for its key to be on disk before anything goes out.
Future<void> uploadKept({required int queue, required int number, required bool written}) => _turn(5230, (o) {
      o.u32(queue);
      o.i64(number);
      o.flag(written);
    }, (i) {});

/// Continue at the last whole chunk already on the device.
Future<bool> downloadBegin({required int handle, required String file, required int length, required int ways}) => _turn(5234, (o) {
      o.u32(handle);
      o.text(file);
      o.i64(length);
      o.u32(ways);
    }, (i) => i.flag());

/// Stop without publishing any bytes still on their way.
Future<void> downloadEnd(int handle) => _turn(5235, (o) => o.u32(handle), (i) {});

/// How much of the requested range has arrived.
Future<void> downloadReading({required int handle, required int number, required int got}) => _turn(5236, (o) {
      o.u32(handle);
      o.i64(number);
      o.i64(got);
    }, (i) {});

/// The host has opened a lot or reports why it couldn't.
Future<void> downloadCame({required int handle, required int number, required int status, int? pause}) => _turn(5237, (o) {
      o.u32(handle);
      o.i64(number);
      o.i64(status);
      o.maybe(pause, (v) => o.i64(v));
    }, (i) {});

/// Finish one ordered write.
Future<void> downloadWritten({required int handle, required int number, required bool done}) => _turn(5238, (o) {
      o.u32(handle);
      o.i64(number);
      o.flag(done);
    }, (i) {});

/// Check the contents before publishing.
Future<void> downloadHashed(int handle, String? sha) => _turn(5239, (o) {
      o.u32(handle);
      o.maybe(sha, (v) => o.text(v));
    }, (i) {});

/// The checked file has its final name.
Future<void> downloadPlaced(int handle, bool done) => _turn(5240, (o) {
      o.u32(handle);
      o.flag(done);
    }, (i) {});

/// Devices use one signer for all shared spaces. A personal drive
/// signs separately and therefore has its own allowance.
Future<int> folderPause({String? drive, required bool deleting, required int now}) => _turn(5280, (o) {
      o.maybe(drive, (v) => o.text(v));
      o.flag(deleting);
      o.i64(now);
    }, (i) => i.i64());

Future<FolderJob> folderBegin(int handle, FolderInput input) => _turn(5281, (o) {
      o.u32(handle);
      _putFolderInput(o, input);
    }, (i) => _readFolderJob(i));

Future<FolderJob?> folderNext(int handle, FolderResult answer) => _turn(5282, (o) {
      o.u32(handle);
      _putFolderResult(o, answer);
    }, (i) => i.maybe(() => _readFolderJob(i)));

/// The full state supersedes any remaining lines in this batch. A failure
/// of that replacement itself must stop the pass without another retry.
Future<RecordWrite?> folderRecover(int handle, RecordStep failed) => _turn(5283, (o) {
      o.u32(handle);
      o.u8(failed.index);
    }, (i) => i.maybe(() => _readRecordWrite(i)));

/// A failed journal is replaced by the complete state, before continuing.
Future<RecordWrite?> folderWhole(int handle) => _turn(5284, (o) => o.u32(handle), (i) => i.maybe(() => _readRecordWrite(i)));

Future<void> folderEnd(int handle) => _turn(5285, (o) => o.u32(handle), (i) {});

/// Begins from the folders of this device and the choices it kept.
Future<void> packsBegin(PackStart start) => _turn(5330, (o) => _putPackStart(o, start), (i) {});

/// Checks a reviewed copy and returns the files to put in place, or the first reason to refuse.
Future<PackWrite> packWant(PackWanted wanted, List<String>? team) => _turn(5331, (o) {
      _putPackWanted(o, wanted);
      o.maybe(team, (v) => o.each(v.length, (n0) => o.text(v[n0])));
    }, (i) => _readPackWrite(i));

/// Whether every file was written. None when the pack is running.
Future<String?> packWritten(bool written) => _turn(5332, (o) => o.flag(written), (i) => i.maybe(() => i.text()));

/// Removes one installed copy and clears its switches.
Future<bool> packRemove(String id, bool forget) => _turn(5333, (o) {
      o.text(id);
      o.flag(forget);
    }, (i) => i.flag());

/// Developer mode was switched on or off.
Future<void> packDevelop(bool on) => _turn(5334, (o) => o.flag(on), (i) {});

/// A new development copy and the permission lines shown here.
Future<String?> packLoad({required Uint8List package, required String source, required bool on, List<String>? shown}) => _turn(5335, (o) {
      o.bytes(package);
      o.text(source);
      o.flag(on);
      o.maybe(shown, (v) => o.each(v.length, (n0) => o.text(v[n0])));
    }, (i) => i.maybe(() => i.text()));

/// The person has agreed to this exact copy.
Future<String?> packAgree(String id, String sha256) => _turn(5336, (o) {
      o.text(id);
      o.text(sha256);
    }, (i) => i.maybe(() => i.text()));

/// Removes a development copy, including its old switches.
Future<bool> packDrop(String id) => _turn(5337, (o) => o.text(id), (i) => i.flag());

/// Pauses a slow pack, or lets it run again.
Future<void> packPause(String id, bool paused) => _turn(5338, (o) {
      o.text(id);
      o.flag(paused);
    }, (i) {});

/// Takes the signed withdrawals and retirements. How many packs stopped running.
Future<int> packsWithdraw(String? list, List<String>? team) => _turn(5339, (o) {
      o.maybe(list, (v) => o.text(v));
      o.maybe(team, (v) => o.each(v.length, (n0) => o.text(v[n0])));
    }, (i) => i.u32());

/// The plugin registry, with only new withdrawals after the first view.
Stream<PacksShown> packsShown() => _watch(5340, (o) {}, (i) => _readPacksShown(i));

/// After startup, and again every six hours, ask the host to fetch the marketplace.
Future<void> marketFollow(bool enabled) => _turn(5375, (o) => o.flag(enabled), (i) {});

/// Checks approvals, skipping only signatures this device has checked itself.
Future<MarketPlan> marketLook({required String catalog, required List<String> verified, List<String>? team}) => _turn(5376, (o) {
      o.text(catalog);
      o.each(verified.length, (n0) => o.text(verified[n0]));
      o.maybe(team, (v) => o.each(v.length, (n0) => o.text(v[n0])));
    }, (i) => _readMarketPlan(i));

/// Whether this package belongs on the shelf and in the cache.
Future<bool> marketTake(String sha256, Uint8List? package) => _turn(5377, (o) {
      o.text(sha256);
      o.maybe(package, (v) => o.bytes(v));
    }, (i) => i.flag());

/// Only listings whose package was checked. The app draws them from the same bytes.
Future<List<MarketListing>> marketListings(String app) => _turn(5378, (o) => o.text(app), (i) => [for (var n = i.u32(); n > 0; n--) _readMarketListing(i)]);

Future<Uint8List?> marketCached(String key, bool shot) => _turn(5410, (o) {
      o.text(key);
      o.flag(shot);
    }, (i) => i.maybe(() => i.bytes()));

Future<bool> marketHold({required String key, required bool shot, required Uint8List bytes}) => _turn(5411, (o) {
      o.text(key);
      o.flag(shot);
      o.bytes(bytes);
    }, (i) => i.flag());

Future<int> marketFinished() => _turn(5412, (o) {}, (i) => i.u32());

Future<String?> marketNext() => _turn(5413, (o) {}, (i) => i.maybe(() => i.text()));

/// Start a new account and take over previously received answers.
Future<String> recapOpen({required int session, required String owner, required bool desktop, required RecapConfig config, required String inbox}) => _turn(5705, (o) {
      o.u32(session);
      o.text(owner);
      o.flag(desktop);
      _putRecapConfig(o, config);
      o.text(inbox);
    }, (i) => i.text());

Future<void> recapClose(int session) => _turn(5706, (o) => o.u32(session), (i) {});

Future<void> recapChoose(int session, RecapConfig config) => _turn(5707, (o) {
      o.u32(session);
      _putRecapConfig(o, config);
    }, (i) {});

/// A request stays live until its caller leaves or an answer arrives.
Future<RecapAdmission?> recapWant(RecapTask request) => _turn(5708, (o) => _putRecapTask(o, request), (i) => i.maybe(() => _readRecapAdmission(i)));

Future<void> recapCancel(int session, int id) => _turn(5709, (o) {
      o.u32(session);
      o.u32(id);
    }, (i) {});

Future<void> recapAnswer({required int session, required int ticket, String? answer, int? delay}) => _turn(5710, (o) {
      o.u32(session);
      o.i64(ticket);
      o.maybe(answer, (v) => o.text(v));
      o.maybe(delay, (v) => o.i64(v));
    }, (i) {});

Future<void> recapSave({required int session, required String kind, required String name, required String answer}) => _turn(5711, (o) {
      o.u32(session);
      o.text(kind);
      o.text(name);
      o.text(answer);
    }, (i) {});

Future<void> recapHeard({required int session, required String from, String? body}) => _turn(5712, (o) {
      o.u32(session);
      o.text(from);
      o.maybe(body, (v) => o.text(v));
    }, (i) {});

Future<void> recapFlush(int session) => _turn(5713, (o) => o.u32(session), (i) {});

/// Answers on this device for the current account.
Stream<RecapRows> recapRows() => _watch(5714, (o) {}, (i) => _readRecapRows(i));

Future<void> cloneBegin(int run, CloneRequest choice) => _turn(5846, (o) {
      o.u32(run);
      _putCloneRequest(o, choice);
    }, (i) {});

Future<void> cloneResult({required int run, required int number, String? value, String? error, required int at}) => _turn(5847, (o) {
      o.u32(run);
      o.u32(number);
      o.maybe(value, (v) => o.text(v));
      o.maybe(error, (v) => o.text(v));
      o.i64(at);
    }, (i) {});

Future<void> cloneWait({required int run, required String channel, double? seconds}) => _turn(5848, (o) {
      o.u32(run);
      o.text(channel);
      o.maybe(seconds, (v) => o.f64(v));
    }, (i) {});

Future<void> cloneCancel(int run) => _turn(5849, (o) => o.u32(run), (i) {});

Future<void> cloneForget(int run) => _turn(5850, (o) => o.u32(run), (i) {});

Stream<CloneProgress?> cloneProgress(int run) => _watch(5851, (o) => o.u32(run), (i) => i.maybe(() => _readCloneProgress(i)));

/// A dropped connection or short response may be tried again twice. All readers
/// waiting on the same request share one budget. A seek can discard its budget.
Future<int?> streamRetry({required int handle, required int number, required int status}) => _turn(6007, (o) {
      o.u32(handle);
      o.i64(number);
      o.i64(status);
    }, (i) => i.maybe(() => i.u32()));

/// The host reads the index and the length of its data file under the same file lock.
Future<StreamOpened?> streamBegin({required int handle, required StreamConfig config, required Uint8List index, required int data}) => _turn(6008, (o) {
      o.u32(handle);
      _putStreamConfig(o, config);
      o.bytes(index);
      o.i64(data);
    }, (i) => i.maybe(() => _readStreamOpened(i)));

/// An existing request gains a foreground reader before a seek can cancel it.
Future<StreamRequest?> streamNeed({required int handle, required int first, required int through}) => _turn(6009, (o) {
      o.u32(handle);
      o.i64(first);
      o.i64(through);
    }, (i) => i.maybe(() => _readStreamRequest(i)));

/// The first read after a seek speculates less than sustained playback.
Future<List<StreamFetch>> streamAhead({required int handle, required int from, int? probe}) => _turn(6010, (o) {
      o.u32(handle);
      o.i64(from);
      o.maybe(probe, (v) => o.i64(v));
    }, (i) => [for (var n = i.u32(); n > 0; n--) _readStreamFetch(i)]);

Future<List<int>> streamSeek({required int handle, required int target, required bool saving}) => _turn(6011, (o) {
      o.u32(handle);
      o.i64(target);
      o.flag(saving);
    }, (i) => i.i64s());

/// The host serializes writes, writes the data before the index, then acknowledges both.
Future<StreamWrite?> streamWrite(int handle, int number) => _turn(6012, (o) {
      o.u32(handle);
      o.i64(number);
    }, (i) => i.maybe(() => _readStreamWrite(i)));

Future<StreamStored?> streamStored(int handle, int slot) => _turn(6013, (o) {
      o.u32(handle);
      o.i32(slot);
    }, (i) => i.maybe(() => _readStreamStored(i)));

Future<void> streamFinished(int handle, int number) => _turn(6014, (o) {
      o.u32(handle);
      o.i64(number);
    }, (i) {});

Future<void> streamEnd(int handle) => _turn(6015, (o) => o.u32(handle), (i) {});

/// Retry state belongs to the device's registry, keyed by the reviewed
/// artifact. The host clock supplies microseconds, as in 0.16.6.
Future<PluginFetchPlan> pluginSyncOffer(PluginFetchInput input) => _turn(6224, (o) => _putPluginFetchInput(o, input), (i) => _readPluginFetchPlan(i));

/// An installation can fail temporarily, fail permanently or complete.
/// Permanent refusals schedule no further attempt for this switch.
Future<String> pluginSyncResult({required String hash, required bool ok, required String code, required int now}) => _turn(6225, (o) {
      o.text(hash);
      o.flag(ok);
      o.text(code);
      o.i64(now);
    }, (i) => i.text());

/// Pipe frames are checked and classified here, including v1 permission replies.
Future<List<OfficeFrame>> officeFrames(int seat, String input) => _turn(6281, (o) {
      o.u32(seat);
      o.text(input);
    }, (i) => [for (var n = i.u32(); n > 0; n--) _readOfficeFrame(i)]);

/// A v1 command or a socket, timer or file result. Replies, changes and work for this adapter only.
Future<List<String>> officeTurn(int seat, String input) => _turn(6282, (o) {
      o.u32(seat);
      o.text(input);
    }, (i) => [for (var n = i.u32(); n > 0; n--) i.text()]);

/// Sign using the existing install signer, including the whole address
/// hint, both parties and the reader's one-use inbox in its statement.
Future<Uint8List?> irohFileNotice({required String room, required String target, required Uint8List inbox, String? hint}) => _turn(6298, (o) {
      o.text(room);
      o.text(target);
      o.bytes(inbox);
      o.maybe(hint, (v) => o.text(v));
    }, (i) => i.maybe(() => i.bytes()));

Future<IrohFileTicket?> irohFileTicket({required IrohFileMeeting meeting, required String from, required Uint8List sealed, Uint8List? own}) => _turn(6299, (o) {
      _putIrohFileMeeting(o, meeting);
      o.text(from);
      o.bytes(sealed);
      o.maybe(own, (v) => o.bytes(v));
    }, (i) => i.maybe(() => _readIrohFileTicket(i)));

Future<bool> irohFilePresent(String account, int until) => _turn(6300, (o) {
      o.text(account);
      o.i64(until);
    }, (i) => i.flag());

/// Probe only signed members' existing Direct routes. These are ordinary
/// packet dials, without file, room or sharing metadata.
Future<List<IrohFilePeer>> irohFileSources(List<String> others, bool seek) => _turn(6301, (o) {
      o.each(others.length, (n0) => o.text(others[n0]));
      o.flag(seek);
    }, (i) => [for (var n = i.u32(); n > 0; n--) _readIrohFilePeer(i)]);

Future<bool> irohFilePermits(String account, String node) => _turn(6302, (o) {
      o.text(account);
      o.text(node);
    }, (i) => i.flag());

/// A node id, account name or signed device card alone is not a live account proof.
/// Ask Direct to establish its normal packet connection before opening the range channel.
Future<List<String>> irohFilePeers(bool seek) => _turn(6303, (o) => o.flag(seek), (i) => [for (var n = i.u32(); n > 0; n--) i.text()]);

/// Ask only the connected account named in the reviewed sale.
Future<void> walletStardustSale({required int number, required String topic, required StardustSaleSnapshot snapshot, required StardustSaleReview review, required bool approved}) => _turn(6391, (o) {
      o.u32(number);
      o.text(topic);
      _putStardustSaleSnapshot(o, snapshot);
      _putStardustSaleReview(o, review);
      o.flag(approved);
    }, (i) {});
}
