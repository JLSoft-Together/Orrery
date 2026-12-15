import 'dart:convert';
import 'dart:ui';

import 'package:flutter_local_notifications/flutter_local_notifications.dart';

import 'push_apk.dart';
import 'push_menu.dart';
import 'push_notice.dart';

const String attentionChannel = 'attention';
const String runningChannel = 'running';
const String quietChannel = 'attention_quiet';
const String alertsChannel = 'alerts';
const String notificationIcon = 'ic_stat_orrery';
const Color notificationAccent = Color(0xFFE8835D);
const Duration runningTimeout = Duration(hours: 6);
const Duration stoppedTimeout = Duration(minutes: 1);

abstract class PushNotifier {
  Future<bool> init({void Function(String? payload)? onTap});

  Future<void> show(PushNotice notice, {required String channelName});

  Future<void> clearMachine(String machine);

  Future<String?> launchPayload();
}

String? payloadWithAction(String? payload, String? actionId) {
  final data = pushTapData(payload);
  if (data == null) return payload;
  return jsonEncode(
    tapDataWithStop(
      tapDataWithInstall(tapDataWithAction(data, actionId), actionId),
      actionId,
    ),
  );
}

List<AndroidNotificationAction> noticeActions(
  PushNotice notice,
  String openLabel, [
  String installLabel = '',
  String stopLabel = '',
]) {
  if (notice.ongoing) {
    if (notice.machine == null || notice.pane == null) return const [];
    return [
      AndroidNotificationAction(
        stopActionId,
        stopLabel,
        showsUserInterface: true,
        cancelNotification: false,
      ),
    ];
  }
  if (notice.apk != null) {
    return [
      AndroidNotificationAction(
        installActionId,
        installLabel,
        showsUserInterface: true,
        cancelNotification: true,
      ),
    ];
  }
  final menu = notice.menu;
  if (menu != null) {
    return [
      for (final item in menu.items.take(pushMenuMax))
        AndroidNotificationAction(
          menuActionId(item.index),
          item.label,
          showsUserInterface: true,
          cancelNotification: false,
        ),
    ];
  }
  if (notice.kind == 'done' && notice.pane != null) {
    return [
      AndroidNotificationAction(
        openActionId,
        openLabel,
        showsUserInterface: true,
      ),
    ];
  }
  return const [];
}

AndroidNotificationDetails noticeDetails(
  PushNotice notice, {
  required String channelName,
  required String openLabel,
  String installLabel = '',
  String stopLabel = '',
  String quietChannelName = '',
  String alertsChannelName = '',
}) {
  if (notice.kind == stoppedKind) {
    return AndroidNotificationDetails(
      runningChannel,
      channelName,
      icon: notificationIcon,
      color: notificationAccent,
      importance: Importance.low,
      priority: Priority.low,
      visibility: NotificationVisibility.public,
      category: AndroidNotificationCategory.status,
      autoCancel: true,
      onlyAlertOnce: true,
      playSound: false,
      enableVibration: false,
      timeoutAfter: stoppedTimeout.inMilliseconds,
      tag: notice.tag,
      styleInformation: BigTextStyleInformation(notice.body),
    );
  }
  if (notice.ongoing) {
    return AndroidNotificationDetails(
      runningChannel,
      channelName,
      icon: notificationIcon,
      color: notificationAccent,
      importance: Importance.low,
      priority: Priority.low,
      visibility: NotificationVisibility.public,
      category: AndroidNotificationCategory.status,
      ongoing: true,
      autoCancel: false,
      onlyAlertOnce: true,
      playSound: false,
      enableVibration: false,
      showWhen: true,
      when: notice.startedAt?.millisecondsSinceEpoch,
      usesChronometer: notice.startedAt != null,
      timeoutAfter: runningTimeout.inMilliseconds,
      tag: notice.tag,
      actions: noticeActions(notice, openLabel, installLabel, stopLabel),
      styleInformation: BigTextStyleInformation(notice.body),
    );
  }
  if (notice.alert && !notice.quiet) {
    return AndroidNotificationDetails(
      alertsChannel,
      alertsChannelName.isEmpty ? channelName : alertsChannelName,
      icon: notificationIcon,
      color: notificationAccent,
      importance: Importance.high,
      priority: Priority.high,
      visibility: NotificationVisibility.public,
      category: AndroidNotificationCategory.message,
      tag: notice.tag,
      styleInformation: BigTextStyleInformation(notice.body),
    );
  }
  if (notice.quiet) {
    return AndroidNotificationDetails(
      quietChannel,
      quietChannelName.isEmpty ? channelName : quietChannelName,
      icon: notificationIcon,
      color: notificationAccent,
      importance: Importance.low,
      priority: Priority.low,
      visibility: NotificationVisibility.public,
      category: AndroidNotificationCategory.message,
      playSound: false,
      enableVibration: false,
      tag: notice.tag,
      actions: noticeActions(notice, openLabel, installLabel),
      styleInformation: BigTextStyleInformation(notice.body),
    );
  }
  return AndroidNotificationDetails(
    attentionChannel,
    channelName,
    icon: notificationIcon,
    color: notificationAccent,
    importance: Importance.high,
    priority: Priority.high,
    visibility: NotificationVisibility.public,
    category: AndroidNotificationCategory.message,
    tag: notice.tag,
    actions: noticeActions(notice, openLabel, installLabel),
    styleInformation: BigTextStyleInformation(notice.body),
  );
}

class LocalPushNotifier implements PushNotifier {
  LocalPushNotifier();

  final FlutterLocalNotificationsPlugin _plugin =
      FlutterLocalNotificationsPlugin();

  @override
  Future<bool> init({void Function(String? payload)? onTap}) async {
    final ready =
        await _plugin.initialize(
          settings: const InitializationSettings(
            android: AndroidInitializationSettings(notificationIcon),
          ),
          onDidReceiveNotificationResponse: onTap == null
              ? null
              : (response) => onTap(
                  payloadWithAction(response.payload, response.actionId),
                ),
        ) ??
        false;
    if (ready) await _ensureChannels();
    return ready;
  }

  Future<void> _ensureChannels() async {
    try {
      final strings = pushStrings(
        PlatformDispatcher.instance.locale.languageCode,
      );
      final android = _plugin
          .resolvePlatformSpecificImplementation<
            AndroidFlutterLocalNotificationsPlugin
          >();
      await android?.createNotificationChannel(
        AndroidNotificationChannel(
          alertsChannel,
          strings.pushAlertsChannel,
          importance: Importance.high,
        ),
      );
      await android?.createNotificationChannel(
        AndroidNotificationChannel(
          runningChannel,
          strings.pushRunningChannel,
          importance: Importance.low,
          playSound: false,
          enableVibration: false,
          showBadge: false,
        ),
      );
    } on Object {
      return;
    }
  }

  @override
  Future<void> show(PushNotice notice, {required String channelName}) {
    final strings = pushStrings(
      PlatformDispatcher.instance.locale.languageCode,
    );
    return _plugin.show(
      id: 0,
      title: notice.title,
      body: notice.body,
      payload: notice.payload,
      notificationDetails: NotificationDetails(
        android: noticeDetails(
          notice,
          channelName: notice.ongoing
              ? strings.pushRunningChannel
              : channelName,
          openLabel: strings.pushActionOpen,
          installLabel: strings.pushActionInstall,
          stopLabel: strings.pushActionStop,
          quietChannelName: strings.sleepQuietChannel,
          alertsChannelName: strings.pushAlertsChannel,
        ),
      ),
    );
  }

  @override
  Future<void> clearMachine(String machine) async {
    final active = await _plugin.getActiveNotifications();
    for (final item in active) {
      final tag = item.tag;
      if (tag == null || !tag.startsWith('$machine:')) continue;
      if (item.channelId == runningChannel) continue;
      await _plugin.cancel(id: item.id ?? 0, tag: tag);
    }
  }

  @override
  Future<String?> launchPayload() async {
    final details = await _plugin.getNotificationAppLaunchDetails();
    if (details == null || !details.didNotificationLaunchApp) return null;
    final response = details.notificationResponse;
    return payloadWithAction(response?.payload, response?.actionId);
  }
}
