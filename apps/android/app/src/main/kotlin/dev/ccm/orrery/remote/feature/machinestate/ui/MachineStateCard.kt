package dev.ccm.orrery.remote.feature.machinestate.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Timeline
import androidx.compose.material.icons.outlined.ViewAgenda
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.asString
import dev.ccm.orrery.remote.core.i18n.quantityResource
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.ErrorRetry
import dev.ccm.orrery.remote.core.kit.LinkDot
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryCard
import dev.ccm.orrery.remote.core.kit.linkLabel
import dev.ccm.orrery.remote.core.theme.Orrery

@Composable
fun MachineStateCard(card: MachineCardUi, nowMillis: Long, actions: StateActions, modifier: Modifier = Modifier) {
    val colors = Orrery.colors
    OrreryCard(modifier.fillMaxWidth().testTag("state-card-${card.id}")) {
        Column(Modifier.fillMaxWidth()) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                LinkDot(card.link.status)
                Spacer(Modifier.width(8.dp))
                Text(card.label, style = Orrery.type.title, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.weight(1f))
                Text(linkLabel(card.link), style = Orrery.type.caption)
            }
            val body = card.body
            if (body is CardBody.Loaded) {
                Row(Modifier.padding(top = 4.dp), verticalAlignment = Alignment.CenterVertically) {
                    Icon(Icons.Outlined.ViewAgenda, contentDescription = null, tint = colors.inkMuted, modifier = Modifier.size(14.dp))
                    Spacer(Modifier.width(4.dp))
                    Text(
                        quantityResource(R.plurals.panes_count, body.state.panes, R.string.panes_count_zero),
                        style = Orrery.type.caption,
                        modifier = Modifier.testTag("state-panes"),
                    )
                }
            }
            OrreryButton(
                label = stringResource(R.string.pip_title),
                onClick = { actions.onPipeline(card.id) },
                icon = Icons.Outlined.Timeline,
                kind = ButtonKind.Secondary,
                expand = false,
                modifier = Modifier.padding(top = 6.dp).testTag("state-pipeline-${card.id}"),
            )
            Column(Modifier.padding(top = 8.dp), verticalArrangement = Arrangement.spacedBy(0.dp)) {
                when (body) {
                    CardBody.Loading -> StateSkeleton()
                    is CardBody.Error -> ErrorRetry(body.message.asString(), { actions.onRetry(card.id) }, Modifier.testTag("state-error"))
                    is CardBody.Loaded -> {
                        if (body.state.projects.isEmpty()) {
                            Text(stringResource(R.string.ms_no_projects), style = Orrery.type.body.copy(color = colors.inkMuted))
                        }
                        for (project in body.state.projects) {
                            ProjectRow(
                                project = project,
                                canSend = card.full,
                                sending = project.name in card.sending,
                                nowMillis = nowMillis,
                                onHandoff = { actions.onHandoff(card.id, project.name) },
                            )
                        }
                    }
                }
            }
        }
    }
}
