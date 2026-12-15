package dev.ccm.orrery.remote.feature.sleep.data

import android.app.AlarmManager
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.net.Uri
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import dev.ccm.orrery.remote.MainActivity
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.feature.sleep.engine.DigestScheduler

const val DIGEST_NOTIFICATION_ID = 7012
const val DIGEST_CHANNEL = "sleep_digest"
const val EXTRA_DIGEST_TITLE = "digest_title"
const val EXTRA_DIGEST_BODY = "digest_body"

class AlarmDigestScheduler(private val context: Context) : DigestScheduler {
    private fun alarms() = context.getSystemService(Context.ALARM_SERVICE) as AlarmManager

    private fun intent(extras: Intent.() -> Unit = {}): PendingIntent {
        val intent = Intent(context, SleepDigestReceiver::class.java).setAction(ACTION).apply(extras)
        return PendingIntent.getBroadcast(context, DIGEST_NOTIFICATION_ID, intent, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
    }

    override suspend fun schedule(at: Long, title: String, body: String, payload: String) {
        val pending = intent {
            putExtra(EXTRA_DIGEST_TITLE, title)
            putExtra(EXTRA_DIGEST_BODY, body)
        }
        alarms().setAndAllowWhileIdle(AlarmManager.RTC, at, pending)
    }

    override suspend fun cancel() {
        alarms().cancel(intent())
        NotificationManagerCompat.from(context).cancel(DIGEST_NOTIFICATION_ID)
    }

    companion object {
        const val ACTION = "dev.ccm.orrery.remote.SLEEP_DIGEST"
    }
}

class SleepDigestReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        if (intent.action != AlarmDigestScheduler.ACTION) return
        val title = intent.getStringExtra(EXTRA_DIGEST_TITLE) ?: return
        val body = intent.getStringExtra(EXTRA_DIGEST_BODY) ?: return
        val manager = NotificationManagerCompat.from(context)
        if (!manager.areNotificationsEnabled()) return
        val channel = NotificationChannel(DIGEST_CHANNEL, context.getString(R.string.sleep_digest_channel), NotificationManager.IMPORTANCE_DEFAULT)
        manager.createNotificationChannel(channel)
        val open = Intent(Intent.ACTION_VIEW, Uri.parse("orrery-remote://sleep"), context, MainActivity::class.java)
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP)
        val tap = PendingIntent.getActivity(context, DIGEST_NOTIFICATION_ID, open, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
        val notification = NotificationCompat.Builder(context, DIGEST_CHANNEL)
            .setSmallIcon(R.drawable.ic_stat_orrery)
            .setColor(context.getColor(R.color.notification_accent))
            .setContentTitle(title)
            .setContentText(body)
            .setStyle(NotificationCompat.BigTextStyle().bigText(body))
            .setCategory(NotificationCompat.CATEGORY_STATUS)
            .setAutoCancel(true)
            .setContentIntent(tap)
            .build()
        manager.notify(DIGEST_NOTIFICATION_ID, notification)
    }
}
