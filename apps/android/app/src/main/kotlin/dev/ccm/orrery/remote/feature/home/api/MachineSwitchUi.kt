package dev.ccm.orrery.remote.feature.home.api

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Dashboard
import androidx.compose.material.icons.rounded.ExpandMore
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.key
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.CountBadge
import dev.ccm.orrery.remote.core.kit.LinkDot
import dev.ccm.orrery.remote.core.kit.ListRow
import dev.ccm.orrery.remote.core.kit.OrreryBottomSheet
import dev.ccm.orrery.remote.core.kit.linkLabel
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.home.domain.othersWaiting
import dev.ccm.orrery.remote.remote.link.LinkStatus

@Composable
fun MachineSwitchChip(rows: List<SwitchRow>, onClick: () -> Unit, modifier: Modifier = Modifier) {
    val colors = Orrery.colors
    val current = rows.firstOrNull { it.current }
    val others = othersWaiting(rows)
    Row(
        modifier = modifier
            .background(colors.raised, CircleShape)
            .clickable(role = Role.Button, onClick = onClick)
            .testTag("machine-switch-chip")
            .padding(start = 10.dp, top = 6.dp, end = 8.dp, bottom = 6.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        LinkDot(current?.status ?: LinkStatus.Idle)
        Spacer(Modifier.width(8.dp))
        Text(text = current?.label.orEmpty(), style = Orrery.type.bodyStrong, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.weight(1f, fill = false))
        if (others > 0) {
            Spacer(Modifier.width(6.dp))
            CountBadge(others, Modifier.testTag("machine-switch-others"))
        }
        Icon(Icons.Rounded.ExpandMore, contentDescription = stringResource(R.string.switch_machine_tooltip), modifier = Modifier.padding(start = 2.dp), tint = colors.inkMuted)
    }
}

@Composable
fun MachineSwitchSheet(rows: List<SwitchRow>, onPick: (String) -> Unit, onStates: () -> Unit, onDismiss: () -> Unit) {
    OrreryBottomSheet(onDismiss = onDismiss) {
        Text(
            text = stringResource(R.string.switch_machine_title),
            style = Orrery.type.title,
            modifier = Modifier.padding(start = 20.dp, top = 4.dp, end = 20.dp, bottom = 8.dp),
        )
        Column(verticalArrangement = Arrangement.spacedBy(Orrery.shape.gap), modifier = Modifier.padding(horizontal = Orrery.shape.pad)) {
            for (row in rows) {
                key(row.id) {
                    ListRow(
                        title = row.label,
                        subtitle = if (row.current) stringResource(R.string.switch_machine_current) else linkLabel(row.link),
                        selected = row.current,
                        leading = { LinkDot(row.status) },
                        trailing = if (row.waiting > 0) ({ CountBadge(row.waiting) }) else null,
                        onClick = { onPick(row.id) },
                        modifier = Modifier.testTag("machine-switch-${row.id}"),
                    )
                }
            }
            ListRow(
                title = stringResource(R.string.ms_title),
                leading = { Icon(Icons.Outlined.Dashboard, contentDescription = null, tint = Orrery.colors.inkMuted) },
                onClick = onStates,
                modifier = Modifier.testTag("machine-switch-states"),
            )
            Spacer(Modifier.padding(bottom = 8.dp))
        }
    }
}
