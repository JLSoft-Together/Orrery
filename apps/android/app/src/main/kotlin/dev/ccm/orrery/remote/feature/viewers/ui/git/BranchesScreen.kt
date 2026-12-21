package dev.ccm.orrery.remote.feature.viewers.ui.git

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Sell
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.CallSplit
import androidx.compose.material.icons.rounded.Cloud
import androidx.compose.material.icons.rounded.CloudDownload
import androidx.compose.material.icons.rounded.MoreVert
import androidx.compose.material.icons.rounded.RadioButtonChecked
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.material3.pulltorefresh.PullToRefreshBox
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.ListRow
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryIconButton
import dev.ccm.orrery.remote.core.kit.OrreryToastHost
import dev.ccm.orrery.remote.core.kit.OrreryTopBar
import dev.ccm.orrery.remote.core.kit.ToastEffect
import dev.ccm.orrery.remote.core.kit.navBarContentPadding
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.viewers.domain.git.LocalRef
import dev.ccm.orrery.remote.feature.viewers.domain.git.NamedRef
import dev.ccm.orrery.remote.feature.viewers.domain.git.RefsInfo
import dev.ccm.orrery.remote.feature.viewers.ui.AsyncPanel

@Composable
fun BranchesScreen(vm: BranchesViewModel, onBack: () -> Unit, modifier: Modifier = Modifier) {
    val state by vm.state.collectAsStateWithLifecycle()
    val role by vm.role.collectAsStateWithLifecycle()
    val dialogs by vm.dialog.collectAsStateWithLifecycle()
    val snack = remember { SnackbarHostState() }
    ToastEffect(vm.toasts, snack)
    Box(modifier.fillMaxSize().background(Orrery.colors.canvas)) {
        Column(Modifier.fillMaxSize()) {
            OrreryTopBar(title = stringResource(R.string.v_branches), onBack = onBack, backDescription = stringResource(R.string.back))
            AsyncPanel(state, onRetry = vm::reload) { info ->
                PullToRefreshBox(isRefreshing = state.loading && state.has, onRefresh = vm::reload, modifier = Modifier.fillMaxSize()) {
                    BranchList(info, role.canFull, dialogs.fetching, vm)
                }
            }
        }
        OrreryToastHost(snack, Modifier.align(Alignment.BottomCenter))
    }
    BranchDialogsHost(dialogs, state.data?.head, vm)
}

@Composable
private fun BranchList(info: RefsInfo, full: Boolean, fetching: Boolean, vm: BranchesViewModel) {
    LazyColumn(
        Modifier.fillMaxSize().testTag("branch-list"),
        contentPadding = navBarContentPadding(start = 16.dp, end = 16.dp, bottom = 16.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        item(key = "buttons") {
            Row(Modifier.padding(top = 8.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                OrreryButton(
                    label = stringResource(R.string.v_fetch),
                    onClick = if (full) vm::fetch else null,
                    icon = Icons.Rounded.CloudDownload,
                    kind = ButtonKind.Secondary,
                    loading = fetching,
                    expand = false,
                    modifier = Modifier.testTag("branch-fetch"),
                )
                OrreryButton(
                    label = stringResource(R.string.v_new_branch),
                    onClick = if (full) vm::askCreate else null,
                    icon = Icons.Rounded.Add,
                    kind = ButtonKind.Secondary,
                    expand = false,
                    modifier = Modifier.testTag("branch-create"),
                )
            }
        }
        item(key = "local-head") { Header(stringResource(R.string.v_local_branches)) }
        items(info.local, key = { "l:${it.ref}" }) { branch -> LocalBranchRow(branch, branch.name == info.head, full, vm) }
        if (info.remotes.isNotEmpty()) item(key = "remote-head") { Header(stringResource(R.string.v_remote_branches)) }
        items(info.remotes, key = { "r:${it.ref}" }) { RefRow(it, Icons.Rounded.Cloud) }
        if (info.tags.isNotEmpty()) item(key = "tag-head") { Header(stringResource(R.string.v_tags)) }
        items(info.tags, key = { "t:${it.ref}" }) { RefRow(it, Icons.Outlined.Sell) }
    }
}

@Composable
private fun Header(text: String) {
    Text(text, style = Orrery.type.caption.copy(color = Orrery.colors.inkMuted, fontWeight = FontWeight.Bold), modifier = Modifier.padding(top = 8.dp))
}

@Composable
private fun RefRow(ref: NamedRef, icon: androidx.compose.ui.graphics.vector.ImageVector) {
    ListRow(
        title = ref.name,
        leading = { Icon(icon, contentDescription = null, tint = Orrery.colors.inkMuted, modifier = Modifier.size(20.dp)) },
    )
}

@Composable
private fun LocalBranchRow(branch: LocalRef, current: Boolean, full: Boolean, vm: BranchesViewModel) {
    val gone = stringResource(R.string.v_upstream_gone)
    val upstream = branch.upstream
    val subtitle = upstream?.let {
        val counts = if (branch.ahead > 0 || branch.behind > 0) "  ↑${branch.ahead} ↓${branch.behind}" else ""
        it + counts + if (branch.gone) "  $gone" else ""
    }
    ListRow(
        title = branch.name,
        subtitle = subtitle,
        leading = {
            Icon(
                if (current) Icons.Rounded.RadioButtonChecked else Icons.Rounded.CallSplit,
                contentDescription = null,
                tint = if (current) Orrery.colors.accent else Orrery.colors.inkMuted,
                modifier = Modifier.size(20.dp),
            )
        },
        trailing = { BranchMenu(branch, current, full, vm) },
        modifier = Modifier.testTag("branch-${branch.name}"),
    )
}

@Composable
private fun BranchMenu(branch: LocalRef, current: Boolean, full: Boolean, vm: BranchesViewModel) {
    var open by remember { mutableStateOf(false) }
    Box {
        OrreryIconButton(
            icon = Icons.Rounded.MoreVert,
            contentDescription = stringResource(R.string.more),
            onClick = { open = true },
            enabled = full,
            modifier = Modifier.testTag("branch-menu-${branch.name}"),
        )
        DropdownMenu(expanded = open, onDismissRequest = { open = false }) {
            DropdownMenuItem(
                text = { Text(stringResource(R.string.v_push_action)) },
                onClick = {
                    open = false
                    vm.askPush(branch)
                },
                modifier = Modifier.testTag("branch-push-${branch.name}"),
            )
            DropdownMenuItem(
                text = { Text(stringResource(R.string.v_update_branch)) },
                enabled = branch.upstream != null && !branch.gone,
                onClick = {
                    open = false
                    vm.update(branch)
                },
                modifier = Modifier.testTag("branch-update-${branch.name}"),
            )
            DropdownMenuItem(
                text = { Text(stringResource(R.string.v_delete_branch), color = Orrery.colors.error) },
                enabled = !current,
                onClick = {
                    open = false
                    vm.askDelete(branch)
                },
                modifier = Modifier.testTag("branch-delete-${branch.name}"),
            )
        }
    }
}
