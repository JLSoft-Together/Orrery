import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:orrery_remote/l10n/app_localizations.dart';
import 'package:orrery_remote/remote/device_role.dart';
import 'package:orrery_remote/remote/protocol.dart';
import 'package:orrery_remote/ui/adopt/adopt_controller.dart';
import 'package:orrery_remote/ui/adopt/adopt_model.dart';
import 'package:orrery_remote/ui/monitor/monitor_page.dart';

import 'support/ui_fakes.dart';
import 'support/wp31_scenario.dart';

Harness harness(String role, FakeMachineApi api) => Harness(
  api: api,
  viewState: view(
    ws: scenarioWorkspace(),
    snapshot: scenarioSnapshot(),
    hello: {'role': role},
  ),
  linkState: linkReady,
);

FakeMachineApi apiWith(List<String> external) => FakeMachineApi()
  ..responder = (type, fields) {
    if (type == 'session.adopt' && fields?['op'] == 'list') {
      return {'ok': true, 'external': external};
    }
    return {'ok': true};
  };

void main() {
  test('the remote envelope is unwrapped before parsing', () {
    final list = adoptBody({
      're': 'c1',
      'ok': true,
      'data': {
        'ok': true,
        'external': ['t1'],
      },
    });
    expect(parseExternalIds(list), {'t1'});
    final failed = adoptBody({
      're': 'c2',
      'ok': true,
      'data': {'ok': false, 'error': 'self'},
    });
    expect(failed['ok'], false);
    expect(parseExternalIds(adoptBody({'ok': true, 'external': ['x']})), {'x'});
  });

  final en = lookupAppLocalizations(const Locale('en'));
  final vi = lookupAppLocalizations(const Locale('vi'));

  group('model', () {
    test('button visible only for chat and full', () {
      expect(canAdopt(DeviceRole.view), isFalse);
      expect(canAdopt(DeviceRole.chat), isTrue);
      expect(canAdopt(DeviceRole.full), isTrue);
    });

    test('request payloads', () {
      expect(adoptListFields(), {'op': 'list'});
      expect(adoptStartFields('t1'), {'op': 'start', 'terminalId': 't1'});
      expect(adoptConfirmFields('t1', 123), {
        'op': 'confirm',
        'terminalId': 't1',
        'stamp': 123,
      });
      expect(adoptConfirmFields('t1', null), {
        'op': 'confirm',
        'terminalId': 't1',
      });
      expect(adoptCancelFields(flow: 'f1', terminalId: 't1'), {
        'op': 'cancel',
        'flow': 'f1',
      });
      expect(adoptCancelFields(terminalId: 't1'), {
        'op': 'cancel',
        'terminalId': 't1',
      });
      expect(adoptWaitFields('f1', ms: 5000), {
        'op': 'wait',
        'flow': 'f1',
        'ms': 5000,
      });
    });

    test('parse external ids, plan and stage', () {
      expect(
        parseExternalIds({
          'ok': true,
          'external': ['a', '', 3, 'b'],
        }),
        {'a', 'b'},
      );
      expect(parseExternalIds({'ok': true}), isEmpty);
      expect(parseAdoptPlan('asking'), AdoptPlan.asking);
      expect(parseAdoptPlan('x'), isNull);
      expect(parseAdoptStage('stopping'), AdoptStage.stopping);
      expect(parseAdoptStage('zzz'), AdoptStage.unknown);
      expect(AdoptStage.open.isFinal, isTrue);
      expect(AdoptStage.waiting.isFinal, isFalse);
      final offer = AdoptOffer.parse({
        'plan': 'busy',
        'terminalId': 't1',
        'title': 'Fix',
        'stamp': 'S',
      }, 'fallback');
      expect(offer?.plan, AdoptPlan.busy);
      expect(offer?.stamp, 'S');
      expect(AdoptOffer.parse({'plan': 'nope'}, 't'), isNull);
    });

    test('plan to text mapping differs per plan in en and vi', () {
      for (final l in [en, vi]) {
        final titles = {for (final p in AdoptPlan.values) adoptPlanTitle(l, p)};
        final bodies = {for (final p in AdoptPlan.values) adoptPlanBody(l, p)};
        expect(bodies.length, 4);
        expect(titles.length, greaterThanOrEqualTo(3));
      }
      expect(adoptPlanBody(en, AdoptPlan.idle), contains('close the agent'));
      expect(adoptPlanBody(en, AdoptPlan.busy), contains('waits until'));
      expect(adoptPlanBody(en, AdoptPlan.asking), contains('Answer in the'));
      expect(adoptPlanBody(en, AdoptPlan.gone), contains('directly'));
      expect(adoptPlanBody(vi, AdoptPlan.idle), contains('đóng agent'));
    });

    test('reason text', () {
      expect(adoptReasonText(en, 'inPane'), en.adoptErrInPane);
      expect(adoptReasonText(en, 'newTurn'), en.adoptErrNewTurn);
      expect(adoptReasonText(en, 'stuck'), en.adoptErrStuck);
      expect(adoptReasonText(en, 'denied'), en.errRoleDenied);
      expect(adoptReasonText(en, null), en.errInternal);
    });
  });

  group('controller', () {
    JsonMap ask(String plan) => {
      'ok': true,
      'plan': plan,
      'terminalId': 't1',
      'title': 'Fix',
      'stamp': 77,
    };

    test('start, confirm with stamp, wait until open', () async {
      final sent = <JsonMap>[];
      final stages = ['waiting', 'stopping', 'open'];
      final c = AdoptController(
        terminalId: 't1',
        title: 'T',
        invoke: (type, fields) async {
          sent.add(fields);
          switch (fields['op']) {
            case 'start':
              return ask('idle');
            case 'confirm':
              return {'ok': true, 'flow': 'f1', 'stage': 'waiting'};
            default:
              return {'ok': true, 'flow': 'f1', 'stage': stages.removeAt(0)};
          }
        },
      );
      await c.start();
      expect(c.phase, AdoptPhase.ask);
      expect(c.offer?.plan, AdoptPlan.idle);
      await c.confirm();
      await pumpEventQueue();
      expect(c.phase, AdoptPhase.opened);
      expect(sent[0], {'op': 'start', 'terminalId': 't1'});
      expect(sent[1], {'op': 'confirm', 'terminalId': 't1', 'stamp': 77});
      expect(sent[2]['op'], 'wait');
      expect(sent[2]['flow'], 'f1');
      c.dispose();
    });

    test('gone plan opens at once', () async {
      final c = AdoptController(
        terminalId: 't1',
        title: 'T',
        invoke: (type, fields) async => fields['op'] == 'start'
            ? ask('gone')
            : {'ok': true, 'flow': 'f1', 'stage': 'open'},
      );
      await c.start();
      await c.confirm();
      expect(c.phase, AdoptPhase.opened);
      c.dispose();
    });

    test('refusal on start and failed flow show reasons', () async {
      final refused = AdoptController(
        terminalId: 't1',
        title: 'T',
        invoke: (type, fields) async => {'ok': false, 'error': 'inPane'},
      );
      await refused.start();
      expect(refused.phase, AdoptPhase.failed);
      expect(refused.error, 'inPane');
      refused.dispose();

      final failed = AdoptController(
        terminalId: 't1',
        title: 'T',
        invoke: (type, fields) async => fields['op'] == 'start'
            ? ask('idle')
            : {
                'ok': true,
                'flow': 'f1',
                'stage': 'failed',
                'reason': 'newTurn',
              },
      );
      await failed.start();
      await failed.confirm();
      expect(failed.phase, AdoptPhase.failed);
      expect(failed.error, 'newTurn');
      failed.dispose();
    });

    test('cancel while waiting sends op cancel with flow id', () async {
      final sent = <JsonMap>[];
      final hold = Completer<JsonMap>();
      final c = AdoptController(
        terminalId: 't1',
        title: 'T',
        invoke: (type, fields) {
          sent.add(fields);
          switch (fields['op']) {
            case 'start':
              return Future.value(ask('busy'));
            case 'confirm':
              return Future.value({
                'ok': true,
                'flow': 'f9',
                'stage': 'waiting',
              });
            case 'wait':
              return hold.future;
            default:
              return Future.value({
                'ok': true,
                'flow': 'f9',
                'stage': 'canceled',
              });
          }
        },
      );
      await c.start();
      await c.confirm();
      expect(c.phase, AdoptPhase.waiting);
      await c.cancel();
      expect(c.phase, AdoptPhase.canceled);
      expect(sent.last, {'op': 'cancel', 'flow': 'f9'});
      hold.complete({'ok': true, 'flow': 'f9', 'stage': 'waiting'});
      await pumpEventQueue();
      expect(c.phase, AdoptPhase.canceled);
      c.dispose();
    });

    test('cancel refused once stopping keeps waiting', () async {
      final hold = Completer<JsonMap>();
      final c = AdoptController(
        terminalId: 't1',
        title: 'T',
        invoke: (type, fields) {
          switch (fields['op']) {
            case 'start':
              return Future.value(ask('idle'));
            case 'confirm':
              return Future.value({
                'ok': true,
                'flow': 'f1',
                'stage': 'stopping',
              });
            case 'wait':
              return hold.future;
            default:
              return Future.value({'ok': false, 'error': 'stopping'});
          }
        },
      );
      await c.start();
      await c.confirm();
      await c.cancel();
      expect(c.phase, AdoptPhase.waiting);
      expect(c.error, 'stopping');
      c.dispose();
    });
  });

  group('monitor ui by role', () {
    Future<void> open(WidgetTester tester, String role) async {
      final api = apiWith(['t-c']);
      final h = harness(role, api);
      await h.pump(tester, MonitorPage(machineId: 'm1', onOpen: (_) {}));
      await tester.pump(const Duration(milliseconds: 200));
      await tester.pump();
    }

    for (final role in ['chat', 'full']) {
      testWidgets('$role sees tag and button', (tester) async {
        await open(tester, role);
        expect(find.byKey(const ValueKey('adopt-tag')), findsOneWidget);
        expect(
          find.byKey(const ValueKey('adopt-btn-t-c')),
          findsOneWidget,
        );
      });
    }

    testWidgets('view sees nothing and never lists', (tester) async {
      final api = apiWith(['t-c']);
      final h = harness('view', api);
      await h.pump(tester, MonitorPage(machineId: 'm1', onOpen: (_) {}));
      await tester.pump(const Duration(milliseconds: 200));
      expect(find.byKey(const ValueKey('adopt-tag')), findsNothing);
      expect(find.byKey(const ValueKey('adopt-btn-t-c')), findsNothing);
      expect(api.commands.where((c) => c.$1 == 'session.adopt'), isEmpty);
    });

    testWidgets('tap shows plan text then confirm sends stamp', (tester) async {
      final api = FakeMachineApi()
        ..responder = (type, fields) {
          switch (fields?['op']) {
            case 'list':
              return {
                'ok': true,
                'external': ['t-c'],
              };
            case 'start':
              return {
                'ok': true,
                'plan': 'idle',
                'terminalId': 't-c',
                'title': 'Fix',
                'stamp': 5,
              };
            default:
              return {'ok': true, 'flow': 'f1', 'stage': 'open'};
          }
        };
      final h = harness('chat', api);
      await h.pump(tester, MonitorPage(machineId: 'm1', onOpen: (_) {}));
      await tester.pump(const Duration(milliseconds: 200));
      await tester.pump();
      await tester.ensureVisible(find.byKey(const ValueKey('adopt-btn-t-c')));
      await tester.tap(find.byKey(const ValueKey('adopt-btn-t-c')));
      await tester.pump();
      await tester.pump(const Duration(milliseconds: 400));
      expect(find.text(en.adoptBodyIdle), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey('adopt-confirm')));
      await tester.pump();
      await tester.pump(const Duration(milliseconds: 400));
      expect(find.text(en.adoptStageOpen), findsOneWidget);
      final confirm = api.commands
          .where((c) => c.$2?['op'] == 'confirm')
          .single;
      expect(confirm.$1, 'session.adopt');
      expect(confirm.$2, {'op': 'confirm', 'terminalId': 't-c', 'stamp': 5});
    });
  });
}
