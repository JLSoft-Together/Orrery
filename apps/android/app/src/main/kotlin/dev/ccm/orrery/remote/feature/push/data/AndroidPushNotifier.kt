package dev.ccm.orrery.remote.feature.push.data

import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import androidx.core.content.ContextCompat
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.feature.push.domain.ALERTS_CHANNEL
import dev.ccm.orrery.remote.feature.push.domain.ATTENTION_CHANNEL
import dev.ccm.orrery.remote.feature.push.domain.PushNotice
import dev.ccm.orrery.remote.feature.push.domain.PushNotifier
import dev.ccm.orrery.remote.feature.push.domain.PushTexts
import dev.ccm.orrery.remote.feature.push.domain.QUIET_CHANNEL
import dev.ccm.orrery.remote.feature.push.domain.RUNNING_CHANNEL
import dev.ccm.orrery.remote.feature.push.domain.noticeSpec

const val PUSH_TAP_ACTION = "dev.ccm.orrery.remote.PUSH_TAP"
const val EXTRA_PUSH_PAYLOAD = "push_payload"
const val EXTRA_PUSH_ACTION = "push_action"

class AndroidPushNotifier(private val context: Context, private val texts: () -> PushTexts) : PushNotifier {
    private val manager get() = context.getSystemService(NotificationManager::class.java)

    fun ensureChannels() {
        val t = texts()
        val m = manager ?: return
        m.createNotificationChannel(NotificationChannel(ATTENTION_CHANNEL, t.channel, NotificationManager.IMPORTANCE_HIGH))
        m.createNotificationChannel(NotificationChannel(ALERTS_CHANNEL, t.alertsChannel, NotificationManager.IMPORTANCE_HIGH))
        m.createNotificationChannel(
            NotificationChannel(QUIET_CHANNEL, t.quietChannel, NotificationManager.IMPORTANCE_LOW).apply {
                setSound(null, null)
                enableVibration(false)
            },
        )
        m.createNotificationChannel(
            NotificationChannel(RUNNING_CHANNEL, t.runningChannel, NotificationManager.IMPORTANCE_LOW).apply {
                setSound(null, null)
                enableVibration(false)
                setShowBadge(false)
            },
        )
    }

    override suspend fun ready(): Boolean = NotificationManagerCompat.from(context).areNotificationsEnabled()

    private fun tapIntent(payload: String?, action: String?, code: Int): PendingIntent {
        val base = context.packageManager.getLaunchIntentForPackage(context.packageName) ?: Intent().setPackage(context.packageName)
        val intent = Intent(base)
            .setAction(PUSH_TAP_ACTION)
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP)
            .putExtra(EXTRA_PUSH_PAYLOAD, payload)
            .putExtra(EXTRA_PUSH_ACTION, action)
        return PendingIntent.getActivity(context, code, intent, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
    }

    override suspend fun show(notice: PushNotice) {
        ensureChannels()
        val spec = noticeSpec(notice, texts())
        val group = "orrery:${notice.machine ?: "orrery"}"
        val builder = NotificationCompat.Builder(context, spec.channel)
            .setSmallIcon(R.drawable.ic_stat_orrery)
            .setColor(ContextCompat.getColor(context, R.color.notification_accent))
            .setContentTitle(notice.title)
            .setContentText(notice.body)
            .setStyle(NotificationCompat.BigTextStyle().bigText(notice.body))
            .setPriority(if (spec.high) NotificationCompat.PRIORITY_HIGH else NotificationCompat.PRIORITY_LOW)
            .setCategory(if (spec.status) NotificationCompat.CATEGORY_STATUS else NotificationCompat.CATEGORY_MESSAGE)
            .setVisibility(NotificationCompat.VISIBILITY_PRIVATE)
            .setAutoCancel(spec.autoCancel)
            .setOngoing(spec.ongoing)
            .setOnlyAlertOnce(spec.ongoing || spec.status)
            .setSilent(spec.silent)
            .setGroup(group)
            .setContentIntent(tapIntent(notice.payload, null, notice.tag.hashCode()))
        spec.timeoutMillis?.let { builder.setTimeoutAfter(it) }
        spec.chronometerFrom?.let { builder.setWhen(it).setShowWhen(true).setUsesChronometer(true) }
        for (action in spec.actions) {
            builder.addAction(0, action.label, tapIntent(notice.payload, action.id, (notice.tag + action.id).hashCode()))
        }
        val compat = NotificationManagerCompat.from(context)
        try {
            compat.notify(notice.tag, 0, builder.build())
            if (!spec.ongoing) {
                val summary = NotificationCompat.Builder(context, spec.channel)
                    .setSmallIcon(R.drawable.ic_stat_orrery)
                    .setColor(ContextCompat.getColor(context, R.color.notification_accent))
                    .setGroup(group)
                    .setGroupSummary(true)
                    .setSilent(true)
                    .setAutoCancel(true)
                    .build()
                compat.notify("$group:summary", 0, summary)
            }
        } catch (e: SecurityException) {
            throw IllegalStateException("notify")
        }
    }

    override suspend fun clearMachine(machine: String) {
        val m = manager ?: return
        for (item in m.activeNotifications) {
            val tag = item.tag ?: continue
            if (!tag.startsWith("$machine:") && tag != "orrery:$machine:summary") continue
            if (item.notification.channelId == RUNNING_CHANNEL) continue
            m.cancel(tag, item.id)
        }
    }
}
