package dev.ccm.orrery.remote.feature.chat.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onRoot
import com.github.takahirom.roborazzi.captureRoboImage
import dev.ccm.orrery.remote.core.kit.UiState
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.chat.domain.OutboxItem
import dev.ccm.orrery.remote.feature.chat.domain.OutboxState
import dev.ccm.orrery.remote.feature.chat.domain.menuJson
import dev.ccm.orrery.remote.feature.chat.domain.paneJson
import dev.ccm.orrery.remote.feature.chat.domain.tabJson
import dev.ccm.orrery.remote.feature.chat.domain.workspaceJson
import dev.ccm.orrery.remote.feature.chat.domain.me
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

abstract class ChatSendShots(private val suffix: String) {
    @get:Rule
    val rule = createComposeRule()

    protected fun shoot(dark: Boolean, content: @Composable () -> Unit) {
        rule.mainClock.autoAdvance = false
        rule.setContent { OrreryTheme(darkTheme = dark) { content() } }
        rule.mainClock.advanceTimeBy(500)
        val mode = if (dark) "dark" else "light"
        rule.onRoot().captureRoboImage("src/test/screenshots/chat_send_${mode}_$suffix.png")
    }

    @Composable
    protected fun sendScreen() {
        val pane = paneJson("a", title = "Refactor auth", rail = "asked", menu = menuJson(question = "Run npm test in the sandbox?", labels = listOf("Yes", "Yes, and don't ask again", "No")))
        val view = chatViewOf(workspace = workspaceJson(listOf(tabJson("t1", listOf(pane), project = "/w/alpha"))))
        val content = chatContent(items = listOf(me("m1", 1, "Please fix the redirect uri"), dev.ccm.orrery.remote.feature.chat.domain.ai("a1", 2, "Done, running tests next.")), view = view)
        val menu = content.pane.menu!!
        val outbox = listOf(OutboxItem(1, "and add a test", emptySet(), state = OutboxState.Unsent))
        val slots = ChatListSlots(
            outbox = { for (o in outbox) item(key = "o${o.id}") { OutboxBubble(o, onResend = {}) } },
            ask = { item(key = "ask") { AskCard(menu, enabled = true, actions = AskActions({}, {}), command = null) } },
            pending = true,
        )
        Column(Modifier.fillMaxSize().background(Orrery.colors.canvas)) {
            ChatHeader(content, online = true, onBack = {}, onMore = {})
            ChatList(content, NOW, ChatListActions({}, {}), Modifier.weight(1f), slots)
            ChatComposer(
                hint = androidx.compose.ui.res.stringResource(dev.ccm.orrery.remote.R.string.chat_reply_to, content.agentName),
                enabled = true,
                working = false,
                actions = ComposerActions({ _, _ -> }, {}, onPlus = {}),
            )
        }
    }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h800dp-xxhdpi")
class ChatSendShotsEnTest : ChatSendShots("en") {
    @Test fun light() = shoot(false) { sendScreen() }

    @Test fun dark() = shoot(true) { sendScreen() }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "vi-w360dp-h800dp-xxhdpi")
class ChatSendShotsViTest : ChatSendShots("vi") {
    @Test fun light() = shoot(false) { sendScreen() }
}
