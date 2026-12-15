package dev.ccm.orrery.remote.feature.home.ui

import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.home.api.MachineSwitchChip
import dev.ccm.orrery.remote.feature.home.api.MachineSwitchSheet
import dev.ccm.orrery.remote.feature.home.api.SwitchRow
import dev.ccm.orrery.remote.remote.link.LinkState
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h900dp-xxhdpi")
class MachineSwitchTest {
    @get:Rule
    val rule = createComposeRule()

    private val rows = listOf(
        SwitchRow("a", "Desk", ReadyLan, 5, true),
        SwitchRow("b", "Laptop", LinkState(), 2, false),
        SwitchRow("c", "Mini", LinkState(), 1, false),
    )

    @Test
    fun chipShowsCurrentNameAndOthersWaiting() {
        rule.setContent { OrreryTheme(darkTheme = false) { MachineSwitchChip(rows, onClick = {}) } }
        rule.onNodeWithText("Desk").assertExists()
        rule.onNodeWithTag("machine-switch-others", useUnmergedTree = true).assertExists()
        rule.onNodeWithText("3", useUnmergedTree = true).assertExists()
    }

    @Test
    fun sheetPicksAMachineAndOpensStates() {
        val picked = mutableListOf<String>()
        rule.setContent {
            OrreryTheme(darkTheme = false) {
                MachineSwitchSheet(rows, onPick = { picked += "pick:$it" }, onStates = { picked += "states" }, onDismiss = {})
            }
        }
        rule.onNodeWithText("Current").assertExists()
        rule.onNodeWithTag("machine-switch-b").performClick()
        rule.onNodeWithTag("machine-switch-states").performClick()
        assertEquals(listOf("pick:b", "states"), picked)
    }
}
