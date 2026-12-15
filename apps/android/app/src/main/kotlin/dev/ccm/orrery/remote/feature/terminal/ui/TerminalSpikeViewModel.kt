package dev.ccm.orrery.remote.feature.terminal.ui

import android.util.Log
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.platform.AndroidUiDispatcher
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.feature.terminal.domain.FrameStats
import dev.ccm.orrery.remote.feature.terminal.engine.TerminalModel
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

data class SpikeStats(
    val running: Boolean = false,
    val bytesDone: Long = 0,
    val bytesTotal: Long = 0,
    val streamKbPerSec: Double = 0.0,
    val parseMbPerSec: Double = 0.0,
    val frameP50Ms: Double = 0.0,
    val frameP95Ms: Double = 0.0,
    val frameMaxMs: Double = 0.0,
    val drawP50Ms: Double = 0.0,
    val drawP95Ms: Double = 0.0,
    val drawMaxMs: Double = 0.0,
    val rowsPerFrame: Double = 0.0,
    val rowsPerFrameMax: Long = 0,
    val scrollbackLines: Int = 0,
    val heapMb: Double = 0.0,
)

class TerminalSpikeViewModel(
    private val loadFixture: () -> ByteArray,
    private val parse: CoroutineDispatcher = Dispatchers.Default.limitedParallelism(1),
) : ViewModel() {
    private var model = newModel()
    val view = TerminalViewState(model.frame(), model::history)
    private val _stats = MutableStateFlow(SpikeStats())
    val stats: StateFlow<SpikeStats> = _stats.asStateFlow()
    private val frameIntervals = FrameStats()
    private val drawTimes = FrameStats()
    private val rowsRecorded = FrameStats()
    private var parseNanos = 0L
    private var bytesDone = 0L
    private var bytesTotal = 0L
    private var startNanos = 0L
    private var lastPublish = 0L
    private var job: Job? = null
    private var fixture: ByteArray? = null

    fun replay(chunkBytes: Int, times: Int) {
        job?.cancel()
        job = viewModelScope.launch(AndroidUiDispatcher.Main) {
            val data = fixture ?: withContext(Dispatchers.IO) { loadFixture() }.also { fixture = it }
            val fresh = newModel().also { model = it }
            view.replace(fresh.frame(), fresh::history)
            resetStats()
            bytesTotal = data.size.toLong() * times
            _stats.value = _stats.value.copy(running = true, bytesTotal = bytesTotal)
            var lastFrame = 0L
            startNanos = System.nanoTime()
            repeat(times) {
                var offset = 0
                while (offset < data.size) {
                    val now = withFrameNanos { it }
                    if (lastFrame != 0L) frameIntervals.add(now - lastFrame)
                    lastFrame = now
                    val len = minOf(chunkBytes, data.size - offset)
                    val start = offset
                    val target = fresh
                    val (frame, spent) = withContext(parse) {
                        val t0 = System.nanoTime()
                        target.append(data, start, len)
                        target.frame() to System.nanoTime() - t0
                    }
                    parseNanos += spent
                    offset += len
                    bytesDone += len
                    view.show(frame)
                    publish(false)
                }
            }
            withFrameNanos { }
            publish(true)
            _stats.value = _stats.value.copy(running = false)
            Log.i(TAG, "replay chunk=$chunkBytes times=$times ${_stats.value}")
        }
    }

    fun onFrameDrawn(drawNanos: Long, rows: Int) {
        drawTimes.add(drawNanos)
        rowsRecorded.add(rows.toLong())
        if (job?.isActive != true) publish(false)
    }

    fun clearStats() {
        resetStats()
        publish(true)
    }

    private fun resetStats() {
        frameIntervals.clear()
        drawTimes.clear()
        rowsRecorded.clear()
        parseNanos = 0
        bytesDone = 0
        startNanos = System.nanoTime()
    }

    private fun publish(force: Boolean) {
        val now = System.nanoTime()
        if (!force && now - lastPublish < PUBLISH_NANOS) return
        lastPublish = now
        val rt = Runtime.getRuntime()
        val wall = (now - startNanos).coerceAtLeast(1)
        _stats.value = _stats.value.copy(
            bytesDone = bytesDone,
            streamKbPerSec = bytesDone / 1024.0 / (wall / 1e9),
            parseMbPerSec = if (parseNanos == 0L) 0.0 else bytesDone / 1_048_576.0 / (parseNanos / 1e9),
            frameP50Ms = frameIntervals.percentile(50.0) / 1e6,
            frameP95Ms = frameIntervals.percentile(95.0) / 1e6,
            frameMaxMs = frameIntervals.max / 1e6,
            drawP50Ms = drawTimes.percentile(50.0) / 1e6,
            drawP95Ms = drawTimes.percentile(95.0) / 1e6,
            drawMaxMs = drawTimes.max / 1e6,
            rowsPerFrame = rowsRecorded.mean(),
            rowsPerFrameMax = rowsRecorded.max,
            scrollbackLines = view.frame.transcriptRows,
            heapMb = (rt.totalMemory() - rt.freeMemory()) / 1_048_576.0,
        )
    }

    private fun newModel() = TerminalModel(COLUMNS, ROWS, SCROLLBACK)

    companion object {
        const val COLUMNS = 120
        const val ROWS = 40
        const val SCROLLBACK = 10_000
        const val CHUNK_SMALL = 4096
        const val CHUNK_LARGE = 65536
        private const val PUBLISH_NANOS = 250_000_000L
        private const val TAG = "OrreryTermSpike"
    }
}
