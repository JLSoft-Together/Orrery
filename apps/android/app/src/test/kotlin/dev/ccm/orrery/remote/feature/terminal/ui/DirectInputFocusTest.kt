package dev.ccm.orrery.remote.feature.terminal.ui

import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import dev.ccm.orrery.remote.core.kit.OrreryTextField
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h900dp-xxhdpi")
class DirectInputFocusTest {
    @get:Rule
    val rule = createComposeRule()

    @Test
    fun inactiveDirectInputDoesNotStealFocusFromTheComposeBox() {
        var active by mutableStateOf(false)
        rule.setContent {
            OrreryTheme(darkTheme = false) {
                Column {
                    var text by remember { mutableStateOf("") }
                    OrreryTextField(value = text, onValueChange = { text = it }, modifier = Modifier.testTag("box"))
                    DirectInput(active = active, enabled = true, onText = {}, onKey = { _, _, _, _ -> })
                }
            }
        }
        rule.onNodeWithTag("box").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("box").assertIsFocused()
        active = true
        rule.waitForIdle()
        rule.onNodeWithTag("direct-input").assertIsFocused()
        active = false
        rule.waitForIdle()
        rule.onNodeWithTag("box").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("box").assertIsFocused()
    }
}
