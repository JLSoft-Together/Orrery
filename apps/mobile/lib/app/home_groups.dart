import 'dart:convert';

import '../remote/machines.dart';

class MachineGroups {
  const MachineGroups(this.primary, this.duplicates);

  final List<Machine> primary;
  final List<Machine> duplicates;
}

String machineKeyOf(Machine m) => base64Url.encode(m.mkey);

bool _isBlankKey(Machine m) => m.mkey.every((b) => b == 0);

MachineGroups groupMachines(List<Machine> machines, Set<String> readyIds) {
  final parent = List<int>.generate(machines.length, (i) => i);
  int find(int i) {
    while (parent[i] != i) {
      parent[i] = parent[parent[i]];
      i = parent[i];
    }
    return i;
  }

  void union(int a, int b) {
    final ra = find(a);
    final rb = find(b);
    if (ra != rb) parent[rb] = ra;
  }

  final byId = <String, int>{};
  final byKey = <String, int>{};
  for (var i = 0; i < machines.length; i++) {
    final m = machines[i];
    final sameId = byId[m.id];
    if (sameId != null) union(sameId, i);
    byId[m.id] = i;
    if (_isBlankKey(m)) continue;
    final key = machineKeyOf(m);
    final sameKey = byKey[key];
    if (sameKey != null) union(sameKey, i);
    byKey[key] = i;
  }
  final groups = <int, List<Machine>>{};
  for (var i = 0; i < machines.length; i++) {
    groups.putIfAbsent(find(i), () => []).add(machines[i]);
  }
  final keep = <Machine>{};
  for (final group in groups.values) {
    final sorted = [...group]
      ..sort((a, b) {
        final ready =
            (readyIds.contains(b.id) ? 1 : 0) -
            (readyIds.contains(a.id) ? 1 : 0);
        if (ready != 0) return ready;
        final alive = (a.revoked ? 1 : 0) - (b.revoked ? 1 : 0);
        if (alive != 0) return alive;
        return b.pairedAt.compareTo(a.pairedAt);
      });
    keep.add(sorted.first);
  }
  return MachineGroups(
    [
      for (final m in machines)
        if (keep.contains(m)) m,
    ],
    [
      for (final m in machines)
        if (!keep.contains(m)) m,
    ]..sort((a, b) => b.pairedAt.compareTo(a.pairedAt)),
  );
}
