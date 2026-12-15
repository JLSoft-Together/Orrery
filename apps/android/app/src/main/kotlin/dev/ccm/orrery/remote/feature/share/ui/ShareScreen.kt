package dev.ccm.orrery.remote.feature.share.ui

import android.graphics.BitmapFactory
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.ContentCut
import androidx.compose.material.icons.outlined.Computer
import androidx.compose.material.icons.outlined.SmartToy
import androidx.compose.material.icons.automirrored.rounded.Input
import androidx.compose.material3.Icon
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ChipTone
import dev.ccm.orrery.remote.core.kit.EmptyState
import dev.ccm.orrery.remote.core.kit.ListRow
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryCard
import dev.ccm.orrery.remote.core.kit.OrreryChip
import dev.ccm.orrery.remote.core.kit.OrreryNote
import dev.ccm.orrery.remote.core.kit.OrreryToastHost
import dev.ccm.orrery.remote.core.kit.OrreryTopBar
import dev.ccm.orrery.remote.core.kit.SectionLabel
import dev.ccm.orrery.remote.core.kit.SwitchRow
import dev.ccm.orrery.remote.core.kit.ToastEffect
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.share.data.ShareMachine
import dev.ccm.orrery.remote.feature.share.domain.MAX_SHARE_TEXT_BYTES
import dev.ccm.orrery.remote.feature.share.domain.ShareIssue
import dev.ccm.orrery.remote.feature.share.domain.ShareKind
import dev.ccm.orrery.remote.feature.share.domain.SharedContent
import dev.ccm.orrery.remote.remote.link.LinkStatus

@Composable
fun ShareScreen(
    vm: ShareViewModel,
    onBack: () -> Unit,
    onOpen: (ShareOpen) -> Unit,
    modifier: Modifier = Modifier,
) {
    val ui by vm.ui.collectAsStateWithLifecycle()
    val snack = remember { SnackbarHostState() }
    ToastEffect(vm.toasts, snack)
    LaunchedEffect(vm) { vm.opens.collect(onOpen) }
    Box(modifier.fillMaxSize().background(Orrery.colors.canvas)) {
        Column(Modifier.fillMaxSize()) {
            OrreryTopBar(title = stringResource(R.string.share_title), onBack = onBack, backDescription = stringResource(R.string.back))
            val issue = ui.issue
            if (issue != null) {
                EmptyState(title = stringResource(issueRes(issue)), modifier = Modifier.weight(1f).testTag("share-issue"))
            } else {
                ShareBody(ui, vm, Modifier.weight(1f))
                ShareFooter(ui, vm)
            }
        }
        OrreryToastHost(snack, Modifier.align(Alignment.BottomCenter))
    }
}

private fun issueRes(issue: ShareIssue): Int = when (issue) {
    ShareIssue.Empty -> R.string.share_empty
    ShareIssue.TooLarge -> R.string.share_too_large
    ShareIssue.Unsupported -> R.string.share_unsupported
}

@Composable
private fun ShareBody(ui: ShareUi, vm: ShareViewModel, modifier: Modifier) {
    val content = ui.content ?: return
    val plan = ui.plan
    LazyColumn(
        modifier = modifier.fillMaxWidth().testTag("share-list"),
        contentPadding = androidx.compose.foundation.layout.PaddingValues(start = 16.dp, end = 16.dp, top = 8.dp, bottom = 16.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        item(key = "preview") { SharePreview(content, plan?.text.orEmpty()) }
        if (plan != null && plan.secrets > 0) {
            item(key = "secrets") {
                SwitchRow(
                    title = stringResource(R.string.share_secret_found, plan.secrets),
                    subtitle = stringResource(R.string.share_secret_drop),
                    checked = ui.dropSecrets,
                    onChange = vm::setDropSecrets,
                    modifier = Modifier.testTag("share-drop-secrets"),
                )
            }
        }
        if (plan != null && plan.truncated) {
            item(key = "cut") {
                OrreryNote(Icons.Outlined.ContentCut, stringResource(R.string.share_truncated, MAX_SHARE_TEXT_BYTES / 1024), Orrery.colors.waiting)
            }
        }
        item(key = "machine-head") { SectionLabel(stringResource(R.string.share_machine), Modifier.padding(top = 12.dp)) }
        if (ui.machines.isEmpty()) {
            item(key = "no-machine") { Text(stringResource(R.string.share_no_machine), style = Orrery.type.body.copy(color = Orrery.colors.inkMuted)) }
        }
        items(ui.machines, key = { "m:${it.id}" }) { machine -> MachineRow(machine, machine.id == ui.machineId) { vm.pickMachine(machine.id) } }
        if (ui.machineId != null) {
            item(key = "pane-head") { SectionLabel(stringResource(R.string.share_pane), Modifier.padding(top = 12.dp)) }
            if (ui.panes.isEmpty()) {
                item(key = "no-pane") { Text(stringResource(R.string.share_no_pane), style = Orrery.type.body.copy(color = Orrery.colors.inkMuted), modifier = Modifier.testTag("share-no-pane")) }
            }
            items(ui.panes, key = { "p:${it.key}" }) { pane ->
                ListRow(
                    title = pane.title,
                    subtitle = pane.branch,
                    leading = { Icon(Icons.Outlined.SmartToy, contentDescription = null, tint = Orrery.colors.inkMuted) },
                    selected = pane.key == ui.paneKey,
                    onClick = { vm.pickPane(pane.key) },
                    modifier = Modifier.testTag("share-pane-${pane.key}"),
                )
            }
        }
    }
}

@Composable
private fun MachineRow(machine: ShareMachine, selected: Boolean, onClick: () -> Unit) {
    val ready = machine.status == LinkStatus.Ready
    val connecting = machine.status in setOf(LinkStatus.Idle, LinkStatus.Discovering, LinkStatus.Handshaking, LinkStatus.Reconnecting)
    ListRow(
        title = machine.label,
        leading = { Icon(Icons.Outlined.Computer, contentDescription = null, tint = if (ready) Orrery.colors.accent else Orrery.colors.inkFaint) },
        trailing = if (ready) {
            null
        } else {
            {
                OrreryChip(
                    tone = if (connecting) ChipTone.Waiting else ChipTone.Idle,
                    label = stringResource(if (connecting) R.string.share_connecting else R.string.share_offline),
                    dense = true,
                )
            }
        },
        selected = selected,
        enabled = ready,
        onClick = onClick,
        modifier = Modifier.testTag("share-machine-${machine.id}"),
    )
}

@Composable
private fun SharePreview(content: SharedContent, text: String) {
    OrreryCard(Modifier.fillMaxWidth().testTag("share-preview")) {
        val bytes = content.bytes
        if (content.kind == ShareKind.Image && bytes != null) {
            val bitmap = remember(bytes) { decodeSampled(bytes) }
            if (bitmap != null) {
                Image(bitmap, contentDescription = stringResource(R.string.share_image), contentScale = ContentScale.Fit, modifier = Modifier.fillMaxWidth().height(160.dp))
            } else {
                Icon(Icons.Outlined.SmartToy, contentDescription = stringResource(R.string.share_image), modifier = Modifier.size(48.dp))
            }
        } else {
            Text(text, style = Orrery.type.body, maxLines = 10, overflow = TextOverflow.Ellipsis)
        }
    }
}

private fun decodeSampled(bytes: ByteArray): androidx.compose.ui.graphics.ImageBitmap? {
    val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
    BitmapFactory.decodeByteArray(bytes, 0, bytes.size, bounds)
    var sample = 1
    while (bounds.outWidth / (sample * 2) >= 640) sample *= 2
    val options = BitmapFactory.Options().apply { inSampleSize = sample }
    return BitmapFactory.decodeByteArray(bytes, 0, bytes.size, options)?.asImageBitmap()
}

@Composable
private fun ShareFooter(ui: ShareUi, vm: ShareViewModel) {
    Column(Modifier.fillMaxWidth().navigationBarsPadding().padding(start = 16.dp, end = 16.dp, top = 4.dp, bottom = 12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Text(stringResource(R.string.share_hint), style = Orrery.type.caption.copy(color = Orrery.colors.inkMuted))
        OrreryButton(
            label = stringResource(R.string.share_insert),
            onClick = if (ui.chosen == null) null else vm::insert,
            icon = Icons.AutoMirrored.Rounded.Input,
            loading = ui.busy,
            modifier = Modifier.testTag("share-insert"),
        )
    }
}
