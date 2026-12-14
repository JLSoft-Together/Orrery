import 'dart:async';

import 'package:flutter/services.dart';

import 'share_model.dart';

const String shareChannelName = 'dev.ccm.orrery.remote/share';

abstract class ShareSource {
  Stream<ShareParse> get shares;
}

class NoShareSource implements ShareSource {
  const NoShareSource();

  @override
  Stream<ShareParse> get shares => const Stream.empty();
}

class ChannelShareSource implements ShareSource {
  ChannelShareSource({MethodChannel? channel})
    : _channel = channel ?? const MethodChannel(shareChannelName);

  final MethodChannel _channel;
  late final StreamController<ShareParse> _controller =
      StreamController<ShareParse>.broadcast(onListen: _start);
  bool _started = false;

  @override
  Stream<ShareParse> get shares => _controller.stream;

  ShareParse? _decode(Object? raw) {
    if (raw is! Map) return null;
    return classifyShare(raw);
  }

  Future<void> _start() async {
    if (_started) return;
    _started = true;
    _channel.setMethodCallHandler((call) async {
      if (call.method != 'share') return null;
      final parsed = _decode(call.arguments);
      if (parsed != null) _controller.add(parsed);
      return null;
    });
    try {
      final pending = _decode(await _channel.invokeMethod<Object?>('ready'));
      if (pending != null) _controller.add(pending);
    } on PlatformException {
      return;
    } on MissingPluginException {
      return;
    }
  }
}
