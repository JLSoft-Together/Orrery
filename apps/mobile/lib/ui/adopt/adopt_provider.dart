import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../remote/link_state.dart';
import '../../remote/providers.dart';
import '../../remote/role_provider.dart';
import '../ui_providers.dart';
import 'adopt_model.dart';

String terminalSignature(Map<String, dynamic>? snapshot) {
  final raw = snapshot?['terminals'];
  if (raw is! List) return '';
  final parts = <String>[];
  for (final t in raw) {
    if (t is Map && t['id'] is String) {
      parts.add('${t['id']}:${t['status']}');
    }
  }
  return parts.join(',');
}

class ExternalIdsNotifier extends Notifier<Set<String>> {
  ExternalIdsNotifier(this.machineId);

  final String machineId;
  bool _busy = false;
  bool _dirty = false;
  bool _gone = false;

  @override
  Set<String> build() {
    final role = ref.watch(machineRoleProvider(machineId));
    final ready = ref.watch(
      linkProvider(machineId).select((s) => s.status == LinkStatus.ready),
    );
    ref.listen(
      machineViewProvider(
        machineId,
      ).select((v) => terminalSignature(v.snapshot)),
      (_, _) => refresh(),
    );
    ref.onDispose(() => _gone = true);
    if (canAdopt(role) && ready) scheduleMicrotask(refresh);
    return const {};
  }

  Future<void> refresh() async {
    if (_gone) return;
    if (_busy) {
      _dirty = true;
      return;
    }
    if (!canAdopt(ref.read(machineRoleProvider(machineId)))) return;
    _busy = true;
    try {
      do {
        _dirty = false;
        final api = ref.read(machineApiProvider(machineId));
        final reply = adoptBody(await api.command(adoptCommand, adoptListFields()));
        if (_gone) return;
        if (reply['ok'] == false) continue;
        final ids = parseExternalIds(reply);
        if (!_same(ids, state)) state = ids;
      } while (_dirty && !_gone);
    } on Object {
      return;
    } finally {
      _busy = false;
    }
  }

  bool _same(Set<String> a, Set<String> b) =>
      a.length == b.length && a.containsAll(b);
}

final externalIdsProvider =
    NotifierProvider.family<ExternalIdsNotifier, Set<String>, String>(
      ExternalIdsNotifier.new,
    );
