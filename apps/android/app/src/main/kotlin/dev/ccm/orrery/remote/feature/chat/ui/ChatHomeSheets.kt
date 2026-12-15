package dev.ccm.orrery.remote.feature.chat.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.FolderOpen
import androidx.compose.material.icons.outlined.SpaceDashboard
import androidx.compose.material.icons.outlined.Tune
import androidx.compose.material.icons.rounded.ChevronRight
import androidx.compose.material.icons.rounded.Folder
import androidx.compose.material.icons.rounded.Star
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.ListRow
import dev.ccm.orrery.remote.core.kit.OrreryBottomSheet
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryFilterChip
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.chat.domain.ProjectChoice
import dev.ccm.orrery.remote.feature.chat.domain.baseName

class MoreActions(
    val onWorkspace: (() -> Unit)? = null,
    val onTools: ((String) -> Unit)? = null,
    val onSettings: (() -> Unit)? = null,
)

@Composable
fun ChatMoreSheet(actions: MoreActions, root: String?, onDismiss: () -> Unit) {
    val chevron: @Composable () -> Unit = { Icon(Icons.Rounded.ChevronRight, contentDescription = null, tint = Orrery.colors.inkMuted) }
    OrreryBottomSheet(onDismiss = onDismiss) {
        SheetTitle(stringResource(R.string.chat_more_title))
        Column(Modifier.padding(horizontal = Orrery.shape.pad), verticalArrangement = Arrangement.spacedBy(Orrery.shape.gap)) {
            actions.onWorkspace?.let { open ->
                ListRow(
                    title = stringResource(R.string.nav_workspace),
                    leading = { Icon(Icons.Outlined.SpaceDashboard, contentDescription = null, tint = Orrery.colors.inkMuted) },
                    trailing = chevron,
                    onClick = { onDismiss(); open() },
                    modifier = Modifier.testTag("home-more-workspace"),
                )
            }
            val tools = actions.onTools
            if (tools != null && root != null) {
                ListRow(
                    title = stringResource(R.string.chat_tools),
                    subtitle = baseName(root),
                    leading = { Icon(Icons.Outlined.FolderOpen, contentDescription = null, tint = Orrery.colors.inkMuted) },
                    trailing = chevron,
                    onClick = { onDismiss(); tools(root) },
                    modifier = Modifier.testTag("home-more-tools"),
                )
            }
            actions.onSettings?.let { open ->
                ListRow(
                    title = stringResource(R.string.nav_settings),
                    leading = { Icon(Icons.Outlined.Tune, contentDescription = null, tint = Orrery.colors.inkMuted) },
                    trailing = chevron,
                    onClick = { onDismiss(); open() },
                    modifier = Modifier.testTag("home-more-settings"),
                )
            }
            Spacer(Modifier.height(8.dp))
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun NewSessionSheet(
    choices: List<ProjectChoice>,
    initial: String?,
    onPick: (preset: String, dir: String) -> Unit,
    onAdvanced: () -> Unit,
    onDismiss: () -> Unit,
) {
    var dir by rememberSaveable { mutableStateOf(initial ?: choices.firstOrNull()?.dir) }
    OrreryBottomSheet(onDismiss = onDismiss) {
        SheetTitle(stringResource(R.string.chat_new_session))
        Column(Modifier.padding(horizontal = Orrery.shape.pad), verticalArrangement = Arrangement.spacedBy(Orrery.shape.gap)) {
            for ((preset, label) in listOf("claude" to "Claude", "codex" to "Codex", "shell" to stringResource(R.string.chat_new_shell))) {
                ListRow(
                    title = label,
                    leading = { ChatGlyph(preset, size = 36.dp, avatar = true) },
                    enabled = dir != null,
                    onClick = { dir?.let { onPick(preset, it) } },
                    modifier = Modifier.testTag("new-$preset"),
                )
            }
            Text(text = stringResource(R.string.chat_where), style = Orrery.type.body, modifier = Modifier.padding(start = 6.dp, top = 6.dp))
            if (choices.isEmpty()) Text(text = stringResource(R.string.no_projects), style = Orrery.type.body, modifier = Modifier.padding(horizontal = 6.dp))
            FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                for (choice in choices) {
                    OrreryFilterChip(
                        label = choice.label,
                        selected = choice.dir == dir,
                        onClick = { dir = choice.dir },
                        leading = { Icon(if (choice.favorite) Icons.Rounded.Star else Icons.Rounded.Folder, contentDescription = null, tint = Orrery.colors.inkMuted) },
                        modifier = Modifier.testTag("new-project-${choice.dir}"),
                    )
                }
            }
            OrreryButton(label = stringResource(R.string.chat_new_advanced), onClick = onAdvanced, kind = ButtonKind.Ghost, expand = false, modifier = Modifier.testTag("new-advanced"))
            Spacer(Modifier.height(8.dp))
        }
    }
}

@Composable
private fun SheetTitle(text: String) {
    Text(text = text, style = Orrery.type.title, modifier = Modifier.padding(start = 20.dp, top = 4.dp, end = 20.dp, bottom = 8.dp))
}
