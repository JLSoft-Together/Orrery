package dev.ccm.orrery.remote.feature.chat.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.feature.chat.domain.RowMenuPlan
import dev.ccm.orrery.remote.remote.command.RemoteMenuItem

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun RowMenuReply(
    plan: RowMenuPlan,
    enabled: Boolean,
    sentLabel: String?,
    onPick: (RemoteMenuItem) -> Unit,
    onOpen: () -> Unit,
    modifier: Modifier = Modifier,
) {
    if (sentLabel != null) {
        SentLine(sentLabel, modifier.testTag("row-reply-sent"))
        return
    }
    FlowRow(modifier, horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        if (!plan.inline) {
            OrreryButton(
                label = stringResource(R.string.chat_reply_open),
                onClick = onOpen,
                kind = ButtonKind.Secondary,
                expand = false,
                modifier = Modifier.testTag("row-reply-open"),
            )
        } else {
            for (choice in plan.choices) {
                OrreryButton(
                    label = choice.label,
                    onClick = if (enabled) ({ onPick(choice.item) }) else null,
                    kind = ButtonKind.Secondary,
                    expand = false,
                    modifier = Modifier.testTag("row-reply-${choice.item.index}"),
                )
            }
        }
    }
}
