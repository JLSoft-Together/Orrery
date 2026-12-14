import 'dart:async';

import 'package:flutter/material.dart';

import '../l10n/app_localizations.dart';
import '../security/app_lock.dart';
import '../ui/commands.dart';
import 'share_model.dart';
import 'share_page.dart';
import 'share_source.dart';

String shareIssueText(AppLocalizations l, ShareIssue issue) => switch (issue) {
  ShareIssue.empty => l.shareEmpty,
  ShareIssue.tooLarge => l.shareTooLarge,
  ShareIssue.unsupported => l.shareUnsupported,
};

class ShareHost extends StatefulWidget {
  const ShareHost({
    super.key,
    required this.navigatorKey,
    required this.child,
    this.source,
    this.lock,
  });

  final GlobalKey<NavigatorState> navigatorKey;
  final ShareSource? source;
  final AppLock? lock;
  final Widget child;

  @override
  State<ShareHost> createState() => _ShareHostState();
}

class _ShareHostState extends State<ShareHost> {
  StreamSubscription<ShareParse>? _sub;
  late final ShareSource _source = widget.source ?? ChannelShareSource();
  ShareParse? _held;

  @override
  void initState() {
    super.initState();
    _sub = _source.shares.listen(_onShare, onError: (Object _) {});
    widget.lock?.addListener(_onLockChanged);
  }

  @override
  void dispose() {
    _sub?.cancel();
    widget.lock?.removeListener(_onLockChanged);
    super.dispose();
  }

  bool get _shut {
    final lock = widget.lock;
    return lock != null && lock.enabled && (lock.locked || !lock.loaded);
  }

  void _onLockChanged() {
    if (_shut) return;
    final held = _held;
    if (held == null) return;
    _held = null;
    _show(held);
  }

  void _onShare(ShareParse parsed) {
    if (widget.lock?.expired ?? false) widget.lock?.lock();
    if (_shut) {
      _held = parsed;
      return;
    }
    _show(parsed);
  }

  void _show(ShareParse parsed, {int tries = 0}) {
    final nav = widget.navigatorKey.currentState;
    final context = nav?.overlay?.context;
    if (nav == null || context == null) {
      if (tries < 5) {
        WidgetsBinding.instance.addPostFrameCallback((_) {
          if (mounted) _show(parsed, tries: tries + 1);
        });
        WidgetsBinding.instance.ensureVisualUpdate();
      }
      return;
    }
    final content = parsed.content;
    if (content == null) {
      toast(
        context,
        shareIssueText(AppLocalizations.of(context), parsed.issue!),
      );
      return;
    }
    nav.push(
      MaterialPageRoute<void>(builder: (_) => SharePage(content: content)),
    );
  }

  @override
  Widget build(BuildContext context) => widget.child;
}
