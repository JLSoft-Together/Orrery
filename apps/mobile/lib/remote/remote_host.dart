import 'dart:async';
import 'dart:io';

import 'cache.dart';
import 'connection.dart';
import 'live_set.dart';
import 'machines.dart';
import 'pairing.dart';
import 'pty_stream.dart';
import 'store.dart';

class MachineBundle {
  MachineBundle(this.connection, this.store, this.pty);

  final MachineConnection connection;
  final MachineStore store;
  final PtyStreams pty;
}

class RemoteHost {
  RemoteHost({
    required this.deps,
    required this.cacheDirectory,
    required this.deviceName,
  }) : cache = MachineCache(cacheDirectory);

  final ConnectionDeps deps;
  final Directory cacheDirectory;
  final String deviceName;
  final MachineCache cache;
  final Map<String, MachineBundle> _bundles = {};
  final StreamController<MachineConnection> _created =
      StreamController.broadcast();
  bool _foreground = true;
  bool _locked = false;
  Set<String> _live = {};
  Future<void> _lockOp = Future.value();
  Future<void> _liveOp = Future.value();
  final Set<String> _peeking = {};

  bool get locked => _locked;

  Set<String> get live => Set.unmodifiable(_live);

  MachineRepository get machines => deps.machines;

  Stream<MachineConnection> get connectionCreated => _created.stream;

  List<MachineConnection> get connections => [
    for (final bundle in _bundles.values) bundle.connection,
  ];

  Future<List<Machine>> init() => machines.load();

  MachineBundle bundle(String machineId) {
    final existing = _bundles[machineId];
    if (existing != null) return existing;
    final connection = MachineConnection(machineId: machineId, deps: deps);
    final pty = PtyStreams(connection);
    final store = MachineStore(
      machineId: machineId,
      commander: (type, [fields]) {
        final session = connection.session;
        if (session == null) {
          return Future.error(StateError('offline'));
        }
        return session.request(type, fields);
      },
      cache: cache,
      tailsSource: () => pty.tails,
    );
    connection.events.listen(store.handleEvent);
    connection.states.listen(store.onLink);
    final created = MachineBundle(connection, store, pty);
    _bundles[machineId] = created;
    if (!_created.isClosed) _created.add(connection);
    return created;
  }

  Future<void> start(String machineId) async {
    final entry = bundle(machineId);
    await entry.store.restoreFromCache();
    _live.add(machineId);
    if (_foreground && !_locked) await entry.connection.connect();
  }

  Future<void> startAll({Set<String>? live}) async {
    final first = machines.all.where((m) => !m.revoked).firstOrNull;
    final wanted = live ?? {?first?.id};
    for (final machine in machines.all) {
      if (machine.revoked) continue;
      if (wanted.contains(machine.id)) {
        await start(machine.id);
      } else {
        await bundle(machine.id).store.restoreFromCache();
      }
    }
  }

  Future<void> setLive(Set<String> next) {
    final job = _liveOp.then((_) => _applyLive(next));
    _liveOp = job.then<void>((_) {}, onError: (_) {});
    return job;
  }

  Future<void> _applyLive(Set<String> next) async {
    final diff = diffLive(_live, next);
    if (diff.isEmpty) return;
    _live = {...next};
    for (final id in diff.disconnect) {
      final entry = _bundles[id];
      if (entry == null || _peeking.contains(id)) continue;
      await entry.pty.suspendAll();
      await entry.connection.disconnect();
    }
    if (!_foreground || _locked) return;
    for (final id in diff.connect) {
      if (!_live.contains(id)) continue;
      final entry = bundle(id);
      await entry.connection.connect();
      await entry.pty.resumeAll();
    }
  }

  Future<void> peek(
    String machineId, {
    Duration timeout = const Duration(seconds: 12),
    Future<void> Function()? onFresh,
  }) async {
    if (_live.contains(machineId) || _peeking.contains(machineId)) return;
    if (!_foreground || _locked) return;
    final entry = bundle(machineId);
    _peeking.add(machineId);
    try {
      await entry.connection.connect();
      bool fresh() => !entry.store.view.stale && !entry.store.view.fromCache;
      if (!fresh()) {
        await entry.store.changes.firstWhere((_) => fresh()).timeout(timeout);
      }
      await onFresh?.call();
    } on Object {
      return;
    } finally {
      _peeking.remove(machineId);
      if (!_live.contains(machineId) && _bundles[machineId] == entry) {
        await entry.pty.suspendAll();
        await entry.connection.disconnect();
      }
    }
  }

  Future<Machine> pairWithQr(
    String qrText, {
    PairRouteListener? onRoute,
  }) async {
    final pairing = Pairing(
      crypto: deps.crypto,
      connector: deps.connector,
      keys: deps.keys,
      machines: machines,
      deviceName: deviceName,
      discovery: deps.discovery,
      config: deps.config,
    );
    final machine = await pairing.pair(qrText, onRoute: onRoute);
    await start(machine.id);
    return machine;
  }

  Future<void> forget(String machineId) async {
    _live.remove(machineId);
    final entry = _bundles.remove(machineId);
    if (entry != null) {
      final session = entry.connection.session;
      if (session != null && !session.isClosed) {
        await session
            .request('push.unregister')
            .then<void>((_) {}, onError: (Object _) {});
      }
      await entry.pty.dispose();
      await entry.connection.dispose();
      await entry.store.dispose();
    }
    await machines.remove(machineId);
    await cache.delete(machineId);
  }

  Future<void> setForeground(bool foreground) async {
    if (_foreground == foreground) return;
    _foreground = foreground;
    if (_locked) return;
    for (final id in _live.toList()) {
      final entry = _bundles[id];
      if (entry == null) continue;
      if (foreground) {
        await entry.connection.goForeground();
        await entry.pty.resumeAll();
      } else {
        await entry.pty.suspendAll();
        entry.connection.goBackground();
      }
    }
  }

  Future<void> setLocked(bool locked) {
    if (_locked == locked) return _lockOp;
    _locked = locked;
    return _lockOp = _lockOp.then((_) => _applyLock(locked));
  }

  Future<void> _applyLock(bool locked) async {
    for (final id in _live.toList()) {
      final entry = _bundles[id];
      if (entry == null) continue;
      if (locked != _locked) return;
      if (locked) {
        await entry.connection.disconnect();
        await entry.pty.suspendAll();
      } else if (_foreground) {
        await entry.connection.connect();
        await entry.pty.resumeAll();
      }
    }
  }

  Future<void> dispose() async {
    for (final entry in _bundles.values) {
      await entry.pty.dispose();
      await entry.connection.dispose();
      await entry.store.dispose();
    }
    _bundles.clear();
    await _created.close();
  }
}
