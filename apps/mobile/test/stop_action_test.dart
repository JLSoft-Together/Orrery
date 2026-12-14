import 'package:flutter_test/flutter_test.dart';
import 'package:orrery_remote/app/pane_link.dart';
import 'package:orrery_remote/app/stop_action.dart';
import 'package:orrery_remote/push/local_notifier.dart';
import 'package:orrery_remote/push/push_menu.dart';
import 'package:orrery_remote/push/push_notice.dart';
import 'package:orrery_remote/push/push_service.dart';
import 'package:orrery_remote/remote/secure_kv.dart';
import 'package:orrery_remote/ui/model/workspace_model.dart';

import 'support/push_fakes.dart';

PaneInfo pane(RailState rail) => PaneInfo(
  key: 'p1',
  kind: 'agent',
  title: 'Fix',
  rail: rail,
  subagents: 0,
  dirty: false,
  busy: false,
);

PushNotice running({String? pane = 'p1', String? machine = 'M1'}) =>
    PushNotice(
      machine: machine,
      kind: 'running',
      title: 'Agent is working',
      body: 'Working',
      sealed: false,
      pane: pane,
    );

void main() {
  group('notification action', () {
    test('running notice with machine and pane gets a Stop action', () {
      final actions = noticeActions(running(), 'Open', '', 'Stop (Esc)');
      expect(actions.map((a) => a.id), [stopActionId]);
      expect(actions.single.title, 'Stop (Esc)');
      expect(actions.single.showsUserInterface, isTrue);
      expect(actions.single.cancelNotification, isFalse);
    });

    test('running notice without pane or machine has no action', () {
      expect(noticeActions(running(pane: null), 'Open'), isEmpty);
      expect(noticeActions(running(machine: null), 'Open'), isEmpty);
    });

    test('ongoing details carry the Stop action and stay ongoing', () {
      final d = noticeDetails(
        running(),
        channelName: 'R',
        openLabel: 'O',
        stopLabel: 'Stop (Esc)',
      );
      expect(d.ongoing, isTrue);
      expect(d.actions?.map((a) => a.id), [stopActionId]);
    });

    test('done and menu notices keep their old actions', () {
      final done = PushNotice(
        machine: 'M1',
        kind: 'done',
        title: 't',
        body: 'b',
        sealed: false,
        pane: 'p1',
      );
      expect(noticeActions(done, 'Open').map((a) => a.id), [openActionId]);
    });

    test('stopped notice replaces the ongoing one and is not ongoing', () {
      final stopped = PushNotice(
        machine: 'M1',
        kind: stoppedKind,
        title: 'Stopped',
        body: 'b',
        sealed: false,
        pane: 'p1',
      );
      expect(stopped.tag, running().tag);
      final d = noticeDetails(stopped, channelName: 'R', openLabel: 'O');
      expect(d.ongoing, isFalse);
      expect(d.channelId, runningChannel);
      expect(d.autoCancel, isTrue);
      expect(d.timeoutAfter, stoppedTimeout.inMilliseconds);
      expect(d.actions, isNull);
    });
  });

  group('tap to link', () {
    test('Stop tap carries stop into the pane link', () {
      final payload = payloadWithAction(running().payload, stopActionId)!;
      final uri = pushLink(pushTapData(payload)!)!;
      expect(uri.toString(), 'orrery-remote://m/M1/p/p1?stop=1');
      expect(parsePaneLink(uri), const PaneLink('M1', 'p1', stop: true));
    });

    test('plain tap or other actions do not set stop', () {
      expect(
        pushLink(pushTapData(payloadWithAction(running().payload, null))!)
            .toString(),
        'orrery-remote://m/M1/p/p1',
      );
      expect(
        pushLink(pushTapData(payloadWithAction(running().payload, 'open'))!)
            .toString(),
        'orrery-remote://m/M1/p/p1',
      );
      expect(
        parsePaneLink(Uri.parse('orrery-remote://m/M1/p/p1'))!.stop,
        isFalse,
      );
    });

    test('stop without a pane is ignored', () {
      expect(tapDataWithStop({'m': 'M1'}, stopActionId), {'m': 'M1'});
    });

    test('stop link never equals a plain link', () {
      expect(
        const PaneLink('M1', 'p1', stop: true) == const PaneLink('M1', 'p1'),
        isFalse,
      );
    });
  });

  group('runStopAction', () {
    Future<StopResult> run({
      PaneInfo? target,
      bool online = true,
      bool confirmed = true,
      Future<void> Function()? send,
      List<String>? log,
      bool Function()? connected,
    }) => runStopAction(
      pane: target ?? pane(RailState.working),
      connected: connected ?? () => online,
      confirm: () async {
        log?.add('confirm');
        return confirmed;
      },
      send: send ??
          () async {
            log?.add('send');
          },
    );

    test('confirmed sends once, after confirm', () async {
      final log = <String>[];
      final r = await run(log: log);
      expect(r.outcome, StopOutcome.sent);
      expect(log, ['confirm', 'send']);
    });

    test('cancelled sends nothing', () async {
      final log = <String>[];
      final r = await run(confirmed: false, log: log);
      expect(r.outcome, StopOutcome.cancelled);
      expect(log, ['confirm']);
    });

    test('offline never asks and never sends', () async {
      final log = <String>[];
      final r = await run(online: false, log: log);
      expect(r.outcome, StopOutcome.offline);
      expect(log, isEmpty);
    });

    test('connection lost while the dialog is open does not send', () async {
      final log = <String>[];
      var online = true;
      final r = await runStopAction(
        pane: pane(RailState.working),
        connected: () => online,
        confirm: () async {
          online = false;
          return true;
        },
        send: () async => log.add('send'),
      );
      expect(r.outcome, StopOutcome.offline);
      expect(log, isEmpty);
    });

    test('pane that is not running is refused before asking', () async {
      for (final rail in [RailState.done, RailState.idle, RailState.asked]) {
        final log = <String>[];
        final r = await run(target: pane(rail), log: log);
        expect(r.outcome, StopOutcome.notRunning);
        expect(log, isEmpty);
      }
      final gone = await runStopAction(
        pane: null,
        connected: () => true,
        confirm: () async => true,
        send: () async {},
      );
      expect(gone.outcome, StopOutcome.notRunning);
    });

    test('subagents state counts as running', () async {
      final r = await run(target: pane(RailState.subagents));
      expect(r.outcome, StopOutcome.sent);
    });

    test('send error is reported with the error', () async {
      final r = await run(send: () async => throw StateError('x'));
      expect(r.outcome, StopOutcome.failed);
      expect(r.error, isA<StateError>());
    });
  });

  group('stopped notice', () {
    test('service shows the Stopped notice with the same tag', () async {
      final gateway = FakeGateway();
      final service = PushService(
        gateway: gateway,
        kv: MemorySecureKv(),
        host: FakeHost(),
        platform: 'android',
        localeCode: () => 'vi',
      );
      await service.showStopped('M1', 'p1');
      final notice = gateway.shown.single;
      expect(notice.kind, stoppedKind);
      expect(notice.title, 'Đã dừng');
      expect(notice.tag, running().tag);
      expect(notice.ongoing, isFalse);
    });

    test('a failing gateway does not throw', () async {
      final gateway = FakeGateway()..showFails = true;
      final service = PushService(
        gateway: gateway,
        kv: MemorySecureKv(),
        host: FakeHost(),
        platform: 'android',
        localeCode: () => 'en',
      );
      await service.showStopped('M1', 'p1');
      expect(gateway.shown, isEmpty);
    });
  });
}
