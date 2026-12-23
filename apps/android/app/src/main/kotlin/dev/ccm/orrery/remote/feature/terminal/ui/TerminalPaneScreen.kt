package dev.ccm.orrery.remote.feature.terminal.ui

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.DesktopWindows
import androidx.compose.material.icons.outlined.StopCircle
import androidx.compose.material.icons.rounded.LinkOff
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import dev.ccm.orrery.remote.core.perf.TrackJank
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.core.i18n.resolve
import dev.ccm.orrery.remote.core.kit.CalmConnectionBanner
import dev.ccm.orrery.remote.core.kit.FloatingNotice
import dev.ccm.orrery.remote.core.kit.OrreryToastHost
import dev.ccm.orrery.remote.core.kit.rememberNowMillis
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.actions.api.DangerConfirmHost
import dev.ccm.orrery.remote.feature.terminal.domain.ExtraKey
import dev.ccm.orrery.remote.feature.terminal.domain.TermKey
import dev.ccm.orrery.remote.feature.terminal.domain.TerminalZoom
import kotlinx.coroutines.launch

class TerminalPaneCallbacks(
    val onText: (String) -> Unit = {},
    val onExtraKey: (ExtraKey) -> Unit = {},
    val onSaveKeys: (List<ExtraKey>) -> Unit = {},
    val onResetKeys: () -> Unit = {},
    val onHardKey: (TermKey, Boolean, Boolean, Boolean) -> Unit = { _, _, _, _ -> },
    val onSubmit: (String) -> Boolean = { false },
    val onToggleDirect: () -> Unit = {},
    val onInputFocus: (Boolean) -> Unit = {},
    val onAnswer: (String) -> Unit = {},
    val onSendQueued: () -> Unit = {},
    val onDropQueued: () -> Unit = {},
    val onOpenRead: () -> Unit = {},
    val onCloseRead: () -> Unit = {},
    val onSaveFont: (Float?) -> Unit = {},
    val onRetryNow: () -> Unit = {},
    val onClearError: () -> Unit = {},
    val onBack: (() -> Unit)? = null,
    val onActions: (() -> Unit)? = null,
    val quickBar: (@Composable ((UiText) -> Unit) -> Unit)? = null,
)

@Composable
fun TerminalPaneScreen(vm: TerminalPaneViewModel, callbacks: TerminalPaneCallbacks, nowMillis: () -> Long) {
    TrackJank("terminal")
    val state by vm.state.collectAsStateWithLifecycle()
    TerminalPaneContent(state, vm.view, callbacks, nowMillis)
    DangerConfirmHost(vm.danger)
}

@Composable
fun errorLabel(code: String): String = stringResource(
    when (code) {
        "denied" -> R.string.err_denied
        "busy" -> R.string.err_busy
        "limit" -> R.string.err_limit
        "notFound" -> R.string.err_not_found
        "invalid" -> R.string.err_invalid
        "timeout" -> R.string.err_timeout
        "offline" -> R.string.err_offline
        "rate" -> R.string.err_rate
        "needsAuth" -> R.string.err_needs_auth
        "proto" -> R.string.err_proto
        "role" -> R.string.err_role_denied
        else -> R.string.err_internal
    },
)

@Composable
fun TerminalPaneContent(
    state: TerminalUiState,
    view: TerminalViewState,
    callbacks: TerminalPaneCallbacks,
    nowMillis: () -> Long,
    modifier: Modifier = Modifier,
    showInput: Boolean = true,
    compactHeader: Boolean = false,
) {
    val read = state.read
    val toasts = remember { SnackbarHostState() }
    val resources = LocalContext.current.resources
    val scope = rememberCoroutineScope()
    val actionError = state.actionError?.let { errorLabel(it) }
    LaunchedEffect(actionError) {
        if (actionError != null) {
            toasts.showSnackbar(actionError)
            callbacks.onClearError()
        }
    }
    BackHandler(enabled = read != null) { callbacks.onCloseRead() }
    Box(modifier.fillMaxSize().background(Orrery.colors.canvas)) {
        PaneColumn(state, view, callbacks, nowMillis, showInput, compactHeader) { text -> scope.launch { toasts.showSnackbar(text.resolve(resources)) } }
        if (read != null) {
            ReadPage(read, state.context.pane.title, onBack = callbacks.onCloseRead, onCopied = { msg -> scope.launch { toasts.showSnackbar(msg) } })
        }
        OrreryToastHost(toasts, Modifier.align(Alignment.BottomCenter).navigationBarsPadding())
    }
}

@Composable
private fun PaneColumn(
    state: TerminalUiState,
    view: TerminalViewState,
    callbacks: TerminalPaneCallbacks,
    nowMillis: () -> Long,
    showInput: Boolean,
    compactHeader: Boolean,
    onToast: (UiText) -> Unit,
) {
    val ctx = state.context
    val pane = ctx.pane
    var editKeys by rememberSaveable { mutableStateOf(false) }
    val online = ctx.online
    val role = ctx.role
    BoxWithConstraints(Modifier.fillMaxSize().statusBarsPadding().navigationBarsPadding().imePadding()) {
        val density = LocalDensity.current
        val bars = (WindowInsets.statusBars.getTop(density) + WindowInsets.navigationBars.getBottom(density)) / density.density
        val keysFit = TerminalZoom.keysFit(maxHeight.value + bars, state.typing, density.fontScale)
        Column(Modifier.fillMaxSize()) {
            PaneHeader(pane, ctx.facts, claimed = state.typing && online, compact = compactHeader, nowMillis = nowMillis, onActions = callbacks.onActions)
            CalmConnectionBanner("terminal-${pane.key}", ctx.link, nowMillis, callbacks.onRetryNow, Modifier.padding(horizontal = 12.dp, vertical = 4.dp))
            if (state.status.queued > 0) {
                UnsentStrip(
                    queued = state.status.queued,
                    onSend = if (online && state.attached) callbacks.onSendQueued else null,
                    onDrop = if (state.attached) callbacks.onDropQueued else null,
                )
            }
            Box(Modifier.heightIn(max = 240.dp).verticalScroll(rememberScrollState())) {
                PermissionBar(pane, enabled = online && role.canChat, onKeys = callbacks.onAnswer)
            }
            Box(Modifier.fillMaxWidth().weight(1f)) {
                TerminalSurface(
                    view = view,
                    deskCols = state.status.deskCols,
                    paneKey = pane.key,
                    savedFont = state.savedFont,
                    onFontSaved = callbacks.onSaveFont,
                    modifier = Modifier.fillMaxSize(),
                    overlay = overlayOf(state)?.let { (icon, text) -> { FloatingNotice(icon, text, Modifier.align(Alignment.TopCenter).testTag("pane-notice")) } },
                )
                if (pane.canAttach) {
                    ReadButton(callbacks.onOpenRead, Modifier.align(Alignment.TopEnd).padding(4.dp))
                }
                DirectInput(state.direct, state.canType, callbacks.onText, callbacks.onHardKey, Modifier.align(Alignment.BottomStart))
            }
            if (showInput && !role.canFull) {
                Text(
                    stringResource(if (role.canChat) R.string.role_need_full else R.string.role_view_only),
                    modifier = Modifier.padding(8.dp).testTag("terminal-locked"),
                    style = Orrery.type.body.copy(color = Orrery.colors.inkMuted),
                )
            }
            if (showInput) callbacks.quickBar?.invoke(onToast)
            if (showInput && keysFit) {
                ExtraKeysRow(state.keys, state.mods, enabled = state.canType, onKey = callbacks.onExtraKey, onEdit = { editKeys = true })
            }
            if (editKeys) {
                ExtraKeysSheet(state.keyKind, state.keys, onChange = callbacks.onSaveKeys, onReset = callbacks.onResetKeys, onDismiss = { editKeys = false })
            }
            if (showInput) {
                InputBar(
                    enabled = state.inputEnabled,
                    direct = state.direct,
                    onToggleDirect = callbacks.onToggleDirect,
                    onFocusChange = callbacks.onInputFocus,
                    onSubmit = callbacks.onSubmit,
                    clearTick = state.clearTick,
                    hint = state.inputHint,
                )
            }
        }
    }
}

@Composable
private fun overlayOf(state: TerminalUiState): Pair<androidx.compose.ui.graphics.vector.ImageVector, String>? {
    val pane = state.context.pane
    if (!pane.canAttach) {
        val opening = pane.isOpening && state.context.role.canChat
        val text = when {
            !opening -> stringResource(if (pane.isParked) R.string.pane_parked else R.string.pane_not_terminal)
            state.error != null -> errorLabel(state.error.orEmpty())
            else -> stringResource(R.string.pane_opening)
        }
        return Icons.Outlined.DesktopWindows to text
    }
    val error = state.error
    if (error != null) {
        val text = if (error == "limit") stringResource(R.string.attach_limit) else errorLabel(error)
        return Icons.Rounded.LinkOff to text
    }
    if (state.status.exited) {
        val code = state.status.exitCode
        val text = if (code == null) stringResource(R.string.session_lost) else stringResource(R.string.session_ended, code)
        return Icons.Outlined.StopCircle to text
    }
    return null
}
