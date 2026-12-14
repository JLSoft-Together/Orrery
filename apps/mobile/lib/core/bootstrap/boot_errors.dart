import 'dart:ui';

import 'package:flutter/foundation.dart';
import 'package:flutter/widgets.dart';

enum BootErrorSource { flutter, platform, boot }

abstract interface class BootErrorSink {
  void record(
    Object error,
    StackTrace? stack, {
    required bool fatal,
    required BootErrorSource source,
  });
}

bool isGpuOrSilentError(Object error) =>
    error is PictureRasterizationException ||
    error.toString().contains('Failed to submit image decoding command buffer');

class BootErrorRouter {
  BootErrorRouter({
    List<BootErrorSink> sinks = const [],
    this.nonFatal = isGpuOrSilentError,
    this.presentInDebug = kDebugMode,
  }) : _sinks = List.of(sinks);

  final List<BootErrorSink> _sinks;
  final bool Function(Object error) nonFatal;
  final bool presentInDebug;
  bool _dispatching = false;

  void addSink(BootErrorSink sink) => _sinks.add(sink);

  void onFlutterError(FlutterErrorDetails details) {
    if (presentInDebug) FlutterError.presentError(details);
    final fatal = !details.silent && !nonFatal(details.exception);
    dispatch(
      details.exception,
      details.stack,
      fatal: fatal,
      source: BootErrorSource.flutter,
    );
  }

  bool onPlatformError(Object error, StackTrace stack) {
    if (presentInDebug) debugPrint('[boot] uncaught: $error\n$stack');
    dispatch(
      error,
      stack,
      fatal: !nonFatal(error),
      source: BootErrorSource.platform,
    );
    return true;
  }

  void dispatch(
    Object error,
    StackTrace? stack, {
    required bool fatal,
    required BootErrorSource source,
  }) {
    if (_dispatching) return;
    _dispatching = true;
    try {
      for (final sink in List.of(_sinks)) {
        try {
          sink.record(error, stack, fatal: fatal, source: source);
        } on Object catch (e) {
          debugPrint('[boot] error sink threw: $e');
        }
      }
    } finally {
      _dispatching = false;
    }
  }
}

class CallbackErrorSink implements BootErrorSink {
  const CallbackErrorSink(this._record);

  final void Function(
    Object error,
    StackTrace? stack,
    bool fatal,
    BootErrorSource source,
  )
  _record;

  @override
  void record(
    Object error,
    StackTrace? stack, {
    required bool fatal,
    required BootErrorSource source,
  }) => _record(error, stack, fatal, source);
}

class ErrorHooksHandle {
  ErrorHooksHandle._(this._flutter, this._platform, this._widget);

  final FlutterExceptionHandler? _flutter;
  final ErrorCallback? _platform;
  final ErrorWidgetBuilder _widget;

  void restore() {
    FlutterError.onError = _flutter;
    PlatformDispatcher.instance.onError = _platform;
    ErrorWidget.builder = _widget;
  }
}

Widget quietErrorWidget(FlutterErrorDetails details) =>
    const ColoredBox(color: Color(0x00000000));

ErrorHooksHandle installErrorHooks(
  BootErrorRouter router, {
  ErrorWidgetBuilder releaseErrorWidget = quietErrorWidget,
  bool keepDebugErrorWidget = kDebugMode,
}) {
  final handle = ErrorHooksHandle._(
    FlutterError.onError,
    PlatformDispatcher.instance.onError,
    ErrorWidget.builder,
  );
  FlutterError.onError = router.onFlutterError;
  PlatformDispatcher.instance.onError = router.onPlatformError;
  if (!keepDebugErrorWidget) ErrorWidget.builder = releaseErrorWidget;
  return handle;
}
