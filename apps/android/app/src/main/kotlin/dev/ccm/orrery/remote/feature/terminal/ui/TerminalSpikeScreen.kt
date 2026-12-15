package dev.ccm.orrery.remote.feature.terminal.ui

import android.graphics.Typeface
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.theme.Orrery

@Composable
fun TerminalSpikeScreen(viewModel: TerminalSpikeViewModel, extra: @Composable () -> Unit = {}) {
    val stats by viewModel.stats.collectAsStateWithLifecycle()
    val context = LocalContext.current
    val typeface: Typeface = remember(context) { context.resources.getFont(R.font.cascadia_mono_terminal) }
    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(Orrery.colors.canvas)
            .safeDrawingPadding()
            .padding(Orrery.shape.pad),
        verticalArrangement = Arrangement.spacedBy(Orrery.shape.gap),
    ) {
        Text(text = stringResource(R.string.home_terminal_spike), color = Orrery.colors.ink, fontSize = 20.sp, fontWeight = FontWeight.SemiBold)
        FlowRow(horizontalArrangement = Arrangement.spacedBy(Orrery.shape.gap)) {
            FilledTonalButton(onClick = { viewModel.replay(TerminalSpikeViewModel.CHUNK_SMALL, 1) }, modifier = Modifier.testTag("replay_small")) {
                Text(stringResource(R.string.terminal_replay_small))
            }
            FilledTonalButton(onClick = { viewModel.replay(TerminalSpikeViewModel.CHUNK_LARGE, 5) }, modifier = Modifier.testTag("replay_large")) {
                Text(stringResource(R.string.terminal_replay_large))
            }
            FilledTonalButton(onClick = viewModel::clearStats) {
                Text(stringResource(R.string.terminal_clear_stats))
            }
            FilledTonalButton(onClick = viewModel.view::scrollToBottom) {
                Text(stringResource(R.string.terminal_bottom))
            }
        }
        extra()
        StatsBlock(stats)
        TerminalView(
            state = viewModel.view,
            typeface = typeface,
            background = Orrery.colors.well,
            foreground = Orrery.colors.wellInk,
            cursor = Orrery.colors.wellInk,
            modifier = Modifier.fillMaxWidth().weight(1f).testTag("terminal"),
            onFrameDrawn = viewModel::onFrameDrawn,
        )
    }
}

@Composable
private fun StatsBlock(s: SpikeStats) {
    val muted = Orrery.colors.inkMuted
    val size = 12.sp
    Column {
        Text(
            text = stringResource(if (s.running) R.string.terminal_state_running else R.string.terminal_state_idle),
            color = if (s.running) Orrery.colors.working else Orrery.colors.done,
            fontSize = size,
        )
        Text(stringResource(R.string.terminal_stats_stream, s.streamKbPerSec, s.parseMbPerSec, s.bytesDone / 1024, s.bytesTotal / 1024), color = muted, fontSize = size)
        Text(stringResource(R.string.terminal_stats_frame, s.frameP50Ms, s.frameP95Ms, s.frameMaxMs), color = muted, fontSize = size)
        Text(stringResource(R.string.terminal_stats_draw, s.drawP50Ms, s.drawP95Ms, s.drawMaxMs, s.rowsPerFrame, s.rowsPerFrameMax), color = muted, fontSize = size)
        Text(stringResource(R.string.terminal_stats_mem, s.scrollbackLines, s.heapMb), color = muted, fontSize = size)
    }
}
