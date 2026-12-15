package dev.ccm.orrery.remote.core.kit

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.platform.SoftwareKeyboardController
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.input.TextFieldValue
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@OptIn(ExperimentalTestApi::class)
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h900dp-xxhdpi")
class FieldInputTest {
    @get:Rule
    val rule = createComposeRule()

    private class CountingKeyboard : SoftwareKeyboardController {
        var shows = 0
        var hides = 0

        override fun show() {
            shows++
        }

        override fun hide() {
            hides++
        }
    }

    @Test
    fun tapOnFieldFocusesItAndRaisesTheKeyboard() {
        val keyboard = CountingKeyboard()
        rule.setContent {
            CompositionLocalProvider(LocalSoftwareKeyboardController provides keyboard) {
                OrreryTheme(darkTheme = false) {
                    var text by remember { mutableStateOf(TextFieldValue("")) }
                    OrreryTextField(value = text, onValueChange = { text = it }, modifier = Modifier.testTag("f"))
                }
            }
        }
        rule.onNodeWithTag("f").performClick()
        rule.mainClock.advanceTimeBy(200)
        rule.waitForIdle()
        rule.onNodeWithTag("f").assertIsFocused()
        assertTrue(keyboard.shows >= 1)
    }

    @Test
    fun tapOnFocusedFieldRaisesTheKeyboardAgain() {
        val keyboard = CountingKeyboard()
        rule.setContent {
            CompositionLocalProvider(LocalSoftwareKeyboardController provides keyboard) {
                OrreryTheme(darkTheme = false) {
                    var text by remember { mutableStateOf(TextFieldValue("")) }
                    OrreryTextField(value = text, onValueChange = { text = it }, modifier = Modifier.testTag("f"))
                }
            }
        }
        rule.onNodeWithTag("f").performClick()
        rule.mainClock.advanceTimeBy(200)
        val first = keyboard.shows
        rule.onNodeWithTag("f").performClick()
        rule.mainClock.advanceTimeBy(200)
        assertTrue(keyboard.shows > first)
    }

    @Test
    fun disabledFieldNeverRaisesTheKeyboard() {
        val keyboard = CountingKeyboard()
        rule.setContent {
            CompositionLocalProvider(LocalSoftwareKeyboardController provides keyboard) {
                OrreryTheme(darkTheme = false) {
                    OrreryTextField(value = "", onValueChange = {}, enabled = false, modifier = Modifier.testTag("f"))
                }
            }
        }
        rule.onNodeWithTag("f").performClick()
        rule.mainClock.advanceTimeBy(200)
        assertEquals(0, keyboard.shows)
    }

    @Test
    fun leadingBlankIsDroppedOnlyWhenFieldWasEmpty() {
        var text by mutableStateOf("")
        rule.setContent {
            OrreryTheme(darkTheme = false) {
                OrreryTextField(value = text, onValueChange = { text = it }, modifier = Modifier.testTag("f"))
            }
        }
        rule.onNodeWithTag("f").performTextInput(" abc")
        rule.waitForIdle()
        assertEquals("abc", text)
        rule.onNodeWithTag("f").performTextInput(" def")
        rule.waitForIdle()
        assertEquals("abc def", text)
    }

    @Test
    fun dropLeadingBlankKeepsSelectionAndComposition() {
        val empty = TextFieldValue("")
        val next = TextFieldValue("  ab", TextRange(4), TextRange(2, 4))
        val out = FieldText.dropLeadingBlank(empty, next)
        assertEquals("ab", out.text)
        assertEquals(TextRange(2), out.selection)
        assertEquals(TextRange(0, 2), out.composition)
        val kept = FieldText.dropLeadingBlank(TextFieldValue("x"), TextFieldValue(" xy"))
        assertEquals(" xy", kept.text)
        assertNull(FieldText.dropLeadingBlank(empty, TextFieldValue("  ", TextRange(2), TextRange(0, 2))).composition)
        assertEquals("abc", FieldText.dropLeadingBlank("", " ​abc"))
        assertEquals(" abc", FieldText.dropLeadingBlank("z", " abc"))
    }
}
