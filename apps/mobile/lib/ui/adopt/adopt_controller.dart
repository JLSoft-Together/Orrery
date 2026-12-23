import 'dart:async';

import 'package:flutter/foundation.dart';

import '../../remote/protocol.dart';
import 'adopt_model.dart';

typedef AdoptCall = Future<JsonMap> Function(String type, JsonMap fields);

enum AdoptPhase { starting, ask, confirming, waiting, opened, failed, canceled }

class AdoptController extends ChangeNotifier {
  AdoptController({
    required this.invoke,
    required this.terminalId,
    required this.title,
    this.maxPollErrors = 2,
  });

  final AdoptCall invoke;
  final String terminalId;
  final String title;
  final int maxPollErrors;

  AdoptPhase phase = AdoptPhase.starting;
  AdoptOffer? offer;
  AdoptFlow? flow;
  String? error;
  bool _disposed = false;
  bool _cancelRequested = false;

  bool get finished =>
      phase == AdoptPhase.opened ||
      phase == AdoptPhase.failed ||
      phase == AdoptPhase.canceled;

  String get shownTitle => offer?.title ?? title;

  void _set(AdoptPhase next, {String? err}) {
    if (_disposed) return;
    phase = next;
    error = err;
    notifyListeners();
  }

  String _codeOf(Object e) => e is RemoteCommandException ? e.code : 'internal';

  Future<void> start() async {
    _set(AdoptPhase.starting);
    try {
      final reply = await invoke(adoptCommand, adoptStartFields(terminalId));
      if (reply['ok'] == false) {
        return _set(AdoptPhase.failed, err: _errOf(reply));
      }
      final parsed = AdoptOffer.parse(reply, terminalId);
      if (parsed == null) return _set(AdoptPhase.failed, err: 'internal');
      offer = parsed;
      _set(AdoptPhase.ask);
    } on Object catch (e) {
      _set(AdoptPhase.failed, err: _codeOf(e));
    }
  }

  String _errOf(JsonMap reply) {
    final e = reply['error'];
    return e is String ? e : 'internal';
  }

  Future<void> confirm() async {
    final current = offer;
    if (current == null || phase != AdoptPhase.ask) return;
    _set(AdoptPhase.confirming);
    try {
      final reply = await invoke(
        adoptCommand,
        adoptConfirmFields(current.terminalId, current.stamp),
      );
      if (reply['ok'] == false) {
        return _set(AdoptPhase.failed, err: _errOf(reply));
      }
      final parsed = AdoptFlow.parse(reply);
      if (parsed == null) return _set(AdoptPhase.failed, err: 'internal');
      flow = parsed;
      if (_settle(parsed)) return;
      _set(AdoptPhase.waiting);
      unawaited(_poll(parsed.flow));
    } on Object catch (e) {
      _set(AdoptPhase.failed, err: _codeOf(e));
    }
  }

  bool _settle(AdoptFlow f) {
    switch (f.stage) {
      case AdoptStage.open:
        _set(AdoptPhase.opened);
        return true;
      case AdoptStage.canceled:
        _set(AdoptPhase.canceled);
        return true;
      case AdoptStage.failed:
      case AdoptStage.unknown:
        _set(AdoptPhase.failed, err: f.reason ?? 'internal');
        return true;
      default:
        return false;
    }
  }

  Future<void> _poll(String id) async {
    var errors = 0;
    while (!_disposed && phase == AdoptPhase.waiting) {
      try {
        final reply = await invoke(adoptCommand, adoptWaitFields(id));
        errors = 0;
        if (_disposed || phase != AdoptPhase.waiting) return;
        if (reply['ok'] == false) {
          return _set(AdoptPhase.failed, err: _errOf(reply));
        }
        final next = AdoptFlow.parse(reply);
        if (next == null) return _set(AdoptPhase.failed, err: 'internal');
        flow = next;
        if (_settle(next)) return;
        notifyListeners();
      } on Object catch (e) {
        final code = _codeOf(e);
        errors++;
        if (code != 'timeout' || errors > maxPollErrors) {
          return _set(AdoptPhase.failed, err: code);
        }
      }
    }
  }

  Future<void> cancel() async {
    if (phase == AdoptPhase.ask) {
      return _set(AdoptPhase.canceled);
    }
    if (phase != AdoptPhase.waiting || _cancelRequested) return;
    _cancelRequested = true;
    final f = flow;
    try {
      final reply = await invoke(
        adoptCommand,
        adoptCancelFields(flow: f?.flow, terminalId: terminalId),
      );
      if (reply['ok'] == false) {
        _cancelRequested = false;
        error = _errOf(reply);
        notifyListeners();
        return;
      }
      final parsed = AdoptFlow.parse(reply);
      if (parsed != null) flow = parsed;
      if (phase == AdoptPhase.waiting) _set(AdoptPhase.canceled);
    } on Object catch (e) {
      _cancelRequested = false;
      error = _codeOf(e);
      notifyListeners();
    }
  }

  @override
  void dispose() {
    _disposed = true;
    super.dispose();
  }
}
