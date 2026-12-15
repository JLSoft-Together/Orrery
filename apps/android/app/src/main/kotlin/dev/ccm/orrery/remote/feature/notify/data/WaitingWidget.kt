package dev.ccm.orrery.remote.feature.notify.data

import android.content.Context
import android.content.Intent
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.glance.GlanceId
import androidx.glance.GlanceModifier
import androidx.glance.action.clickable
import androidx.glance.appwidget.GlanceAppWidget
import androidx.glance.appwidget.GlanceAppWidgetManager
import androidx.glance.appwidget.GlanceAppWidgetReceiver
import androidx.glance.appwidget.action.actionStartActivity
import androidx.glance.appwidget.cornerRadius
import androidx.glance.appwidget.provideContent
import androidx.glance.appwidget.updateAll
import androidx.glance.background
import androidx.glance.layout.Column
import androidx.glance.layout.fillMaxSize
import androidx.glance.layout.padding
import androidx.glance.text.FontWeight
import androidx.glance.text.Text
import androidx.glance.text.TextStyle
import androidx.glance.unit.ColorProvider
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.feature.notify.domain.displayOf
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.launch

fun clockLabel(at: Long): String = SimpleDateFormat("HH:mm", Locale.getDefault()).format(Date(at))

class WaitingWidget : GlanceAppWidget() {
    override suspend fun provideGlance(context: Context, id: GlanceId) {
        val state = WaitingStore.read(context)
        val now = System.currentTimeMillis()
        val d = displayOf(state, now)
        val open = context.packageManager.getLaunchIntentForPackage(context.packageName)
            ?.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP)
        val text = ColorProvider(R.color.widget_text)
        val muted = ColorProvider(R.color.widget_muted)
        provideContent {
            var root = GlanceModifier.fillMaxSize().background(ColorProvider(R.color.widget_background)).cornerRadius(20.dp).padding(12.dp)
            if (open != null) root = root.clickable(actionStartActivity(open))
            Column(root) {
                Text(context.getString(R.string.tile_label), style = TextStyle(color = ColorProvider(R.color.widget_accent), fontSize = 13.sp, fontWeight = FontWeight.Bold))
                if (state.isFresh(now)) {
                    Text(d.count.toString(), style = TextStyle(color = text, fontSize = 40.sp, fontWeight = FontWeight.Bold))
                    val labels = if (d.count == 0) context.getString(R.string.widget_none) else d.labels.joinToString("\n")
                    Text(labels, maxLines = 2, style = TextStyle(color = text, fontSize = 13.sp))
                    Text(context.getString(R.string.widget_at, clockLabel(state.at)), style = TextStyle(color = muted, fontSize = 11.sp))
                } else {
                    Text(context.getString(R.string.waiting_open_app), maxLines = 2, style = TextStyle(color = text, fontSize = 13.sp))
                }
                if (d.paused) {
                    Text(context.getString(R.string.waiting_paused_until, clockLabel(state.pausedUntil)), style = TextStyle(color = muted, fontSize = 11.sp))
                }
            }
        }
    }

    companion object {
        private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Default)

        fun update(context: Context) {
            val app = context.applicationContext
            scope.launch {
                try {
                    if (GlanceAppWidgetManager(app).getGlanceIds(WaitingWidget::class.java).isNotEmpty()) WaitingWidget().updateAll(app)
                } catch (error: Exception) {
                    return@launch
                }
            }
        }
    }
}

class WaitingWidgetReceiver : GlanceAppWidgetReceiver() {
    override val glanceAppWidget: GlanceAppWidget = WaitingWidget()

    override fun onReceive(context: Context, intent: Intent) {
        if (intent.action == WaitingStore.ACTION_REFRESH) {
            WaitingStore.refresh(context)
            return
        }
        super.onReceive(context, intent)
    }
}
