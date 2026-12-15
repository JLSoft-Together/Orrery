package dev.ccm.orrery.remote.core.kit

import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTextReplacement
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h800dp-xxhdpi")
class NameDialogTest {
    @get:Rule
    val rule = createComposeRule()

    @Test(timeout = 60_000)
    fun submitsTrimmedTypedName() {
        val submitted = mutableListOf<String>()
        rule.setContent {
            OrreryTheme(darkTheme = false) {
                NameDialog(title = "Rename", initial = "old", maxLength = 20, hint = "name", onSubmit = { submitted += it }, onDismiss = {})
            }
        }
        rule.onNodeWithTag("rename-field").performTextReplacement("  new name ")
        rule.onNodeWithTag("rename-save").performClick()
        assertEquals(listOf("new name"), submitted)
    }

    @Test(timeout = 60_000)
    fun capsLengthAtMax() {
        val submitted = mutableListOf<String>()
        rule.setContent {
            OrreryTheme(darkTheme = false) {
                NameDialog(title = "Rename", initial = "", maxLength = 5, hint = "name", onSubmit = { submitted += it }, onDismiss = {})
            }
        }
        rule.onNodeWithTag("rename-field").performTextInput("abcdefgh")
        rule.onNodeWithTag("rename-save").performClick()
        assertEquals(listOf("abcde"), submitted)
    }
}
