import 'dart:convert';

import 'package:flutter_test/flutter_test.dart';
import 'package:orrery_remote/ui/testdev/test_dev_model.dart';

void main() {
  final raw = {
    'adb': true,
    'full': true,
    'devices': [
      {'id': 'R58M', 'name': 'Pixel 7', 'state': 'ready', 'ready': true},
      {
        'id': 'emulator-5554',
        'name': 'API 34',
        'state': 'unauthorized',
        'ready': false,
        'emulator': true,
      },
      {'name': 'no id'},
    ],
    'apps': [
      {
        'session': 's-flutter',
        'pkg': 'com.ex.game',
        'name': 'Game',
        'install': false,
      },
      {
        'session': 's-new',
        'pkg': 'com.ex.app',
        'name': 'App',
        'variant': 'debug',
        'install': true,
        'size': 9,
        'cwd': '/w/app',
      },
    ],
  };

  test('parses devices, apps and picks an installable default', () {
    final view = TestDevView.parse(raw);
    expect(view.adb, isTrue);
    expect(view.full, isTrue);
    expect(view.devices.map((d) => d.id), ['R58M', 'emulator-5554']);
    expect(view.devices[1].emulator, isTrue);
    expect(view.defaultApp?.session, 's-new');
    expect(view.appFor('s-flutter')?.pkg, 'com.ex.game');
    expect(view.appFor('gone')?.session, 's-new');
    expect(view.apps[1].label, 'App, com.ex.app (debug)');
    expect(TestDevView.parse(null).devices, isEmpty);
  });

  test('controls lock without full role, unready device or a build', () {
    final view = TestDevView.parse(raw);
    final ready = view.devices[0];
    final flutter = view.appFor('s-flutter');
    final apk = view.appFor('s-new');
    bool on(
      TestAction a, {
      bool full = true,
      TestApp? app,
      bool busy = false,
    }) => actionEnabled(a, full: full, device: ready, app: app, busy: busy);
    for (final a in TestAction.values) {
      expect(on(a, app: apk), isTrue, reason: a.wire);
      expect(on(a, app: apk, full: false), isFalse, reason: a.wire);
      expect(on(a, app: apk, busy: true), isFalse, reason: a.wire);
      expect(
        actionEnabled(
          a,
          full: true,
          device: view.devices[1],
          app: apk,
          busy: false,
        ),
        isFalse,
      );
    }
    expect(on(TestAction.install, app: flutter), isFalse);
    expect(on(TestAction.reinstall, app: flutter), isFalse);
    expect(on(TestAction.launch, app: flutter), isTrue);
    expect(on(TestAction.clear, app: flutter), isTrue);
    expect(on(TestAction.shot), isTrue);
    expect(on(TestAction.launch), isFalse);
  });

  test('only clear and reinstall need device auth', () {
    expect(TestAction.values.where((a) => a.dangerous), [
      TestAction.clear,
      TestAction.reinstall,
    ]);
  });

  test('fields never carry a path', () {
    final view = TestDevView.parse(raw);
    final d = view.devices[0];
    expect(actionFields(TestAction.shot, d, view.defaultApp), {
      'device': 'R58M',
    });
    expect(actionFields(TestAction.install, d, view.defaultApp), {
      'device': 'R58M',
      'action': 'install',
      'session': 's-new',
    });
  });

  test('shot accepts only a bounded jpeg', () {
    final now = DateTime(2026, 12, 15, 9);
    final jpeg = base64Encode([0xFF, 0xD8, 0xFF, 0xE0, 1, 2]);
    final shot = TestShot.parse({'jpeg': jpeg, 'w': 576, 'h': 1280}, now);
    expect(shot?.width, 576);
    expect(shot?.at, now);
    expect(
      TestShot.parse({
        'jpeg': base64Encode([1, 2, 3]),
        'w': 1,
        'h': 1,
      }, now),
      isNull,
    );
    expect(TestShot.parse({'jpeg': '!!', 'w': 1, 'h': 1}, now), isNull);
    expect(TestShot.parse({'jpeg': jpeg, 'w': 0, 'h': 1}, now), isNull);
    expect(
      TestShot.parse({'jpeg': 'A' * (maxShotBytes * 2), 'w': 1, 'h': 1}, now),
      isNull,
    );
    expect(TestShot.parse('x', now), isNull);
  });

  test('error codes map to known messages', () {
    expect(testErrorOf('not-connected'), TestError.notConnected);
    expect(testErrorOf('offline'), TestError.notConnected);
    expect(testErrorOf('signature'), TestError.signature);
    expect(testErrorOf('secure'), TestError.secure);
    expect(testErrorOf('weird'), TestError.other);
  });
}
