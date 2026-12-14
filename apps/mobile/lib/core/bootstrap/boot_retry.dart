import 'dart:async';

typedef BootDelay = Future<void> Function(Duration gap);

Future<void> bootSleep(Duration gap) => Future<void>.delayed(gap);

Future<T?> openWithRetry<T extends Object>(
  Future<T> Function() open, {
  int tries = 2,
  Duration timeout = const Duration(seconds: 2),
  Duration gap = const Duration(milliseconds: 300),
  BootDelay delay = bootSleep,
  void Function(int attempt, Object error)? onError,
}) async {
  final total = tries < 1 ? 1 : tries;
  for (var attempt = 1; attempt <= total; attempt++) {
    try {
      return await open().timeout(timeout);
    } on Object catch (e) {
      onError?.call(attempt, e);
      if (attempt < total) await delay(gap);
    }
  }
  return null;
}

Future<bool> runCapped(
  Future<void> Function() step, {
  required Duration cap,
  void Function(Object error, StackTrace stack)? onError,
}) async {
  try {
    await step().timeout(cap);
    return true;
  } on Object catch (e, st) {
    onError?.call(e, st);
    return false;
  }
}
