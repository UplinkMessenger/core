import 'dart:io';
import 'dart:typed_data';

import 'package:test/test.dart';
import 'package:uplink_core/uplink_core.dart';

/// Conversations in a running core, as an app has them: in a file, and in the blocks a browser keeps.
class _Seat implements Host {
  _Seat({this.file});

  final String? file;
  int opened = 0;
  final kept = {'chat_marks': ''}, blocks = <String, Uint8List>{}, read = <(String, int)>[];
  late final core = Core(this)
    ..add(
      CorePart(
        kept: kept,
        keep: (name, value) => kept[name] = value,
        blocks: blocks,
        keepBlock: (name, bytes) => bytes == null ? blocks.remove(name) : blocks[name] = bytes,
        begin: (core) {
          opened++;
          core.chatsBegin(file: file, base: 0, again: opened > 1).ignore();
          core.chatsFriends(['maya'], ['maya']).ignore();
        },
      ),
    );

  @override
  Future<bool> sendMine({required String kind, required String body, required bool keep}) async => true;

  @override
  void noteRead(String address, int at) => read.add((address, at));
}

void main() {
  late Directory folder;
  setUp(() async => folder = await Directory.systemTemp.createTemp('chats'));
  tearDown(() => folder.delete(recursive: true));

  for (final inFile in [true, false]) {
    test('what is said is there again after the core failed, ${inFile ? 'from its file' : 'from its blocks'}', () async {
      final seat = _Seat(file: inFile ? '${folder.path}/chats' : null), seen = <ChatList>[];
      addTearDown(seat.core.end);
      seat.core.chats().listen(seen.add);
      final came = await seat.core.chatIn(address: '@maya', body: 'hello 🚀', at: 5, fresh: true, mid: 'a');
      expect((came.at, came.added, came.tell), (5, true, true));
      expect(seen.last.chats.single.last?.body, 'hello 🚀');
      final out = await seat.core.chatOut(address: '@maya', body: 'hi', mid: 'b');
      expect(seat.blocks.isEmpty, inFile);

      await expectLater(seat.core.debugFail(), throwsA(isA<CoreFault>()));
      await seat.core.chatState(out, ChatState.delivered);
      final rows = await seat.core.chatRows(came.thread, 0);
      expect([for (final row in rows) (row.body, row.state)], [('hi', ChatState.delivered), ('hello 🚀', ChatState.received)]);
      expect(seen.last.chats.single.last?.state, ChatState.delivered);

      expect((await seat.core.chatIn(address: '@maya', body: 'hello 🚀', at: 5, fresh: true, mid: 'a')).added, isFalse);
      await seat.core.chatIn(address: '@maya', body: 'more', at: 9000000000000, fresh: true, mid: 'c');
      await seat.core.chatRead(came.thread);
      expect(seat.read, [('@maya', 9000000000000)]);
    });
  }

  test('a file that is no database is put aside as it is, and one that can not be opened refused', () async {
    final file = File('${folder.path}/chats')..writeAsStringSync('not one' * 999);
    final core = Core(_Seat());
    expect(await core.chatsBegin(file: file.path, base: 0, again: false), isTrue);
    final aside = folder.listSync().whereType<File>().singleWhere((it) => it.path.contains('.unreadable-'));
    expect(aside.readAsStringSync(), 'not one' * 999);
    await expectLater(core.chatsBegin(file: folder.path, base: 0, again: false), throwsA(isA<CoreRefusal>()));
    await core.end();
  });

  test('where the file is not to be had after a turn that failed, nothing is taken in until it is', () async {
    final file = File('${folder.path}/chats'), away = Directory('${folder.path}/away'), seen = <ChatList>[];
    final seat = _Seat(file: file.path);
    addTearDown(seat.core.end);
    seat.core.chats().listen(seen.add);
    Future<ChatKept> comes(String body) => seat.core.chatIn(address: '@maya', body: body, at: 5, fresh: true, mid: body);
    await comes('one');
    for (final part in ['', '-wal']) {
      File('${file.path}$part').renameSync('${folder.path}/kept$part');
    }
    away.createSync();
    away.renameSync(file.path);
    await expectLater(seat.core.debugFail(), throwsA(isA<CoreFault>()));
    for (var i = 0; i < 20; i++) {
      await expectLater(comes('two'), throwsA(isA<CoreFault>()));
    }
    expect(seat.opened, 2, reason: 'it is not opened again and again');
    expect(seen.last.chats.single.last?.body, 'one', reason: 'the screens keep what they had');

    Directory(file.path).deleteSync();
    for (final part in ['', '-wal']) {
      File('${folder.path}/kept$part').renameSync('${file.path}$part');
    }
    await Future<void>.delayed(const Duration(milliseconds: 1100));
    expect((await comes('two')).added, isTrue);
    expect(seen.last.chats.single.last?.body, 'two');
    expect([for (final row in await seat.core.chatRows(seen.last.chats.single.id, 0)) row.body], ['two', 'one']);
  });
}
