const int pipelineMaxProjects = 6;
const int pipelineMaxPipelines = 6;
const int pipelineMaxPhases = 60;
const int pipelineMaxWps = 40;
const int pipelineTextMax = 200;

final RegExp _paneKey = RegExp(r'^[A-Za-z0-9._:@-]{1,128}$');
final RegExp _wpNumber = RegExp(r'^[0-9A-Za-z]{1,40}$');

enum PipelineColumn { waiting, running, todo, done }

enum PhaseState { todo, running, done, failed }

enum ReasonKind { gate, failed, stopped, agent, partial, blocked }

enum CardType { phase, wp }

String _text(Object? raw, int max) {
  if (raw is! String) return '';
  final text = String.fromCharCodes(
    raw.runes.map((r) => r < 0x20 || r == 0x7f ? 0x20 : r),
  ).trim();
  final runes = text.runes.toList();
  return runes.length <= max ? text : String.fromCharCodes(runes.take(max));
}

int _count(Object? raw) {
  if (raw is! num || !raw.isFinite || raw < 0) return 0;
  return raw > 1000000 ? 1000000 : raw.toInt();
}

String? _pane(Object? raw) =>
    raw is String && _paneKey.hasMatch(raw) ? raw : null;

class PipelinePhase {
  const PipelinePhase({required this.id, required this.state, this.note});

  final String id;
  final PhaseState state;
  final String? note;

  static PipelinePhase? parse(Object? raw) {
    if (raw is! Map) return null;
    final id = _text(raw['id'], 40);
    if (id.isEmpty) return null;
    final note = _text(raw['note'], pipelineTextMax);
    return PipelinePhase(
      id: id,
      state: switch (raw['status']) {
        'running' => PhaseState.running,
        'done' => PhaseState.done,
        'failed' => PhaseState.failed,
        _ => PhaseState.todo,
      },
      note: note.isEmpty ? null : note,
    );
  }
}

class PipelineInfo {
  const PipelineInfo({
    required this.id,
    required this.kind,
    required this.status,
    required this.phases,
    this.gate,
    this.gateNote,
  });

  final String id;
  final String kind;
  final String status;
  final List<PipelinePhase> phases;
  final String? gate;
  final String? gateNote;

  int get done => phases.where((p) => p.state == PhaseState.done).length;

  static PipelineInfo? parse(Object? raw) {
    if (raw is! Map) return null;
    final phases = <PipelinePhase>[];
    final list = raw['phases'];
    if (list is List) {
      for (final item in list) {
        final p = PipelinePhase.parse(item);
        if (p == null) continue;
        phases.add(p);
        if (phases.length == pipelineMaxPhases) break;
      }
    }
    if (phases.isEmpty) return null;
    final status = raw['status'];
    final waiting = raw['waiting'];
    return PipelineInfo(
      id: _text(raw['id'], 40),
      kind: _text(raw['kind'], 60),
      status:
          status is String &&
              const ['running', 'waiting', 'done', 'stopped'].contains(status)
          ? status
          : 'running',
      phases: phases,
      gate: waiting is Map ? _text(waiting['gate'], 60) : null,
      gateNote: waiting is Map ? _text(waiting['note'], pipelineTextMax) : null,
    );
  }
}

class WpDiff {
  const WpDiff({
    required this.files,
    required this.added,
    required this.removed,
    required this.ahead,
    required this.merged,
  });

  final int files;
  final int added;
  final int removed;
  final int ahead;
  final bool merged;

  bool get mergeable => !merged && (ahead > 0 || files > 0);

  static WpDiff? parse(Object? raw) {
    if (raw is! Map) return null;
    return WpDiff(
      files: _count(raw['files']),
      added: _count(raw['added']),
      removed: _count(raw['removed']),
      ahead: _count(raw['ahead']),
      merged: raw['merged'] == true,
    );
  }
}

class WpInfo {
  const WpInfo({
    required this.n,
    this.report,
    this.pane,
    this.waiting = false,
    this.diff,
  });

  final String n;
  final String? report;
  final String? pane;
  final bool waiting;
  final WpDiff? diff;

  static WpInfo? parse(Object? raw) {
    if (raw is! Map) return null;
    final n = raw['n'];
    if (n is! String || !_wpNumber.hasMatch(n)) return null;
    final report = raw['report'];
    return WpInfo(
      n: n,
      report:
          report is String &&
              const ['DONE', 'PARTIAL', 'BLOCKED'].contains(report)
          ? report
          : null,
      pane: _pane(raw['pane']),
      waiting: raw['waiting'] == true,
      diff: WpDiff.parse(raw['diff']),
    );
  }
}

class PipelineProject {
  const PipelineProject({
    required this.name,
    required this.pipelines,
    required this.wps,
    this.pane,
  });

  final String name;
  final String? pane;
  final List<PipelineInfo> pipelines;
  final List<WpInfo> wps;

  static PipelineProject? parse(Object? raw) {
    if (raw is! Map) return null;
    final name = _text(raw['name'], 80);
    if (name.isEmpty) return null;
    final pipelines = <PipelineInfo>[];
    final pl = raw['pipelines'];
    if (pl is List) {
      for (final item in pl) {
        final p = PipelineInfo.parse(item);
        if (p == null) continue;
        pipelines.add(p);
        if (pipelines.length == pipelineMaxPipelines) break;
      }
    }
    final wps = <WpInfo>[];
    final wl = raw['wps'];
    if (wl is List) {
      for (final item in wl) {
        final w = WpInfo.parse(item);
        if (w == null || wps.any((x) => x.n == w.n)) continue;
        wps.add(w);
        if (wps.length == pipelineMaxWps) break;
      }
    }
    if (pipelines.isEmpty && wps.isEmpty) return null;
    return PipelineProject(
      name: name,
      pane: _pane(raw['pane']),
      pipelines: pipelines,
      wps: wps,
    );
  }
}

class PipelineData {
  const PipelineData({required this.projects});

  final List<PipelineProject> projects;

  static PipelineData? parse(Object? raw) {
    if (raw is! Map) return null;
    final projects = <PipelineProject>[];
    final list = raw['projects'];
    if (list is List) {
      for (final item in list) {
        final p = PipelineProject.parse(item);
        if (p == null) continue;
        projects.add(p);
        if (projects.length == pipelineMaxProjects) break;
      }
    }
    return PipelineData(projects: projects);
  }

  static PipelineData? fromReply(Map<String, dynamic> reply) =>
      parse(reply['data'] is Map ? reply['data'] : reply);

  List<PipelineCard> get cards => buildCards(projects);

  int get done =>
      projects.fold(0, (n, p) => n + p.pipelines.fold(0, (m, x) => m + x.done));

  int get total => projects.fold(
    0,
    (n, p) => n + p.pipelines.fold(0, (m, x) => m + x.phases.length),
  );
}

class PipelineCard {
  const PipelineCard({
    required this.id,
    required this.project,
    required this.type,
    required this.label,
    required this.column,
    this.reason,
    this.reasonNote,
    this.pane,
    this.note,
    this.diff,
    this.mergeN,
    this.mergePane,
  });

  final String id;
  final String project;
  final CardType type;
  final String label;
  final PipelineColumn column;
  final ReasonKind? reason;
  final String? reasonNote;
  final String? pane;
  final String? note;
  final WpDiff? diff;
  final String? mergeN;
  final String? mergePane;

  bool get canMerge => mergeN != null && mergePane != null;
}

List<PipelineCard> buildCards(List<PipelineProject> projects) {
  final cards = <PipelineCard>[];
  for (final p in projects) {
    for (final pl in p.pipelines) {
      cards.addAll(_phaseCards(p, pl));
    }
    cards.addAll(_wpCards(p));
  }
  int rank(PipelineCard c) => switch (c.reason) {
    ReasonKind.failed => 0,
    ReasonKind.gate => 1,
    _ => 2,
  };
  final ordered = [
    for (final col in PipelineColumn.values)
      ...(cards.where((c) => c.column == col).toList()..sort((a, b) {
        final r = col == PipelineColumn.waiting
            ? rank(a).compareTo(rank(b))
            : 0;
        if (r != 0) return r;
        final byProject = a.project.compareTo(b.project);
        return byProject != 0 ? byProject : a.id.compareTo(b.id);
      })),
  ];
  return ordered;
}

List<PipelineCard> _phaseCards(PipelineProject p, PipelineInfo pl) {
  final first = pl.phases.where((x) => x.state != PhaseState.done).firstOrNull;
  final gate = pl.status == 'waiting' ? pl : null;
  return [
    for (final ph in pl.phases)
      () {
        final id = '${p.name}#${pl.id}#${ph.id}';
        PipelineCard card(
          PipelineColumn col, {
          ReasonKind? reason,
          String? reasonNote,
          bool pane = false,
        }) => PipelineCard(
          id: id,
          project: p.name,
          type: CardType.phase,
          label: ph.id,
          column: col,
          reason: reason,
          reasonNote: reasonNote,
          note: ph.note,
          pane: pane ? p.pane : null,
        );
        if (ph.state == PhaseState.done) return card(PipelineColumn.done);
        if (ph.state == PhaseState.failed) {
          return card(
            PipelineColumn.waiting,
            reason: ReasonKind.failed,
            reasonNote: ph.note ?? '',
          );
        }
        final current = identical(ph, first);
        if (gate != null && current) {
          return card(
            PipelineColumn.waiting,
            reason: ReasonKind.gate,
            reasonNote: [
              if ((gate.gate ?? '').isNotEmpty) gate.gate!,
              if ((gate.gateNote ?? '').isNotEmpty) gate.gateNote!,
            ].join(': '),
            pane: true,
          );
        }
        if (pl.status == 'stopped' && current) {
          return card(
            PipelineColumn.waiting,
            reason: ReasonKind.stopped,
            pane: true,
          );
        }
        if (ph.state == PhaseState.running) {
          return card(PipelineColumn.running, pane: true);
        }
        return card(PipelineColumn.todo);
      }(),
  ];
}

List<PipelineCard> _wpCards(PipelineProject p) {
  return [
    for (final w in p.wps)
      () {
        final d = w.diff;
        final mergeable = d != null && d.mergeable;
        PipelineCard card(
          PipelineColumn col, {
          ReasonKind? reason,
          bool merge = false,
        }) => PipelineCard(
          id: '${p.name}@wp${w.n}',
          project: p.name,
          type: CardType.wp,
          label: 'WP-${w.n}',
          column: col,
          reason: reason,
          pane: w.pane,
          diff: d,
          mergeN: merge ? w.n : null,
          mergePane: merge ? (p.pane ?? w.pane) : null,
        );
        if ((d?.merged ?? false) || w.report == 'DONE') {
          return card(PipelineColumn.done, merge: mergeable);
        }
        if (w.report == 'PARTIAL' || w.report == 'BLOCKED') {
          return card(
            PipelineColumn.waiting,
            reason: w.report == 'PARTIAL'
                ? ReasonKind.partial
                : ReasonKind.blocked,
            merge: mergeable && w.report == 'PARTIAL',
          );
        }
        if (w.pane != null && w.waiting) {
          return card(PipelineColumn.waiting, reason: ReasonKind.agent);
        }
        if (w.pane != null) return card(PipelineColumn.running);
        return card(PipelineColumn.todo);
      }(),
  ];
}
