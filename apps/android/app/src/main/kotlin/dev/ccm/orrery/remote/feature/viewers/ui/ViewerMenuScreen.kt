package dev.ccm.orrery.remote.feature.viewers.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Checklist
import androidx.compose.material.icons.outlined.Difference
import androidx.compose.material.icons.outlined.FolderOpen
import androidx.compose.material.icons.outlined.History
import androidx.compose.material.icons.outlined.PhoneAndroid
import androidx.compose.material.icons.outlined.PlayCircleOutline
import androidx.compose.material.icons.rounded.ChevronRight
import androidx.compose.material3.Icon
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ListRow
import dev.ccm.orrery.remote.core.kit.OrreryTopBar
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.viewers.domain.ViewerTool
import dev.ccm.orrery.remote.feature.viewers.domain.baseName

fun ViewerTool.icon(): ImageVector = when (this) {
    ViewerTool.Explorer -> Icons.Outlined.FolderOpen
    ViewerTool.Changes -> Icons.Outlined.Difference
    ViewerTool.Log -> Icons.Outlined.History
    ViewerTool.Checklist -> Icons.Outlined.Checklist
    ViewerTool.Run -> Icons.Outlined.PlayCircleOutline
    ViewerTool.TestDev -> Icons.Outlined.PhoneAndroid
}

fun ViewerTool.labelRes(): Int = when (this) {
    ViewerTool.Explorer -> R.string.v_explorer
    ViewerTool.Changes -> R.string.v_changes
    ViewerTool.Log -> R.string.v_git_log
    ViewerTool.Checklist -> R.string.v_checklist
    ViewerTool.Run -> R.string.v_run
    ViewerTool.TestDev -> R.string.qd_title
}

@Composable
fun ViewerMenuScreen(root: String, tools: List<ViewerTool>, onPick: (ViewerTool) -> Unit, onBack: () -> Unit, modifier: Modifier = Modifier) {
    Column(modifier.fillMaxSize().background(Orrery.colors.canvas)) {
        OrreryTopBar(title = baseName(root), subtitle = root, onBack = onBack, backDescription = stringResource(R.string.back))
        Column(
            Modifier.verticalScroll(rememberScrollState()).padding(Orrery.shape.pad).navigationBarsPadding(),
            verticalArrangement = Arrangement.spacedBy(Orrery.shape.gap),
        ) {
            for (tool in tools) {
                ListRow(
                    title = stringResource(tool.labelRes()),
                    leading = { Icon(tool.icon(), contentDescription = null, tint = Orrery.colors.inkMuted) },
                    trailing = { Icon(Icons.Rounded.ChevronRight, contentDescription = null, tint = Orrery.colors.inkMuted) },
                    onClick = { onPick(tool) },
                    modifier = Modifier.testTag("viewer-${tool.name.lowercase()}"),
                )
            }
        }
    }
}
