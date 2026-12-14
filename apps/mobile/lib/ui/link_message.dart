import '../l10n/app_localizations.dart';
import '../remote/link_state.dart';
import '../remote/protocol.dart';
import 'widgets/link_widgets.dart';

enum ConnFailureKind { phoneOffline, linkDown, unreachable, peerSilent }

class ConnFailure {
  const ConnFailure(this.kind, [this.reason = LinkReason.none]);

  final ConnFailureKind kind;
  final LinkReason reason;

  @override
  bool operator ==(Object other) =>
      other is ConnFailure && other.kind == kind && other.reason == reason;

  @override
  int get hashCode => Object.hash(kind, reason);
}

ConnFailure? connFailure(LinkState link, Object error) {
  if (error is! RemoteCommandException || error.code != 'offline') return null;
  if (link.status == LinkStatus.ready) {
    return const ConnFailure(ConnFailureKind.peerSilent);
  }
  if (link.reason == LinkReason.networkLost) {
    return const ConnFailure(ConnFailureKind.phoneOffline);
  }
  if (link.reason == LinkReason.none) {
    return const ConnFailure(ConnFailureKind.unreachable);
  }
  return ConnFailure(ConnFailureKind.linkDown, link.reason);
}

String? connFailureText(AppLocalizations l, String name, ConnFailure? f) {
  if (f == null) return null;
  return switch (f.kind) {
    ConnFailureKind.phoneOffline => l.connPhoneOffline(name),
    ConnFailureKind.peerSilent => l.connSilent(name),
    ConnFailureKind.unreachable => l.connUnreachable(name),
    ConnFailureKind.linkDown =>
      reasonText(l, f.reason).isEmpty
          ? l.connUnreachable(name)
          : l.connLinkDown(name, reasonText(l, f.reason)),
  };
}

bool connRetryable(ConnFailure? failure) =>
    failure != null && failure.kind != ConnFailureKind.peerSilent;
