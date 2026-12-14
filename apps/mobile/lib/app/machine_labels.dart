import '../remote/machines.dart';

String pairedDateText(int pairedAtSeconds) {
  final d = DateTime.fromMillisecondsSinceEpoch(pairedAtSeconds * 1000);
  String two(int v) => v.toString().padLeft(2, '0');
  return '${two(d.day)}/${two(d.month)}/${d.year}';
}

String? osOfHello(Map<String, dynamic>? hello) {
  for (final key in const ['os', 'platform']) {
    final value = hello?[key];
    if (value is String && value.trim().isNotEmpty) return value.trim();
  }
  return null;
}

Map<String, String> machineLabels(
  List<Machine> machines, {
  String? Function(String id)? osOf,
}) {
  final byName = <String, List<Machine>>{};
  for (final m in machines) {
    byName.putIfAbsent(m.displayName, () => []).add(m);
  }
  final out = <String, String>{};
  for (final entry in byName.entries) {
    final group = entry.value;
    if (group.length == 1) {
      out[group.first.id] = entry.key;
      continue;
    }
    final osCount = <String, int>{};
    for (final m in group) {
      final os = osOf?.call(m.id);
      if (os != null) osCount[os] = (osCount[os] ?? 0) + 1;
    }
    for (final m in group) {
      final os = osOf?.call(m.id);
      final suffix = os != null && osCount[os] == 1
          ? os
          : pairedDateText(m.pairedAt);
      out[m.id] = '${entry.key} ($suffix)';
    }
  }
  return out;
}
