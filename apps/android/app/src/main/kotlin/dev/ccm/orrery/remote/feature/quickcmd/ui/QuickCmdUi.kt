package dev.ccm.orrery.remote.feature.quickcmd.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.PushPin
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Bolt
import androidx.compose.material.icons.rounded.MoreVert
import androidx.compose.material.icons.rounded.PushPin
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
import dev.ccm.orrery.remote.core.kit.ListRow
import dev.ccm.orrery.remote.core.kit.OrreryBottomSheet
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryDialog
import dev.ccm.orrery.remote.core.kit.OrreryFilterChip
import dev.ccm.orrery.remote.core.kit.OrreryIconButton
import dev.ccm.orrery.remote.core.kit.OrreryTextField
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.prompts.api.SavedPrompt
import dev.ccm.orrery.remote.feature.quickcmd.domain.pinnedFirst

class QuickBarActions(
    val onRun: (SavedPrompt) -> Unit,
    val onOpenAll: () -> Unit,
)

@Composable
fun QuickBar(commands: List<SavedPrompt>, pins: Set<String>, enabled: Boolean, actions: QuickBarActions, modifier: Modifier = Modifier) {
    val description = stringResource(R.string.quick_bar)
    val pinned = commands.filter { it.id in pins }
    LazyRow(
        modifier = modifier.fillMaxWidth().padding(vertical = 4.dp).semantics { contentDescription = description }.testTag("quick-bar"),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        item(key = "all") {
            OrreryFilterChip(
                label = stringResource(R.string.quick_chip),
                selected = false,
                onClick = actions.onOpenAll,
                leading = { Icon(Icons.Rounded.Bolt, contentDescription = null, tint = Orrery.colors.accentInk) },
                modifier = Modifier.testTag("quick-open"),
            )
        }
        items(pinned, key = { it.id }) { command ->
            OrreryFilterChip(
                label = command.title,
                selected = false,
                onClick = { actions.onRun(command) },
                enabled = enabled,
                modifier = Modifier.widthIn(max = 200.dp).testTag("quick-chip-${command.id}"),
            )
        }
    }
}

class QuickSheetActions(
    val onRun: (SavedPrompt) -> Unit,
    val onPin: (SavedPrompt) -> Unit,
    val onMore: (SavedPrompt) -> Unit,
    val onAdd: () -> Unit,
    val onDismiss: () -> Unit,
)

@Composable
fun QuickSheet(commands: List<SavedPrompt>, pins: Set<String>, enabled: Boolean, actions: QuickSheetActions) {
    OrreryBottomSheet(actions.onDismiss) { QuickSheetBody(commands, pins, enabled, actions) }
}

@Composable
fun QuickSheetBody(commands: List<SavedPrompt>, pins: Set<String>, enabled: Boolean, actions: QuickSheetActions) {
    Column(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.padding(start = 6.dp, top = 4.dp)) {
            Text(stringResource(R.string.quick_title), style = Orrery.type.title, modifier = Modifier.weight(1f))
            OrreryIconButton(
                icon = Icons.Rounded.Add,
                contentDescription = stringResource(R.string.quick_add),
                onClick = actions.onAdd,
                modifier = Modifier.testTag("quick-add"),
            )
        }
        Text(stringResource(R.string.quick_vars_hint), style = Orrery.type.caption.copy(color = Orrery.colors.inkMuted), modifier = Modifier.padding(start = 6.dp))
        if (commands.isEmpty()) {
            Text(
                stringResource(R.string.quick_empty),
                style = Orrery.type.body.copy(color = Orrery.colors.inkMuted),
                modifier = Modifier.padding(6.dp).testTag("quick-empty"),
            )
        }
        LazyColumn(Modifier.heightIn(max = 420.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            items(pinnedFirst(commands, pins), key = { it.id }) { command ->
                QuickRow(command, command.id in pins, enabled, actions)
            }
        }
    }
}

@Composable
private fun QuickRow(command: SavedPrompt, pinned: Boolean, enabled: Boolean, actions: QuickSheetActions) {
    ListRow(
        title = command.title,
        subtitle = command.insertText.lines().firstOrNull()?.take(PREVIEW_CHARS),
        enabled = enabled,
        trailing = {
            Row(verticalAlignment = Alignment.CenterVertically) {
                OrreryIconButton(
                    icon = if (pinned) Icons.Rounded.PushPin else Icons.Outlined.PushPin,
                    contentDescription = stringResource(if (pinned) R.string.quick_unpin else R.string.quick_pin),
                    onClick = { actions.onPin(command) },
                    tint = if (pinned) Orrery.colors.accent else Orrery.colors.inkMuted,
                    modifier = Modifier.testTag("quick-pin-${command.id}"),
                )
                OrreryIconButton(
                    icon = Icons.Rounded.MoreVert,
                    contentDescription = stringResource(R.string.quick_more),
                    onClick = { actions.onMore(command) },
                    modifier = Modifier.testTag("quick-more-${command.id}"),
                )
            }
        },
        onClick = { actions.onRun(command) },
        modifier = Modifier.testTag("quick-row-${command.id}"),
    )
}

@Composable
fun QuickAskDialog(ask: QuickAsk, onFill: (String, String) -> Unit, onSend: () -> Unit, onDismiss: () -> Unit) {
    OrreryDialog(
        onDismiss = onDismiss,
        title = stringResource(R.string.quick_ask_title),
        body = ask.command.title,
        content = { QuickAskFields(ask, onFill) },
    ) {
        OrreryButton(label = stringResource(R.string.cancel), onClick = onDismiss, kind = ButtonKind.Ghost, expand = false, modifier = Modifier.testTag("quick-ask-cancel"))
        OrreryButton(
            label = stringResource(R.string.quick_ask_send),
            onClick = if (ask.complete) onSend else null,
            expand = false,
            modifier = Modifier.testTag("quick-ask-send"),
        )
    }
}

private const val PREVIEW_CHARS = 80

@Composable
fun QuickAskFields(ask: QuickAsk, onFill: (String, String) -> Unit) {
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        for (name in ask.missing) {
            OrreryTextField(
                value = ask.values[name].orEmpty(),
                onValueChange = { onFill(name, it) },
                label = stringResource(R.string.quick_ask_field, name),
                modifier = Modifier.testTag("quick-var-$name"),
            )
        }
    }
}
