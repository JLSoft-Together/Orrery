import 'package:flutter_local_notifications/flutter_local_notifications.dart';
import 'package:timezone/timezone.dart' as tz;

import '../push/local_notifier.dart';
import 'sleep_digest.dart';

const int digestNotificationId = 7012;
const String digestChannel = 'sleep_digest';

class LocalDigestScheduler implements DigestScheduler {
  LocalDigestScheduler({
    this.channelName = 'Morning digest',
    this.initialize = false,
  });

  final String channelName;
  final bool initialize;
  final FlutterLocalNotificationsPlugin _plugin =
      FlutterLocalNotificationsPlugin();
  bool _ready = false;

  Future<void> _init() async {
    if (_ready || !initialize) return;
    await _plugin.initialize(
      settings: const InitializationSettings(
        android: AndroidInitializationSettings(notificationIcon),
      ),
    );
    _ready = true;
  }

  @override
  Future<void> schedule(
    DateTime at,
    String title,
    String body,
    String payload,
  ) async {
    await _init();
    await _plugin.zonedSchedule(
      id: digestNotificationId,
      title: title,
      body: body,
      payload: payload,
      scheduledDate: tz.TZDateTime.fromMillisecondsSinceEpoch(
        tz.UTC,
        at.millisecondsSinceEpoch,
      ),
      notificationDetails: NotificationDetails(
        android: AndroidNotificationDetails(
          digestChannel,
          channelName,
          icon: notificationIcon,
          color: notificationAccent,
          importance: Importance.defaultImportance,
          priority: Priority.defaultPriority,
          category: AndroidNotificationCategory.status,
          styleInformation: BigTextStyleInformation(body),
        ),
      ),
      androidScheduleMode: AndroidScheduleMode.inexactAllowWhileIdle,
    );
  }

  @override
  Future<void> cancel() async {
    await _init();
    await _plugin.cancel(id: digestNotificationId);
  }
}
