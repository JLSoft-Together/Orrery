package dev.ccm.orrery.remote.feature.chat.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onRoot
import com.github.takahirom.roborazzi.captureRoboImage
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

abstract class ChatShots(private val suffix: String) {
    @get:Rule
    val rule = createComposeRule()

    protected fun shoot(name: String, dark: Boolean, content: @Composable () -> Unit) {
        rule.mainClock.autoAdvance = false
        rule.setContent { OrreryTheme(darkTheme = dark) { content() } }
        rule.mainClock.advanceTimeBy(500)
        val mode = if (dark) "dark" else "light"
        rule.onRoot().captureRoboImage("src/test/screenshots/chat_${name}_${mode}_$suffix.png")
    }

    @Composable
    protected fun home() {
        ChatHomeBody(homeUi(), SWITCH_ROWS, HomeTaps().nav(), ChatHomeSlots(), { NOW }, {}, {}, { _, _ -> }, { dev.ccm.orrery.remote.feature.chat.domain.openTarget(it.row.pane, true) })
    }

    @Composable
    protected fun screen() {
        val content = chatContent()
        Column(Modifier.fillMaxSize().background(Orrery.colors.canvas)) {
            ChatHeaderBar(content, onBack = {})
            ChatList(content, NOW, ChatListActions({}, {}), Modifier.weight(1f))
        }
    }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h800dp-xxhdpi")
class ChatShotsEnTest : ChatShots("en") {
    @Test fun homeLight() = shoot("home", false) { home() }

    @Test fun homeDark() = shoot("home", true) { home() }

    @Test fun screenLight() = shoot("screen", false) { screen() }

    @Test fun screenDark() = shoot("screen", true) { screen() }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "vi-w360dp-h800dp-xxhdpi")
class ChatShotsViTest : ChatShots("vi") {
    @Test fun homeLight() = shoot("home", false) { home() }

    @Test fun homeDark() = shoot("home", true) { home() }
}
