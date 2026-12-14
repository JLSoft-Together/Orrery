import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:orrery_remote/l10n/app_localizations.dart';
import 'package:orrery_remote/remote/link_state.dart';
import 'package:orrery_remote/remote/machines.dart';
import 'package:orrery_remote/remote/protocol.dart';
import 'package:orrery_remote/ui/commands.dart';

void main() {
  final en = lookupAppLocalizations(const Locale('en'));
  const offline = RemoteCommandException('offline');
  const ready = LinkState(status: LinkStatus.ready, route: LinkRoute.relay);
  const down = LinkState(
    status: LinkStatus.reconnecting,
    reason: LinkReason.desktopAbsent,
  );

  group('commandRetryable', () {
    test('peerSilent is never retried', () {
      expect(commandRetryable(offline, link: ready), isFalse);
    });

    test('phoneOffline, linkDown and unreachable are retried', () {
      const lost = LinkState(
        status: LinkStatus.offline,
        reason: LinkReason.networkLost,
      );
      expect(commandRetryable(offline, link: lost), isTrue);
      expect(commandRetryable(offline, link: down), isTrue);
      expect(
        commandRetryable(
          offline,
          link: const LinkState(status: LinkStatus.offline),
        ),
        isTrue,
      );
    });

    test('non offline errors are not retried', () {
      expect(
        commandRetryable(const RemoteCommandException('busy'), link: down),
        isFalse,
      );
    });
  });

  group('commandErrorText', () {
    test('uses machine name for connection failures', () {
      final text = commandErrorText(
        en,
        offline,
        machineName: 'Mac mini',
        link: down,
      );
      expect(text, contains('Mac mini'));
    });

    test('falls back to errorText without a name or failure', () {
      expect(
        commandErrorText(en, offline, machineName: null, link: down),
        errorText(en, offline),
      );
      expect(
        commandErrorText(
          en,
          const RemoteCommandException('busy'),
          machineName: 'Mac',
          link: down,
        ),
        en.errBusy,
      );
    });
  });

  test('machineNameOf resolves from a snapshot, no ref needed', () {
    expect(machineNameOf(const <Machine>[], 'x'), isNull);
  });
}
