import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../l10n/app_localizations.dart';
import '../remote/machines.dart';
import '../remote/device_role.dart';
import '../remote/protocol.dart';
import '../remote/providers.dart';
import '../remote/link_state.dart';
import 'link_message.dart';
import 'ui_providers.dart';
import 'widgets/common.dart';

String errorText(AppLocalizations l, Object error) {
  if (error is RemoteCommandException && isRoleDenied(error.detail)) {
    return l.errRoleDenied;
  }
  final code = error is RemoteCommandException ? error.code : 'internal';
  return switch (code) {
    'denied' => l.errDenied,
    'busy' => l.errBusy,
    'limit' => l.errLimit,
    'notFound' => l.errNotFound,
    'invalid' => l.errInvalid,
    'timeout' => l.errTimeout,
    'offline' => l.errOffline,
    'rate' => l.errRate,
    'needsAuth' => l.errNeedsAuth,
    'proto' => l.errProto,
    _ => l.errInternal,
  };
}

void toast(BuildContext context, String message) {
  final messenger = ScaffoldMessenger.maybeOf(context);
  messenger
    ?..hideCurrentSnackBar()
    ..showSnackBar(
      SnackBar(content: Text(message), duration: const Duration(seconds: 4)),
    );
}

String commandErrorText(
  AppLocalizations l,
  Object error, {
  required String? machineName,
  required LinkState link,
}) {
  final failed = connFailure(link, error);
  if (failed != null && machineName != null) {
    return connFailureText(l, machineName, failed)!;
  }
  return errorText(l, error);
}

bool commandRetryable(Object error, {required LinkState link}) =>
    connRetryable(connFailure(link, error));

String? machineNameOf(List<Machine> machines, String machineId) => machines
    .where((m) => m.id == machineId)
    .map((m) => m.displayName)
    .firstOrNull;

Future<JsonMap?> runCommand(
  BuildContext context,
  WidgetRef ref,
  String machineId,
  String type, [
  JsonMap? fields,
  String? successText,
]) async {
  final api = ref.read(machineApiProvider(machineId));
  final l = context.l10n;
  final messenger = ScaffoldMessenger.maybeOf(context);
  final name = machineNameOf(ref.read(machinesProvider), machineId);
  final linkBefore = ref.read(linkProvider(machineId));
  try {
    final reply = await api.command(type, fields);
    if (successText != null && messenger != null) {
      messenger
        ..hideCurrentSnackBar()
        ..showSnackBar(SnackBar(content: Text(successText)));
    }
    return reply;
  } on Object catch (error) {
    final link = context.mounted
        ? ref.read(linkProvider(machineId))
        : linkBefore;
    final text = commandErrorText(l, error, machineName: name, link: link);
    final retry = name != null && commandRetryable(error, link: link);
    messenger
      ?..hideCurrentSnackBar()
      ..showSnackBar(
        SnackBar(
          content: Text(text),
          duration: const Duration(seconds: 6),
          action: !retry
              ? null
              : SnackBarAction(
                  label: l.retry,
                  onPressed: () {
                    if (context.mounted) {
                      runCommand(
                        context,
                        ref,
                        machineId,
                        type,
                        fields,
                        successText,
                      );
                    }
                  },
                ),
        ),
      );
    return null;
  }
}
