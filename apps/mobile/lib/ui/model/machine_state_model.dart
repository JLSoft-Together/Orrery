const int stateMaxProjects = 6;
const int stateNameMax = 80;
const int stateCountMax = 100000;
const int stateAgentsMax = 16;

final RegExp _handoffName = RegExp(r'^HANDOFF[A-Za-z0-9._-]{0,100}\.md$');
final RegExp _paneKey = RegExp(r'^[A-Za-z0-9._:@-]{1,128}$');

String _text(Object? raw, [int max = stateNameMax]) {
  if (raw is! String) return '';
  final text = String.fromCharCodes(
    raw.runes.map((r) => r < 0x20 || r == 0x7f ? 0x20 : r),
  ).trim();
  final runes = text.runes.toList();
  return runes.length <= max ? text : String.fromCharCodes(runes.take(max));
}

int? _count(Object? raw) {
  if (raw is! num || !raw.isFinite) return null;
  final value = raw.toInt();
  if (value < 0) return null;
  return value > stateCountMax ? stateCountMax : value;
}

class HandoffRef {
  const HandoffRef({required this.name, required this.atMs});

  final String name;
  final int atMs;

  DateTime get at => DateTime.fromMillisecondsSinceEpoch(atMs);

  static HandoffRef? parse(Object? raw) {
    if (raw is! Map) return null;
    final name = raw['name'];
    final at = raw['at'];
    if (name is! String || !_handoffName.hasMatch(name)) return null;
    if (at is! num || !at.isFinite || at <= 0) return null;
    return HandoffRef(name: name, atMs: at.toInt());
  }
}

class ProjectState {
  const ProjectState({
    required this.name,
    this.branch,
    this.ahead,
    this.behind,
    this.handoff,
    this.pipeline = 0,
    this.agents = const [],
  });

  final String name;
  final String? branch;
  final int? ahead;
  final int? behind;
  final HandoffRef? handoff;
  final int pipeline;
  final List<String> agents;

  bool get hasSync => ahead != null || behind != null;

  bool get canHandoff => handoff != null && agents.isNotEmpty;

  static ProjectState? parse(Object? raw) {
    if (raw is! Map) return null;
    final name = _text(raw['name']);
    if (name.isEmpty) return null;
    final branch = _text(raw['branch']);
    final agents = <String>[];
    final list = raw['agents'];
    if (list is List) {
      for (final item in list) {
        if (item is String &&
            _paneKey.hasMatch(item) &&
            !agents.contains(item)) {
          agents.add(item);
          if (agents.length == stateAgentsMax) break;
        }
      }
    }
    return ProjectState(
      name: name,
      branch: branch.isEmpty ? null : branch,
      ahead: _count(raw['ahead']),
      behind: _count(raw['behind']),
      handoff: HandoffRef.parse(raw['handoff']),
      pipeline: _count(raw['pipeline']) ?? 0,
      agents: agents,
    );
  }
}

class MachineState {
  const MachineState({
    required this.at,
    required this.panes,
    required this.projects,
  });

  final int at;
  final int panes;
  final List<ProjectState> projects;

  DateTime get atTime => DateTime.fromMillisecondsSinceEpoch(at * 1000);

  HandoffRef? get latestHandoff => newestHandoff(projects);

  static MachineState? parse(Object? raw) {
    if (raw is! Map) return null;
    final projects = <ProjectState>[];
    final list = raw['projects'];
    if (list is List) {
      for (final item in list) {
        final project = ProjectState.parse(item);
        if (project == null) continue;
        projects.add(project);
        if (projects.length == stateMaxProjects) break;
      }
    }
    return MachineState(
      at: raw['at'] is num && (raw['at'] as num).isFinite
          ? (raw['at'] as num).toInt()
          : 0,
      panes: _count(raw['panes']) ?? 0,
      projects: projects,
    );
  }

  static MachineState? fromReply(Map<String, dynamic> reply) =>
      parse(reply['data'] is Map ? reply['data'] : reply);
}

HandoffRef? newestHandoff(Iterable<ProjectState> projects) {
  HandoffRef? best;
  for (final project in projects) {
    final h = project.handoff;
    if (h != null && (best == null || h.atMs > best.atMs)) best = h;
  }
  return best;
}

String? roleOfHello(Map<String, dynamic>? hello) {
  final role = hello?['role'];
  return role is String ? role : null;
}

bool canHandoffRole(Map<String, dynamic>? hello) {
  final role = roleOfHello(hello);
  return role == null || role == 'full';
}

class HandoffTarget {
  const HandoffTarget({required this.paneKey, required this.title});

  final String paneKey;
  final String title;
}

List<HandoffTarget> handoffTargets(
  List<String> agents,
  Map<String, String> titles,
) => [
  for (final key in agents)
    HandoffTarget(
      paneKey: key,
      title: (titles[key] ?? '').isEmpty ? key : titles[key]!,
    ),
];
