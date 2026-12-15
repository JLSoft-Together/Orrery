package dev.ccm.orrery.remote.feature.pipeline.ui

import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.pipeline.FakePipelineSource
import dev.ccm.orrery.remote.feature.pipeline.PIPELINE_READY
import dev.ccm.orrery.remote.feature.pipeline.SAMPLE_WORKSPACE
import dev.ccm.orrery.remote.feature.pipeline.data.PipelineFeed
import dev.ccm.orrery.remote.feature.pipeline.domain.PaneRef
import dev.ccm.orrery.remote.feature.pipeline.helloOf
import dev.ccm.orrery.remote.remote.command.CommandError
import dev.ccm.orrery.remote.remote.command.CommandResult
import dev.ccm.orrery.remote.remote.store.MachineView
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.launchIn
import kotlinx.coroutines.flow.onEach
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class PipelineViewModelTest {
    @After
    fun tearDown() = Dispatchers.resetMain()

    private class Probe(val vm: PipelineViewModel) {
        val toasts = mutableListOf<UiText>()
        val ui: PipelineUi
            get() = vm.ui.value
    }

    private fun TestScope.probe(source: FakePipelineSource): Probe {
        Dispatchers.setMain(StandardTestDispatcher(testScheduler))
        val vm = PipelineViewModel("m", source)
        val probe = Probe(vm)
        vm.runner.toasts.onEach { probe.toasts += it.text }.launchIn(backgroundScope)
        runCurrent()
        return probe
    }

    private fun feedOf(role: String?) = PipelineFeed("Mac", PIPELINE_READY, MachineView(workspace = SAMPLE_WORKSPACE, hello = helloOf(role), stale = false))

    private fun Probe.cards() = (ui.body as PipelineBody.Content).data.cards

    @Test
    fun loadsBoardAfterLoadingState() = runTest {
        Dispatchers.setMain(StandardTestDispatcher(testScheduler))
        val source = FakePipelineSource()
        val vm = PipelineViewModel("m", source)
        assertTrue(vm.ui.value.body is PipelineBody.Loading)
        runCurrent()
        assertTrue(vm.ui.value.body is PipelineBody.Content)
        assertEquals(1, source.fetches)
    }

    @Test
    fun failureShowsErrorAndRetryRecovers() = runTest {
        val source = FakePipelineSource()
        source.reply = { CommandResult.Failed(CommandError("timeout", null, null)) }
        val p = probe(source)
        assertTrue(p.ui.body is PipelineBody.Error)
        source.reply = { CommandResult.Ok(dev.ccm.orrery.remote.feature.pipeline.sampleReply()) }
        p.vm.load()
        assertTrue(p.ui.body is PipelineBody.Loading)
        runCurrent()
        assertEquals(6, p.cards().size)
    }

    @Test
    fun reloadFailureKeepsTheBoard() = runTest {
        val source = FakePipelineSource()
        val p = probe(source)
        source.reply = { CommandResult.Failed(CommandError("timeout", null, null)) }
        p.vm.load()
        runCurrent()
        assertTrue(p.ui.body is PipelineBody.Content)
    }

    @Test
    fun nonListProjectsGivesAnEmptyBoard() = runTest {
        val source = FakePipelineSource()
        source.reply = { CommandResult.Ok(dev.ccm.orrery.remote.feature.pipeline.jsonOf("""{"ok":true,"data":{"projects":5}}""")) }
        val p = probe(source)
        assertTrue(p.ui.body is PipelineBody.Content)
        assertEquals(0, p.cards().size)
    }

    @Test
    fun mergeSendsExactPayloadAndToasts() = runTest {
        val source = FakePipelineSource()
        val p = probe(source)
        val wp3 = p.cards().first { it.label == "WP-3" }
        p.vm.merge(wp3)
        assertTrue(wp3.id in p.ui.merging)
        runCurrent()
        assertEquals("ws.merge" to """{"paneKey":"p1","n":"3"}""", source.commands.calls.single().let { it.first to it.second.toString() })
        assertFalse(wp3.id in p.ui.merging)
        assertEquals(listOf<UiText>(UiText.Res(R.string.pip_merge_filled)), p.toasts)
    }

    @Test
    fun mergeNeedsFullRole() = runTest {
        val source = FakePipelineSource(feedOf("view"))
        val p = probe(source)
        assertFalse(p.ui.full)
        p.vm.merge(p.cards().first { it.label == "WP-3" })
        runCurrent()
        assertTrue(source.commands.calls.isEmpty())
        assertEquals(listOf<UiText>(UiText.Res(R.string.role_need_full)), p.toasts)
    }

    @Test
    fun mergeOnlyForMergeableCards() = runTest {
        val source = FakePipelineSource()
        val p = probe(source)
        p.vm.merge(p.cards().first { it.label == "WP-7" })
        runCurrent()
        assertTrue(source.commands.calls.isEmpty())
    }

    @Test
    fun mergeFailureToastsAndClearsBusy() = runTest {
        val source = FakePipelineSource()
        source.commands.failure = CommandError("denied", null, null)
        val p = probe(source)
        val wp3 = p.cards().first { it.label == "WP-3" }
        p.vm.merge(wp3)
        runCurrent()
        assertEquals(listOf<UiText>(UiText.Res(R.string.err_denied)), p.toasts)
        assertTrue(p.ui.merging.isEmpty())
    }

    @Test
    fun openResolvesPaneThroughWorkspaceAndGoneToasts() = runTest {
        val source = FakePipelineSource()
        val p = probe(source)
        var opened: Pair<PaneRef, Boolean>? = null
        p.vm.open(p.cards().first { it.label == "w2" }) { pane, chat -> opened = pane to chat }
        assertEquals("p1", opened!!.first.key)
        assertTrue(opened!!.first.isAgent)
        assertFalse(opened!!.second)
        opened = null
        p.vm.open(p.cards().first { it.label == "WP-5" }) { pane, chat -> opened = pane to chat }
        assertNull(opened)
        val gone = p.cards().first { it.label == "WP-3" }
        source.feedFlow.value = PipelineFeed("Mac", PIPELINE_READY, MachineView(workspace = null, stale = false))
        runCurrent()
        p.vm.open(gone) { _, _ -> opened = null }
        runCurrent()
        assertEquals(listOf<UiText>(UiText.Res(R.string.pip_pane_gone)), p.toasts)
    }

    @Test
    fun refreshFlagClearsAfterDelay() = runTest {
        val source = FakePipelineSource()
        val p = probe(source)
        p.vm.refresh()
        assertTrue(p.ui.refreshing)
        advanceTimeBy(700)
        runCurrent()
        assertFalse(p.ui.refreshing)
        assertEquals(2, source.fetches)
    }
}
