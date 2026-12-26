part of '../uplink_core.dart';

/// A core that is running (src/running.rs): it keeps what it knows from one turn to the next, wakes when it
/// has something to do, and tells its watches what changed. What can be asked of it is in [Turns].
///
/// A turn that fails takes with it all the core knew. It is opened again at once from what was kept, and its watches go on.
class Core {
  /// Begins with what was kept, by name. What is to be kept from now on is given to [keep], and [opened] is run each time
  /// it is opened, to tell it what is not kept.
  ///
  /// In a browser, which has no database, the larger things are kept as [blocks]. A changed one is given to [keepBlock], and
  /// null for one that is to go.
  Core(
    Map<String, String> kept, {
    required void Function(String name, String value) keep,
    required Host host,
    required void Function(Core) opened,
    Map<String, Uint8List> blocks = const {},
    void Function(String name, Uint8List? bytes)? keepBlock,
  }) : _kept = {...kept},
      _keep = keep,
      _blocks = {...blocks},
      _keepBlock = keepBlock,
      _host = host,
      _onOpened = opened {
    _start();
  }

  final Map<String, String> _kept;
  final void Function(String name, String value) _keep;
  final Map<String, Uint8List> _blocks;
  final void Function(String name, Uint8List? bytes)? _keepBlock;
  final Host _host;
  final void Function(Core) _onOpened;

  final _id = Random.secure().nextInt(0x100000000);
  final _watches = <int, _Watch>{};
  int _watched = 0;

  /// How many times it was opened, and whether it was the last time.
  int _opened = 0;
  bool _open = false;

  Timer? _timer;
  int? _wakes;

  void _start() {
    _opened++;
    _open = false;
    final kept = [for (final MapEntry(:key, :value) in _kept.entries) (name: key, value: value)];
    final blocks = [for (final MapEntry(:key, :value) in _blocks.entries) (name: key, bytes: value)];
    unawaited(_begin(kept, blocks).then((_) => _open = true));
    _onOpened(this);
    _watches.forEach(_show);
  }

  Future<T> _turn<T>(int number, void Function(Out) write, T Function(In) read) async {
    final opened = _opened;
    try {
      return await _door.turn(number, (o) {
        o.u32(_id);
        o.i64(_now);
        write(o);
      }, read, (i) {
        if (opened == _opened) _take(i);
      });
    } on CoreFault {
      // One that can't even be opened stays shut.
      if (opened == _opened && _open) _start();
      rethrow;
    }
  }

  /// The last time the core was woken for. It is never earlier than that, though a test's timers don't go by the clock on the wall.
  int _due = 0;
  int get _now => max(DateTime.now().millisecondsSinceEpoch, _due);

  Stream<T> _watch<T>(int number, void Function(Out) write, T Function(In) read) {
    final id = _watched++;
    final to = StreamController<T>(sync: true);
    to
      ..onListen = () {
        _show(id, _watches[id] = (number: number, write: write, show: (i) => to.add(read(i)), fail: to.addError));
      }
      ..onCancel = () {
        if (_watches.remove(id) != null) unawaited(_unwatch(id));
      };
    return to.stream;
  }

  void _show(int id, _Watch watch) {
    unawaited(
      _turn(watch.number, (o) {
        o.u32(id);
        watch.write(o);
      }, (_) {}).catchError((Object fault) {
        if (_watches.remove(id) != null) watch.fail(fault);
      }),
    );
  }

  /// Ends it. The files it had open are let go once this is done, and nothing is kept or shown from now on.
  Future<void> end() {
    final ended = _end();
    _opened++;
    _timer?.cancel();
    _watches.clear();
    return ended;
  }

  /// A turn that fails, for a test of what comes after.
  Future<void> debugFail() => _turn(0xffffffff, (_) {}, (_) {});

  /// Takes in what a turn changed (`Parcel` in running.rs): every watch has it before anything that was waiting for the turn.
  void _take(In i) {
    for (final (name, value) in i.list(() => (i.text(), i.text()))) {
      _kept[name] = value;
      _keep(name, value);
    }
    for (final (name, bytes) in i.list(() => (i.text(), i.maybe(i.bytes)))) {
      bytes == null ? _blocks.remove(name) : _blocks[name] = bytes;
      _keepBlock?.call(name, bytes);
    }
    final seen = i.list(() => (i.u32(), i.bytes())), asked = i.list(() => (i.u32(), i.u32(), i.bytes()));
    _wakeAt(i.maybe(i.i64));
    for (final (watch, what) in seen) {
      _watches[watch]?.show(In(what));
    }
    for (final (ticket, question, given) in asked) {
      unawaited(_answer(ticket, question, given));
    }
  }

  void _wakeAt(int? time) {
    if (time == _wakes) return;
    _timer?.cancel();
    _wakes = time;
    if (time == null) return;
    _timer = Timer(Duration(milliseconds: max(0, time - _now)), () {
      _wakes = null;
      _due = time;
      unawaited(_wake());
    });
  }

  Future<void> _answer(int ticket, int question, Uint8List given) async {
    final opened = _opened, said = Memory();
    var done = true;
    try {
      await _ask(_host, question, In(given), said);
    } on Exception {
      done = false;
    }
    if (opened == _opened) await _said(ticket, done ? said.written : null);
  }
}

typedef _Watch = ({int number, void Function(Out) write, void Function(In) show, void Function(Object) fail});
