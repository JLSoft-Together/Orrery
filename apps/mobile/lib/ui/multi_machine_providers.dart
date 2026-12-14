import 'dart:async';
import 'dart:convert';
import 'dart:io';

import 'package:flutter/foundation.dart' show mapEquals;
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:path_provider/path_provider.dart';

import '../app/home_groups.dart';
import '../app/machine_labels.dart';
import '../push/push_providers.dart';
import '../push/waiting_record.dart';
import '../remote/link_state.dart';
import '../remote/live_set.dart';
import '../remote/machines.dart';
import '../remote/providers.dart';
import 'model/all_inbox.dart';
import 'model/machine_switch_model.dart';
import 'ui_providers.dart';

class OpenMachines extends Notifier<Map<String, int>> {
  @override
  Map<String, int> build() => const {};

  void enter(String id) {
    if (!ref.mounted) return;
    state = {...state, id: (state[id] ?? 0) + 1};
  }

  void leave(String id) {
    if (!ref.mounted) return;
    final count = (state[id] ?? 0) - 1;
    final next = {...state};
    if (count <= 0) {
      next.remove(id);
    } else {
      next[id] = count;
    }
    state = next;
  }
}

final openMachinesProvider = NotifierProvider<OpenMachines, Map<String, int>>(
  OpenMachines.new,
);

final liveSyncProvider = Provider<void>((ref) {
  final machines = ref.watch(machinesProvider);
  final active = ref.watch(activeMachineProvider);
  final open = ref.watch(openMachinesProvider).keys.toSet();
  final ids = liveMachineIds(machines: machines, active: active, open: open);
  unawaited(ref.read(remoteHostProvider).setLive(ids));
});

final machineLabelsProvider = Provider<Map<String, String>>((ref) {
  final machines = ref.watch(machinesProvider);
  final os = <String, String?>{
    for (final m in machines)
      m.id: ref.watch(
        machineViewProvider(m.id).select((v) => osOfHello(v.hello)),
      ),
  };
  return machineLabels(machines, osOf: (id) => os[id]);
});

abstract class LastTabsStore {
  Future<LastTabs> load();

  Future<void> save(LastTabs tabs);
}

class FileLastTabsStore implements LastTabsStore {
  FileLastTabsStore([this._dir]);

  final Directory? _dir;

  Future<File> _file() async {
    final dir = _dir ?? await getApplicationSupportDirectory();
    return File('${dir.path}${Platform.pathSeparator}last_tabs_v1.json');
  }

  @override
  Future<LastTabs> load() async {
    try {
      final file = await _file();
      if (!await file.exists()) return const LastTabs();
      return LastTabs.fromJson(jsonDecode(await file.readAsString()));
    } on Object {
      return const LastTabs();
    }
  }

  @override
  Future<void> save(LastTabs tabs) async {
    try {
      final file = await _file();
      await file.writeAsString(jsonEncode(tabs.toJson()));
    } on Object {
      return;
    }
  }
}

final lastTabsStoreProvider = Provider<LastTabsStore>(
  (ref) => FileLastTabsStore(),
);

class LastTabsNotifier extends Notifier<LastTabs> {
  bool _touched = false;

  @override
  LastTabs build() {
    unawaited(
      ref.read(lastTabsStoreProvider).load().then((loaded) {
        if (!_touched && ref.mounted) state = loaded;
      }),
    );
    return const LastTabs();
  }

  void remember(String machineId, String tabKey) {
    final next = state.remember(machineId, tabKey);
    if (identical(next, state)) return;
    _touched = true;
    state = next;
    unawaited(ref.read(lastTabsStoreProvider).save(next));
  }
}

final lastTabsProvider = NotifierProvider<LastTabsNotifier, LastTabs>(
  LastTabsNotifier.new,
);

class AnsweredKeys extends Notifier<Set<String>> {
  @override
  Set<String> build() => const {};

  void add(String key) {
    if (!ref.mounted) return;
    state = {...state, key};
  }
}

final answeredProvider = NotifierProvider<AnsweredKeys, Set<String>>(
  AnsweredKeys.new,
);

List<Machine> switchableMachines(
  List<Machine> machines,
  Set<String> readyIds,
) => [
  for (final m in groupMachines(machines, readyIds).primary)
    if (!m.revoked) m,
];

class PushedWaitingNotifier extends Notifier<Map<String, PushedWaiting>> {
  @override
  Map<String, PushedWaiting> build() {
    final service = ref.read(pushServiceProvider);
    if (service == null) return const {};
    final sub = service.waitingChanges.listen((_) => unawaited(reload()));
    ref.onDispose(sub.cancel);
    unawaited(reload());
    return const {};
  }

  Future<void> reload() async {
    final service = ref.read(pushServiceProvider);
    if (service == null) return;
    final next = await readPushedWaiting(service.kv);
    if (!ref.mounted || mapEquals(next, state)) return;
    state = next;
  }
}

final pushedWaitingProvider =
    NotifierProvider<PushedWaitingNotifier, Map<String, PushedWaiting>>(
      PushedWaitingNotifier.new,
    );

final pushWaitingOverrideProvider = Provider.family<int?, String>((ref, id) {
  final pushed = ref.watch(pushedWaitingProvider.select((m) => m[id]));
  if (pushed == null) return null;
  final live =
      ref.watch(linkProvider(id).select((s) => s.status)) == LinkStatus.ready &&
      !ref.watch(machineViewProvider(id).select((v) => v.stale));
  final at = ref.watch(machineViewProvider(id).select((v) => v.updatedAt));
  final cached = waitingOf(ref.watch(workspaceModelProvider(id)));
  final value = effectiveWaiting(
    cached: cached,
    cachedAt: at,
    pushed: pushed,
    live: live,
  );
  return live || value == cached ? null : value;
});

final machineWaitingProvider = Provider.family<int, String>(
  (ref, id) =>
      ref.watch(pushWaitingOverrideProvider(id)) ??
      waitingOf(ref.watch(workspaceModelProvider(id))),
);

final switchRowsProvider = Provider.family<List<SwitchRow>, String>((
  ref,
  current,
) {
  final machines = ref.watch(machinesProvider);
  final labels = ref.watch(machineLabelsProvider);
  final ready = <String>{
    for (final m in machines)
      if (ref.watch(linkProvider(m.id).select((s) => s.status)) ==
          LinkStatus.ready)
        m.id,
  };
  return [
    for (final m in switchableMachines(machines, ready))
      SwitchRow(
        id: m.id,
        label: labels[m.id] ?? m.displayName,
        link: ref.watch(linkProvider(m.id)),
        waiting: ref.watch(machineWaitingProvider(m.id)),
        current: m.id == current,
      ),
  ];
});

final allWaitingProvider = Provider<int>((ref) {
  final machines = ref.watch(machinesProvider);
  final inbox = ref.watch(allInboxProvider);
  final ready = <String>{
    for (final m in machines)
      if (ref.watch(linkProvider(m.id).select((s) => s.status)) ==
          LinkStatus.ready)
        m.id,
  };
  var total = 0;
  for (final m in switchableMachines(machines, ready)) {
    final override = ref.watch(pushWaitingOverrideProvider(m.id));
    total +=
        override ??
        inbox.rows.where((r) => r.machineId == m.id && r.needsUser).length;
  }
  return total;
});

final allInboxProvider = Provider<AllInbox>((ref) {
  final machines = ref.watch(machinesProvider);
  final labels = ref.watch(machineLabelsProvider);
  final hidden = ref.watch(answeredProvider);
  final ready = <String>{
    for (final m in machines)
      if (ref.watch(linkProvider(m.id).select((s) => s.status)) ==
          LinkStatus.ready)
        m.id,
  };
  final sources = [
    for (final m in switchableMachines(machines, ready))
      MachineInbox(
        id: m.id,
        name: labels[m.id] ?? m.displayName,
        model: ref.watch(workspaceModelProvider(m.id)),
        live:
            ready.contains(m.id) &&
            !ref.watch(machineViewProvider(m.id).select((v) => v.stale)),
      ),
  ];
  return mergeInbox(sources, hidden: hidden);
});
