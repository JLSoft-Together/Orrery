package dev.ccm.orrery.remote.feature.checklist.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Checklist
import androidx.compose.material.icons.outlined.SmartToy
import androidx.compose.material.icons.rounded.Cancel
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.RadioButtonUnchecked
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material.icons.rounded.Schedule
import androidx.compose.material.icons.rounded.Sync
import androidx.compose.material.icons.rounded.Verified
import androidx.compose.material3.Icon
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.EmptyState
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryCheckRow
import dev.ccm.orrery.remote.core.kit.OrreryIconButton
import dev.ccm.orrery.remote.core.kit.OrreryToastHost
import dev.ccm.orrery.remote.core.kit.OrreryTopBar
import dev.ccm.orrery.remote.core.kit.SectionLabel
import dev.ccm.orrery.remote.core.kit.SkeletonRows
import dev.ccm.orrery.remote.core.kit.StateHost
import dev.ccm.orrery.remote.core.kit.ToastEffect
import dev.ccm.orrery.remote.core.kit.navBarContentPadding
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.checklist.domain.CheckView
import dev.ccm.orrery.remote.feature.checklist.domain.ChecklistData
import dev.ccm.orrery.remote.feature.checklist.domain.ChecklistItem
import dev.ccm.orrery.remote.feature.checklist.domain.checkViewText
import dev.ccm.orrery.remote.feature.checklist.domain.checklistBaseName

class ChecklistActions(
    val onToggle: (ChecklistItem, Boolean) -> Unit,
    val onRun: () -> Unit,
)

@Composable
fun ChecklistScreen(vm: ChecklistViewModel, onBack: () -> Unit, modifier: Modifier = Modifier) {
    val ui by vm.ui.collectAsStateWithLifecycle()
    val snack = remember { SnackbarHostState() }
    ToastEffect(vm.runner.toasts, snack)
    val actions = remember(vm) { ChecklistActions(vm::toggle, vm::run) }
    Box(modifier.fillMaxSize().background(Orrery.colors.canvas)) {
        Column(Modifier.fillMaxSize()) {
            OrreryTopBar(
                title = stringResource(R.string.v_checklist) + ", " + checklistBaseName(vm.root),
                onBack = onBack,
                backDescription = stringResource(R.string.back),
                actions = {
                    OrreryIconButton(
                        icon = Icons.Rounded.Refresh,
                        contentDescription = stringResource(R.string.cl_refresh),
                        onClick = vm::reload,
                        modifier = Modifier.testTag("cl-refresh"),
                    )
                },
            )
            StateHost(
                state = ui.body,
                onRetry = vm::load,
                loading = { SkeletonRows(Modifier.testTag("cl-loading")) },
                modifier = Modifier.weight(1f),
            ) { data ->
                ChecklistContent(data, ui.canFull, ui.starting, actions)
            }
        }
        OrreryToastHost(snack, Modifier.align(Alignment.BottomCenter))
    }
}

@Composable
fun ChecklistContent(
    data: ChecklistData,
    canFull: Boolean,
    starting: Boolean,
    actions: ChecklistActions,
    modifier: Modifier = Modifier,
) {
    LazyColumn(
        modifier = modifier.fillMaxSize().testTag("cl-list"),
        contentPadding = navBarContentPadding(start = 16.dp, end = 16.dp, top = 8.dp, bottom = 32.dp),
    ) {
        item(key = "summary") { ChecklistSummary(data) }
        item(key = "gap") { Spacer(Modifier.height(4.dp)) }
        if (data.items.isEmpty()) {
            item(key = "empty") {
                EmptyState(
                    modifier = Modifier.fillParentMaxWidth().height(320.dp),
                    title = stringResource(R.string.v_cl_empty),
                    art = { Icon(Icons.Outlined.Checklist, contentDescription = null, tint = Orrery.colors.inkFaint, modifier = Modifier.size(40.dp)) },
                )
            }
        } else {
            items(data.items, key = { it.id }) { item ->
                OrreryCheckRow(
                    label = item.text,
                    checked = item.done,
                    onChange = if (canFull) ({ actions.onToggle(item, it) }) else null,
                    badge = if (item.byAgent) Icons.Outlined.SmartToy else null,
                    badgeDescription = if (item.byAgent) stringResource(R.string.v_cl_by_agent) else null,
                    modifier = Modifier.testTag("cl-item-${item.id}"),
                )
            }
        }
        item(key = "rule") {
            Box(Modifier.padding(vertical = 16.dp).fillMaxWidth().height(1.dp).background(Orrery.colors.line))
        }
        item(key = "check") { CheckSection(data, canFull, starting, actions.onRun) }
    }
}

@Composable
private fun ChecklistSummary(data: ChecklistData) {
    val ready = data.ready
    val color = if (ready) Orrery.colors.done else Orrery.colors.inkMuted
    Row(verticalAlignment = Alignment.CenterVertically) {
        Icon(
            imageVector = if (ready) Icons.Rounded.Verified else Icons.Outlined.Checklist,
            contentDescription = null,
            tint = color,
            modifier = Modifier.size(18.dp),
        )
        Spacer(Modifier.width(8.dp))
        Text(
            text = if (ready) stringResource(R.string.v_cl_ready) else stringResource(R.string.v_cl_open, data.open),
            style = Orrery.type.titleSmall.copy(color = color),
            modifier = Modifier.testTag("cl-summary"),
        )
    }
}

@Composable
private fun CheckSection(data: ChecklistData, canFull: Boolean, starting: Boolean, onRun: () -> Unit) {
    Column {
        SectionLabel(stringResource(R.string.v_cl_check))
        Spacer(Modifier.height(8.dp))
        if (data.script.isNotEmpty()) {
            Text(text = data.script, style = Orrery.type.mono, modifier = Modifier.testTag("cl-script"))
            Spacer(Modifier.height(8.dp))
        }
        CheckStateRow(data.view)
        Spacer(Modifier.height(12.dp))
        OrreryButton(
            label = stringResource(R.string.v_cl_run),
            onClick = if (canFull && data.canRun) onRun else null,
            icon = Icons.Rounded.PlayArrow,
            kind = ButtonKind.Secondary,
            loading = starting,
            modifier = Modifier.testTag("cl-run"),
        )
    }
}

@Composable
private fun CheckStateRow(view: CheckView) {
    val colors = Orrery.colors
    val color: Color = when (view) {
        CheckView.Pass -> colors.done
        CheckView.Fail -> colors.error
        CheckView.Running -> colors.working
        else -> colors.inkMuted
    }
    Row(verticalAlignment = Alignment.CenterVertically) {
        Icon(imageVector = checkViewIcon(view), contentDescription = null, tint = color, modifier = Modifier.size(16.dp))
        Spacer(Modifier.width(8.dp))
        Text(text = stringResource(checkViewText(view)), style = Orrery.type.body.copy(color = color), modifier = Modifier.testTag("cl-state"))
    }
}

private fun checkViewIcon(view: CheckView): ImageVector = when (view) {
    CheckView.None, CheckView.Idle -> Icons.Rounded.RadioButtonUnchecked
    CheckView.Running -> Icons.Rounded.Sync
    CheckView.Pass -> Icons.Rounded.CheckCircle
    CheckView.Fail -> Icons.Rounded.Cancel
    CheckView.Stale -> Icons.Rounded.Schedule
}
