package dev.ccm.orrery.remote.feature.chat.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.CheckBox
import androidx.compose.material.icons.outlined.CheckBoxOutlineBlank
import androidx.compose.material.icons.outlined.Lock
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.FormatListBulleted
import androidx.compose.material.icons.rounded.Schedule
import androidx.compose.material.icons.rounded.Terminal
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryCard
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.remote.command.RemoteMenu
import dev.ccm.orrery.remote.remote.command.RemoteMenuItem
import dev.ccm.orrery.remote.remote.command.RemoteMenuKind

class AskActions(
    val onPick: (RemoteMenuItem) -> Unit,
    val onTerminal: () -> Unit,
)

fun RemoteMenu.isPermission(): Boolean = kind == RemoteMenuKind.Permission || kind == RemoteMenuKind.CodexApproval

@Composable
fun AskCard(
    menu: RemoteMenu,
    enabled: Boolean,
    actions: AskActions,
    modifier: Modifier = Modifier,
    command: String? = null,
    sentLabel: String? = null,
) {
    if (sentLabel != null) {
        SentLine(sentLabel, modifier)
        return
    }
    val permission = menu.isPermission()
    val title = menu.question.ifEmpty { stringResource(if (permission) R.string.chat_ask_permission else R.string.chat_ask_choose) }
    AskFrame(
        icon = if (permission) Icons.Outlined.Lock else Icons.Rounded.FormatListBulleted,
        title = title,
        modifier = modifier.testTag("chat-ask"),
    ) {
        if (permission && !command.isNullOrEmpty()) {
            val form = remember { RoundedCornerShape(14.dp) }
            Text(
                text = command,
                style = Orrery.type.mono,
                modifier = Modifier.padding(top = 12.dp).fillMaxWidth().background(Orrery.colors.well, form).padding(horizontal = 14.dp, vertical = 10.dp),
            )
        }
        Spacer(Modifier.height(12.dp))
        Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
            menu.items.forEachIndexed { position, item ->
                AskButton(item, numbered = !permission, primary = if (permission) position == 0 else item.submit, enabled = enabled, actions = actions)
            }
        }
    }
}

@Composable
private fun AskButton(item: RemoteMenuItem, numbered: Boolean, primary: Boolean, enabled: Boolean, actions: AskActions) {
    val terminal = item.other || !item.plainChoice
    val label = when {
        item.other -> "${item.label} (${stringResource(R.string.chat_open_terminal)})"
        numbered && item.checked == null -> "${item.index}. ${item.label}"
        else -> item.label
    }
    val icon: ImageVector? = when {
        item.checked == true -> Icons.Outlined.CheckBox
        item.checked == false -> Icons.Outlined.CheckBoxOutlineBlank
        item.other -> Icons.Rounded.Terminal
        else -> null
    }
    OrreryButton(
        label = label,
        onClick = if (enabled) ({ if (terminal) actions.onTerminal() else actions.onPick(item) }) else null,
        icon = icon,
        kind = if (primary) ButtonKind.Primary else ButtonKind.Secondary,
        modifier = Modifier.testTag("chat-menu-${item.index}"),
    )
}

@Composable
fun AskFrame(icon: ImageVector, title: String, modifier: Modifier = Modifier, content: @Composable () -> Unit) {
    val tone = Orrery.colors.waiting
    OrreryCard(modifier.fillMaxWidth(), muted = true, padding = PaddingValues(16.dp)) {
        Column(Modifier.fillMaxWidth()) {
            Row(verticalAlignment = Alignment.Top) {
                Icon(icon, contentDescription = null, modifier = Modifier.padding(top = 2.dp).size(16.dp), tint = tone)
                Spacer(Modifier.width(8.dp))
                Text(text = title, style = Orrery.type.bodyStrong.copy(color = tone), modifier = Modifier.weight(1f))
            }
            content()
        }
    }
}

@Composable
fun WaitCard(title: String, onTerminal: () -> Unit, modifier: Modifier = Modifier) {
    AskFrame(icon = Icons.Rounded.Schedule, title = title, modifier = modifier.testTag("chat-wait")) {
        Spacer(Modifier.height(12.dp))
        OrreryButton(
            label = stringResource(R.string.chat_open_terminal),
            onClick = onTerminal,
            icon = Icons.Rounded.Terminal,
            kind = ButtonKind.Secondary,
            modifier = Modifier.testTag("chat-wait-terminal"),
        )
    }
}

@Composable
fun SentLine(label: String, modifier: Modifier = Modifier) {
    Row(modifier.fillMaxWidth().testTag("chat-sent"), horizontalArrangement = Arrangement.Center, verticalAlignment = Alignment.CenterVertically) {
        Icon(Icons.Rounded.Check, contentDescription = null, modifier = Modifier.size(14.dp), tint = Orrery.colors.done)
        Spacer(Modifier.width(6.dp))
        Text(text = stringResource(R.string.chat_sent, label), style = Orrery.type.caption, textAlign = TextAlign.Center, modifier = Modifier.weight(1f, fill = false))
    }
}
