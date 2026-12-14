import '../l10n/app_localizations.dart';
import '../remote/link_state.dart';
import 'widgets/common.dart';
import 'widgets/link_widgets.dart';

Duration? retryRemaining(Duration? retryIn, Duration elapsed) {
  if (retryIn == null) return null;
  final left = retryIn - elapsed;
  return left.isNegative || left == Duration.zero ? null : left;
}

String offlineDetail(
  AppLocalizations l, {
  required LinkState link,
  required DateTime? updatedAt,
  required DateTime now,
}) {
  final parts = <String>[];
  final reason = reasonText(l, link.reason);
  if (reason.isNotEmpty) parts.add(reason);
  final setAt = link.retrySetAt;
  final elapsed = setAt == null ? Duration.zero : now.difference(setAt);
  final left = retryRemaining(link.retryIn, elapsed);
  if (left != null) {
    parts.add(
      l.offlineRetryIn((left.inMilliseconds / 1000).ceil(), link.attempt),
    );
  } else if (link.retryIn != null && link.status != LinkStatus.ready) {
    parts.add(l.offlineReconnecting);
  }
  if (updatedAt != null) {
    parts.add(l.offlineDataAge(shortElapsed(l, now.difference(updatedAt))));
  }
  return parts.join('\n');
}
