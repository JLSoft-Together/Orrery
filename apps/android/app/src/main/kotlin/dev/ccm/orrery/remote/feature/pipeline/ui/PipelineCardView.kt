package dev.ccm.orrery.remote.feature.pipeline.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Lock
import androidx.compose.material.icons.outlined.OpenInNew
import androidx.compose.material.icons.rounded.Autorenew
import androidx.compose.material.icons.rounded.CallMerge
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.RadioButtonUnchecked
import androidx.compose.material.icons.rounded.Schedule
import androidx.compose.material.icons.rounded.WarningAmber
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.ChipTone
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryCard
import dev.ccm.orrery.remote.core.kit.OrreryChip
import dev.ccm.orrery.remote.core.kit.resolve
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.pipeline.domain.PipelineCard
import dev.ccm.orrery.remote.feature.pipeline.domain.PipelineColumn
import dev.ccm.orrery.remote.feature.pipeline.domain.ReasonKind

@Composable
fun columnLabel(column: PipelineColumn): String = stringResource(
    when (column) {
        PipelineColumn.Waiting -> R.string.pip_col_waiting
        PipelineColumn.Running -> R.string.pip_col_running
        PipelineColumn.Todo -> R.string.pip_col_todo
        PipelineColumn.Done -> R.string.pip_col_done
    },
)

fun columnTone(card: PipelineCard): ChipTone = when {
    card.isProblem -> ChipTone.Error
    else -> when (card.column) {
        PipelineColumn.Waiting -> ChipTone.Waiting
        PipelineColumn.Running -> ChipTone.Working
        PipelineColumn.Todo -> ChipTone.Idle
        PipelineColumn.Done -> ChipTone.Done
    }
}

fun columnIcon(card: PipelineCard): ImageVector = when {
    card.isProblem -> Icons.Rounded.WarningAmber
    else -> when (card.column) {
        PipelineColumn.Waiting -> Icons.Rounded.Schedule
        PipelineColumn.Running -> Icons.Rounded.Autorenew
        PipelineColumn.Todo -> Icons.Rounded.RadioButtonUnchecked
        PipelineColumn.Done -> Icons.Rounded.Check
    }
}

@Composable
fun reasonText(card: PipelineCard): String? {
    val note = card.reasonNote.orEmpty()
    return when (card.reason) {
        ReasonKind.Gate -> stringResource(R.string.pip_reason_gate, note)
        ReasonKind.Failed -> if (note.isEmpty()) stringResource(R.string.pip_reason_failed_bare) else stringResource(R.string.pip_reason_failed, note)
        ReasonKind.Stopped -> stringResource(R.string.pip_reason_stopped)
        ReasonKind.Agent -> stringResource(R.string.pip_reason_agent)
        ReasonKind.Partial -> stringResource(R.string.pip_reason_partial)
        ReasonKind.Blocked -> stringResource(R.string.pip_reason_blocked)
        null -> null
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun PipelineCardView(
    card: PipelineCard,
    canMerge: Boolean,
    merging: Boolean,
    onOpen: (() -> Unit)?,
    onMerge: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val colors = Orrery.colors
    val reason = reasonText(card)
    val diff = card.diff
    val tone = columnTone(card)
    OrreryCard(modifier.fillMaxWidth().testTag("pipeline-card-${card.id}")) {
        Column(Modifier.fillMaxWidth()) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text(card.label, style = Orrery.type.title, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.weight(1f))
                Spacer(Modifier.width(8.dp))
                OrreryChip(tone = tone, label = columnLabel(card.column), icon = columnIcon(card), dense = true)
            }
            Text(card.project, style = Orrery.type.caption, maxLines = 1, modifier = Modifier.padding(top = 2.dp))
            if (reason != null) {
                Text(
                    reason,
                    style = Orrery.type.body.copy(color = tone.resolve(colors)),
                    modifier = Modifier.padding(top = 6.dp).testTag("pipeline-reason-${card.id}"),
                )
            }
            if (card.note != null && card.reason == null) {
                Text(card.note, style = Orrery.type.caption, maxLines = 3, overflow = TextOverflow.Ellipsis, modifier = Modifier.padding(top = 6.dp))
            }
            if (diff != null && diff.files > 0) {
                Text(stringResource(R.string.pip_diff_stat, diff.files, diff.added, diff.removed), style = Orrery.type.mono, modifier = Modifier.padding(top = 6.dp))
            }
            if (onOpen != null || card.canMerge) {
                FlowRow(
                    modifier = Modifier.padding(top = 8.dp),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    if (onOpen != null) {
                        OrreryButton(
                            label = stringResource(R.string.pip_open_pane),
                            onClick = onOpen,
                            icon = Icons.Outlined.OpenInNew,
                            kind = ButtonKind.Secondary,
                            expand = false,
                            modifier = Modifier.testTag("pipeline-open-${card.id}"),
                        )
                    }
                    if (card.canMerge) {
                        OrreryButton(
                            label = stringResource(R.string.pip_merge),
                            onClick = if (canMerge && !merging) onMerge else null,
                            icon = Icons.Rounded.CallMerge,
                            kind = ButtonKind.Secondary,
                            loading = merging,
                            expand = false,
                            modifier = Modifier.testTag("pipeline-merge-${card.id}"),
                        )
                    }
                }
            }
            if (card.canMerge && !canMerge) {
                Row(Modifier.padding(top = 4.dp), verticalAlignment = Alignment.CenterVertically) {
                    Icon(Icons.Outlined.Lock, contentDescription = null, tint = colors.inkMuted, modifier = Modifier.size(14.dp))
                    Spacer(Modifier.width(4.dp))
                    Text(stringResource(R.string.pip_need_full), style = Orrery.type.caption, modifier = Modifier.weight(1f))
                }
            }
        }
    }
}
