package dev.ccm.orrery.remote.feature.pipeline.ui

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.pipeline.FakePipelineSource
import dev.ccm.orrery.remote.feature.pipeline.PIPELINE_READY
import dev.ccm.orrery.remote.feature.pipeline.SAMPLE_WORKSPACE
import dev.ccm.orrery.remote.feature.pipeline.data.PipelineFeed
import dev.ccm.orrery.remote.feature.pipeline.domain.PaneRef
import dev.ccm.orrery.remote.feature.pipeline.helloOf
import dev.ccm.orrery.remote.feature.pipeline.jsonOf
import dev.ccm.orrery.remote.feature.pipeline.sampleReply
import dev.ccm.orrery.remote.remote.command.CommandError
import dev.ccm.orrery.remote.remote.command.CommandResult
import dev.ccm.orrery.remote.remote.store.MachineView
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.TestCoroutineScheduler
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@OptIn(ExperimentalCoroutinesApi::class)
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w390dp-h2600dp-xxhdpi")
class PipelineScreenTest {
    @get:Rule
    val rule = createComposeRule()

    private val scheduler = TestCoroutineScheduler()
    private val opened = mutableListOf<Pair<PaneRef, Boolean>>()

    @After
    fun tearDown() = Dispatchers.resetMain()

    private fun show(source: FakePipelineSource): PipelineViewModel {
        Dispatchers.setMain(StandardTestDispatcher(scheduler))
        val vm = PipelineViewModel("m", source)
        rule.setContent {
            OrreryTheme(darkTheme = false) {
                PipelineScreen(vm, onBack = {}, onOpenPane = { pane, chat -> opened += pane to chat })
            }
        }
        settle()
        return vm
    }

    private fun settle() {
        scheduler.runCurrent()
        rule.waitForIdle()
        scheduler.runCurrent()
        rule.waitForIdle()
    }

    @Test
    fun showsColumnsReasonsAndSendsMergeForAPackage() {
        val source = FakePipelineSource()
        show(source)
        rule.onNodeWithText("Pipeline and work packages").assertIsDisplayed()
        rule.onNodeWithText("1 of 3 phases done").assertIsDisplayed()
        rule.onNodeWithText("Gate G2: approve").assertIsDisplayed()
        rule.onNodeWithText("Report: partial").assertIsDisplayed()
        rule.onNodeWithText("WP-3").assertIsDisplayed()
        rule.onNodeWithTag("pipeline-merge-api@wp3").performClick()
        settle()
        val sent = source.commands.calls.single()
        assertEquals("ws.merge", sent.first)
        assertEquals("""{"paneKey":"p1","n":"3"}""", sent.second.toString())
        rule.onNodeWithText("Typed on the computer. Press Enter there to merge.").assertIsDisplayed()
    }

    @Test
    fun aPhoneWithoutFullRoleCannotMerge() {
        val source = FakePipelineSource(PipelineFeed("Mac", PIPELINE_READY, MachineView(workspace = SAMPLE_WORKSPACE, hello = helloOf("view"), stale = false)))
        show(source)
        rule.onNodeWithText("Merge needs Full access.").assertIsDisplayed()
        rule.onNodeWithTag("pipeline-merge-api@wp3").assertIsNotEnabled()
        assertTrue(source.commands.calls.isEmpty())
    }

    @Test
    fun errorShowsRetryInPlaceAndRecovers() {
        val source = FakePipelineSource()
        source.reply = { CommandResult.Failed(CommandError("timeout", null, null)) }
        show(source)
        rule.onNodeWithTag("pipeline-error").assertIsDisplayed()
        source.reply = { CommandResult.Ok(sampleReply()) }
        rule.onNodeWithText("Retry").performClick()
        settle()
        rule.onNodeWithText("WP-3").assertIsDisplayed()
    }

    @Test
    fun noPipelineShowsTheEmptyState() {
        val source = FakePipelineSource()
        source.reply = { CommandResult.Ok(jsonOf("""{"ok":true,"data":{"projects":[]}}""")) }
        show(source)
        rule.onNodeWithText("No pipeline or work package in the projects of open panes.").assertIsDisplayed()
    }

    @Test
    fun openPaneRoutesThroughTheWorkspacePane() {
        show(FakePipelineSource())
        rule.onNodeWithTag("pipeline-open-api#pipeline#w2").performClick()
        settle()
        assertEquals("p1", opened.single().first.key)
    }
}
