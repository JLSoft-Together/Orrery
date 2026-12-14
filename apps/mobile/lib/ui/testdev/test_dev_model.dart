import 'dart:convert';
import 'dart:typed_data';

import '../viewers/viewer_models.dart';

const String testDevCap = 'qadev';
const int maxShotBytes = 400 * 1024;

enum TestAction {
  install('install'),
  launch('launch'),
  shot('shot'),
  clear('clear'),
  reinstall('reinstall');

  const TestAction(this.wire);

  final String wire;

  bool get dangerous => this == clear || this == reinstall;

  bool get needsApk => this == install || this == reinstall;

  bool get needsApp => this != shot;
}

class TestDevice {
  const TestDevice({
    required this.id,
    required this.name,
    required this.state,
    required this.ready,
    required this.emulator,
  });

  final String id;
  final String name;
  final String state;
  final bool ready;
  final bool emulator;

  static List<TestDevice> parseAll(Object? raw) => [
    for (final m in maps(raw))
      if (str(m['id']) != null)
        TestDevice(
          id: m['id'] as String,
          name: str(m['name']) ?? m['id'] as String,
          state: str(m['state']) ?? 'offline',
          ready: m['ready'] == true,
          emulator: m['emulator'] == true,
        ),
  ];
}

class TestApp {
  const TestApp({
    required this.session,
    required this.pkg,
    required this.name,
    required this.variant,
    required this.install,
    required this.cwd,
    this.size,
  });

  final String session;
  final String pkg;
  final String name;
  final String variant;
  final bool install;
  final String cwd;
  final int? size;

  String get label {
    final head = name.isEmpty ? pkg : '$name, $pkg';
    return variant.isEmpty ? head : '$head ($variant)';
  }

  static List<TestApp> parseAll(Object? raw) => [
    for (final m in maps(raw))
      if (str(m['session']) != null && str(m['pkg']) != null)
        TestApp(
          session: m['session'] as String,
          pkg: m['pkg'] as String,
          name: str(m['name']) ?? '',
          variant: str(m['variant']) ?? '',
          install: m['install'] == true,
          cwd: str(m['cwd']) ?? '',
          size: m['size'] is int ? m['size'] as int : null,
        ),
  ];
}

class TestDevView {
  const TestDevView({
    required this.adb,
    required this.full,
    required this.devices,
    required this.apps,
  });

  final bool adb;
  final bool full;
  final List<TestDevice> devices;
  final List<TestApp> apps;

  static TestDevView parse(Object? raw) {
    final m = raw is Map
        ? raw.cast<String, dynamic>()
        : const <String, dynamic>{};
    return TestDevView(
      adb: m['adb'] == true,
      full: m['full'] == true,
      devices: TestDevice.parseAll(m['devices']),
      apps: TestApp.parseAll(m['apps']),
    );
  }

  TestApp? appFor(String? session) {
    for (final a in apps) {
      if (a.session == session) return a;
    }
    return defaultApp;
  }

  TestApp? get defaultApp {
    for (final a in apps) {
      if (a.install) return a;
    }
    return apps.isEmpty ? null : apps.first;
  }
}

bool actionEnabled(
  TestAction action, {
  required bool full,
  required TestDevice device,
  required TestApp? app,
  required bool busy,
}) {
  if (!full || !device.ready || busy) return false;
  if (!action.needsApp) return true;
  if (app == null) return false;
  return !action.needsApk || app.install;
}

Map<String, Object?> actionFields(
  TestAction action,
  TestDevice device,
  TestApp? app,
) => action == TestAction.shot
    ? {'device': device.id}
    : {'device': device.id, 'action': action.wire, 'session': app?.session};

class TestShot {
  const TestShot({
    required this.bytes,
    required this.width,
    required this.height,
    required this.at,
  });

  final Uint8List bytes;
  final int width;
  final int height;
  final DateTime at;

  static TestShot? parse(Object? raw, DateTime now) {
    if (raw is! Map) return null;
    final b64 = raw['jpeg'];
    final w = raw['w'];
    final h = raw['h'];
    if (b64 is! String || w is! int || h is! int || w <= 0 || h <= 0) {
      return null;
    }
    if (b64.length > maxShotBytes * 4 ~/ 3 + 4) return null;
    final Uint8List bytes;
    try {
      bytes = base64Decode(b64);
    } on FormatException {
      return null;
    }
    if (bytes.length < 3 || bytes[0] != 0xFF || bytes[1] != 0xD8) return null;
    return TestShot(bytes: bytes, width: w, height: h, at: now);
  }
}

enum TestError {
  notConnected,
  noApk,
  noLauncher,
  launch,
  secure,
  capture,
  signature,
  storage,
  downgrade,
  unauthorized,
  adb,
  other,
}

TestError testErrorOf(String code) => switch (code) {
  'not-connected' || 'offline' => TestError.notConnected,
  'no-apk' => TestError.noApk,
  'no-launcher' => TestError.noLauncher,
  'launch-failed' => TestError.launch,
  'secure' => TestError.secure,
  'capture-failed' => TestError.capture,
  'signature' => TestError.signature,
  'storage' => TestError.storage,
  'downgrade' => TestError.downgrade,
  'unauthorized' => TestError.unauthorized,
  'adb-missing' => TestError.adb,
  _ => TestError.other,
};
