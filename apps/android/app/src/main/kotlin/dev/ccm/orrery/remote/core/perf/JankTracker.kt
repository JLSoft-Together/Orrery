package dev.ccm.orrery.remote.core.perf

import android.app.Activity
import android.util.Log
import android.view.View
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.ui.platform.LocalView
import androidx.metrics.performance.JankStats
import androidx.metrics.performance.PerformanceMetricsState
import dev.ccm.orrery.remote.BuildConfig

object JankTracker {
    const val TAG = "JankStats"
    private const val STATE_KEY = "Screen"
    private const val FLUSH_NANOS = 10_000_000_000L
    private const val IDLE_SCREEN = "other"

    private val book = JankBook()
    private var stats: JankStats? = null
    private var lastFlush = 0L

    fun attach(activity: Activity) {
        if (!BuildConfig.JANK_LOG || stats != null) return
        stats = JankStats.createAndTrack(activity.window, JankStats.OnFrameListener { frame ->
            val screen = frame.states.lastOrNull { it.key == STATE_KEY }?.value ?: IDLE_SCREEN
            book.record(screen, frame.frameDurationUiNanos, frame.isJank)
            val now = System.nanoTime()
            if (now - lastFlush >= FLUSH_NANOS) flush()
        })
    }

    fun detach() {
        flush()
        stats?.isTrackingEnabled = false
        stats = null
    }

    fun pause() {
        flush()
        stats?.isTrackingEnabled = false
    }

    fun resume() {
        stats?.isTrackingEnabled = true
    }

    @Synchronized
    fun flush() {
        lastFlush = System.nanoTime()
        book.drain().forEach { if (it.frames > 0) Log.i(TAG, it.line()) }
    }

    internal fun markScreen(view: View, screen: String?) {
        val state = PerformanceMetricsState.getHolderForHierarchy(view).state ?: return
        if (screen == null) state.removeState(STATE_KEY) else state.putState(STATE_KEY, screen)
    }
}

@Composable
fun TrackJank(screen: String) {
    if (!BuildConfig.JANK_LOG) return
    val view = LocalView.current
    DisposableEffect(view, screen) {
        JankTracker.markScreen(view, screen)
        onDispose { JankTracker.markScreen(view, null) }
    }
}
