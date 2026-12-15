package dev.ccm.orrery.remote.feature.needsyou.data

import android.app.NotificationChannel
import android.app.NotificationManager
import android.content.Context
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import dev.ccm.orrery.remote.R

const val BADGE_CHANNEL = "needs_badge"
const val BADGE_NOTIFICATION_ID = 7114

class LauncherBadge(private val context: Context) {
    @Volatile
    private var last = -1

    @Synchronized
    fun set(count: Int) {
        val value = count.coerceIn(0, 999)
        if (value == last) return
        last = value
        val manager = NotificationManagerCompat.from(context)
        if (value == 0) {
            manager.cancel(BADGE_NOTIFICATION_ID)
            return
        }
        if (!manager.areNotificationsEnabled()) return
        val channel = NotificationChannel(BADGE_CHANNEL, context.getString(R.string.needs_badge_channel), NotificationManager.IMPORTANCE_MIN)
        channel.setShowBadge(true)
        manager.createNotificationChannel(channel)
        val open = context.packageManager.getLaunchIntentForPackage(context.packageName) ?: return
        val tap = android.app.PendingIntent.getActivity(context, BADGE_NOTIFICATION_ID, open, android.app.PendingIntent.FLAG_UPDATE_CURRENT or android.app.PendingIntent.FLAG_IMMUTABLE)
        val notification = NotificationCompat.Builder(context, BADGE_CHANNEL)
            .setSmallIcon(R.drawable.ic_stat_orrery)
            .setColor(context.getColor(R.color.notification_accent))
            .setContentTitle(context.getString(R.string.needs_you_count, value))
            .setNumber(value)
            .setBadgeIconType(NotificationCompat.BADGE_ICON_NONE)
            .setPriority(NotificationCompat.PRIORITY_MIN)
            .setOnlyAlertOnce(true)
            .setSilent(true)
            .setShowWhen(false)
            .setVisibility(NotificationCompat.VISIBILITY_SECRET)
            .setCategory(NotificationCompat.CATEGORY_STATUS)
            .setContentIntent(tap)
            .build()
        try {
            manager.notify(BADGE_NOTIFICATION_ID, notification)
        } catch (error: SecurityException) {
            return
        }
    }
}
