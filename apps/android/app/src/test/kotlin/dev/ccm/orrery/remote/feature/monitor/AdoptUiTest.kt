package dev.ccm.orrery.remote.feature.monitor

import android.content.Context
import android.content.res.Configuration
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.test.core.app.ApplicationProvider
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.monitor.domain.AdoptFlowInfo
import dev.ccm.orrery.remote.feature.monitor.domain.AdoptOffer
import dev.ccm.orrery.remote.feature.monitor.domain.AdoptPhase
import dev.ccm.orrery.remote.feature.monitor.domain.AdoptPlan
import dev.ccm.orrery.remote.feature.monitor.domain.AdoptStage
import dev.ccm.orrery.remote.feature.monitor.domain.AdoptState
import dev.ccm.orrery.remote.feature.monitor.ui.AdoptActions
import dev.ccm.orrery.remote.feature.monitor.ui.AdoptSheetBody
import dev.ccm.orrery.remote.feature.monitor.ui.MonitorActions
import dev.ccm.orrery.remote.feature.monitor.ui.MonitorScreen
import dev.ccm.orrery.remote.feature.monitor.ui.SessionDetailScreen
import dev.ccm.orrery.remote.feature.monitor.ui.adoptPlanBody
import dev.ccm.orrery.remote.feature.monitor.ui.adoptReasonText
import java.util.Locale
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
class AdoptUiTest {
    @get:Rule
    val rule = createComposeRule()

    private fun res(locale: String) = ApplicationProvider.getApplicationContext<Context>().let { ctx ->
        val config = Configuration(ctx.resources.configuration).apply { setLocale(Locale.forLanguageTag(locale)) }
        ctx.createConfigurationContext(config).resources
    }

    private fun actions(opened: MutableList<String>) = MonitorActions(
        onSelect = {},
        onToggleMode = {},
        onOpenDetail = {},
        onAskRename = {},
        onRetry = {},
        onSubmitRename = {},
        onDismissRename = {},
        onAdopt = { opened.add(it.terminalId) },
    )

    @Test
    fun externalCardShowsTagAndButtonForChatOrFull() {
        val opened = mutableListOf<String>()
        val two = scenarioSessions().filter { it.terminalId == "t-c" || it.terminalId == "t-a" }
        val state = scenarioState(sessions = two).copy(external = setOf("t-c"), canAdopt = true)
        rule.setContent { OrreryTheme(darkTheme = false) { MonitorScreen(state, NOW, actions(opened)) } }
        rule.onNodeWithTag("adopt-tag", useUnmergedTree = true).assertExists()
        rule.onNodeWithTag("adopt-btn-t-c").performClick()
        assertEquals(listOf("t-c"), opened)
        rule.onNodeWithTag("adopt-btn-t-a").assertDoesNotExist()
    }

    @Test
    fun viewRoleShowsNoTagNoButton() {
        val state = scenarioState().copy(external = emptySet(), canAdopt = false)
        rule.setContent { OrreryTheme(darkTheme = false) { MonitorScreen(state, NOW, actions(mutableListOf())) } }
        rule.onNodeWithTag("adopt-tag", useUnmergedTree = true).assertDoesNotExist()
        rule.onNodeWithTag("adopt-btn-t-c").assertDoesNotExist()
    }

    @Test
    fun detailShowsOpenInOrreryAboveOpenTerminal() {
        var taps = 0
        val detail = scenarioDetail("t-c").copy(external = true, canAdopt = true)
        rule.setContent {
            OrreryTheme(darkTheme = false) {
                SessionDetailScreen(detail, onBack = {}, onOpenTerminal = {}, onAskRename = {}, onSubmitRename = {}, onDismissRename = {}, onAdopt = { taps++ })
            }
        }
        rule.onNodeWithTag("adopt-btn-t-c").performClick()
        assertEquals(1, taps)
        rule.onNodeWithTag("detail-open-terminal").assertIsDisplayed()
    }

    @Test
    fun askSheetShowsPlanTextAndConfirms() {
        var confirms = 0
        val state = AdoptState("t-c", "Fix", AdoptPhase.Ask, AdoptOffer(AdoptPlan.Busy, "t-c", "Fix"))
        rule.setContent { OrreryTheme(darkTheme = false) { AdoptSheetBody(state, AdoptActions({ confirms++ }, {}, {})) } }
        rule.onNodeWithText("Open in Orrery when idle?").assertIsDisplayed()
        rule.onNodeWithText(res("en").getString(R.string.adopt_body_busy)).assertIsDisplayed()
        rule.onNodeWithText("Wait and open").performClick()
        assertEquals(1, confirms)
    }

    @Test
    fun waitingSheetOffersHideAndCancelAndShowsTheNote() {
        var cancels = 0
        val state = AdoptState("t-c", "Fix", AdoptPhase.Waiting, AdoptOffer(AdoptPlan.Busy, "t-c", "Fix"), AdoptFlowInfo("f1", AdoptStage.Stopping), error = "stopping")
        rule.setContent { OrreryTheme(darkTheme = false) { AdoptSheetBody(state, AdoptActions({}, { cancels++ }, {})) } }
        rule.onNodeWithText("Closing the agent in the external terminal").assertIsDisplayed()
        rule.onNodeWithText("Already closing, cannot cancel now").assertIsDisplayed()
        rule.onNodeWithTag("adopt-close").assertIsDisplayed()
        rule.onNodeWithTag("adopt-stop-wait").performClick()
        assertEquals(1, cancels)
    }

    @Test
    fun startingSheetShowsShimmerNotSpinner() {
        rule.setContent { OrreryTheme(darkTheme = false) { AdoptSheetBody(AdoptState("t-c", "Fix"), AdoptActions({}, {}, {})) } }
        rule.onNodeWithTag("adopt-loading").assertExists()
        rule.onNodeWithTag("adopt-body").assertDoesNotExist()
    }

    @Test
    fun planBodiesDifferAndReasonsMapInBothLanguages() {
        for (locale in listOf("en", "vi")) {
            val r = res(locale)
            val bodies = AdoptPlan.entries.map { r.getString(adoptPlanBody(it)) }.toSet()
            assertEquals(4, bodies.size)
            for (text in bodies) assertTrue(text, !text.contains('\u2014') && !text.contains('\u00b7'))
        }
        for (plan in listOf(AdoptPlan.Idle, AdoptPlan.Gone)) {
            assertTrue(!res("vi").getString(adoptPlanBody(plan, fresh = true)).contains("Lịch sử giữ nguyên"))
        }
        assertTrue(res("vi").getString(adoptPlanBody(AdoptPlan.Idle)).contains("đóng agent"))
        assertEquals(R.string.adopt_err_in_pane, adoptReasonText("inPane"))
        assertEquals(R.string.adopt_err_new_turn, adoptReasonText("newTurn"))
        assertEquals(R.string.err_role_denied, adoptReasonText("denied"))
        assertEquals(R.string.err_internal, adoptReasonText(null))
        assertEquals("Ngoài Orrery", res("vi").getString(R.string.adopt_tag))
        assertEquals("Mở trong Orrery", res("vi").getString(R.string.adopt_button))
    }
}
