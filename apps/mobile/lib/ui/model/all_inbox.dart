import '../../remote/chat_protocol.dart';
import '../queue/queue_card.dart';
import '../queue/queue_model.dart';
import 'inbox_model.dart';
import 'workspace_model.dart';

const Set<String> waitingGroups = {
  'menu',
  'permission',
  'question',
  'clash',
  'error',
};

const int longTextChars = 140;

bool isLongText(String text) => text.length > longTextChars;

class MachineInbox {
  const MachineInbox({
    required this.id,
    required this.name,
    required this.model,
    required this.live,
  });

  final String id;
  final String name;
  final WorkspaceModel model;
  final bool live;
}

class AllInboxRow {
  const AllInboxRow({
    required this.machineId,
    required this.machineName,
    required this.row,
    required this.live,
  });

  final String machineId;
  final String machineName;
  final InboxRow row;
  final bool live;

  String get key => '$machineId|${row.pane.key}|${queueSignature(row.pane)}';

  bool get needsUser => waitingGroups.contains(row.group);

  List<RemoteMenuItem> get inlineChoices =>
      live && row.pane.isTerm && row.pane.rail == RailState.asked
      ? queueChoices(row.pane)
      : const [];
}

class AllInbox {
  const AllInbox(this.rows);

  static const AllInbox empty = AllInbox([]);

  final List<AllInboxRow> rows;

  int get waiting => rows.where((r) => r.needsUser).length;

  bool get isEmpty => rows.isEmpty;
}

AllInbox mergeInbox(
  List<MachineInbox> sources, {
  Set<String> hidden = const {},
}) {
  final entries = <(int, int, AllInboxRow)>[];
  for (var s = 0; s < sources.length; s++) {
    final source = sources[s];
    final rows = buildInboxRows(source.model);
    for (var i = 0; i < rows.length; i++) {
      final row = rows[i];
      if (row.group == 'done' && !source.model.inboxMode) continue;
      final item = AllInboxRow(
        machineId: source.id,
        machineName: source.name,
        row: row,
        live: source.live,
      );
      if (hidden.contains(item.key)) continue;
      entries.add((s, i, item));
    }
  }
  entries.sort((x, y) {
    final byGroup = inboxGroups
        .indexOf(x.$3.row.group)
        .compareTo(inboxGroups.indexOf(y.$3.row.group));
    if (byGroup != 0) return byGroup;
    final a = x.$3.row.since;
    final b = y.$3.row.since;
    if (a != null && b != null) {
      final byTime = a.compareTo(b);
      if (byTime != 0) return byTime;
    } else if (a != null) {
      return -1;
    } else if (b != null) {
      return 1;
    }
    final byMachine = x.$1.compareTo(y.$1);
    if (byMachine != 0) return byMachine;
    return x.$2.compareTo(y.$2);
  });
  return AllInbox([for (final e in entries) e.$3]);
}
