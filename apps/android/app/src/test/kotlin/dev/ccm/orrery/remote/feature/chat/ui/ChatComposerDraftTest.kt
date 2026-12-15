package dev.ccm.orrery.remote.feature.chat.ui

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performTextInput
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h900dp-xxhdpi")
class ChatComposerDraftTest {
    @get:Rule
    val rule = createComposeRule()

    private val seen = mutableListOf<String>()
    private val actions = ComposerActions(onSubmit = { _, _ -> }, onStop = {})

    @Test
    fun restoredTextFillsAnEmptyFieldAndIsReported() {
        var restored by mutableStateOf<String?>(null)
        rule.setContent {
            OrreryTheme(darkTheme = false) {
                ChatComposer(hint = "msg", enabled = true, working = false, actions = actions, restored = restored, onDraft = { seen += it })
            }
        }
        rule.waitForIdle()
        restored = "left over"
        rule.waitForIdle()
        rule.onNodeWithTag("chat-input").assertTextContains("left over")
        assertEquals("left over", seen.last())
    }

    @Test
    fun restoredTextNeverOverwritesWhatTheOwnerAlreadyTyped() {
        var restored by mutableStateOf<String?>(null)
        rule.setContent {
            OrreryTheme(darkTheme = false) {
                ChatComposer(hint = "msg", enabled = true, working = false, actions = actions, restored = restored, onDraft = { seen += it })
            }
        }
        rule.onNodeWithTag("chat-input").performTextInput("typed")
        rule.waitForIdle()
        restored = "left over"
        rule.waitForIdle()
        rule.onNodeWithTag("chat-input").assertTextContains("typed")
        assertEquals("typed", seen.last())
    }

    @Test
    fun withoutACallbackNothingIsReported() {
        rule.setContent { OrreryTheme(darkTheme = false) { ChatComposer(hint = "msg", enabled = true, working = false, actions = actions) } }
        rule.onNodeWithTag("chat-input").performTextInput("x")
        rule.waitForIdle()
        assertTrue(seen.isEmpty())
    }
}
