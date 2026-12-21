package dev.ccm.orrery.remote.feature.testdev.ui

import androidx.activity.compose.BackHandler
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
import androidx.compose.material.icons.outlined.PhoneAndroid
import androidx.compose.material.icons.outlined.Lock
import androidx.compose.material.icons.outlined.UsbOff
import androidx.compose.material.icons.rounded.ExpandMore
import androidx.compose.material.icons.rounded.Refresh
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
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.asString
import dev.ccm.orrery.remote.core.kit.Choice
import dev.ccm.orrery.remote.core.kit.ChoiceSheet
import dev.ccm.orrery.remote.core.kit.EmptyState
import dev.ccm.orrery.remote.core.kit.ErrorState
import dev.ccm.orrery.remote.core.kit.ListRow
import dev.ccm.orrery.remote.core.kit.OrreryIconButton
import dev.ccm.orrery.remote.core.kit.OrreryNote
import dev.ccm.orrery.remote.core.kit.OrreryToastHost
import dev.ccm.orrery.remote.core.kit.OrreryTopBar
import dev.ccm.orrery.remote.core.kit.SkeletonRows
import dev.ccm.orrery.remote.core.kit.ToastEffect
import dev.ccm.orrery.remote.core.kit.navBarContentPadding
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.testdev.domain.TestApp
import dev.ccm.orrery.remote.feature.testdev.domain.TestDevView

@Composable
fun TestDevScreen(
    vm: TestDevViewModel,
    onBack: () -> Unit,
    onOpenLog: (TestApp) -> Unit,
    modifier: Modifier = Modifier,
) {
    val ui by vm.ui.collectAsStateWithLifecycle()
    val snack = remember { SnackbarHostState() }
    var viewing by remember { mutableStateOf<String?>(null) }
    ToastEffect(vm.toasts, snack)
    val view = ui.view
    BackHandler(enabled = viewing != null) { viewing = null }
    Box(modifier.fillMaxSize().background(Orrery.colors.canvas)) {
        Column(Modifier.fillMaxSize()) {
            OrreryTopBar(
                title = stringResource(R.string.qd_title),
                onBack = onBack,
                backDescription = stringResource(R.string.back),
                actions = {
                    OrreryIconButton(
                        icon = Icons.Rounded.Refresh,
                        contentDescription = stringResource(R.string.retry),
                        onClick = vm::load,
                        enabled = !ui.loading,
                        modifier = Modifier.testTag("qd-refresh"),
                    )
                },
            )
            when {
                view == null && ui.error != null -> ErrorState(onRetry = vm::load, body = testDevErrorText(ui.error!!).asString(), modifier = Modifier.weight(1f))
                view == null -> SkeletonRows(Modifier.weight(1f).fillMaxWidth(), count = 3, rowHeight = 140.dp)
                else -> PullToRefreshBox(isRefreshing = ui.loading, onRefresh = vm::load, modifier = Modifier.weight(1f)) {
                    TestDevBody(ui, view, vm, onOpenLog, onShot = { viewing = it })
                }
            }
        }
        OrreryToastHost(snack, Modifier.align(Alignment.BottomCenter))
        val shotDevice = viewing?.let { id -> view?.devices?.firstOrNull { it.id == id } }
        val shot = viewing?.let { ui.shots[it] }
        if (shotDevice != null && shot != null) ShotViewer(shotDevice.name, shot, onClose = { viewing = null })
    }
}

@Composable
private fun TestDevBody(ui: TestDevUi, view: TestDevView, vm: TestDevViewModel, onOpenLog: (TestApp) -> Unit, onShot: (String) -> Unit) {
    var picking by remember { mutableStateOf(false) }
    val app = ui.app
    LazyColumn(
        modifier = Modifier.fillMaxSize().testTag("qd-list"),
        contentPadding = navBarContentPadding(start = 16.dp, end = 16.dp, top = 8.dp, bottom = 32.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        if (!ui.full) {
            item(key = "locked") {
                OrreryNote(Icons.Outlined.Lock, stringResource(R.string.qd_locked), Orrery.colors.inkMuted, Modifier.testTag("qd-locked"))
            }
        }
        item(key = "app") {
            if (view.apps.isEmpty()) {
                Text(stringResource(R.string.qd_no_apps), style = Orrery.type.body.copy(color = Orrery.colors.inkMuted), modifier = Modifier.testTag("qd-no-apps"))
            } else {
                ListRow(
                    title = app?.label.orEmpty(),
                    subtitle = stringResource(R.string.qd_app),
                    trailing = { Icon(Icons.Rounded.ExpandMore, contentDescription = null, tint = Orrery.colors.inkMuted) },
                    onClick = { picking = true },
                    modifier = Modifier.testTag("qd-app"),
                )
            }
        }
        when {
            !view.adb -> item(key = "no-adb") {
                EmptyState(
                    title = stringResource(R.string.qd_no_adb),
                    modifier = Modifier.fillMaxWidth().height(220.dp).testTag("qd-no-adb"),
                    art = { Icon(Icons.Outlined.UsbOff, contentDescription = null, tint = Orrery.colors.inkFaint, modifier = Modifier.padding(8.dp)) },
                )
            }
            view.devices.isEmpty() -> item(key = "no-devices") {
                EmptyState(
                    title = stringResource(R.string.qd_no_devices),
                    modifier = Modifier.fillMaxWidth().height(220.dp).testTag("qd-no-devices"),
                    art = { Icon(Icons.Outlined.PhoneAndroid, contentDescription = null, tint = Orrery.colors.inkFaint, modifier = Modifier.padding(8.dp)) },
                )
            }
            else -> items(view.devices, key = { it.id }) { device ->
                DeviceCard(
                    device = device,
                    app = app,
                    full = ui.full,
                    busy = device.id in ui.busy,
                    shot = ui.shots[device.id],
                    onAction = { vm.run(it, device) },
                    onShot = { onShot(device.id) },
                    onLog = app?.let { { onOpenLog(it) } },
                )
            }
        }
    }
    if (picking) {
        ChoiceSheet(
            title = stringResource(R.string.qd_app),
            choices = view.apps.map { Choice(it.session, it.label) },
            selected = app?.session.orEmpty(),
            onPick = { vm.pickApp(it); picking = false },
            onDismiss = { picking = false },
        )
    }
}
