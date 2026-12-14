import 'machines.dart';

Set<String> liveMachineIds({
  required List<Machine> machines,
  required String? active,
  required Set<String> open,
}) {
  final wanted = <String>{?active, ...open};
  return {
    for (final m in machines)
      if (!m.revoked && wanted.contains(m.id)) m.id,
  };
}

class LiveDiff {
  const LiveDiff({required this.connect, required this.disconnect});

  final Set<String> connect;
  final Set<String> disconnect;

  bool get isEmpty => connect.isEmpty && disconnect.isEmpty;
}

LiveDiff diffLive(Set<String> current, Set<String> next) => LiveDiff(
  connect: next.difference(current),
  disconnect: current.difference(next),
);
