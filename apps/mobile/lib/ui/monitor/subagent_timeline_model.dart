import '../model/workspace_model.dart';
import '../viewers/viewer_models.dart';
import 'monitor_model.dart';

const int timelineMaxBars = 60;
const int timelineMinBarMs = 1000;

class SubBar {
  const SubBar({
    required this.id,
    required this.label,
    required this.rail,
    required this.startMs,
    required this.endMs,
    required this.running,
    required this.depth,
  });

  final String id;
  final String label;
  final RailState rail;
  final int startMs;
  final int endMs;
  final bool running;
  final int depth;

  Duration get length => Duration(milliseconds: endMs - startMs);
}

class SubTimeline {
  const SubTimeline({
    required this.fromMs,
    required this.toMs,
    required this.bars,
  });

  final int fromMs;
  final int toMs;
  final List<SubBar> bars;

  int get running => bars.where((b) => b.running).length;

  double startFraction(SubBar b) =>
      (b.startMs - fromMs) / (toMs - fromMs).clamp(1, 1 << 60);

  double widthFraction(SubBar b) =>
      ((b.endMs - b.startMs) / (toMs - fromMs).clamp(1, 1 << 60)).clamp(
        0.0,
        1.0,
      );
}

int? _ms(Object? raw) =>
    raw is String ? DateTime.tryParse(raw)?.millisecondsSinceEpoch : null;

String _label(Map<String, dynamic> a) {
  final text = str(a['name']) ?? str(a['type']) ?? '';
  final runes = text.trim().runes.where((r) => r >= 0x20 && r != 0x7f);
  return String.fromCharCodes(runes.take(40));
}

SubTimeline? parseSubTimeline(
  Map<String, dynamic>? snapshot,
  String? terminalId,
  int nowMs,
) {
  if (snapshot == null || terminalId == null) return null;
  final mine = [
    for (final a in maps(snapshot['agents']))
      if (a['terminalId'] == terminalId) a,
  ];
  final byId = {for (final a in mine) str(a['id']) ?? '': a};
  int depthOf(Map<String, dynamic> a) {
    var depth = 0;
    var cur = a;
    final seen = <String>{};
    while (true) {
      final parent = str(cur['parentId']);
      if (parent == null || !seen.add(parent)) return depth;
      final next = byId[parent];
      if (next == null) return depth;
      if (next['role'] != 'main') depth++;
      cur = next;
    }
  }

  final bars = <SubBar>[];
  for (final a in mine) {
    if (a['role'] != 'subagent') continue;
    final id = str(a['id']);
    final start = _ms(a['startedAt']);
    if (id == null || start == null) continue;
    final status = str(a['status']);
    final completed = _ms(a['completedAt']);
    final running =
        (status == 'working' || status == 'waiting') && completed == null;
    final end = running ? nowMs : (completed ?? _ms(a['updatedAt']) ?? start);
    bars.add(
      SubBar(
        id: id,
        label: _label(a),
        rail: railOfStatus(status),
        startMs: start,
        endMs: end < start + timelineMinBarMs ? start + timelineMinBarMs : end,
        running: running,
        depth: depthOf(a),
      ),
    );
  }
  bars.sort((a, b) {
    final r = a.startMs.compareTo(b.startMs);
    return r != 0 ? r : a.id.compareTo(b.id);
  });
  final shown = bars.length > timelineMaxBars
      ? bars.sublist(bars.length - timelineMaxBars)
      : bars;
  if (shown.isEmpty) {
    return SubTimeline(fromMs: nowMs, toMs: nowMs, bars: const []);
  }
  final from = shown.map((b) => b.startMs).reduce((a, b) => a < b ? a : b);
  final to = shown.map((b) => b.endMs).reduce((a, b) => a > b ? a : b);
  return SubTimeline(
    fromMs: from,
    toMs: to < from + timelineMinBarMs ? from + timelineMinBarMs : to,
    bars: shown,
  );
}
