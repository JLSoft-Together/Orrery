package dev.ccm.orrery.remote.feature.home.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Bedtime
import androidx.compose.material.icons.outlined.FrontHand
import androidx.compose.material.icons.rounded.Autorenew
import androidx.compose.material.icons.rounded.Computer
import androidx.compose.material.icons.rounded.MoreVert
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.quantityResource
import dev.ccm.orrery.remote.core.kit.ChipTone
import dev.ccm.orrery.remote.core.kit.ConnectionBanner
import dev.ccm.orrery.remote.core.kit.LinkPill
import dev.ccm.orrery.remote.core.kit.OrreryCard
import dev.ccm.orrery.remote.core.kit.OrreryChip
import dev.ccm.orrery.remote.core.kit.OrreryIconButton
import dev.ccm.orrery.remote.core.kit.OrreryIconTile
import dev.ccm.orrery.remote.core.kit.quietSize
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.home.domain.CardLine
import dev.ccm.orrery.remote.feature.home.domain.MachineCardModel

@Composable
private fun cardLineText(line: CardLine): String? = when (line) {
    CardLine.Hidden -> null
    is CardLine.Panes -> quantityResource(R.plurals.panes_count, line.count, R.string.panes_count_zero)
    is CardLine.OldData -> stringResource(R.string.last_seen_at, line.clock)
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun MachineCard(
    card: MachineCardModel,
    nowMillis: Long,
    onOpen: () -> Unit,
    onMenu: () -> Unit,
    onRename: () -> Unit,
    onRetryNow: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val line = cardLineText(card.line)
    OrreryCard(modifier = modifier.fillMaxWidth().testTag("machine-card-${card.id}"), onClick = onOpen, onLongClick = onRename) {
        Column(Modifier.fillMaxWidth().quietSize()) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                OrreryIconTile(Icons.Rounded.Computer, card.active)
                Spacer(Modifier.width(Orrery.spacing.md))
                Column(Modifier.weight(1f)) {
                    Text(card.title, style = Orrery.type.titleSmall, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    if (line != null) Text(line, style = Orrery.type.caption)
                    if (card.originalName != null) {
                        Text(
                            stringResource(R.string.machine_original, card.originalName),
                            style = Orrery.type.caption.copy(color = Orrery.colors.inkFaint),
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                }
                Spacer(Modifier.width(Orrery.spacing.sm))
                if (card.link != null) LinkPill(card.link)
                OrreryIconButton(
                    icon = Icons.Rounded.MoreVert,
                    contentDescription = stringResource(R.string.more),
                    onClick = onMenu,
                    tint = Orrery.colors.inkMuted,
                    modifier = Modifier.testTag("machine-menu-${card.id}"),
                )
            }
            if (card.tally.chipTotal > 0) {
                FlowRow(
                    modifier = Modifier.padding(top = 10.dp),
                    horizontalArrangement = Arrangement.spacedBy(Orrery.spacing.sm),
                    verticalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    if (card.tally.working > 0) {
                        OrreryChip(ChipTone.Working, stringResource(R.string.running_count, card.tally.working), icon = Icons.Rounded.Autorenew)
                    }
                    if (card.tally.needs > 0) {
                        OrreryChip(ChipTone.Waiting, stringResource(R.string.needs_you_count, card.tally.needs), icon = Icons.Outlined.FrontHand)
                    }
                    if (card.tally.idle > 0) {
                        OrreryChip(ChipTone.Idle, stringResource(R.string.idle_count, card.tally.idle), icon = Icons.Outlined.Bedtime)
                    }
                }
            }
            if (card.showsBanner && card.link != null) {
                Spacer(Modifier.padding(top = 10.dp))
                ConnectionBanner(link = card.link, nowMillis = nowMillis, onRetryNow = onRetryNow)
            }
        }
    }
}

