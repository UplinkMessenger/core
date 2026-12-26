import 'dart:io';
import 'dart:typed_data';

import 'package:test/test.dart';
import 'package:uplink_core/uplink_core.dart';

/// Conversations in a running core, as an app has them: in a file, and in the blocks a browser keeps.
class _Seat implements Host {
  _Seat({this.file});

  final String? file;
  final kept = {'chat_marks': ''}, blocks = <String, Uint8List>{}, read = <(String, int)>[];
  late final core = Core(this)
    ..add(
      CorePart(
        kept: kept,
        keep: (name, value) => kept[name] = value,
        blocks: blocks,
        keepBlock: (name, bytes) => bytes == null ? blocks.remove(name) : blocks[name] = bytes,
        begin: (core) {
          core.chatsBegin(file, 0);
          core.chatsFriends(['maya'], ['maya']);
        },
      ),
    );

  @override
  Future<bool> sendMine({required String kind, required String body, required bool keep}) async => true;

  @override
  Future<bool> noteRead(String address, int at) async {
    read.add((address, at));
    return true;
  }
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
    expect(await core.chatsBegin(file.path, 0), isFalse);
    final aside = folder.listSync().whereType<File>().singleWhere((it) => it.path.contains('.unreadable-'));
    expect(aside.readAsStringSync(), 'not one' * 999);
    await expectLater(core.chatsBegin(folder.path, 0), throwsA(isA<CoreRefusal>()));
    await core.end();
  });
}
