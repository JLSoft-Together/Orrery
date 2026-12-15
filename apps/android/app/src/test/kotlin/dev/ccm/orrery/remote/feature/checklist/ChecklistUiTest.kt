package dev.ccm.orrery.remote.feature.checklist

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.checklist.ui.ChecklistScreen
import dev.ccm.orrery.remote.feature.checklist.ui.ChecklistViewModel
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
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
@Config(sdk = [35], qualifiers = "w360dp-h800dp-xxhdpi")
class ChecklistUiTest {
    @get:Rule
    val rule = createComposeRule()

    private fun show(role: String = "full", responder: (String, kotlinx.serialization.json.JsonObject?) -> dev.ccm.orrery.remote.remote.command.CommandResult): FakeChecklistSource {
        val source = FakeChecklistSource(role)
        source.fake.responder = responder
        val vm = ChecklistViewModel("m", ROOT, source) { "error" }
        rule.setContent { OrreryTheme(darkTheme = false) { ChecklistScreen(vm, onBack = {}) } }
        rule.waitUntil(5000) { rule.onAllNodes(hasTestTag("cl-summary")).fetchSemanticsNodes().isNotEmpty() }
        return source
    }

    @Test
    fun showsItemsAndTheCheckStateAndTickingSendsAToggle() {
        var toggled = false
        val source = show { type, _ ->
            if (type == "checklist.toggle") toggled = true
            reply(
                listData(
                    items = listOf(item("t1", "Write tests", toggled), item("t2", "Ship", true, "agent")),
                    state = "pass",
                ),
            )
        }
        rule.onNodeWithText("Write tests").assertIsDisplayed()
        rule.onNodeWithTag("cl-summary").assertTextEquals("1 open")
        rule.onNodeWithTag("cl-state").assertTextEquals("Passed")
        rule.onNodeWithTag("cl-script").assertTextEquals("npm run qa")
        rule.onNodeWithTag("cl-item-t1").performClick()
        rule.waitUntil(5000) { source.fake.count("checklist.toggle") == 1 }
        rule.waitUntil(5000) { rule.onNodeWithTag("cl-summary").fetchSemanticsNode().config.toString().contains("Ready to merge") }
        val toggle = source.fake.of("checklist.toggle").single()
        assertEquals(JsonPrimitive(true), toggle["done"])
        rule.onNodeWithTag("cl-summary").assertTextEquals("Ready to merge")
    }

    @Test
    fun runAsksForTheCheckAndTellsWhenItStarted() {
        val source = show { type, _ ->
            if (type == "checklist.run") reply(buildJsonObject { put("ok", true); put("started", true) }) else reply(listData())
        }
        rule.onNodeWithTag("cl-run").assertIsEnabled().performClick()
        rule.waitUntil(5000) { source.fake.count("checklist.run") == 1 }
        rule.waitUntil(5000) { rule.onAllNodes(androidx.compose.ui.test.hasText("Check started on the computer")).fetchSemanticsNodes().isNotEmpty() }
        assertEquals(JsonPrimitive(ROOT), source.fake.of("checklist.run").single()["dir"])
    }

    @Test
    fun runIsOffWithoutAScriptAndShowsNoScript() {
        show { _, _ -> reply(listData(script = "")) }
        rule.onNodeWithText("No check script set").assertIsDisplayed()
        rule.onNodeWithTag("cl-run").assertIsNotEnabled()
    }

    @Test
    fun aChatPhoneSeesTheListButCannotToggleOrRun() {
        val source = show(role = "chat") { _, _ -> reply(listData(items = listOf(item("t1", "Write tests", false)))) }
        rule.onNodeWithTag("cl-run").assertIsNotEnabled()
        rule.onNodeWithTag("cl-item-t1").performClick()
        rule.waitForIdle()
        assertTrue(source.fake.of("checklist.toggle").isEmpty())
    }

    @Test
    fun anEmptyChecklistShowsTheEmptyState() {
        show { _, _ -> reply(listData()) }
        rule.onNodeWithText("No items yet. Agents and the computer add them.").assertIsDisplayed()
    }
}
