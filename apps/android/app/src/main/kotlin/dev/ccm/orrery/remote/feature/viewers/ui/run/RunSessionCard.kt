package dev.ccm.orrery.remote.feature.viewers.ui.run

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.Subject
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.ChipTone
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryCard
import dev.ccm.orrery.remote.core.kit.OrreryChip
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.viewers.domain.run.RunLine
import dev.ccm.orrery.remote.feature.viewers.domain.run.RunSessionInfo

fun runTone(session: RunSessionInfo): ChipTone = when {
    session.live && session.state == "running" -> ChipTone.Done
    session.live -> ChipTone.Working
    session.state == "failed" -> ChipTone.Error
    else -> ChipTone.Idle
}

@Composable
fun runLevelColor(level: String?): Color = when (level) {
    "E", "F" -> Orrery.colors.error
    "W" -> Orrery.colors.waiting
    else -> Orrery.colors.ink
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun RunSessionCard(
    session: RunSessionInfo,
    lines: List<RunLine>,
    canControl: Boolean,
    onStop: () -> Unit,
    onReload: (hot: Boolean) -> Unit,
    onLog: () -> Unit,
    modifier: Modifier = Modifier,
) {
    OrreryCard(modifier.fillMaxWidth().testTag("run-session-${session.id}")) {
        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text(session.configName, style = Orrery.type.title, maxLines = 1, modifier = Modifier.weight(1f).padding(end = 8.dp))
                OrreryChip(tone = runTone(session), label = session.state, pulse = session.live, dense = true, modifier = Modifier.testTag("run-state"))
            }
            val detail = listOfNotNull(session.deviceName, session.progress).joinToString(", ")
            if (detail.isNotEmpty()) Text(detail, style = Orrery.type.caption.copy(color = Orrery.colors.inkMuted))
            if (session.live) {
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    OrreryButton(
                        label = stringResource(R.string.v_run_hot_reload),
                        onClick = if (canControl) ({ onReload(true) }) else null,
                        kind = ButtonKind.Secondary,
                        expand = false,
                        modifier = Modifier.testTag("run-hot"),
                    )
                    OrreryButton(
                        label = stringResource(R.string.v_run_restart),
                        onClick = if (canControl) ({ onReload(false) }) else null,
                        kind = ButtonKind.Secondary,
                        expand = false,
                        modifier = Modifier.testTag("run-restart"),
                    )
                    OrreryButton(
                        label = stringResource(R.string.v_run_stop),
                        onClick = if (canControl) onStop else null,
                        kind = ButtonKind.Danger,
                        expand = false,
                        modifier = Modifier.testTag("run-stop"),
                    )
                }
            }
            OrreryButton(
                label = stringResource(R.string.run_log_open),
                onClick = onLog,
                icon = Icons.AutoMirrored.Rounded.Subject,
                kind = ButtonKind.Secondary,
                expand = false,
                modifier = Modifier.testTag("run-open-log"),
            )
            RunLogBox(lines)
        }
    }
}

@Composable
fun RunLogBox(lines: List<RunLine>, modifier: Modifier = Modifier) {
    val shape = RoundedCornerShape(10.dp)
    Box(modifier.fillMaxWidth().height(220.dp).clip(shape).background(Orrery.colors.raised)) {
        if (lines.isEmpty()) {
            Text(
                stringResource(R.string.v_run_no_log),
                style = Orrery.type.body.copy(color = Orrery.colors.inkMuted),
                modifier = Modifier.align(Alignment.Center),
            )
            return@Box
        }
        val state = rememberLazyListState()
        val near by remember { derivedStateOf { state.layoutInfo.let { (it.visibleItemsInfo.lastOrNull()?.index ?: -1) >= it.totalItemsCount - 4 } } }
        var follow by remember { mutableStateOf(true) }
        LaunchedEffect(state) { snapshotFlow { near }.collect { follow = it } }
        LaunchedEffect(lines.size) { if (follow) state.scrollToItem(lines.lastIndex) }
        LazyColumn(state = state, modifier = Modifier.fillMaxWidth().testTag("run-log"), contentPadding = PaddingValues(8.dp)) {
            itemsIndexed(lines) { _, line ->
                Text(
                    text = line.text,
                    style = Orrery.type.mono.copy(fontSize = 11.5.sp, lineHeight = 15.sp, color = runLevelColor(line.level), fontWeight = FontWeight.Normal),
                )
            }
        }
    }
}
