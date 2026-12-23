package dev.ccm.orrery.remote.feature.pairing.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.ContentPaste
import androidx.compose.material.icons.rounded.Lock
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextAlign
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.NoticeCard
import dev.ccm.orrery.remote.core.kit.NoticeTone
import dev.ccm.orrery.remote.core.kit.OrreryBottomSheet
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryTopBar
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.pairing.domain.NoNotifyAsk
import dev.ccm.orrery.remote.feature.pairing.domain.NotifyAsk

typealias QrScannerSlot = @Composable (modifier: Modifier, onText: (String) -> Unit) -> Unit

val CameraScanner: QrScannerSlot = { modifier, onText -> CameraScanArea(modifier, onText) }

@Composable
fun PairScreen(
    vm: PairViewModel,
    onClose: () -> Unit,
    onPaired: (String) -> Unit,
    scanner: QrScannerSlot = CameraScanner,
    startInPaste: Boolean = false,
    notifyAsk: NotifyAsk = NoNotifyAsk,
) {
    val state by vm.state.collectAsStateWithLifecycle()
    val phase = state.phase
    LaunchedEffect(phase) {
        if (phase == PairPhase.Closed) onClose()
    }
    Column(Modifier.fillMaxSize().background(Orrery.colors.canvas)) {
        OrreryTopBar(
            title = stringResource(R.string.pair_machine),
            onBack = onClose,
            backDescription = stringResource(R.string.back),
        )
        Column(
            modifier = Modifier.weight(1f).fillMaxWidth().navigationBarsPadding()
                .padding(horizontal = Orrery.spacing.lg, vertical = Orrery.spacing.xs),
            verticalArrangement = Arrangement.spacedBy(Orrery.spacing.md),
        ) {
            when (phase) {
                PairPhase.Invalid -> NoticeCard(NoticeTone.Error, stringResource(R.string.pair_invalid_code), Modifier.testTag("pair-invalid"))
                PairPhase.Scanning -> ScanBody(state, vm, scanner, startInPaste)
                else -> Unit
            }
        }
    }
    if (phase is PairPhase.Confirm) {
        OrreryBottomSheet(onDismiss = vm::cancel) {
            PairConfirmContent(phase.info, state, onPair = vm::confirm, onCancel = vm::cancel)
        }
    }
    if (phase is PairPhase.Success) PairedNotifyGate(phase.machineId, notifyAsk, onPaired)
}

@Composable
private fun ColumnScope.ScanBody(state: PairUiState, vm: PairViewModel, scanner: QrScannerSlot, startInPaste: Boolean) {
    var paste by rememberSaveable { mutableStateOf(startInPaste) }
    state.failure?.let { failure ->
        NoticeCard(
            tone = NoticeTone.Error,
            title = stringResource(pairFailureText(failure)),
            modifier = Modifier.testTag("pair-error"),
            trailing = if (state.canRetry) {
                {
                    OrreryButton(
                        label = stringResource(R.string.retry),
                        onClick = vm::retry,
                        kind = ButtonKind.Ghost,
                        expand = false,
                        modifier = Modifier.testTag("pair-retry"),
                    )
                }
            } else {
                null
            },
        )
    }
    Column(Modifier.weight(1f).fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(Orrery.spacing.md)) {
        if (paste) {
            PasteTab(busy = state.pairing, onSubmit = vm::submitPaste, onScan = { paste = false })
        } else {
            ScanTab(scanner, vm::onScanned, onPaste = { paste = true })
        }
    }
    if (state.pairing) PairRouteRow(state.route)
}

@Composable
private fun ColumnScope.ScanTab(scanner: QrScannerSlot, onText: (String) -> Unit, onPaste: () -> Unit) {
    val shape = RoundedCornerShape(Orrery.shape.card)
    scanner(Modifier.weight(1f).fillMaxWidth().clip(shape).background(Orrery.colors.raised, shape).testTag("pair-scanner"), onText)
    Text(
        stringResource(R.string.pair_scan_title),
        style = Orrery.type.titleSmall,
        color = Orrery.colors.ink,
        textAlign = TextAlign.Center,
        modifier = Modifier.fillMaxWidth(),
    )
    Text(
        stringResource(R.string.pair_scan_hint),
        style = Orrery.type.caption,
        color = Orrery.colors.inkMuted,
        textAlign = TextAlign.Center,
        modifier = Modifier.fillMaxWidth().testTag("pair-hint"),
    )
    OrreryButton(
        label = stringResource(R.string.pair_paste_open),
        onClick = onPaste,
        kind = ButtonKind.Ghost,
        icon = Icons.Rounded.ContentPaste,
        modifier = Modifier.testTag("pair-paste-open"),
    )
    NoticeCard(
        tone = NoticeTone.Info,
        title = stringResource(R.string.pair_e2e_title),
        body = stringResource(R.string.pair_e2e_body),
        icon = Icons.Rounded.Lock,
    )
}

@Composable
private fun CameraScanArea(modifier: Modifier, onText: (String) -> Unit) {
    val permission = rememberCameraPermission()
    LaunchedEffect(Unit) {
        if (permission.access == CameraAccess.Unknown) permission.request()
    }
    when (permission.access) {
        CameraAccess.Granted -> QrCameraPreview(onText, modifier)
        else -> Box(modifier.padding(Orrery.spacing.lg), contentAlignment = Alignment.Center) {
            Column(verticalArrangement = Arrangement.spacedBy(Orrery.spacing.md), horizontalAlignment = Alignment.CenterHorizontally) {
                val message = when (permission.access) {
                    CameraAccess.Missing -> R.string.pair_camera_unavailable
                    CameraAccess.Blocked -> R.string.media_camera_denied
                    else -> R.string.pair_camera_rationale
                }
                Text(stringResource(message), style = Orrery.type.body, color = Orrery.colors.inkMuted, textAlign = TextAlign.Center)
                if (permission.access != CameraAccess.Missing) {
                    val label = if (permission.access == CameraAccess.Blocked) R.string.pair_camera_settings else R.string.pair_camera_allow
                    OrreryButton(
                        label = stringResource(label),
                        onClick = permission.request,
                        expand = false,
                        modifier = Modifier.testTag("pair-camera-allow"),
                    )
                }
            }
        }
    }
}
