import '../../remote/device_role.dart';
import '../../remote/protocol.dart';
import '../../l10n/app_localizations.dart';

const adoptCommand = 'session.adopt';

enum AdoptPlan { idle, busy, asking, gone }

AdoptPlan? parseAdoptPlan(Object? raw) => switch (raw) {
  'idle' => AdoptPlan.idle,
  'busy' => AdoptPlan.busy,
  'asking' => AdoptPlan.asking,
  'gone' => AdoptPlan.gone,
  _ => null,
};

enum AdoptStage {
  waiting,
  asking,
  stopping,
  open,
  failed,
  canceled,
  unknown;

  bool get isFinal =>
      this == open || this == failed || this == canceled || this == unknown;
}

AdoptStage parseAdoptStage(Object? raw) => switch (raw) {
  'waiting' => AdoptStage.waiting,
  'asking' => AdoptStage.asking,
  'stopping' => AdoptStage.stopping,
  'open' => AdoptStage.open,
  'failed' => AdoptStage.failed,
  'canceled' => AdoptStage.canceled,
  _ => AdoptStage.unknown,
};

bool canAdopt(DeviceRole role) => role.canChat;

JsonMap adoptListFields() => {'op': 'list'};

JsonMap adoptBody(JsonMap reply) {
  final data = reply['data'];
  return data is Map ? data.cast<String, Object?>() : reply;
}

JsonMap adoptStartFields(String terminalId) => {
  'op': 'start',
  'terminalId': terminalId,
};

JsonMap adoptConfirmFields(String terminalId, Object? stamp) => {
  'op': 'confirm',
  'terminalId': terminalId,
  'stamp': ?stamp,
};

JsonMap adoptCancelFields({String? flow, required String terminalId}) => {
  'op': 'cancel',
  if (flow != null) 'flow': flow else 'terminalId': terminalId,
};

JsonMap adoptWaitFields(String flow, {int ms = 8000}) => {
  'op': 'wait',
  'flow': flow,
  'ms': ms,
};

Set<String> parseExternalIds(JsonMap reply) {
  final raw = reply['external'];
  if (raw is! List) return const {};
  return {
    for (final id in raw)
      if (id is String && id.isNotEmpty) id,
  };
}

class AdoptOffer {
  const AdoptOffer({
    required this.plan,
    required this.terminalId,
    required this.title,
    this.stamp,
  });

  final AdoptPlan plan;
  final String terminalId;
  final String title;
  final Object? stamp;

  static AdoptOffer? parse(JsonMap reply, String fallbackId) {
    final plan = parseAdoptPlan(reply['plan']);
    if (plan == null) return null;
    final title = reply['title'];
    return AdoptOffer(
      plan: plan,
      terminalId: reply['terminalId'] is String
          ? reply['terminalId'] as String
          : fallbackId,
      title: title is String && title.isNotEmpty ? title : fallbackId,
      stamp: reply['stamp'],
    );
  }
}

class AdoptFlow {
  const AdoptFlow({
    required this.flow,
    required this.stage,
    this.reason,
    this.plan,
  });

  final String flow;
  final AdoptStage stage;
  final String? reason;
  final AdoptPlan? plan;

  static AdoptFlow? parse(JsonMap reply) {
    final flow = reply['flow'];
    if (flow is! String || flow.isEmpty) return null;
    final reason = reply['reason'];
    return AdoptFlow(
      flow: flow,
      stage: parseAdoptStage(reply['stage']),
      reason: reason is String ? reason : null,
      plan: parseAdoptPlan(reply['plan']),
    );
  }
}

String adoptPlanTitle(AppLocalizations l, AdoptPlan plan) => switch (plan) {
  AdoptPlan.idle => l.adoptTitleIdle,
  AdoptPlan.busy => l.adoptTitleBusy,
  AdoptPlan.asking => l.adoptTitleAsking,
  AdoptPlan.gone => l.adoptTitleGone,
};

String adoptPlanBody(AppLocalizations l, AdoptPlan plan) => switch (plan) {
  AdoptPlan.idle => l.adoptBodyIdle,
  AdoptPlan.busy => l.adoptBodyBusy,
  AdoptPlan.asking => l.adoptBodyAsking,
  AdoptPlan.gone => l.adoptBodyGone,
};

String adoptPlanConfirm(AppLocalizations l, AdoptPlan plan) => switch (plan) {
  AdoptPlan.idle => l.adoptConfirmIdle,
  AdoptPlan.busy => l.adoptConfirmBusy,
  AdoptPlan.asking => l.adoptConfirmAsking,
  AdoptPlan.gone => l.adoptConfirmGone,
};

String adoptStageText(AppLocalizations l, AdoptStage stage) => switch (stage) {
  AdoptStage.waiting => l.adoptStageWaiting,
  AdoptStage.asking => l.adoptStageAsking,
  AdoptStage.stopping => l.adoptStageStopping,
  AdoptStage.open => l.adoptStageOpen,
  AdoptStage.failed => l.adoptStageFailed,
  AdoptStage.canceled => l.adoptStageCanceled,
  AdoptStage.unknown => l.adoptStageFailed,
};

String adoptReasonText(AppLocalizations l, String? code) => switch (code) {
  'inPane' => l.adoptErrInPane,
  'notFound' || 'pid' || 'session' => l.adoptErrChanged,
  'provider' || 'noSession' || 'noCwd' || 'noPid' => l.adoptErrNoResume,
  'self' => l.adoptErrSelf,
  'unavailable' => l.adoptErrUnavailable,
  'newTurn' => l.adoptErrNewTurn,
  'timeout' => l.adoptErrTimeout,
  'stuck' => l.adoptErrStuck,
  'stopping' => l.adoptErrStopping,
  'denied' => l.errRoleDenied,
  'offline' => l.errOffline,
  _ => l.errInternal,
};
