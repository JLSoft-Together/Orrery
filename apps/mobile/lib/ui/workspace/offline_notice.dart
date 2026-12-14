import 'dart:async';

import 'package:clock/clock.dart' as pkg;
import 'package:flutter/material.dart';

import '../../remote/link_state.dart';
import '../kit/kit.dart';
import '../offline_text.dart';
import '../widgets/common.dart';

class OfflineNotice extends StatefulWidget {
  const OfflineNotice({
    super.key,
    required this.link,
    required this.updatedAt,
    required this.onRetry,
  });

  final LinkState link;
  final DateTime? updatedAt;
  final VoidCallback onRetry;

  @override
  State<OfflineNotice> createState() => _OfflineNoticeState();
}

class _OfflineNoticeState extends State<OfflineNotice> {
  Timer? _timer;

  bool get _visible =>
      widget.link.status != LinkStatus.ready && !widget.link.isTerminal;

  @override
  void initState() {
    super.initState();
    _sync();
  }

  @override
  void didUpdateWidget(OfflineNotice old) {
    super.didUpdateWidget(old);
    _sync();
  }

  void _sync() {
    if (_visible && _timer == null) {
      _timer = Timer.periodic(const Duration(seconds: 1), (_) {
        if (mounted) setState(() {});
      });
    } else if (!_visible) {
      _timer?.cancel();
      _timer = null;
    }
  }

  @override
  void dispose() {
    _timer?.cancel();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final at = widget.updatedAt;
    final now = pkg.clock.now();
    final detail = offlineDetail(l, link: widget.link, updatedAt: at, now: now);
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: 16),
      child: ConnectionBanner(
        link: widget.link,
        title: at == null ? l.offlineNoData : l.offlineBanner(clock(at)),
        detail: detail.isEmpty ? null : detail,
        retryLabel: l.retry,
        onRetry: widget.onRetry,
      ),
    );
  }
}
