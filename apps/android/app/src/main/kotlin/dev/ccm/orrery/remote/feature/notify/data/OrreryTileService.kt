package dev.ccm.orrery.remote.feature.notify.data

import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.graphics.drawable.Icon
import android.os.Build
import android.service.quicksettings.Tile
import android.service.quicksettings.TileService
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.feature.notify.domain.WaitingView
import dev.ccm.orrery.remote.feature.notify.domain.displayOf

class OrreryTileService : TileService() {
    override fun onStartListening() {
        super.onStartListening()
        update()
    }

    override fun onTileAdded() {
        super.onTileAdded()
        update()
    }

    override fun onClick() {
        super.onClick()
        val intent = packageManager.getLaunchIntentForPackage(packageName)
            ?.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP) ?: return
        if (Build.VERSION.SDK_INT >= 34) {
            startActivityAndCollapse(PendingIntent.getActivity(this, 0, intent, PendingIntent.FLAG_IMMUTABLE))
        } else {
            collapseLegacy(intent)
        }
    }

    @Suppress("DEPRECATION")
    private fun collapseLegacy(intent: Intent) {
        startActivityAndCollapse(intent)
    }

    private fun update() {
        val tile = qsTile ?: return
        val now = System.currentTimeMillis()
        val state = WaitingStore.read(this)
        val d = displayOf(state, now)
        val subtitle = when (d.view) {
            WaitingView.Paused -> getString(R.string.waiting_paused_until, clockLabel(state.pausedUntil))
            WaitingView.Fresh -> getString(R.string.tile_waiting_count, d.count)
            WaitingView.Stale -> getString(R.string.waiting_open_app)
        }
        val name = getString(R.string.tile_label)
        tile.icon = Icon.createWithResource(this, R.drawable.ic_stat_orrery)
        tile.state = if (d.active) Tile.STATE_ACTIVE else Tile.STATE_INACTIVE
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            tile.label = name
            tile.subtitle = subtitle
        } else {
            tile.label = "$name, $subtitle"
        }
        tile.updateTile()
    }
}

class WaitingPushReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val extras = intent.extras ?: return
        val kind = extras.getString("k")
        val raw = extras.getString("w")
        if (kind == "clear") {
            WaitingStore.apply(context, 0, emptyList(), System.currentTimeMillis())
            return
        }
        val count = raw?.trim()?.toIntOrNull() ?: return
        if (count < 0) return
        WaitingStore.apply(context, count, parseLabels(extras.getString("wl")), System.currentTimeMillis())
    }

    private fun parseLabels(raw: String?): List<String> {
        if (raw.isNullOrBlank()) return emptyList()
        val items = try {
            val array = org.json.JSONArray(raw)
            (0 until array.length()).mapNotNull { array.optString(it, "").takeIf { s -> s.isNotBlank() } }
        } catch (error: org.json.JSONException) {
            raw.split('\n', '\r')
        }
        return items.map { it.trim() }.filter { it.isNotEmpty() }
    }
}
