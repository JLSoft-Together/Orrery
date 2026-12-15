package dev.ccm.orrery.remote.feature.workspace.ui

import androidx.compose.animation.animateColorAsState
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.OrreryIconButton
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.workspace.domain.TabInfo

@Composable
fun TabStrip(tabs: List<TabInfo>, selected: String, onSelect: (TabInfo) -> Unit, onAdd: () -> Unit, modifier: Modifier = Modifier) {
    val colors = Orrery.colors
    Box(modifier.fillMaxWidth().height(48.dp)) {
        Row(
            Modifier.horizontalScroll(rememberScrollState()).padding(horizontal = 12.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            for (tab in tabs) TabLabel(tab, tab.key == selected) { onSelect(tab) }
            OrreryIconButton(
                icon = Icons.Rounded.Add,
                contentDescription = stringResource(R.string.open_pane),
                onClick = onAdd,
                tint = colors.inkMuted,
                modifier = Modifier.testTag("workspace-tab-add"),
            )
        }
        Box(Modifier.align(Alignment.BottomCenter).fillMaxWidth().height(Orrery.shape.hairline).background(colors.line))
    }
}

@Composable
private fun TabLabel(tab: TabInfo, selected: Boolean, onClick: () -> Unit) {
    val colors = Orrery.colors
    val ink by animateColorAsState(if (selected) colors.ink else colors.inkMuted, Orrery.motion.base(), label = "tabInk")
    val underline by animateColorAsState(if (selected) colors.accent else androidx.compose.ui.graphics.Color.Transparent, Orrery.motion.base(), label = "tabLine")
    Box(
        Modifier
            .height(48.dp)
            .semantics { this.selected = selected }
            .clickable(role = Role.Tab, onClick = onClick)
            .testTag("tab-${tab.key}")
            .padding(horizontal = 8.dp),
        contentAlignment = Alignment.Center,
    ) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(tab.displayName, style = Orrery.type.bodyStrong.copy(color = ink), maxLines = 1)
            if (tab.needsUser) {
                Spacer(Modifier.width(6.dp))
                Box(Modifier.size(7.dp).background(colors.waiting, CircleShape))
            }
        }
        Box(Modifier.align(Alignment.BottomCenter).fillMaxWidth().height(2.dp).background(underline))
    }
}
