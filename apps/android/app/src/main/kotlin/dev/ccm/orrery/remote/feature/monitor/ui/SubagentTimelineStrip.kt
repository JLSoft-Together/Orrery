package dev.ccm.orrery.remote.feature.monitor.ui

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.AutoMode
import androidx.compose.material.icons.rounded.ExpandLess
import androidx.compose.material.icons.rounded.ExpandMore
import androidx.compose.material.icons.rounded.StackedBarChart
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ChipTone
import dev.ccm.orrery.remote.core.kit.OrreryChip
import dev.ccm.orrery.remote.core.kit.OrreryDivider
import dev.ccm.orrery.remote.core.kit.OrreryTrackBar
import dev.ccm.orrery.remote.core.kit.RailChip
import dev.ccm.orrery.remote.core.kit.ShimmerHost
import dev.ccm.orrery.remote.core.kit.SkeletonBlock
import dev.ccm.orrery.remote.core.kit.quietSize
import dev.ccm.orrery.remote.core.kit.railLook
import dev.ccm.orrery.remote.core.kit.resolve
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.monitor.domain.SubTimeline
import dev.ccm.orrery.remote.feature.monitor.domain.parseSubTimeline
import dev.ccm.orrery.remote.feature.monitor.domain.shortElapsed
import kotlinx.serialization.json.JsonObject

@Composable
fun SubagentTimelineStrip(
    snapshot: JsonObject?,
    terminalId: String?,
    nowMillis: Long,
    modifier: Modifier = Modifier,
    live: Boolean = true,
    initiallyOpen: Boolean = false,
) {
    if (terminalId == null) return
    if (snapshot == null) {
        ShimmerHost(modifier.padding(horizontal = 16.dp, vertical = 8.dp)) { SkeletonBlock(Modifier.fillMaxWidth().height(14.dp)) }
        return
    }
    var open by rememberSaveable { mutableStateOf(initiallyOpen) }
    val first = remember(snapshot, terminalId, nowMillis) { parseSubTimeline(snapshot, terminalId, nowMillis) }
    if (first == null || first.bars.isEmpty()) return
    val colors = Orrery.colors
    Column(modifier.fillMaxWidth().quietSize()) {
        Row(
            modifier = Modifier.fillMaxWidth().clickable { open = !open }.padding(horizontal = 16.dp, vertical = 8.dp).testTag("timeline-toggle"),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Icon(Icons.Rounded.StackedBarChart, contentDescription = null, modifier = Modifier.size(16.dp), tint = colors.inkMuted)
            Spacer(Modifier.width(8.dp))
            Text(text = "${stringResource(R.string.stl_title)} (${first.bars.size})", style = Orrery.type.body.copy(fontSize = Orrery.type.caption.fontSize), modifier = Modifier.weight(1f))
            if (first.running > 0) {
                OrreryChip(tone = ChipTone.Working, label = first.running.toString(), icon = Icons.Rounded.AutoMode, dense = true)
            }
            Icon(
                if (open) Icons.Rounded.ExpandLess else Icons.Rounded.ExpandMore,
                contentDescription = stringResource(if (open) R.string.mon_collapse else R.string.mon_expand),
                tint = colors.inkMuted,
            )
        }
        if (open) {
            Column(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 10.dp)) {
                if (first.running > 0 && live) {
                    val now by rememberNowMillis(1_000L)
                    TimelineBars(parseSubTimeline(snapshot, terminalId, now) ?: first)
                } else {
                    TimelineBars(first)
                }
            }
        }
        OrreryDivider()
    }
}

@Composable
fun TimelineBars(timeline: SubTimeline, modifier: Modifier = Modifier) {
    val colors = Orrery.colors
    Column(modifier.fillMaxWidth().testTag("timeline-bars")) {
        for (bar in timeline.bars) {
            Column(Modifier.padding(bottom = 6.dp)) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Text(
                        text = "  ".repeat(bar.depth) + bar.label,
                        style = Orrery.type.caption.copy(color = colors.ink),
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.weight(1f),
                    )
                    Spacer(Modifier.width(8.dp))
                    Text(text = elapsedText(shortElapsed(bar.lengthMs)), style = Orrery.type.caption.copy(fontSize = Orrery.type.caption.fontSize * 0.92f))
                    Spacer(Modifier.width(6.dp))
                    RailChip(bar.rail, dense = true)
                }
                Spacer(Modifier.height(3.dp))
                OrreryTrackBar(
                    startFraction = timeline.startFraction(bar),
                    widthFraction = timeline.widthFraction(bar),
                    color = railLook(bar.rail).tone.resolve(colors),
                )
            }
        }
    }
}
