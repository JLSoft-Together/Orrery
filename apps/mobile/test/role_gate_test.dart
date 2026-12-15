import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:orrery_remote/l10n/app_localizations.dart';
import 'package:orrery_remote/media/image_upload.dart';
import 'package:orrery_remote/remote/clip_sync.dart';
import 'package:orrery_remote/remote/protocol.dart';
import 'package:orrery_remote/remote/store.dart';
import 'package:orrery_remote/ui/clip/clip_ui.dart';
import 'package:orrery_remote/ui/commands.dart';
import 'package:orrery_remote/ui/viewers/async_panel.dart';
import 'package:orrery_remote/ui/viewers/viewer_api.dart';

import 'support/ui_fakes.dart';

Future<void> settle(WidgetTester tester) async {
  for (var i = 0; i < 4; i++) {
    await tester.pump(const Duration(milliseconds: 150));
  }
}

Harness build(String role) => Harness(
  api: FakeMachineApi(),
  viewState: MachineView(
    hello: {
      'caps': ['clip'],
      'role': role,
    },
  ),
  linkState: linkReady,
);

void main() {
  final en = lookupAppLocalizations(const Locale('en'));
  const denied = RemoteCommandException('denied', 'role');

  group('shared role error', () {
    test('errorText maps detail role to the role message', () {
      expect(errorText(en, denied), en.errRoleDenied);
      expect(
        errorText(en, const RemoteCommandException('denied')),
        en.errDenied,
      );
    });

    test('viewerErrorText maps both failure shapes', () {
      expect(viewerErrorText(en, denied), en.errRoleDenied);
      expect(
        viewerErrorText(en, const ViewerFailure('denied', 'role')),
        en.errRoleDenied,
      );
      expect(viewerErrorText(en, const ViewerFailure('denied')), en.errDenied);
    });

    test('pushClip reports role denial', () async {
      expect(
        await pushClip((t, [f]) => Future.error(denied), 'x'),
        ClipPushResult.role,
      );
    });

    test('putImage reports role denial', () async {
      Future<ViewerReply> call(
        String t, [
        Map<String, dynamic>? f,
        Duration? d,
      ]) => Future.error(denied);
      await expectLater(
        putImage(call, '/r', Uint8List.fromList([1, 2, 3])),
        throwsA(
          isA<PutFailure>().having((e) => e.error, 'error', PutError.role),
        ),
      );
    });
  });

  group('ClipTile by role', () {
    Widget tile() => const Scaffold(
      body: ClipTile(machineId: 'm1', read: _clip),
    );

    testWidgets('view role is blocked before any command', (tester) async {
      final h = build('view');
      await h.pump(tester, tile());
      await tester.tap(find.byKey(const ValueKey('clip-send')));
      await settle(tester);
      expect(h.api.commands, isEmpty);
      expect(find.text(en.roleNeedFull), findsOneWidget);
    });

    testWidgets('chat role is blocked before any command', (tester) async {
      final h = build('chat');
      await h.pump(tester, tile());
      await tester.tap(find.byKey(const ValueKey('clip-send')));
      await settle(tester);
      expect(h.api.commands, isEmpty);
    });

    testWidgets('full role sends', (tester) async {
      final h = build('full');
      await h.pump(tester, tile());
      await tester.tap(find.byKey(const ValueKey('clip-send')));
      await settle(tester);
      expect(h.api.commands.single.$1, 'clip.push');
    });
  });
}

Future<String?> _clip() async => 'abc';
