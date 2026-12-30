// Written by `make`. Change it there.
// ignore_for_file: type=lint
part of '../uplink_core.dart';

const _contract = 0x21105dc0;

enum AccessPrice { free, once, period }

enum AccountChannel { want, follow, waitUp, probe, redial, waitAgain, send, receive, reset, answer, unanswered, unavailable }

enum AccountClear { friends, mine, curl, leaveDrive, put, leaveGithub, leaveWork, leaveImages, exclude, clearChoice, clearSecret, imagesKey, githubKey, workKey, clearIfKept, waitDrive, prekeys, circleKeys, direct, relayHost, ledger, ledgerFiles, routes, waitFriends, legacyLedger }

enum AccountExit { signOut, delete, removed }

enum AccountProfileTask { apply, forget, take, stop, leave, wipe }

enum AccountStart { removeWords, check, resume }

enum AccountSync { unknown, known, take, refresh, ifChanged, periodic }

enum AccountUpkeep { first, change, refresh, withPassword, take, relist }

/// What becomes of a message, the mildest first.
enum Action { allow, hold, block }

enum AgentPostFault { replyUnknown, threadUnknown }

enum AgentSend { prepare, resolve, checkRate, readKey, connect, recheck, visibility, bind, checkAgain, deliver, record, empty, denied, limited, noKey, noRoom, lostAccess, noReply, noThread, refused }

enum ApiAccess { master, agent, localOnly, denied }

enum ApiPhase { off, connecting, waiting, connected, refused, retry }

enum ArchiveFault { invalid, repeated }

enum Asks { written, again, later, together }

enum AssignmentBlock { protected, rank, owner }

/// Whose model it is. Each has a chat, a set of keys and a folder of its own.
enum Assistant { claude, codex, local }

enum AssistantActivity { tasks, quiet, working, thinking, doing, waiting, local }

enum AssistantControl { stop, archive, unarchive }

enum AssistantMedium { plain, picture, pdf }

enum AssistantNotice { ignore, retry, hear, ask, running }

enum AssistantWait { write, queue, replace }

enum AudioSignalKind { hello, stop, candidate, offer, answer, quality }

enum AuthorStart { none, given, broken, device, kept }

enum BlendDelivery { skip, invite, send, keep, remove }

enum BlendEdit { take, forget, settled, show, load }

enum BlendRefusal { lapsed, host, joined, rights }

enum BoardError { denied, full, missing, empty, large, format }

/// How the bubble of a message comes.
enum BubbleEffect { slam, loud, gentle, invisibleInk }

enum BuddyCommand { list, introductions, lookup, add, accept, decline, remove, block, unblock, share, activity, unknown }

enum BuddyFound { nobody, you, someone, elsewhere }

enum BuddyIntroAction { ask, offer, accept, close }

enum BuddySaveEvent { changed, begin, finish }

enum BuddySaveState { idle, waiting, writing, again }

enum BuiltInScope { device, circle, both }

enum ButtonAction { nothing, reply, markRead, mute }

enum CallAction { raiseHand, captions, camera, deafen, mute, quietMute, away }

/// Why the call is over with nobody here having left it: the relay did not answer, it put this account out, or another
/// of this account's devices took the call over.
enum CallEnded { unanswered, putOut, moved }

enum CallEvent { came, went, lost, back, replaced, putOut, keyCame }

/// What the conversation with a friend keeps of a call: one from them that was missed, or that came from a relay
/// calls don't cross to, and what became of one to them.
enum CallLine { missed, otherRelay, noAnswer, declined, cancelled }

/// How a connection stands: still finding its way or having lost it, through, or with no way there.
enum CallLink { finding, through, failed }

enum CallSound { connected, moved, disconnected, userJoined, mute, unmute, deafen, undeafen, streamStarted, streamEnded }

enum CallStage { before, microphone, relay, joined, left }

enum CardKind { ask, address, payment, request }

/// Why something is not carried now.
enum CarryNot { damaged, review, oldRelay, passing, full, longDraft, waiting }

enum CatchUpWith { nobody, account, friends }

enum ChangerIssue { quota, missing, key, busy, message, other }

enum ChangerSetup { key, voice, paused, active }

enum ChatBanner { invited, add, requested, encrypt, plain, newKey, incomingKey, waitingKey, obstacle, plainPictures }

enum ChatButton { attach, friendMenu, voice, sticker, later, loud, vault, poll }

enum ChatButtonStep { ignore, reopen, reply, read, mute, unsent }

enum ChatClosed { earlier, left, onPhone, blocked, outsideBlend, agentOnly, comments, readOnly }

/// Facts of the chat, the device and its composer. An absent capability is off.
enum ChatFact { group, google, googleFiles, earlier, left, paired, remote, friend, texts, ownNetwork, encrypted, invited, offeredFriend, requestSent, canEncrypt, offerEncryption, plainWarning, waitingKey, newKey, incomingKey, obstacle, editing, replying, sending, checking, hasMentions, command, readOnly, blocked, comments, waiting, inThread, workspace, assistant, agentOnly, outsideBlend, accountHelper, files, threadFiles, voice, stickers, schedule, vault, call, standalone, ios, createImages, pickFiles, storeBuild, spends, tips, wallet, transfer }

enum ChatHint { message, text, encrypted, picture }

enum ChatKind { texts, friend, network, thread, space }

/// What a person can say of a conversation.
enum ChatMark { pinned, muted, archived }

enum ChatSpeaker { mine, known, only, address }

/// What has become of a message: the first four of the person's own, `Received` of anyone else's.
enum ChatState { sending, sent, delivered, failed, received }

/// What a question of the Human check is.
enum CheckKind { sum, word, riddle }

/// Where a chat stands that the Human check holds, or held.
enum CheckStand { checking, asked, unsent, manual, failed, passed, released, blocked }

enum Chime { silent, message, callsign, activity }

enum CircleAsk { allowed, role, limit }

enum CircleBanner { hidden, invite, offer, alpha, joined }

enum CircleBasis { post, admin, call, readOnly, direct, override, everyone, role, missing }

enum CircleCheck { accepted, refused, failed }

enum CircleDestination { blend, circle, word }

/// How something came out that a person asked for.
enum CircleDid { done, same, refused }

enum CircleHosting { chosen, waiting, accepted, declined }

enum CircleImage { standIn, animated, full }

enum CircleLineKind { unshared, alone, counting, talking, files, message }

enum CircleMusic { local, remote, silent }

/// What a line of news is of.
enum CircleNews { joined, banned, kicked, admin, noAdmin, blendIn, blendOut, blendAdded, blendLeft, relayOffered, relayAccepted, relayWithdrawn, relayDeclined }

enum CircleOperation { left, signIn, prepare, load, unavailable, start, failed, choose, finish }

/// What a seal is for, beside the circle's own room.
enum CirclePurpose { space, files, webMember, call }

enum CircleReason { protected, tooHigh, manageRoles, ownRight, everyone, owner }

enum CircleRelayState { offered, accepted, declined, withdrawn }

/// What can be allowed in a circle.
enum CircleRight { circle, spaces, roles, invite, write, voice, files, claude, codex, delegate }

enum CircleSave { idle, queued, writing, pending, failed }

enum CircleSaveEvent { change, start, stored, error }

enum CircleSection { overview, paid, members, roles, spaces, invite, welcome, automod, plugins }

enum CircleSetup { role, browser, ready }

enum CircleSuggestion { verb, person, role, right, space, review }

enum CircleSweep { run, wait, finish }

enum CircleSwitch { begin, prepared, started, applied }

enum ClearDraft { now, onAcceptance, never }

enum CloneAction { layout, icon, make, page, download, chunk, topic, contents, publish }

enum CloneFault { offline, empty, make, publish }

enum CloneStage { reading, making, messages, finishing, done, cancelled, failed }

enum CloneState { waiting, running, done, failed, cancelled }

enum CopyKey { keep, replace, clear }

enum DashboardAction { load, edit, move, resize, reorder, add, remove, configure, reset, undo, save, cancel, preview }

enum DeliveryStep { retry, sent, failed }

enum DeskAction { keep, startLocal, stopLocal, startDesk, stopDesk }

enum DeskAdoptWrite { vault, account, buddies, history, marker }

enum DeskBlock { done, short, over, report, write }

enum DeskBoot { messages, attach, mirror, link, sounds, summaries, mapWarmup, notices, keys, lists }

enum DeskChannelTarget { native, browser }

enum DeskClipSource { wav, aac }

enum DeskConnect { inbox, humanCheck, watchInbox, updates, plugins, analytics, links, pluginSync, gateway, signIns, pull, initial }

enum DeskDeb { launch, cancelled, failed }

enum DeskDestination { wizard, wait, offer, paired, restart, removed, added, welcome, alone }

enum DeskElevation { missing, hash, discard, install }

enum DeskErase { done, verify, failed }

enum DeskExchangeEvent { flush, joined, finish, synced }

enum DeskExternalAction { ignore, relay, add, holdAdd, circle, holdCircle }

enum DeskFeed { read, absent, rejected, tooLong }

enum DeskHandoverAction { identity, profile, sync, done, flush, restart }

enum DeskJobAction { dispatch, checkKey, use, interrupted, ignore }

enum DeskKeyError { locked, propagate, absent }

enum DeskLayout { deb, probe, folder, readOnly }

enum DeskLocalService { people, phoneAccount, pairedSpaces, ownFriends, phoneFriends, handover, wake }

enum DeskMapRead { rejected, tooLong, read, short, verify }

enum DeskMemberships { rooms, saved, ready, fetching, limited, unavailable }

enum DeskMiniStep { stay, skip, ask, restore, entered }

enum DeskOwnMethod { identity, sign, peers, exportIdentity, importIdentity, forgetIdentity, keepSecret, readSecret, restart, keepBuddies, readBuddies, encryption, unavailable, drain, ignore, reject, pass }

enum DeskPackage { size, hash, discard, accepted }

enum DeskPeerAction { keep, reject, save }

enum DeskPersist { skip, delta, snapshot }

enum DeskProfileAction { check, create, verify, list, probe, cache, state }

enum DeskProfileSource { inspect, local, companion, adopted }

enum DeskRangeStart { whole, done, probe, fail }

enum DeskRecorderAction { start, keep, missing, failed }

enum DeskRecorderResult { begin, spawnFailed, exited, running }

enum DeskReviewAction { service, spaces, current, legacy, trim, commit }

enum DeskReviewGate { signIn, leaveCall, choose }

enum DeskSelection { keep, clear, select }

enum DeskSignal { check, offer, installed, failed, restart, restarted }

enum DeskStage { ready, manual, unpack, readOnly }

enum DeskTransfer { verify, cached, incremental, ranges, sequential, complete }

enum DeskUpdateButton { busy, install, check }

enum DeskVaultRead { stored, retire, missing, locked, migrate, local }

enum DeskVoiceControl { pauseMedia, pauseNative, haltMedia, haltOgg, haltNative }

enum DeskVoiceStep { resume, absent, open }

enum DeskWebTarget { rejected, system, desktop }

enum DeviceAction { none, compare, resolve }

enum DirectIncoming { ignore, close, accept }

enum DirectLoad { stop, ready, read }

enum DirectStatus { off, connecting, down, up }

enum DirectStep { read, off, need, waiting, ready, failed }

enum DownloadStep { cut, read, write, forget, hash, place, drop, here, failed, moved }

enum DraftChange { words, files, edit, destination, reply, account, mentions, options, upload }

enum DraftPrompt { topic, group }

enum DraftResume { proceed, abandon, retargeted, expired }

enum DriverOp { send, optional, root, evaluate, normalize, pause, until, repeatKey, settle, sync, create, activate, forget, keep }

enum DriverPhase { begin, point, keys, scrolled, read, form, revealed, text, address, navigated, loaded, history, revisited, metrics, picture, jpeg, kept, created, complete }

enum DropFix { ask, read, stop }

enum DropPaste { picture, overflow, text }

enum DropPayload { remote, pin, files, text }

enum DropStage { discard, many, review }

enum EntryAct { ask, stretch, wait, choose, secret, become, take, turn, opened, done, wipeInbox, switchKeys, moved, tell, unanswered, refused, nobody, needsCode, needsApproval, mustWait, wrongPassword, unreadable, notListed, badWords, needsPassword, sameWords, wrongAccount, saveRecovery, pauseSharing, moveOwner }

enum EntryAction { none, leave, claim, refer, make, remind, signIn, sendCode, verify, ask, wait, readWords, checkIdentity, finish, authenticate, checkPin, checkPassword, replace, signOut, deleteAccount, backedUp }

/// Actions of the person, or the outcome of a request.
enum EntryEvent { back, submit, skip, showWords, askDevice, resend, claimed, referred, created, failed, credentialsRejected, needsNumber, codeSent, codeAutomatic, needsApproval, approved, refused, noAnswer, needsPassword, different, confirmed, opened, restart, pinRequired, passwordRequired, authenticated, underway }

enum EntryPage { welcome, create, writeWords, checkWords, credentials, phoneNumber, verifyCode, approval, recoveryWords, newPassword, differentIdentity, startOver, checkPin, checkPassword, progress, restart, signOut, deleteAccount, done }

enum ExitAction { leaveList, requireWords, releaseName, deleteAccount, stopAll, forgetAccount, renewIdentity, forgetProfile, clearKeys, wipeProfile, wipeStore, restart }

enum FeedbackProblem { tooManyShots, shotTooLarge, empty, tooLong, tooLarge, noRelay }

enum FileCacheChoice { stay, confirm, apply }

enum FileCacheIssue { none, both, usage, limits, incomplete }

enum FileCacheReport { failed, partial, saved, cleared, busy, empty }

enum FileChatAction { reuse, retry, queue }

enum FileChatState { waiting, sent, cancelled, failed }

enum FileCommand { rename, move, delete, newFolder, moveFolder, renameFolder, removeFolder, deleteFolder }

enum FileDealAction { revoke, enable, renew }

enum FileDealState { revoked, expired, open, until }

enum FileDelta { same, stage, finish, splice }

/// Why something is not done to the list.
enum FileDenial { nothing, role, gone, inside, taken, deep, others }

enum FileExitQueue { skip, leave, scrub }

enum FileExport { unavailable, browser, android, mac, downloads }

enum FileFolderRemoval { empty, protected, contents }

enum FileFrameReader { android, apple, player }

enum FileIssue { connection, timeout, secure, fetch, missing, keys, stopped, incomplete }

enum FileJournalEvent { add, flush, saved, failed }

enum FileMediaReply { empty, body, error }

enum FileMediaSource { blob, web, file }

enum FileOpKind { add, rename, move, delete, folder, unfolder, moveFolder, roster }

enum FileOpenStep { refuse, checkName, checkHeader, checkFile, android, desktop }

enum FilePickResult { denied, changed, send }

enum FilePickRoute { none, photos, android, linux, panel }

enum FileReplyKind { info, log, other }

enum FileRetention { move, copy, skip }

enum FileSyncOption { ignore, inspect, offer }

enum FileThumbLoad { skip, wait, checkCache, inspect, read, generate, absent }

enum FileThumbRoute { skip, frame, disk, memory }

enum FileThumbSource { skip, disk, bytes }

enum FileWatchEvent { open, close, missing, reading, keys }

enum FilesFetchPath { local, join, player, download }

enum FilesOpenRoute { page, play, inspect, mixer }

enum FilesViewSource { device, blocked, audio, fetch, words, picture }

enum FixAction { read, mkdir, git, remember, say, key, claude, codex, done }

enum FixRequest { check, find, fix, land, release, branches }

enum FolderCopy { check, partial, whole }

enum FolderEvent { begin, changed, over, stop }

enum FolderFault { skip, taken, stop }

enum FolderRemoval { gone, denied, send }

enum FolderStep { hash, send, bring, remove, aside, over }

enum FolderWake { ready, busy, again }

enum FolderWatch { idle, opening, retiring, active }

enum FolderWatchEvent { need, attached, failed, stop, gone }

enum Footing { nobody, waiting, signedIn, unreadable, elsewhere }

/// What happened between this account and someone, for the app to sound, count or pay for.
enum FriendNews { asked, askedAgain, asks, saidYes, accepted, blocked, plays }

/// The ordered tools in a friend's composer. The Wallet plugin draws its own group of actions.
enum FriendTool { photos, create, files, stardust, wallet, drop, vault }

enum GatheringAttach { device, files, ok }

enum GiftConsent { blocked, ask, warn, changed, approved }

enum GiftProblem { noneHeld, noAmount, tooMany, tooMuch }

enum GiftState { unknown, refused, confirmed }

/// What becomes of what was written, when it did not go: never is it put over anything written since.
enum GiveBack { all, words, offer, nothing }

enum GmDelivery { unavailable, helper, reply, text, compose }

enum GmNumber { direct, group, desktop, media, picture, message, cache }

enum GmRoute { phone, phoneGroup, desktopGroup, unverified, groupFiles, directFiles, direct, listAll, page, pageEnd, row, messages, empty, people, read, part, ignore, phonePictures }

enum GroupingName { empty, known, fresh }

enum GuardStep { review, fetched, sent, unsent, release, block }

enum HandoverStep { idle, waiting, old, adopt, check, exchange }

enum HelpEvent { wake, telegramChanged, telegramSay, telegramRead, telegramHeard, telegramSent, telegramBegun, telegramLink, codeHeard, codeShow, codeRefresh, codeClose, codeEnd, codeSent, follow, signedIn, seen, look, check, said, answered, begun, forget }

enum HelpTask { remember, say, sayLink, switchOn, askLink, approve, display, askComputer, tellComputer, ping, slept, reconnect, update }

enum HelperChange { begin, end, feed, remove, disable, signOut }

enum HelperCleanup { keep, read, files, clear }

enum HelperCode { keep, start, leave, show, clear, unavailable, stopped, refused }

/// Why a helper is not here.
enum HelperFault { unreached, wrongFile }

enum HelperIntent { inspect, begin, end, update, refresh, forget, login }

enum HelperLaunch { skip, join, start }

enum HelperLocation { none, beside, pin }

enum HelperLookup { user, person, member, server }

enum HelperRequest { roles, threads, emoji, voice }

enum HelperSetting { synced, hidden }

enum HelperTask { fetch, checkPart, check, place, dropPart, drop, dropOthers, clear }

enum HelperTransfer { send, check, unsupported, changed, incomplete, done }

enum HelperTransition { asked, done, up, ended }

enum HistoryCopy { linked, username }

enum HopFailure { forbidden, refused, timedOut, unreached }

enum HostAdjustment { same, traffic, direct, restart }

enum HostChannel { idle, open, close, checkNode }

enum HostCleanEvent { tick, review, back, start, stop, tried, finish }

enum HostCleanStep { choose, confirm, deleting, done }

enum HostDay { today, tomorrow, week, month }

enum HostDial { missing, unavailable, disabled, open }

enum HostEffect { notify, start, stop, moveBack, openLan, closeLan, storePass, passChanged, fail, reportLan, badPort, badHub }

enum HostEndpoint { busy, busySocket, hub, files, missing, welcome }

enum HostFiling { none, clear, file }

enum HostFrame { text, binary, invalid, tooBig }

enum HostLeaseEvent { acquire, release, failed, idle }

enum HostListMove { none, text, linked }

enum HostManageOp { reject, pair, limits, writeLimits, stats, pause, resume, grants }

enum HostMove { wait, handOver, sendSettings, takeBack, checkSettings, start, readTime }

enum HostPass { unavailable, require, clear, unchanged }

enum HostPreparation { configured, elsewhere, inspectFile, checkLimits, inspectDrive, noSpace, existing, fresh }

enum HostProbe { idle, handover, lookForTransfer, wait, start }

enum HostSave { inspect, require, write, read, clear, stop, done }

enum HostSetting { power, lan, place, port, via, pass, shared, savedPass, saveFailed, useHere }

enum HostSignal { begin, seat, moved, runner, returnHome, address, started, published, stopping, stop, failed, away, network }

enum HostStage { off, starting, up, failed }

enum HostedPath { invalid, circle, local, direct }

enum HostingAction { idle, start, pause, pauseLater, stopWatching, checkAddress }

enum HostingHealth { quiet, connected, diskLow, capped }

enum HostingPage { quick, wizard, dashboard }

enum HostingRemote { connecting, retry, manage }

enum HostingRoute { missing, disabled, waiting, starting, available }

enum HostingSave { limits, phrase, circles, start, done, failed }

enum HostingSummary { setup, off, paused, state, running }

enum HostingTransfer { server, download, move, away, open }

enum HostingUnit { seconds, minutes, hours, days }

enum InboxMentions { none, provider, explicit, handles }

enum InspectionLocations { finding, empty, ready }

enum InspectionRun { confirm, start, stop }

enum InspectionStatus { syncing, watching, incomplete }

/// Which of the three this account is in an introduction.
enum IntroRole { asker, mutual, guest }

/// What a person does with an invite that waits.
enum InviteAnswer { accept, later, dismiss, seen }

/// Why something the relay keeps for the account was not read or written.
enum KeptNot { unreadable, newer, gap, refused, full, passing, old, lost, conflict, unread, away, oldRelay, noEdge, noAccount, moved }

enum KeyExchangePane { verify, accept, resend, offer }

/// What a word or a message is found to be.
enum Kind { slur, hate, threat, selfHarm, harassment, sexual, profanity, spam, custom }

enum LanState { off, connecting, up, unavailable, noNetwork, noBroadcast }

enum LedgerIssue { unsupported, missing, multiple, busy, access, disconnected, timeout, rejected, openEthereum, mismatch, invalid }

/// How the person is shown to those who watch them.
enum LinkMode { online, away, busy, invisible }

/// How a connection to a relay stands.
enum LinkPhase { off, connecting, up, down }

enum LinkTrouble { unreached, lost, wrongRelay, refused, passNeeded, passWrong, passBusy, startedOver }

enum LinkedAdapter { telegram, bluesky, mastodon, signal, whatsApp, matrix, teams, googleChat, messenger, instagram, discord, twitter, slack }

/// What of a group can be changed from here.
enum LinkedChanges { nothing, leaving, all }

/// How a code reaches the person.
enum LinkedCodeWay { app, text, call, fragment, other }

enum LinkedDelivery { offline, changed, direct, edit, reply, quote }

/// The linked send operation for an admitted draft. Workspace text carries
/// mention entities. Account uploads report each accepted file separately.
enum LinkedDispatch { direct, reply, threadReply, compose, files, threadFiles, accountFiles }

enum LinkedHighlightKind { question, decision, file }

/// What a chat of a workspace is.
enum LinkedKind { channel, private, direct, group }

enum LinkedLaunch { skip, inspect, start, keepOff, keepOn }

enum LinkedLoginIssue { passcode, empty, missing }

enum LinkedMediaFilter { all, files, links, pdf, photos, videos, audio }

enum LinkedPeriod { all, today, week, month }

enum LinkedPostResult { sent, reject, report, failed }

/// How much of a chat the person has read.
enum LinkedReading { chat, line, whole }

/// Why something a person asked for was not done.
enum LinkedRefusal { told, away, chatGone, messageGone, unknown, unfit, already, unsure, late }

/// When someone was there, where Telegram says no more than about when.
enum LinkedRough { recently, week, month }

/// The apps whose accounts are linked through a helper.
enum LinkedService { messenger, instagram, twitter, slack, discord, signal, whatsApp, matrix, telegram }

/// Whether an account's helper is there, and is signed in.
enum LinkedStanding { away, signedOut, ready }

enum LinkedStatus { busy, online, away, justNow, minutes, hours, days, longAgo, rough }

/// What a sign-in waits for.
enum LinkedStep { phone, code, password, elsewhere }

enum LinkedStop { signOut, inspect, local, release }

enum LinkedSubset { ready, available, official, plugins }

enum LinkedTimerUnit { off, seconds, minutes, hours, days, weeks }

/// Why an account is not signed in, or not as it should be. Its helper may have words of its own for it.
enum LinkedTrouble { stillOut, refused, ranOut, noNumber, removed, held, wait, wrongCode, wrongPassword, barred, wrongApp, unready }

/// What the app displays while the helper connects and reports its account.
enum LinkedView { unavailable, signedOut, signingIn, ready }

enum ListEvent { edited, pulled, pushed, failed, linksChanged, linksBegin, linksDone, linksFailed, linksSkipped }

enum ListFault { lost, version, recovery, malformed }

/// Gestures that affect how long read chats stay among the unread ones.
enum ListMotion { touch, down, up, settle }

enum ListWriteMode { background, inline, stop }

enum ListingProblem { noTexts, newerApp }

enum LiveGoal { waiting, ready, ended }

/// What a ledger is told of an envelope: a route handed it to them or kept it for them; it came from them, or they have
/// it; or something of theirs came that this device can't open.
enum Logged { passed, held, came, answered, unopened }

enum LoginArrival { leave, passcode, stay }

enum LoginNews { hide, account, summary }

enum LoginPluginHint { unavailable, summary, otherDevice, none }

enum LoginStage { error, check, approved, who, app, scan }

enum LoginStatus { soon, download, ready, signing, passcode, signedOut, setup, unavailable }

enum LoginWay { code, page, browser }

enum MapRead { prepare, history, skip }

enum MarketBadRoute { package, submission, plugin, report, developer, host, number }

enum MarketModel { info, entry, catalog, note, submission, plugin, mine, review, queue, previous, asked, developer, item, report, sealedReport, draft, draftShot, withdrawals }

/// An operation on the marketplace. The core owns its route, signature and limits.
enum MarketOp { info, catalog, revoked, package, shot, report, reportPerson, submit, check, code, mine, submission, submissionPackage, submissionShot, withdraw, queue, review, decide, list, revoke, reports, settle, block, peopleReports, settlePerson }

enum MarketRefreshStep { join, wait, read }

enum MarketRole { open, submitting, reporting, reviewing }

/// Which rows are found, and in what order.
enum Matching { ranked, every, phrase, words, menu, choices, exact, chats }

enum MatrixDestination { start, open, refuse }

/// What a file in a message is shown as.
enum MediaKind { photo, sticker, video, audio, file, locked }

enum MediaStep { start, stop, enter, exit, check, missing, mute, unmute, deafen, undeafen, camera, noCamera, stopSharing }

/// What becomes of someone in a circle: out for good, out until they come in again, or let back in.
enum MemberStep { ban, kick, letBack }

enum MenuAction { newMessage, topics, markRead, plugins, feedback, voiceCall, videoCall, dial, archive, mute, unmute, callKeys, tor, vpn, search, nextChat, previousChat, closePage, toggleSidebar, back, forward }

enum MergedAction { load, older, read, archive, unarchive, pin, unpin, delete }

enum MergedCaption { none, send, refuse }

enum MeshPart { status, header, size, chunk, separator, trailer, body, untilClose, done }

enum MessageAction { react, reply, thread, edit, editAndRetry, copy, tip, original, retry, play, tools, snooze, follow, pin, translate, report, delete, deleteEveryone, deleteMine }

/// Facts of a single message, including what its network supports and which tools are installed.
enum MessageFact { mine, pending, notice, download, visible, hasBody, original, people, group, notes, effect, inThread, readOnly, replyIsThread, reply, thread, edit, retry, react, tip, pin, snooze, delete, deleteEveryone }

enum MirrorEvent { call, done, idle, dispose, died }

enum MirrorFile { ignore, record, thread }

enum MirrorMutation { write, forget, clear }

enum MoneyNo { silent, refused, stardust, declined, unsure, tooMuch, noFee, noAmount, notAnAmount, notAnAddress, ownAddress, theContract, notItsCoin, busy, noWallet, noAccount, reconnect, noAnswer, ended, turnedAway, unwritten, underway, owned, changed }

/// What came of a move that was heard.
enum MoveTook { first, repeat, contested, refused }

enum MusicBufferEvent { data, corrupt, broken, unsupported, play, pause, opened, ready, failed, report, low, close }

enum MusicCommand { remove, move, skip, play, pause, toggle, add }

enum MusicDenial { quiet, role }

enum MusicIce { hold, ignore, send }

enum MusicReceiverEvent { forget, close, request, offer, connected, lost, quality, decoder, inspect, output, apply, finish, abort }

enum MusicTask { ignore, tell, stop, forget, state, ask, add, offer, answer, listen, candidate, quality }

/// Why a name is not as it was.
enum NameKind { friend, none, changed, old, contradicts, told }

/// How the relay's word on a name stands beside the chain's.
enum NameStands { same, notThere, moving, differs, unknown }

enum NetworkKeyAction { absent, read, cached, publish }

enum NetworkLoad { keys, direct }

enum NetworkNotice { test, radio }

/// Whether a network is switched off on this device.
enum NetworkOff { no, settled, byHand }

enum NetworkPreference { enabled, helpersOnly, postQuantum }

enum NetworkProbeOutcome { failed, reached, held, sent }

enum NetworkRoomAction { close, keep, open }

enum NetworkState { unavailable, signedOut, signingIn, ready }

enum NetworkTarget { direct, lan, carrier }

/// Why something a person did was not done.
enum No { chooseName, notAnAddress, unlinked, nobody, elsewhere, notPassedOn, oldVersion, otherKey, you, notTheirs, unknown, busy, cannotCheck, trouble, notHere, onlyFriends, notSigned, gone, question, settings }

/// Why a friend can't be called.
enum NoCall { unreachable, otherRelay }

/// Why a message does not go, or did not.
enum NoWay { empty, nobody, unverified, closed, fromPhone, filesFromPhone, noFiles, notAFriend, noRoute, refused, captionLeft, blocked, slowMode, tooManyFiles }

enum NodeChange { allow, disallow, public }

enum NodeEventKind { up, down, off, whereabouts, path, opened, openFailed, incoming, frame, sent, closed }

enum NodeInstall { ready, install, failed, another }

enum NodePathKind { none, helper, direct }

enum NodeSend { accepted, overflow, tooLong, closed }

enum NodeShow { none, up, down, lost }

enum NodeStartAction { gone, ready, waiting, resume, begin }

enum NodeStopAction { gone, send, awaiting, nothing }

enum NodeStreamEvent { begin, cancel, close, end }

enum NodeStreamMode { open, deaf, closing, over }

/// Why something did not go.
enum NotSent { noRoute, directOff, directLong, directDenied, directUnknown, directUnreached, directClosed, startedOver, ownStartedOver, noKey, notConnected, silent, lost, full, far, refused, noHome, busy, notTaken, failed, notThere, noOwnRoom, notKept }

enum NoteClock { save, keep, ask, tell }

enum NotePostKind { ask, answer, immediate, queued }

enum NoticeTone { message, activity, problem }

enum OfficeAction { write, permission, failed, complete, view, lost }

enum OfficeTarget { existing, directory, refused }

enum OpenFrom { phone, desktop, join, clipboard, notice }

/// An invite, relay, pairing or add request is an offer. Opening it never grants it.
enum OpenPlace { ignore, incomplete, circleInvite, blend, word, add, relay, pair, circle, space, thread, devices, inbox, widget, computers, addresses, compose }

enum OpenWhen { ignore, holdCircle, holdAdd, now }

/// What a model makes of a held message.
enum Opinion { fine, breaks, unsure }

enum OutgoingRoute { username, usernameAlone, text, textsOff }

/// Whom the room has something for.
enum OwnHow { kept, live }

enum PackBatch { skip, warm, all }

enum PackPreviewPress { add, skip, toggle }

enum PackQueueStep { stale, invalid, preview, send }

enum PackToolStep { blocked, local, call }

enum PackVerb { say, copy, write, read, move, link }

enum PageIntro { next, stop, show }

enum PageLock { free, ask, wait, steal, held, failed }

enum PageLockFailure { reject, taken, ignore }

enum PageReadEvent { asked, begin, received, failed, shown }

enum PairCapabilityEffect { assign, refresh, notify }

enum PairCommit { close, forget, acknowledge, material, proceed }

enum PairDelivery { skip, refused, ready, success, failure, event }

enum PairDeskFinish { append, appendPeers, page, count, divide, alsoPhone, status, answer, direct }

enum PairDeskSource { phone, own, skip, strictPhone }

enum PairDeskStep { phone, strictPhone, own, selectPeers, appendOwn, copyPage, addPage, addCount, delete, notifyPhone, mergeStatus, value }

enum PairFallback { skip, open, recheck }

enum PairGesture { digits, confirm, confirmed, lost, expired, failed, saved }

enum PairInitialAction { propagate, queue, keepRead, localDraft, address, empty }

/// Ordered effects on the currently selected session and its UI.
enum PairLinkOp { digits, remember, announce, clean, persist, connected, notify, offer, cancelled, close, forget, forward, look, deferMode, clearCode, retry, committed, track, switchChannel }

enum PairListFetch { cache, page, all, refresh }

enum PairNotice { pass, ignore, prompt, confirmed, cancel, offerMode, changeMode, forget }

enum PairPhoneLane { inline, pictures, lists, send, translate, storage }

enum PairReconnect { capabilities, sends, reads, invalidate, notify }

enum PairRelayOp { idle, dial, greet, wait, close }

enum PairRelaySignal { dial, connected, text, forget, end }

enum PairReleaseOp { cancel, dropOffer, close, notify, look, tellPhone, releaseRelay, drainSession }

enum PairRemoval { ignore, look, refuse, forget, sayGoodbye }

enum PairReplayStatus { accepted, offline, refused }

enum PairRowEvent { all, gone, read, notify, silent }

/// Which part of the key store has to change before this line may continue.
enum PairSave { none, paired, hold, promote, link, forget }

enum PairSaveStep { key, link, publish }

enum PairSessionOp { bind, unavailable, write, timeout, refuse, ready, resolve, reject, event, close, savePair, saveLink, open, wake }

enum PairStoreAction { skip, save, clear }

enum PairStoreReason { metadata, key, pairing, mode, localClear, peerClear }

enum PairUnlock { key, link, refuse, recover }

enum PairUpdateTask { skip, check, restart }

enum PairUploadIssue { empty, large, incomplete }

enum PaletteSavedAction { undo, load, manage, reminders, digest, empty }

enum PassAction { details, view, manage, add, extend }

enum PassInvite { hidden, waiting, exempt, unknown, price }

enum PassPosting { reclaim, paused, unavailable, wallet, checking, changed, balance, one, posts }

enum PassProblem { price, days, post, free, owner }

enum PassReading { exempt, unknown, free, checking, lifetime, needed, expired, today, days }

/// What a chain says of a payment.
enum PaymentStands { unknown, awaited, there, confirmed, failed, unmatched, missing, replaced }

enum PeekAction { reset, wait, settle, fetch }

enum PeekStep { ignore, close, sign, held }

enum PeerStep { direct, relay, offer, answer, take, candidate, close }

enum PhoneAccessStep { ask, stop, bridge, permissions }

enum PhoneEvent { begin, slow, changed, refresh, catchUp, finished, page, failed, updated }

enum PhoneFetch { wait, load, recent, singles }

enum PhoneLockChange { ignore, refresh, open, close }

enum PhoneSetupPane { ready, rcs, choose }

enum PhoneTap { chat, reply, copy, read }

enum PhotoChange { skip, forget, small, own }

enum PictureAction { post, notify, tool, wait, fetch, show, ready, failed }

enum PictureCommand { initialize, initialized, thread, status, login, call }

enum PictureFit { square, banner, manifest, cut }

enum PictureFrameKind { ignore, reject, login, answer, error, close }

enum PictureKind { reaction, image, sticker }

enum PicturePhase { start, rpc, browse, waiting, done, login, auth, codex }

/// Why there is no picture. The app has words for each.
enum PictureProblem { auth, access, limit, missing, invalid, refused, timeout, network }

enum PictureTransport { direct, discover, known, auth }

enum PictureUse { direct, codex, refresh, reconnect }

enum PluginArea { messages, safety, notifications, calls, presence, wallet, storage, developer, connections, optional }

enum PluginBinding { expired, device, circle }

enum PluginChange { builtIn, install, replace, remove }

/// The host keeps the SDK object itself. It must not reinstall an unchanged copy,
/// since that would invalidate grants for an unrelated change on the shelf.
enum PluginCopyStep { absent, keep, redraw, open }

enum PluginDispatchMode { codes, kinds, spam, batch, other }

enum PluginGroup { organise, safety, messages, tools, networks }

enum PluginIncomingOp { fetch, check, read, cancel, mute, move, skip }

enum PluginMountStep { skip, keep, install, replace }

enum PluginPrefWrite { skip, store, retune }

enum PluginReplyChoice { none, quick, smart, promise }

enum PluginToggle { invalidate, leave, switched, network, on, off, notify }

enum PluginWrite { refuse, preference, network }

/// Whose directory may supply an Uplink presence for an address.
enum PresenceLookup { username, phone, other }

enum PrivateAccessModel { posix, windowsAcl, iosSandbox }

enum PrivateAclPhase { probe, grant, query, remove, recheck, verify, done }

enum PrivateFileOp { owner, checkParent, createParent, checkDirectory, secureDirectory, secureDirectoryAcl, checkTarget, createTemp, checkFile, chmod, checkMode, secureAcl, checkAcl, writeEmpty, replace }

enum PrivateTempAction { create, refuse, next, probe, fail }

enum PrivateVaultOp { keep, retire, forget }

enum PrivateVaultStep { local, verify, inspectFolder, marker, scrub, deleteVault }

enum ProfileEffect { prepare, first, stopCircles, removal, forgetFriends, last, saveFriends, joinFriends, joinCircles, catchUp, releasePush, shutdown, finishCircles, stopSync, leaveDrives, wipeFiles, leaveNetworks, eraseFolders }

enum ProxyFailure { hostname, notProxy, user, method, refused, bound, notSocks, noMethod, connectOnly, address, incomplete }

enum ProxyField { choice, accepted, reply, boundLength, bound, greeting, methods, identity, username, passwordLength, password, command, hostLength, hostname, ipv4, ipv6, port, done }

enum QuickOffer { code, track, event, map, call }

enum RadioPlug { ignore, attach, start, ready }

enum RadioState { off, connecting, up, unreachable, silent, restarted, lost, writeFailed }

enum RecapBackend { skip, ollama, replies, summarize, available, platformReplies, platformSummary, platformStatus }

enum RecapByline { you, sender, title, blank, address }

enum RecapCaption { body, missing, sticker, picture, video, audio, file, empty }

enum RecapConnection { same, choose, open }

enum RecapDue { wait, read, count }

enum RecapFileEvent { reserve, fetch, fetchSummaries, kept, removed, failed, finished }

enum RecapFileOp { fetch, notify, write, select, delete }

enum RecapFocus { remove, keep, remember, request }

enum RecapImage { thumb, original, none }

enum RecapIncoming { ignore, batch, hello }

enum RecapModelChange { model, summary, retry }

enum RecapReceipt { text, chat, thread, space, circle }

enum RecapRefresh { keep, compare, work, show }

enum RecapRun { stop, probe, work }

enum RecapScanEvent { start, disabled, checked, collected, offline, stop, invalidate, finish }

enum RecordStep { record, journal, more }

enum RecordingAdmission { missing, unsupported, busy, audio, video }

enum RecordingChoice { call, video, audio }

enum RecordingEvent { started, stopped }

enum RecoveryAction { tellFriends, tellCircles, forgetComputers, copyDrive }

enum RecoverySave { keep, clear, done }

enum RegistryAdd { unavailable, choose, connect, add }

enum RegistryHint { unavailable, requirement, circle, scoped, network, none }

enum RegistrySource { connections, choices, reminders, packs, empty }

enum RelayChoiceStep { invalid, keep, home, ask, check, failed, decide, confirm, declined, needsPass, move }

enum RelayLabelKind { defaultHub, city, hostedHere, hostedAway, home, custom }

enum RelayMeasure { took, silent, unknown }

enum RelayNotAdded { noAddress, official, tooMany, noAnswer }

enum RelaySampleAction { read, refine, finish }

/// Why the app moves to another relay by itself.
enum RelayUse { nearer, overHop, straight, back }

/// Why a talk with a relay came to nothing.
enum RelayWhy { unreached, noRelay, wrongRelay, full, refused, closed, silent, unknown }

/// What a device in a call can be asked to do.
enum RemoteCommand { mute, deafen, volume, leave }

enum ResourceJob { watch, read, plain, open, fetch, download, draw, select, clear, notify, changed }

enum ReviewRecovery { signIn, manual }

enum RewardFailure { missing, status, refused }

/// One step with a role in the short menu beside a name.
enum RoleStep { add, remove, promote, demote }

/// Who in a room a packet is for, and what becomes of it.
enum RoomHow { now, kept, reaction, toOne }

/// The key a packet is sealed with.
enum RoomKey { space, page, inside, seed }

/// Why a room did not let someone in.
enum RoomNo { full, adminsOnly, other }

/// Why this device's person is not in the space any more.
enum RoomOut { banned, removed }

/// What became of a packet.
enum RoomSent { gone, locked, away }

/// How the relay is to take a packet.
enum RoomWay { kept, passing, reaction }

/// Whether a circle's space is open to websites.
enum RoomWeb { never, shut, open }

enum RoomWord { joined, refused, unanswered, came, went, caughtUp, out, gone, replaced }

enum RosterCredentials { signedOut, password, supplied, kept }

enum RosterRequest { list, add, remove, wasNotMe, delete, leave, seed }

enum RosterState { listed, listAgain, askAgain, moved, removed, off, unknown }

enum RouteAgeUnit { now, minutes, hours, days }

/// How a route is to carry something.
enum RouteBy { any, quiet, linked, line }

enum RouteHeadline { missing, off, empty, connected, connecting, down }

enum RouteHow { passed, held, notLinked, failed }

enum RouteMarkState { off, ready, coming, trouble, waiting }

enum RouteStart { all, hub, none }

enum RouteTor { off, coming, through, stuck }

enum RowStatus { time, stage, waiting, failed }

/// A sign that a chat with a stranger is a scam, those of the name first. What each is in words is the screens' to
/// say (lib/inbox/scams.dart).
enum ScamSign { telegram, hearts, dressed, romance, flirt, emoji, invest, support, money, job }

/// What the code on the other's screen is.
enum Scanned { same, other, notOne }

enum ScheduleLength { hour, evening, tomorrow, monday }

enum ScheduledWay { text, group, inbox, space }

/// What a message sets off over the whole chat.
enum ScreenEffect { confetti, balloons, fireworks, celebration, hearts, kisses, snow, lasers, ghosts, wow, thanks, goodNight, goodMorning, getWell, bye, hungry, sorry, party, echo, spotlight }

/// What is done with each message it finds.
enum SearchEffect { review, remind, digest }

/// What a search can be narrowed by.
enum SearchField { from, place, tag, has, when, network, status }

/// What a search finds. Of rows that answer alike, one of an earlier kind comes first.
enum SearchKind { all, people, spaces, messages, files, plugins, actions }

/// What became of a search that was to be saved under a name.
enum SearchNamed { saved, empty, long, taken }

/// What a saved search runs on.
enum SearchTrigger { manual, arrival, weekday }

enum SendStep { friend, files, text, resend, googleGroup, friendGroup, network, networkFiles, space, spaceFiles, deleteOld }

/// What this device is: one that sends by itself, one that is paired with a phone, which sends for it, and one that has
/// an account of its own besides.
enum Sender { own, paired, pairedWithAccount }

enum SettingsAnchor { own, parent, label, blocked }

enum SettingsModelAction { stop, use, retry, resume, download }

enum SettingsModelDetail { verifying, progress, active, summaries, local, description }

enum SettingsModelPress { summaries, use, download }

enum SettingsReadEvent { refresh, computers, preferences }

enum SettingsUpdateAction { none, install, check }

enum SettingsUpdatePhase { idle, checking, current, available, downloading, permission, ready, installing, offline, differentSignature, notServing, failed, disabled }

enum ShareTask { offer, answer, listen, source, ear }

enum ShelfAction { none, chooseCircle, open, enable, connect, install, agreeDev, remove, disable, disconnect }

enum ShelfSource { builtIn, store, dev, stuck, listing }

enum ShopAction { preview, review, putOn, takeOff }

enum ShopButton { buy, putOn, levelUp, worn, none }

/// Which relays someone is looking at, on the screen.
enum Shown { none, inUse, all }

enum SignupImage { local, remote, decode, omit }

enum SignupResult { accepted, disabled, refused, unavailable }

enum SmsChange { offer, receive, verify, unverify, friend, arrived, dismiss }

enum SmsEvent { changed, open, update, widgets, prefs, leaveCall, ringAction, desk, voice, voiceFull, voiceStopped, netSms, wake, chatAction, sharedFiles }

enum SmsFallback { nothing, yes, no, noModel, noLanguage, translationFailed, noRows, noFlags, noBuddies, zero }

enum SmsObstacle { sim, carrier, data }

enum SmsPacketProblem { noNumber, tooLong }

enum SmsPartResult { leave, retry, weigh }

enum SmsPartSource { held, visible, draft, phone }

enum SmsWay { empty, group, username, beside, text, picture }

enum SmsWriteEffect { read, change, deletion, kept }

enum SnapshotError { incomplete, repeated, unavailable }

enum SnapshotKind { directory, roots, history, thread }

enum SnoozeLength { hour, threeHours, evening, tomorrow, monday }

enum SongButton { play, pause, resume }

/// Why a song was not added.
enum SongRefusal { notASong, full, theirShare }

/// What is wrong where the music comes from.
enum SongTrouble { closed, denied, silent, failed, song, sound, unstarted, system, absent }

enum SourceThread { none, local, external }

enum SpaceDelivery { ignore, remote, friend, group }

enum SpaceGroupEdit { add, rename, move, remove }

enum SpaceInvitation { none, blend, share }

enum SpaceKeyRoute { plain, page, blend, inside, circle }

/// What a space is for. In an open one people walk about and hear who is near.
enum SpaceKind { voice, text, files, open }

enum SpaceLeaseEvent { hold, release, retire, rejoin, closed }

enum SpaceMessagesFrom { empty, room, last, load }

enum SpacePairTask { list, add, forget, circle }

enum SpaceRefresh { none, all, shape, messages }

enum SpaceRetune { same, remember, reopen, anchor, announce }

enum SpaceRoute { direct, reaction, passing, kept, confirm }

enum SpaceSignal { typing, askPicture, picture, sms, sync, revoked, blend }

enum SpaceStep { head, walk, tick, beat }

/// Who writes in a space: people alone, agents too, or agents alone.
enum SpaceWriters { people, both, agents }

/// A sign that a text is spam. What each is in words is the screens' to say (lib/plugins/spam.dart).
enum SpamSign { link, email, prize, pressure, money, delivery, job, abroad, hidden, lonely, toll, replyy, shortlink, opener, brand }

enum SpendProblem { asking, off, empty, amount, tooMany, tooMuch, link }

/// How far a message is. `Came` is somebody else's.
enum Stage { came, sending, waiting, sent, delivered, read, failed }

enum StandaloneAction { updates, identity, sign, peers, exportIdentity, importIdentity, deleteSecret, keepSecret, readSecret, wipe, restart, keepBuddies, getBuddies, prefs, setPref, status, unavailable, empty, nothing, link, photo, pick, voiceLength, voiceStart, voiceLevel, voiceCancel, voiceFinish, chats }

enum StandaloneEvent { opening, loaded, migrating, choice, directory, block, queue, writing, blocksDone, snapshotSaved, failed, close }

/// How far two people are with being friends, as this device has it.
enum Stands { nothing, want, asked, invited, yes }

/// What Stardust goes on.
enum StardustOn { piece, data, gift, tip, firstMessage }

enum StartOn { phone, computer, page }

enum StartService { ownMove, routes, friends, checkRelay, groups, voice, circles, strangers, offers }

enum StoreAction { retry, refuse, wipePage }

enum StoreProblem { unavailable, keychain, lost }

/// What a stranger likely is.
enum StrangerGuess { spam, business, person }

enum StreamAssembly { ready, short, different }

enum StreamCleanup { invalid, staged, published, failed }

enum StreamUse { hold, close, save, saved }

enum SuggestedReplies { thanks, how, where, call, love, birthday, sorry, yesNo, plan, question, date, other }

enum SyncNeed { connection, spaces, ready, wait }

enum TabStep { stopRoutes, writePrefs, flush, close, finished }

enum TaskEnd { said, stopped, atBudget, atSteps, declined, noKey, wrongKey, keyRefused, noCredit, unreached, unreadable, refused }

/// Where a task stands: no computer has it yet, one is at work on it, the person is asked something, or it is over.
enum TaskStatus { waiting, running, asking, done, failed, stopped }

enum TaskStep { begin, bring, keep, close, ask, letGo, save, command, restart, interrupt, edit, browse, sendFiles, over, doing, said, hear }

/// Which tasks are shown. Those put away are in a view of their own, and in no other.
enum TaskView { all, you, working, done, archived }

/// How something goes to the account's other devices.
enum TaskWay { kept, now, room, line }

enum TdAction { ignore, status, approve }

enum TdApproval { ignore, heard, say }

enum TdClientChange { keep, close, replace }

enum TdFailure { text, denied, refused, wait }

enum TdLibrary { download, android, framework, checkout }

enum TdMark { skip, resolve, mark }

enum TestTimeUnit { milliseconds, seconds, minutes }

/// What a text from a stranger is about, in the order they are asked.
enum TextKind { debt, political, sales, scams, reminders, food, deliveries, appointments, notices }

enum TextNotice { ignore, open, clear, held, bubble, show }

enum TextRoute { sms, post, signal }

enum TileAction { source, browse, conversation, filter, layout, pick, mentions }

/// What was changed, as far as the words tell.
enum TopicDifference { timeAndPlace, time, place, date, plan }

enum TopicLookupKind { text, space, call, linked }

enum TopicWindowKind { messages, texts, chatMap }

enum TransferAction { join, say, leave }

enum TransferPhase { starting, waiting, compare, sent, done, expired, refused, failed, unreachable }

enum TranslationMenu { none, ask, showOriginal, showTranslation }

enum TranslationNote { done, fetching, wifi, same, unknown, unsupported, unavailable, needsModel, offline, failed, retry }

enum TranslationProvider { apple, phone, unavailable }

enum TunnelNo { address, sameRelay, noHop, noRoute, noTor }

enum TunnelWay { off, hop, tor }

enum UpdateAction { wait, read, readMinimum, current, download, manual, ready, restart, restarting, failed, permission, install }

enum UpdateLook { background, page, focus, manual }

enum UpdateNoticeKind { hidden, available, getting, ready, installing }

enum UpdateResponse { accept, useResponse, retryTail, startOver, fail }

enum UpkeepStep { readWords, readKey, recheck, unlock, openKeys, verify, identity, fill, stretch, password, renew, seed, openCopy, merge, list, notify, skip, done, signedOut, hasPassword, askPassword, unreadable, showWords, wrongAccount, cannotList }

enum UploadDestination { chat, announce, complete }

enum UploadState { queued, running, waiting, failed, done }

enum UsageConsent { keep, revoke, resume }

enum UsageControlEvent { start, visibility, clear }

enum UsageDelivery { local, skip, sent, failed }

enum UsageFocus { stay, launch, returnToApp, leave, send }

enum UsageOwnerAction { signOut, reset, flush }

enum UsageSignal { begin, revoke, resume, heartbeat, relay, screen, tap, longPress, background, foreground, platform }

enum UsernameAction { forward, nothing, buddies, states, search, conversations, page, count, deleteTogether, deleteThreads, open, send, missingThread, invalidSend, usernameAlone, textsOff, state, person, callNote, conversation, people, messages, read, setOpen, deleteThread, deleteMessage, archive, flag, draft, saveDraft }

enum VoiceRefresh { change, finish }

enum VpnDeviceState { off, connecting, on, error }

enum VpnOffer { hidden, channel, library }

enum VpnPhase { off, connecting, signing, on }

enum VpnPortError { proxy, address, other }

enum WaitFor { space, microphone, relay, back, people, discord, discordAudio }

enum WaitLink { connecting, reconnecting, connected, poor, failed }

enum WakeLink { down, connecting, up, absent }

/// The states a payment card can show, independent of which wallet sent it.
enum WalletCardState { confirmed, pending, failed, unmatched, missing, unknown }

/// Why something about money didn't happen, or not as it was to. `said` beside it is empty where nothing else is told.
enum WalletOperation { own, peer, sign }

enum WayOut { direct, hop, tor, vpn, hopClosed, torClosed, tlsOnly }

enum WeekAnswer { prior, desktop, cached, generate, empty }

enum WhisperAction { press, hold, release, cancel, toggle, interrupt, resume }

/// Who the microphone is open to, in the order the native gate counts them.
enum WhisperGate { room, closed, aside }

enum WindowAgentStatus { active, revoked, expired }

enum WindowDay { today, yesterday, week, year, older }

enum WindowJoin { silent, tell, open }

enum WindowLanding { cancel, wait, welcome, first }

enum WindowMove { visit, settle, step, drop, overlay }

enum WindowUpdate { progress, restart, wait, retry, offer }

/// Why a word can't be had.
enum WordProblem { shape, reserved }

/// What a stretch of a message's words is.
enum WordsKind { words, hidden, bar, item }

enum WorkGitStatus { open, merged, closed, draft, archived }

enum WorkWatchAction { ignore, read, idle, item, error }

enum WorkspaceChange { saved, following, edited, reaction, reply, deleted, gap }

enum WorkspaceEditKind { create, rename, remove, earlier, colour, icon, quiet, channel, pin, unpin, note, removeNote, task, removeTask, toggleTask }

enum WorkspaceEffect { openSource, save, follow, draft }

enum WorkspaceOutcome { completed, denied, stale, unavailable, full, cancelled }

enum WorkspaceUpdate { restore, list, save, purge, observe, gap }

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

/// One more friend was told of a move. Without an id, these are the final counts for the attempt.
void friendMoveProgress({required int number, String? id, required int told, required int of});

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

/// Whether this relay announces changes to the account's linked chats.
Future<bool> linkAnnouncements();

void readChatLinks();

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

/// A directory request and its answer, as JSON, through the current hub.
Future<String> moneyDirectory(String frame, String reply);

/// A directory frame with no reply.
void moneySay(String frame);

/// Asks a relay over https: posts `body` where there is one, and else only reads.
Future<WebSaid> webAsk({required String url, required List<WebHeader> headers, String? body});

/// Signs a hash with the key of the account's own wallet, which has this address.
Future<Uint8List> walletSign(String address, Uint8List hash);

/// Shows the person what their own wallet will sign: `wallet_agreed` has what they say to it.
void walletAgree(int number, PaymentAsked asked);

/// What came of what was asked for under this number: what there is to say of it, or why it didn't happen.
void moneyDid({required int number, MoneyNo? no, required String said});

/// The reply and its original account, even if the wallet selection has since changed.
void walletMessageResult({required int number, required int chain, required String address, required String signature});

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
      host.uploadShow(queue: i.u32(), changed: [for (var n = i.u32(); n > 0; n--) _readUploadView(i)], gone: i.u32s());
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
      o.list((await host.roomAdmits(room: i.u32(), messages: [for (var n = i.u32(); n > 0; n--) _readRoomMessage(i)], past: i.flag())), (v) => o.flag(v));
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
      host.linkLooked(link: i.u32(), room: i.text(), members: [for (var n = i.u32(); n > 0; n--) i.text()]);
    case 104:
      host.relaysMeasure([for (var n = i.u32(); n > 0; n--) i.text()]);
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
      host.netWrite([for (var n = i.u32(); n > 0; n--) _readKept(i)]);
    case 117:
      o.flag((await host.directStart(generation: i.u32(), secret: i.bytes(), helpers: [for (var n = i.u32(); n > 0; n--) i.text()], helpersOnly: i.flag())));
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
      o.flag((await host.lanAnnounce(i.u32(), [for (var n = i.u32(); n > 0; n--) _readLanBeacon(i)])));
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
      host.friendMoveProgress(number: i.u32(), id: i.maybe(() => i.text()), told: i.u32(), of: i.u32());
    case 151:
      _putFriendRecords(o, (await host.friendRecords()));
    case 152:
      host.friendSet(i.text(), Stands.values[i.u8()]);
    case 153:
      o.flag((await host.friendOfferKeys(i.text())));
    case 154:
      o.flag((await host.relayAnswers()));
    case 155:
      host.friendWake(i.text(), i.text());
    case 156:
      o.maybe((await host.deviceVouch(i.text(), i.text())), (v) => o.text(v));
    case 157:
      o.maybe((await host.devicesListed()), (v) => o.each(v.length, (n0) => o.text(v[n0])));
    case 158:
      host.historySent(i.text());
    case 159:
      o.list((await host.spacesReadMarks()), (v) => _putSpaceRead(o, v));
    case 160:
      o.flag((await host.spaceRead(i.text(), i.i64())));
    case 161:
      o.i64((await host.phoneTextOut(address: i.text(), words: i.text(), at: i.i64(), id: i.text())));
    case 162:
      host.phoneTextState(i.i64(), ChatState.values[i.u8()]);
    case 163:
      host.phoneTextDrop(i.i64());
    case 164:
      o.flag((await host.phoneTextIn(address: i.text(), words: i.text(), at: i.i64(), id: i.text(), tune: i.maybe(() => i.text()))));
    case 165:
      host.friendNotice(thread: i.i64(), words: i.text(), tune: i.maybe(() => i.text()));
    case 166:
      host.friendNoticeGone(i.i64());
    case 167:
      host.friendSound();
    case 168:
      host.friendTyping(address: i.text(), id: i.text(), on: i.flag(), here: i.maybe(() => i.flag()), at: i.i64());
    case 169:
      host.friendsDid(ticket: i.u32(), went: i.flag(), said: i.maybe(() => i.text()));
    case 170:
      _putAccountHere(o, (await host.accountHere()));
    case 171:
      _putRelayWords(o, (await host.relayAsk(i.text(), i.i64())));
    case 172:
      host.listsKey(own: i.text(), before: i.text(), good: i.flag(), taken: i.flag());
    case 173:
      host.keptLost(i.flag());
    case 174:
      _putRecordHere(o, (await host.recordHere(i.u8(), i.flag())));
    case 175:
      _putRecordHere(o, (await host.recordPut(slot: i.u8(), carried: i.flag(), look: i.u32(), parts: [for (var n = i.u32(); n > 0; n--) _readRecordLines(i)])));
    case 176:
      o.flag((await host.listsRecover(i.text())));
    case 177:
      _putOwnWordsAt(o, (await host.ownWordsAt()));
    case 178:
      host.accountSaid(work: i.u32(), said: i.maybe(() => i.text()), not: i.maybe(() => KeptNot.values[i.u8()]));
    case 179:
      _putSwitchesHere(o, (await host.switchesHere()));
    case 180:
      host.pluginTurn(i.text(), i.flag());
    case 181:
      host.packFetch(i.text(), i.maybe(() => i.text()));
    case 182:
      _putNetworksHere(o, (await host.networksHere()));
    case 183:
      o.flag((await host.linkAnnouncements()));
    case 184:
      host.readChatLinks();
    case 185:
      o.maybe((await host.phoneAsk(i.text())), (v) => o.text(v));
    case 186:
      host.networkStart(i.text());
    case 187:
      host.passcodeAsk(i.text());
    case 188:
      host.networkSignIn(i.text(), i.text());
    case 189:
      host.linkedSay(LinkedService.values[i.u8()], i.text());
    case 190:
      host.linkedSaid(network: LinkedService.values[i.u8()], ev: i.text(), line: i.text());
    case 191:
      host.linkedUp(LinkedService.values[i.u8()], i.flag());
    case 192:
      host.linkedPinged(network: LinkedService.values[i.u8()], number: i.u32(), answer: i.maybe(() => _readLinkedAnswer(i)));
    case 193:
      host.linkedBlocks(network: LinkedService.values[i.u8()], who: i.text(), name: i.text(), on: i.flag());
    case 194:
      host.linkedAnswered(network: LinkedService.values[i.u8()], number: i.i64(), said: i.maybe(() => i.text()), words: i.text());
    case 195:
      host.linkedDid(LinkedService.values[i.u8()], _readLinkedEnd(i));
    case 196:
      o.list((await host.groupsKept()), (v) => _putGroupRecord(o, v));
    case 197:
      _putGroupRecord(o, (await host.groupDraft(id: i.text(), name: i.text(), addresses: [for (var n = i.u32(); n > 0; n--) i.text()])));
    case 198:
      _putGroupMember(o, (await host.groupMember(i.text())));
    case 199:
      _putGroupRecord(o, (await host.groupSave(_readGroupRecord(i))));
    case 200:
      o.i64((await host.groupTextOut(group: i.text(), words: i.text(), id: i.text())));
    case 201:
      host.groupTextState(i.i64(), ChatState.values[i.u8()]);
    case 202:
      host.groupTextIn(group: i.text(), from: i.text(), words: i.text(), at: i.i64());
    case 203:
      host.groupNote(i.text(), i.text());
    case 204:
      host.groupTyping(group: i.text(), id: i.text(), on: i.flag(), at: i.i64());
    case 205:
      _putWebSaid(o, (await host.chainAsk(server: i.text(), straight: i.flag(), body: i.text())));
    case 206:
      _putMoneyRelay(o, (await host.moneyRelay()));
    case 207:
      o.text((await host.moneyDirectory(i.text(), i.text())));
    case 208:
      host.moneySay(i.text());
    case 209:
      _putWebSaid(o, (await host.webAsk(url: i.text(), headers: [for (var n = i.u32(); n > 0; n--) _readWebHeader(i)], body: i.maybe(() => i.text()))));
    case 210:
      o.bytes((await host.walletSign(i.text(), i.bytes())));
    case 211:
      host.walletAgree(i.u32(), _readPaymentAsked(i));
    case 212:
      host.moneyDid(number: i.u32(), no: i.maybe(() => MoneyNo.values[i.u8()]), said: i.text());
    case 213:
      host.walletMessageResult(number: i.u32(), chain: i.i64(), address: i.text(), signature: i.text());
    case 214:
      host.walletDial(i.u32(), i.text());
    case 215:
      host.walletSay(i.u32(), i.text());
    case 216:
      host.walletHangUp(i.u32());
    case 217:
      o.flag((await host.walletWrite(i.text(), i.text())));
    case 218:
      host.stardustDue();
    case 219:
      host.stardustLinked(number: i.u32(), ready: i.i64(), moved: i.i64());
    case 220:
      host.passConfirmed(i.u32(), i.flag());
    case 221:
      host.passReceipt(i.u32(), i.maybe(() => i.text()));
    case 222:
      host.postPaid(i.u32(), i.flag());
    case 223:
      host.nameCompared(number: i.u32(), stands: NameStands.values[i.u8()], holder: i.maybe(() => _readNameHolder(i)));
    case 224:
      host.nameHoldingSaid(number: i.u32(), name: i.maybe(() => i.text()), nonce: i.i64());
    case 225:
      host.nameProved(number: i.u32(), holder: i.maybe(() => _readNameHolder(i)), claim: i.maybe(() => i.text()));
    case 226:
      host.plannedDue(_readScheduledMessage(i));
    case 227:
      host.snoozeOver(chat: i.text(), id: i.maybe(() => i.text()), title: i.text(), words: i.text());
    case 228:
      o.flag((await host.searchFill(anew: i.flag(), deep: i.flag(), scope: i.maybe(() => i.text()), files: i.flag())));
    case 229:
      o.list((await host.searchThread(i.text(), i.flag())), (v) => _putSearchMessage(o, v));
    case 230:
      host.searchDue(i.u32());
  }
}
