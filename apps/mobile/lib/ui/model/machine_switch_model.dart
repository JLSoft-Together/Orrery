import '../../remote/link_state.dart';
import 'workspace_model.dart';

const int lastTabsVersion = 1;

class LastTabs {
  const LastTabs([this._byMachine = const {}]);

  final Map<String, String> _byMachine;

  String? of(String machineId) => _byMachine[machineId];

  LastTabs remember(String machineId, String tabKey) =>
      _byMachine[machineId] == tabKey
      ? this
      : LastTabs({..._byMachine, machineId: tabKey});

  LastTabs forget(String machineId) {
    if (!_byMachine.containsKey(machineId)) return this;
    return LastTabs({..._byMachine}..remove(machineId));
  }

  Map<String, Object?> toJson() => {'v': lastTabsVersion, 'tabs': _byMachine};

  static LastTabs fromJson(Object? raw) {
    if (raw is! Map || raw['v'] != lastTabsVersion) return const LastTabs();
    final tabs = raw['tabs'];
    if (tabs is! Map) return const LastTabs();
    return LastTabs({
      for (final e in tabs.entries)
        if (e.key is String && e.value is String)
          e.key as String: e.value as String,
    });
  }

  TabInfo? resolve(String machineId, List<TabInfo> tabs) {
    final key = _byMachine[machineId];
    if (key == null) return null;
    for (final tab in tabs) {
      if (tab.key == key) return tab;
    }
    return null;
  }
}

class SwitchRow {
  const SwitchRow({
    required this.id,
    required this.label,
    required this.link,
    required this.waiting,
    required this.current,
  });

  final String id;
  final String label;
  final LinkState link;
  final int waiting;
  final bool current;

  LinkStatus get status => link.status;
}

int waitingOf(WorkspaceModel model) =>
    model.panes.where((p) => p.needsUser).length;

int othersWaiting(List<SwitchRow> rows) =>
    rows.where((r) => !r.current).fold(0, (sum, r) => sum + r.waiting);

String? nextMachineId(List<String> ids, String current, int step) {
  final at = ids.indexOf(current);
  if (at < 0 || step == 0) return null;
  final next = at + step;
  if (next < 0 || next >= ids.length) return null;
  return ids[next];
}
