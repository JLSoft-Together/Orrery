package dev.ccm.orrery.remote.feature.viewers.ui.run

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.PlayDisabled
import androidx.compose.material.icons.rounded.ExpandMore
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material3.Icon
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.asString
import dev.ccm.orrery.remote.core.kit.Choice
import dev.ccm.orrery.remote.core.kit.ChoiceSheet
import dev.ccm.orrery.remote.core.kit.EmptyState
import dev.ccm.orrery.remote.core.kit.ErrorState
import dev.ccm.orrery.remote.core.kit.ListRow
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryCard
import dev.ccm.orrery.remote.core.kit.OrreryToastHost
import dev.ccm.orrery.remote.core.kit.OrreryTopBar
import dev.ccm.orrery.remote.core.kit.SkeletonRows
import dev.ccm.orrery.remote.core.kit.ToastEffect
import dev.ccm.orrery.remote.core.kit.navBarContentPadding
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.viewers.domain.baseName
import dev.ccm.orrery.remote.feature.viewers.domain.run.RunSessionInfo
import dev.ccm.orrery.remote.feature.viewers.ui.viewerErrorText

@Composable
fun RunScreen(
    vm: RunViewModel,
    onBack: () -> Unit,
    onOpenLog: (RunSessionInfo) -> Unit,
    modifier: Modifier = Modifier,
) {
    val ui by vm.ui.collectAsStateWithLifecycle()
    val snack = remember { SnackbarHostState() }
    ToastEffect(vm.toasts, snack)
    Box(modifier.fillMaxSize().background(Orrery.colors.canvas)) {
        Column(Modifier.fillMaxSize()) {
            OrreryTopBar(title = "${stringResource(R.string.v_run)}, ${baseName(vm.root)}", onBack = onBack, backDescription = stringResource(R.string.back))
            when {
                ui.error != null && ui.configs.isEmpty() -> ErrorState(onRetry = vm::load, body = viewerErrorText(ui.error!!).asString(), modifier = Modifier.weight(1f))
                ui.loading && ui.configs.isEmpty() -> SkeletonRows(Modifier.weight(1f).fillMaxWidth(), count = 3, rowHeight = 120.dp)
                else -> RunBody(ui, vm, onOpenLog, Modifier.weight(1f))
            }
        }
        OrreryToastHost(snack, Modifier.align(Alignment.BottomCenter))
    }
}

@Composable
private fun RunBody(ui: RunUi, vm: RunViewModel, onOpenLog: (RunSessionInfo) -> Unit, modifier: Modifier) {
    LazyColumn(
        modifier = modifier.fillMaxWidth().testTag("run-list"),
        contentPadding = navBarContentPadding(start = 16.dp, end = 16.dp, top = 8.dp, bottom = 32.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        item(key = "setup") {
            if (ui.configs.isEmpty()) {
                EmptyState(
                    modifier = Modifier.fillMaxWidth().height(240.dp),
                    title = stringResource(R.string.v_run_no_configs),
                    art = { Icon(Icons.Outlined.PlayDisabled, contentDescription = null, tint = Orrery.colors.inkFaint, modifier = Modifier.padding(8.dp)) },
                )
            } else {
                SetupCard(ui, vm)
            }
        }
        items(ui.board.ordered, key = { it.id }) { session ->
            RunSessionCard(
                session = session,
                lines = ui.board.logs[session.id].orEmpty(),
                canControl = ui.full,
                onStop = { vm.stop(session) },
                onReload = { hot -> vm.reload(session, hot) },
                onLog = { onOpenLog(session) },
            )
        }
    }
}

@Composable
private fun SetupCard(ui: RunUi, vm: RunViewModel) {
    var sheet by remember { mutableStateOf<String?>(null) }
    OrreryCard(Modifier.fillMaxWidth()) {
        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            PickerRow(
                label = stringResource(R.string.v_run_config),
                value = ui.config?.let { "${it.name} (${it.type})" }.orEmpty(),
                onClick = { sheet = "config" },
                modifier = Modifier.testTag("run-config"),
            )
            PickerRow(
                label = stringResource(R.string.v_run_device),
                value = ui.device?.name.orEmpty(),
                onClick = { sheet = "device" },
                modifier = Modifier.testTag("run-device"),
            )
            OrreryButton(
                label = stringResource(R.string.v_run_start),
                onClick = if (ui.starting || ui.configId == null || !ui.full) null else vm::start,
                icon = Icons.Rounded.PlayArrow,
                loading = ui.starting,
                modifier = Modifier.testTag("run-start"),
            )
            if (!ui.full) {
                Text(stringResource(R.string.role_need_full), style = Orrery.type.caption.copy(color = Orrery.colors.inkMuted), modifier = Modifier.testTag("run-locked"))
            }
        }
    }
    when (sheet) {
        "config" -> ChoiceSheet(
            title = stringResource(R.string.v_run_config),
            choices = ui.configs.map { Choice(it.id, "${it.name} (${it.type})") },
            selected = ui.configId.orEmpty(),
            onPick = { vm.pickConfig(it); sheet = null },
            onDismiss = { sheet = null },
        )
        "device" -> ChoiceSheet(
            title = stringResource(R.string.v_run_device),
            choices = ui.devices.filter { it.ready }.map { Choice(it.id, it.name) },
            selected = ui.deviceId.orEmpty(),
            onPick = { vm.pickDevice(it); sheet = null },
            onDismiss = { sheet = null },
        )
    }
}

@Composable
private fun PickerRow(label: String, value: String, onClick: () -> Unit, modifier: Modifier = Modifier) {
    ListRow(
        title = value.ifEmpty { label },
        subtitle = if (value.isEmpty()) null else label,
        trailing = { Icon(Icons.Rounded.ExpandMore, contentDescription = null, tint = Orrery.colors.inkMuted) },
        onClick = onClick,
        modifier = modifier,
    )
}
