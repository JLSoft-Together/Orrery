package dev.ccm.orrery.remote.feature.chat.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.FolderOpen
import androidx.compose.material.icons.outlined.Tune
import androidx.compose.material.icons.rounded.Terminal
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ListRow
import dev.ccm.orrery.remote.core.kit.OrreryBottomSheet
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.chat.domain.baseName

class SessionSheetActions(
    val onTerminal: (() -> Unit)?,
    val onPaneActions: (() -> Unit)?,
    val onTools: ((String) -> Unit)? = null,
)

@Composable
fun ChatSessionSheet(title: String, root: String?, actions: SessionSheetActions, onDismiss: () -> Unit) {
    val muted = Orrery.colors.inkMuted
    OrreryBottomSheet(onDismiss = onDismiss) {
        SheetTitle(title)
        Column(Modifier.padding(horizontal = Orrery.shape.pad), verticalArrangement = Arrangement.spacedBy(Orrery.shape.gap)) {
            actions.onTerminal?.let { open ->
                ListRow(
                    title = stringResource(R.string.chat_view_terminal),
                    leading = { Icon(Icons.Rounded.Terminal, contentDescription = null, tint = muted) },
                    onClick = { onDismiss(); open() },
                    modifier = Modifier.testTag("chat-sheet-terminal"),
                )
            }
            val tools = actions.onTools
            if (tools != null && root != null) {
                ListRow(
                    title = stringResource(R.string.chat_tools),
                    subtitle = baseName(root),
                    leading = { Icon(Icons.Outlined.FolderOpen, contentDescription = null, tint = muted) },
                    onClick = { onDismiss(); tools(root) },
                    modifier = Modifier.testTag("chat-sheet-tools"),
                )
            }
            actions.onPaneActions?.let { open ->
                ListRow(
                    title = stringResource(R.string.chat_pane_actions),
                    leading = { Icon(Icons.Outlined.Tune, contentDescription = null, tint = muted) },
                    onClick = { onDismiss(); open() },
                    modifier = Modifier.testTag("chat-sheet-pane"),
                )
            }
            Spacer(Modifier.height(12.dp))
        }
    }
}

@Composable
fun ChatPlusSheet(cwd: String?, onNewShell: (String) -> Unit, onTerminal: () -> Unit, onDismiss: () -> Unit) {
    val muted = Orrery.colors.inkMuted
    OrreryBottomSheet(onDismiss = onDismiss) {
        SheetTitle(stringResource(R.string.chat_plus))
        Column(Modifier.padding(horizontal = Orrery.shape.pad), verticalArrangement = Arrangement.spacedBy(Orrery.shape.gap)) {
            if (cwd != null) {
                ListRow(
                    title = stringResource(R.string.chat_new_shell),
                    subtitle = baseName(cwd),
                    leading = { ChatGlyph("shell") },
                    onClick = { onDismiss(); onNewShell(cwd) },
                    modifier = Modifier.testTag("chat-plus-shell"),
                )
            }
            ListRow(
                title = stringResource(R.string.chat_view_terminal),
                leading = { Icon(Icons.Rounded.Terminal, contentDescription = null, tint = muted) },
                onClick = { onDismiss(); onTerminal() },
                modifier = Modifier.testTag("chat-plus-terminal"),
            )
            Spacer(Modifier.height(12.dp))
        }
    }
}

@Composable
private fun SheetTitle(text: String) {
    Text(
        text = text,
        style = Orrery.type.title,
        maxLines = 1,
        overflow = TextOverflow.Ellipsis,
        modifier = Modifier.padding(start = 20.dp, top = 4.dp, end = 20.dp, bottom = 8.dp),
    )
}
