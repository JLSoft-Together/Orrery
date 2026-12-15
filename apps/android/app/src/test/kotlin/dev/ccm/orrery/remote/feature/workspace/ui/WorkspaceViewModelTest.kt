package dev.ccm.orrery.remote.feature.workspace.ui

import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.core.kit.UiState
import dev.ccm.orrery.remote.core.time.AppClock
import dev.ccm.orrery.remote.feature.workspace.data.WorkspaceFeed
import dev.ccm.orrery.remote.feature.workspace.domain.pane
import dev.ccm.orrery.remote.remote.link.LinkReason
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus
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
import kotlinx.serialization.json.JsonPrimitive
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class WorkspaceViewModelTest {
    @After
    fun tearDown() = kotlinx.coroutines.Dispatchers.resetMain()

    private class Probe(val vm: WorkspaceViewModel) {
        var ui: WorkspaceUi = WorkspaceUi()
        val toasts = mutableListOf<UiText>()
    }

    private fun TestScope.probe(source: FakeWorkspaceSource): Probe {
        val dispatcher = StandardTestDispatcher(testScheduler)
        kotlinx.coroutines.Dispatchers.setMain(dispatcher)
        val vm = WorkspaceViewModel("m", source, AppClock { testScheduler.currentTime }, { "text$it" }, work = dispatcher)
        val probe = Probe(vm)
        vm.ui.onEach { probe.ui = it }.launchIn(backgroundScope)
        vm.runner.toasts.onEach { probe.toasts += it.text }.launchIn(backgroundScope)
        runCurrent()
        return probe
    }

    private fun Probe.content(): TabsContent = (ui.body as UiState.Content).value

    @Test
    fun cachedWorkspacePaintsAsContentWithoutWaitingForNetwork() = runTest {
        val source = FakeWorkspaceSource(WorkspaceFeed("Mac", LinkState(), viewOf(fromCache = true, stale = true)))
        val p = probe(source)
        assertTrue(p.ui.body is UiState.Content)
        assertEquals("t2".takeIf { false } ?: "t1", p.content().tab.key)
    }

    @Test
    fun firstNeedsYouTabAndPaneWinWithoutHistory() = runTest {
        val p = probe(FakeWorkspaceSource())
        assertEquals("t1", p.content().tab.key)
        assertEquals("b", p.content().paneKey)
        assertEquals(1, p.ui.needsCount)
        assertEquals(1, p.ui.closedCount)
    }

    @Test
    fun lastTabIsRestoredAndSelectionPersists() = runTest {
        val source = FakeWorkspaceSource().also { it.lastTabs.value = "t2" }
        val p = probe(source)
        assertEquals("t2", p.content().tab.key)
        p.vm.selectTab("t1")
        runCurrent()
        assertEquals("t1", p.content().tab.key)
        assertTrue("tab:t1" in source.calls)
    }

    @Test
    fun loadingThenTimeoutShowsErrorAndRetryRestartsTheClock() = runTest {
        val source = FakeWorkspaceSource(WorkspaceFeed("Mac", LinkState(LinkStatus.Discovering), viewOf(workspace = null, updatedAt = null)))
        val p = probe(source)
        assertEquals(UiState.Loading, p.ui.body)
        advanceTimeBy(10_001)
        runCurrent()
        assertEquals(UiState.Error("text${R.string.workspace_load_failed}"), p.ui.body)
        p.vm.retry()
        runCurrent()
        assertEquals(UiState.Loading, p.ui.body)
        assertTrue("retry" in source.calls && "resync" in source.calls)
    }

    @Test
    fun emptyWorkspaceShowsEmptyState() = runTest {
        val source = FakeWorkspaceSource(WorkspaceFeed("Mac", READY, viewOf(workspace = dev.ccm.orrery.remote.feature.workspace.domain.workspace(emptyList()))))
        val p = probe(source)
        assertTrue(p.ui.body is UiState.Empty)
    }

    @Test
    fun gridToggleGoesThroughTheSource() = runTest {
        val source = FakeWorkspaceSource()
        val p = probe(source)
        p.vm.toggleGrid()
        runCurrent()
        assertTrue(p.ui.grid)
    }

    @Test
    fun actionsSendProtocolCommands() = runTest {
        val source = FakeWorkspaceSource()
        val p = probe(source)
        val tab = p.content().tab
        val pane = p.content().pane!!
        p.vm.renameTab(tab, "New")
        p.vm.move(pane, "t2")
        p.vm.close(pane)
        p.vm.compact(pane)
        p.vm.reopen()
        p.vm.renameSession("t-b", "")
        runCurrent()
        assertEquals(listOf("ws.rename", "ws.move", "ws.close", "ws.compact", "ws.reopen", "terminal.alias"), source.commandsFake.calls.map { it.first })
        assertEquals(JsonPrimitive("New"), source.commandsFake.calls[0].second!!["name"])
    }

    @Test
    fun viewRoleBlocksActionsWithToast() = runTest {
        val hello = kotlinx.serialization.json.buildJsonObject { put("role", JsonPrimitive("view")) }
        val source = FakeWorkspaceSource(WorkspaceFeed("Mac", READY, viewOf(hello = hello)))
        val p = probe(source)
        p.vm.close(p.content().pane!!)
        runCurrent()
        assertTrue(source.commandsFake.calls.isEmpty())
        assertEquals(UiText.Res(R.string.role_need_full), p.toasts.single())
    }

    @Test
    fun commandFailureToastsNamedConnectionMessage() = runTest {
        val source = FakeWorkspaceSource()
        source.commandsFake.link = LinkState(LinkStatus.Reconnecting, reason = LinkReason.DesktopAbsent)
        source.commandsFake.failure = dev.ccm.orrery.remote.remote.command.CommandError(
            "offline", null, dev.ccm.orrery.remote.remote.command.connFailure(source.commandsFake.link, "offline"),
        )
        val p = probe(source)
        p.vm.reopen()
        runCurrent()
        val msg = p.toasts.single() as UiText.Res
        assertEquals(R.string.conn_link_down, msg.id)
        assertNotNull(msg.args.firstOrNull())
    }

    @Test
    fun calmLinkHidesFirstThreeSecondsOfReconnectingThenShows() = runTest {
        val source = FakeWorkspaceSource(WorkspaceFeed("Mac", READY, viewOf()))
        val p = probe(source)
        assertEquals(READY, p.ui.shownLink)
        source.feed.value = source.feed.value.copy(link = LinkState(LinkStatus.Reconnecting, attempt = 1))
        runCurrent()
        assertEquals(READY, p.ui.shownLink)
        advanceTimeBy(3_100)
        runCurrent()
        assertEquals(LinkStatus.Reconnecting, p.ui.shownLink!!.status)
    }

    @Test
    fun confirmAnswerGoesToSourceAndCallsDone() = runTest {
        val source = FakeWorkspaceSource()
        val p = probe(source)
        var done = false
        p.vm.answerConfirm("c1", true) { done = true }
        runCurrent()
        assertTrue("confirm:c1:true" in source.calls && done)
    }

    @Test
    fun paneParseHelperIsShared() {
        assertEquals("a", pane("a")["key"].let { (it as JsonPrimitive).content })
    }
}
