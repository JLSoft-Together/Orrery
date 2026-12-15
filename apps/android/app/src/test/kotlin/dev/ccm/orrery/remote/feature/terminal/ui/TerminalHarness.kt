package dev.ccm.orrery.remote.feature.terminal.ui

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.width
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.ComposeContentTestRule
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.terminal.domain.PaneContext
import dev.ccm.orrery.remote.feature.terminal.domain.ReplayChunks
import java.io.File
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow

class TerminalHarness(context: PaneContext = ctx(), sessionError: String? = null, cached: ByteArray? = null, val keyStore: dev.ccm.orrery.remote.feature.terminal.domain.ExtraKeysStore = dev.ccm.orrery.remote.feature.terminal.domain.NoExtraKeysStore) {
    val contexts = MutableStateFlow(context)
    val sessions = FakeSessions(sessionError)
    val actions = FakeActions()
    val fonts = FakeFonts()
    val vm = TerminalPaneViewModel("m1", context.pane.key, context.pane.sessionId, contexts, sessions, actions, fonts, { cached }, CoroutineScope(Dispatchers.Unconfined), keyStore = keyStore)

    val session: FakeSession
        get() = sessions.opened.last()

    val callbacks = TerminalPaneCallbacks(
        onText = vm::sendText,
        onExtraKey = vm::pressKey,
        onHardKey = vm::hardKey,
        onSubmit = vm::submitLine,
        onToggleDirect = vm::toggleDirect,
        onInputFocus = vm::onInputFocus,
        onAnswer = vm::answer,
        onSendQueued = vm::sendQueued,
        onDropQueued = vm::dropQueued,
        onOpenRead = vm::openRead,
        onCloseRead = vm::closeRead,
        onSaveFont = vm::saveFont,
        onSaveKeys = vm::saveKeys,
        onResetKeys = vm::resetKeys,
        onClearError = vm::clearActionError,
    )

    fun show(rule: ComposeContentTestRule, dark: Boolean = false, width: Int = 360, height: Int = 740) {
        rule.setContent {
            OrreryTheme(darkTheme = dark) {
                Box(Modifier.width(width.dp).height(height.dp)) {
                    TerminalPaneScreen(vm, callbacks, nowMillis = { NOW })
                }
            }
        }
    }

    companion object {
        const val NOW = 1_765_800_000_000L

        fun fixture(): String {
            val file = listOf(File("src/main/res/raw/terminal_fixture.ansi"), File("app/src/main/res/raw/terminal_fixture.ansi")).first { it.isFile }
            return String(ReplayChunks.lfToCrLf(file.readBytes()), Charsets.UTF_8)
        }
    }
}
