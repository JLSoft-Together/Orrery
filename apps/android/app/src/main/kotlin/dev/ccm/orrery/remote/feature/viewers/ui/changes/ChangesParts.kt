package dev.ccm.orrery.remote.feature.viewers.ui.changes

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.Remove
import androidx.compose.material.icons.automirrored.rounded.Undo
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.ConfirmDialog
import dev.ccm.orrery.remote.core.kit.ListRow
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryIconButton
import dev.ccm.orrery.remote.core.kit.OrreryTextField
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.viewers.domain.ChangeEntry
import dev.ccm.orrery.remote.feature.viewers.domain.baseName

data class RowActions(
    val onOpen: () -> Unit,
    val onToggle: () -> Unit,
    val onDiscard: (() -> Unit)?,
)

@Composable
fun SectionHeader(title: String, actionLabel: String, onAction: () -> Unit, enabled: Boolean, tag: String) {
    Row(Modifier.fillMaxWidth().padding(top = 8.dp), verticalAlignment = Alignment.CenterVertically) {
        Text(
            title,
            style = Orrery.type.caption.copy(color = Orrery.colors.inkMuted, fontWeight = FontWeight.Bold),
            modifier = Modifier.weight(1f),
        )
        OrreryButton(
            label = actionLabel,
            onClick = if (enabled) onAction else null,
            kind = ButtonKind.Ghost,
            expand = false,
            modifier = Modifier.testTag(tag),
        )
    }
}

@Composable
fun ChangeRow(entry: ChangeEntry, staged: Boolean, reviewed: Boolean, enabled: Boolean, actions: RowActions) {
    val slash = entry.path.lastIndexOf('/')
    val dir = if (slash > 0) entry.path.substring(0, slash) else null
    val tone = markColor(entry.mark)
    ListRow(
        title = baseName(entry.path),
        subtitle = dir,
        leading = {
            Box(Modifier.size(22.dp).clip(RoundedCornerShape(6.dp)).background(tone.copy(alpha = 0.16f)), contentAlignment = Alignment.Center) {
                Text(entry.mark, style = Orrery.type.caption.copy(color = tone, fontWeight = FontWeight.ExtraBold))
            }
        },
        trailing = { RowTrailing(entry, staged, reviewed, enabled, actions) },
        onClick = actions.onOpen,
        modifier = Modifier.testTag("changes-row-${entry.path}"),
    )
}

@Composable
private fun RowTrailing(entry: ChangeEntry, staged: Boolean, reviewed: Boolean, enabled: Boolean, actions: RowActions) {
    Row(verticalAlignment = Alignment.CenterVertically) {
        val added = entry.added
        val removed = entry.removed
        if (added != null && removed != null && !entry.binary) {
            Text("+$added", style = Orrery.type.caption.copy(color = Orrery.colors.diffAdd))
            Text("-$removed", style = Orrery.type.caption.copy(color = Orrery.colors.diffDel), modifier = Modifier.padding(start = 6.dp))
        }
        if (reviewed) {
            Icon(
                Icons.Rounded.CheckCircle,
                contentDescription = stringResource(R.string.review_seen),
                tint = Orrery.colors.accent,
                modifier = Modifier.padding(start = 8.dp).size(18.dp).testTag("changes-seen-${entry.path}"),
            )
        }
        val discard = actions.onDiscard
        if (discard != null) {
            OrreryIconButton(
                icon = Icons.AutoMirrored.Rounded.Undo,
                contentDescription = stringResource(R.string.v_discard_changes),
                onClick = discard,
                tint = Orrery.colors.error,
                enabled = enabled,
                modifier = Modifier.testTag("changes-discard-${entry.path}"),
            )
        }
        OrreryIconButton(
            icon = if (staged) Icons.Rounded.Remove else Icons.Rounded.Add,
            contentDescription = stringResource(if (staged) R.string.v_unstage else R.string.v_stage),
            onClick = actions.onToggle,
            enabled = enabled,
            modifier = Modifier.testTag("changes-${if (staged) "unstage" else "stage"}-${entry.path}"),
        )
    }
}

@Composable
fun CommitBar(ui: CommitUi, enabled: Boolean, canCommit: Boolean, onMessage: (String) -> Unit, onCommit: () -> Unit, modifier: Modifier = Modifier) {
    Column(modifier.fillMaxWidth().background(Orrery.colors.surface).navigationBarsPadding().imePadding()) {
        HorizontalDivider(color = Orrery.colors.line)
        Row(
            Modifier.padding(start = 12.dp, end = 12.dp, top = 8.dp, bottom = 8.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.Top,
        ) {
            OrreryTextField(
                value = ui.message,
                onValueChange = onMessage,
                placeholder = stringResource(R.string.v_commit_message),
                singleLine = false,
                maxLines = 4,
                enabled = enabled && !ui.committing,
                modifier = Modifier.weight(1f).testTag("commit-message"),
            )
            OrreryButton(
                label = stringResource(R.string.v_commit),
                onClick = if (enabled && canCommit) onCommit else null,
                loading = ui.committing,
                expand = false,
                modifier = Modifier.padding(top = 4.dp).testTag("commit-button"),
            )
        }
    }
}

@Composable
fun DiscardDialog(entry: ChangeEntry, onConfirm: () -> Unit, onDismiss: () -> Unit) {
    ConfirmDialog(
        title = stringResource(R.string.v_discard_file_title, baseName(entry.path)),
        body = stringResource(R.string.v_discard_file_body),
        confirmLabel = stringResource(R.string.v_discard_changes),
        cancelLabel = stringResource(R.string.cancel),
        onConfirm = onConfirm,
        onDismiss = onDismiss,
        danger = true,
    )
}

@Composable
fun markColor(mark: String): Color = when (mark) {
    "A", "?" -> Orrery.colors.done
    "D", "!" -> Orrery.colors.error
    else -> Orrery.colors.waiting
}
