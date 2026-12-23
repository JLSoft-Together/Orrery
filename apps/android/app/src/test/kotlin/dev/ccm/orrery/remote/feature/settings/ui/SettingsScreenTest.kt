package dev.ccm.orrery.remote.feature.settings.ui

import androidx.compose.runtime.Composable
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollToNode
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.settings.api.SettingsExtras
import dev.ccm.orrery.remote.feature.settings.domain.LookPrefs
import androidx.compose.material3.Text
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

class Taps {
    val calls = mutableListOf<String>()

    fun actions() = SettingsActions(
        onTheme = { calls += "theme:$it" },
        onLanguage = { calls += "language:$it" },
        onFollow = { calls += "follow:$it" },
        onTextScale = { calls += "scale:$it" },
        onAskForget = { calls += "ask:$it" },
        onCancelForget = { calls += "cancel" },
        onConfirmForget = { calls += "confirm" },
    )
}

fun fullState(look: LookPrefs = LookPrefs()) = SettingsUiState(look = look, machines = twoMachines())

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h900dp-xxhdpi")
class SettingsScreenTest {
    @get:Rule
    val rule = createComposeRule()

    private val taps = Taps()

    private fun show(state: SettingsUiState, extras: SettingsExtras = SettingsExtras()) {
        rule.setContent { OrreryTheme(darkTheme = false) { Screen(state, extras) } }
    }

    @Composable
    private fun Screen(state: SettingsUiState, extras: SettingsExtras) = SettingsScreen(state, taps.actions(), extras, "4.1.1-dev")

    private fun scrollTo(tag: String) {
        rule.onNodeWithTag("settings-list").performScrollToNode(hasTestTag(tag))
    }

    @Test
    fun showsAppearanceConnectionMachinesAndAbout() {
        show(fullState())
        rule.onNodeWithTag("settings-language").assertIsDisplayed()
        rule.onNodeWithTag("settings-theme").assertIsDisplayed()
        scrollTo("settings-role")
        rule.onNodeWithTag("settings-role").assertIsDisplayed()
        rule.onNodeWithText("Full access").assertIsDisplayed()
        scrollTo("paired-b")
        rule.onNodeWithTag("paired-a").assertIsDisplayed()
        scrollTo("settings-version")
        rule.onNodeWithText("4.1.1-dev").assertIsDisplayed()
    }

    @Test
    fun pushRowsAreDisabledUntilPushExists() {
        show(fullState())
        scrollTo("settings-push")
        rule.onNodeWithTag("settings-push").assertIsNotEnabled()
        rule.onNodeWithText("Arrives in a later update").assertIsDisplayed()
    }

    @Test
    fun pickingAThemeReportsTheKey() {
        show(fullState())
        rule.onNodeWithTag("settings-theme").performClick()
        rule.onNodeWithTag("pick-dark").performClick()
        assertEquals(listOf("theme:dark"), taps.calls)
    }

    @Test
    fun pickingTheCurrentLanguageDoesNothing() {
        show(fullState(LookPrefs(language = "vi")))
        rule.onNodeWithTag("settings-language").performClick()
        rule.onNodeWithTag("pick-vi").performClick()
        assertTrue(taps.calls.isEmpty())
        rule.onNodeWithTag("settings-language").performClick()
        rule.onNodeWithTag("pick-en").performClick()
        assertEquals(listOf("language:en"), taps.calls)
    }

    @Test
    fun followDesktopSwitchAndTextScaleReport() {
        show(fullState())
        scrollTo("settings-follow-desktop")
        rule.onNodeWithTag("settings-follow-desktop").performClick()
        rule.onNodeWithTag("text-scale-3").performClick()
        assertEquals(listOf("follow:true", "scale:1.3"), taps.calls)
    }

    @Test
    fun tappingAPairedMachineAsksToForget() {
        show(fullState())
        scrollTo("paired-b")
        rule.onNodeWithTag("paired-b").performClick()
        assertEquals(listOf("ask:b"), taps.calls)
    }

    @Test
    fun forgetDialogShowsNameAndConfirms() {
        show(fullState().copy(forgetTarget = twoMachines()[1]))
        rule.onNodeWithText("Remove Office PC?").assertIsDisplayed()
        rule.onNodeWithTag("orrery-dialog-confirm").performClick()
        assertEquals(listOf("confirm"), taps.calls)
    }

    @Test
    fun securityAndUpdateRowsStayHiddenWithoutExtras() {
        show(fullState())
        rule.onNodeWithText("Security").assertDoesNotExist()
        rule.onNodeWithText("Updates").assertDoesNotExist()
    }

    @Test
    fun extrasAppearWhenProvided() {
        show(fullState(), SettingsExtras(security = { Text("lock-slot") }, update = { Text("update-slot") }))
        rule.onNodeWithText("lock-slot").assertIsDisplayed()
        rule.onNodeWithTag("settings-list").performScrollToNode(androidx.compose.ui.test.hasText("update-slot"))
        rule.onNodeWithText("update-slot").assertIsDisplayed()
    }
}
