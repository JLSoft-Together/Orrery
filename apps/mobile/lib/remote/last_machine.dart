import 'machines.dart';
import 'secure_kv.dart';

const String lastMachineKey = 'remote.last_machine';

abstract class LastMachineStore {
  Future<String?> read();

  Future<void> write(String id);
}

class KvLastMachineStore implements LastMachineStore {
  const KvLastMachineStore(this._kv);

  final SecureKv _kv;

  @override
  Future<String?> read() => _kv.read(lastMachineKey);

  @override
  Future<void> write(String id) => _kv.write(lastMachineKey, id);
}

class MemoryLastMachineStore implements LastMachineStore {
  MemoryLastMachineStore([this.value]);

  String? value;

  @override
  Future<String?> read() async => value;

  @override
  Future<void> write(String id) async => value = id;
}

String? launchMachineId(
  List<Machine> machines,
  String? last, {
  bool Function(String id)? chatReady,
}) {
  final usable = [
    for (final m in machines)
      if (!m.revoked) m,
  ];
  String? pick;
  if (last != null && usable.any((m) => m.id == last)) {
    pick = last;
  } else if (usable.length == 1) {
    pick = usable.first.id;
  }
  if (pick == null) return null;
  if (chatReady != null && !chatReady(pick)) return null;
  return pick;
}
