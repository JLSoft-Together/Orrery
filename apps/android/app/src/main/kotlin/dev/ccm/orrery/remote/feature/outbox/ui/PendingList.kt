package dev.ccm.orrery.remote.feature.outbox.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.ErrorOutline
import androidx.compose.material.icons.outlined.Schedule
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.outbox.domain.PendingItem
import dev.ccm.orrery.remote.feature.outbox.domain.PendingKind

class PendingActions(
    val onEdit: (PendingItem) -> Unit,
    val onDiscard: (PendingItem) -> Unit,
    val onSendAnyway: (PendingItem) -> Unit,
)

@Composable
fun PendingList(items: List<PendingItem>, actions: PendingActions, modifier: Modifier = Modifier) {
    if (items.isEmpty()) return
    val description = stringResource(R.string.outbox_list)
    Column(
        modifier.fillMaxWidth().padding(bottom = 8.dp).semantics { contentDescription = description }.testTag("outbox-list"),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        for (item in items) PendingCard(item, actions)
    }
}

@Composable
private fun PendingCard(item: PendingItem, actions: PendingActions) {
    val colors = Orrery.colors
    val shape = RoundedCornerShape(Orrery.shape.card)
    val attention = item.kind != PendingKind.Waiting
    Column(
        Modifier
            .fillMaxWidth()
            .background(colors.surface, shape)
            .border(Orrery.shape.hairline, if (attention) colors.waiting else colors.lineStrong, shape)
            .padding(12.dp)
            .testTag("outbox-item-${item.id}"),
        verticalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            Icon(
                if (attention) Icons.Outlined.ErrorOutline else Icons.Outlined.Schedule,
                contentDescription = null,
                modifier = Modifier.size(15.dp),
                tint = if (attention) colors.waiting else colors.inkMuted,
            )
            Text(
                text = stringResource(labelOf(item.kind)),
                style = Orrery.type.caption.copy(color = if (attention) colors.waiting else colors.inkMuted),
                modifier = Modifier.testTag("outbox-label-${item.id}"),
            )
        }
        Text(item.text, style = Orrery.type.body, maxLines = 2, overflow = TextOverflow.Ellipsis)
        Row(horizontalArrangement = Arrangement.spacedBy(4.dp), modifier = Modifier.fillMaxWidth()) {
            OrreryButton(
                label = stringResource(R.string.outbox_edit),
                onClick = { actions.onEdit(item) },
                kind = ButtonKind.Secondary,
                expand = false,
                modifier = Modifier.testTag("outbox-edit-${item.id}"),
            )
            OrreryButton(
                label = stringResource(R.string.outbox_cancel),
                onClick = { actions.onDiscard(item) },
                kind = ButtonKind.Ghost,
                expand = false,
                modifier = Modifier.testTag("outbox-cancel-${item.id}"),
            )
            if (item.kind == PendingKind.Held || item.kind == PendingKind.Failed) {
                OrreryButton(
                    label = stringResource(if (item.kind == PendingKind.Held) R.string.outbox_send_anyway else R.string.outbox_retry),
                    onClick = { actions.onSendAnyway(item) },
                    expand = false,
                    modifier = Modifier.testTag("outbox-force-${item.id}"),
                )
            }
        }
    }
}

private fun labelOf(kind: PendingKind): Int = when (kind) {
    PendingKind.Waiting -> R.string.outbox_waiting
    PendingKind.Held -> R.string.outbox_held
    PendingKind.Failed -> R.string.outbox_failed
    PendingKind.Expired -> R.string.outbox_expired
    PendingKind.NeedsRole -> R.string.outbox_needs_role
}
