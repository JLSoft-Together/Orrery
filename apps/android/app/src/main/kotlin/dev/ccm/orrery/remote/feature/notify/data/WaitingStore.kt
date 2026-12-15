package dev.ccm.orrery.remote.feature.notify.data

import android.app.AlarmManager
import android.app.PendingIntent
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.service.quicksettings.TileService
import dev.ccm.orrery.remote.feature.notify.domain.WaitingState
import dev.ccm.orrery.remote.feature.notify.domain.applyWaiting
import dev.ccm.orrery.remote.feature.notify.domain.nextRefresh

object WaitingStore {
    const val ACTION_REFRESH = "dev.ccm.orrery.remote.WAITING_REFRESH"
    private const val PREFS = "orrery_waiting"
    private const val KEY_COUNT = "count"
    private const val KEY_LABELS = "labels"
    private const val KEY_AT = "at"
    private const val KEY_PAUSED = "pausedUntil"
    private const val ALARM_CODE = 7113

    fun read(context: Context): WaitingState {
        val prefs = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
        return WaitingState(
            count = prefs.getInt(KEY_COUNT, -1),
            labels = prefs.getString(KEY_LABELS, "").orEmpty().split('\n').filter { it.isNotEmpty() },
            at = prefs.getLong(KEY_AT, 0L),
            pausedUntil = prefs.getLong(KEY_PAUSED, 0L),
        )
    }

    @Synchronized
    fun apply(context: Context, count: Int, labels: List<String>, at: Long) {
        val next = applyWaiting(read(context), count, labels, at) ?: return
        context.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit()
            .putInt(KEY_COUNT, next.count)
            .putString(KEY_LABELS, next.labels.joinToString("\n"))
            .putLong(KEY_AT, next.at)
            .apply()
        refresh(context)
    }

    @Synchronized
    fun setPausedUntil(context: Context, until: Long) {
        context.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit().putLong(KEY_PAUSED, until.coerceAtLeast(0L)).apply()
        refresh(context)
    }

    fun refresh(context: Context) {
        val app = context.applicationContext
        WaitingWidget.update(app)
        try {
            TileService.requestListeningState(app, ComponentName(app, OrreryTileService::class.java))
        } catch (error: RuntimeException) {
            return
        } finally {
            scheduleRefresh(app)
        }
    }

    private fun scheduleRefresh(context: Context) {
        val alarms = context.getSystemService(AlarmManager::class.java) ?: return
        val intent = Intent(context, WaitingWidgetReceiver::class.java).setAction(ACTION_REFRESH)
        val pending = PendingIntent.getBroadcast(context, ALARM_CODE, intent, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
        val next = nextRefresh(read(context), System.currentTimeMillis())
        if (next == null) alarms.cancel(pending) else alarms.set(AlarmManager.RTC, next, pending)
    }
}
