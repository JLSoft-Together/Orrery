package dev.ccm.orrery.remote.feature.deeplink

import androidx.navigation3.runtime.NavKey
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.deeplink.api.LinkFeed
import dev.ccm.orrery.remote.feature.deeplink.api.LinkNav
import dev.ccm.orrery.remote.feature.deeplink.api.LinkPort
import dev.ccm.orrery.remote.feature.deeplink.api.LinkSurface
import dev.ccm.orrery.remote.feature.deeplink.domain.DeepLink
import dev.ccm.orrery.remote.feature.deeplink.domain.PaneAction
import dev.ccm.orrery.remote.feature.deeplink.engine.DeepLinkRunner
import dev.ccm.orrery.remote.feature.home.api.HomeRoute
import dev.ccm.orrery.remote.feature.queue.api.QueueRoute
import dev.ccm.orrery.remote.feature.queue.menuJson
import dev.ccm.orrery.remote.feature.queue.paneJson
import dev.ccm.orrery.remote.feature.queue.workspaceJson
import dev.ccm.orrery.remote.feature.terminal.api.TerminalRoute
import dev.ccm.orrery.remote.feature.workspace.api.WorkspaceRoute
import dev.ccm.orrery.remote.remote.command.MachineCommands
import dev.ccm.orrery.remote.remote.link.LinkRoute
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus
import dev.ccm.orrery.remote.remote.store.MachineView
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.async
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.JsonObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

internal class FakeNav : LinkNav {
    val stack = mutableListOf<NavKey>()

    override fun reset(keys: List<NavKey>) {
        stack.clear()
        stack.addAll(keys)
    }

    override fun go(key: NavKey) {
        stack.add(key)
    }
}

internal class FakePort(val commands: ReadyCommands = ReadyCommands()) : LinkPort {
    val feeds = MutableStateFlow(LinkFeed("Mac", LinkState(LinkStatus.Ready, LinkRoute.Lan), MachineView(stale = false)))
    val selected = mutableListOf<String>()
    val stopped = mutableListOf<Pair<String, String>>()
    var machines = setOf("m1")

    override fun known(machineId: String) = machineId in machines

    override suspend fun select(machineId: String) {
        selected += machineId
    }

    override fun feed(machineId: String): Flow<LinkFeed> = feeds.map { it }

    override fun commands(machineId: String): MachineCommands = commands

    override fun stopped(machineId: String, paneKey: String) {
        stopped += machineId to paneKey
    }

    fun workspace(json: JsonObject?, stale: Boolean = false) {
        feeds.value = feeds.value.copy(view = MachineView(workspace = json, stale = stale))
    }
}

@OptIn(ExperimentalCoroutinesApi::class)
class DeepLinkRunnerTest {
    private val nav = FakeNav()
    private val port = FakePort()
    private val surface = LinkSurface()
    private val toasts = mutableListOf<UiText>()
    private val runner = DeepLinkRunner(port, nav, surface, waitMillis = 1_000)

    private fun collectToasts(scope: kotlinx.coroutines.CoroutineScope) {
        scope.async { surface.toasts.collect { toasts += it.text } }
    }

    @Test
    fun unknownMachineToastsAndDoesNotNavigate() = runTest {
        collectToasts(backgroundScope)
        runCurrent()
        runner.run(DeepLink.Machine("zzz"))
        runCurrent()
        assertEquals(listOf<UiText>(UiText.Res(R.string.link_unknown_machine)), toasts)
        assertTrue(nav.stack.isEmpty())
        assertTrue(port.selected.isEmpty())
    }

    @Test
    fun machineLinkSelectsAndResetsToHomeThenWorkspace() = runTest {
        runner.run(DeepLink.Machine("m1"))
        assertEquals(listOf("m1"), port.selected)
        assertEquals(listOf<NavKey>(HomeRoute, WorkspaceRoute("m1")), nav.stack)
    }

    @Test
    fun sleepPopsToRoot() = runTest {
        nav.stack.addAll(listOf(HomeRoute, WorkspaceRoute("m1")))
        runner.run(DeepLink.Sleep)
        assertEquals(listOf<NavKey>(HomeRoute), nav.stack)
    }

    @Test
    fun queueLinkPushesQueue() = runTest {
        runner.run(DeepLink.Queue("m1"))
        assertEquals(QueueRoute("m1"), nav.stack.last())
    }

    @Test
    fun testDevOnlyWithCap() = runTest {
        runner.run(DeepLink.TestDev("m1"))
        assertEquals(2, nav.stack.size)
    }

    @Test
    fun paneOpensTerminalWhenChatOff() = runTest {
        port.workspace(workspaceJson(paneJson("p1")))
        runner.run(DeepLink.Pane("m1", "p1"))
        assertEquals(TerminalRoute("m1", "p1", "s-p1"), nav.stack.last())
    }

    @Test
    fun paneGoneToastsWhenWorkspaceFresh() = runTest {
        collectToasts(backgroundScope)
        runCurrent()
        port.workspace(workspaceJson(paneJson("p1")))
        runner.run(DeepLink.Pane("m1", "nope"))
        runCurrent()
        assertEquals(listOf<UiText>(UiText.Res(R.string.link_pane_gone)), toasts)
        assertEquals(2, nav.stack.size)
    }

    @Test
    fun paneWaitsForWorkspaceThenOpens() = runTest {
        val job = async { runner.run(DeepLink.Pane("m1", "p1")) }
        runCurrent()
        assertEquals(2, nav.stack.size)
        port.workspace(workspaceJson(paneJson("p1")))
        job.await()
        assertEquals(3, nav.stack.size)
    }

    @Test
    fun paneGivesUpAfterWaitWithoutToast() = runTest {
        collectToasts(backgroundScope)
        runCurrent()
        val job = async { runner.run(DeepLink.Pane("m1", "p1")) }
        advanceTimeBy(1_500)
        job.await()
        assertEquals(2, nav.stack.size)
        assertTrue(toasts.isEmpty())
    }

    @Test
    fun stalePaneKeepsWaiting() = runTest {
        port.workspace(workspaceJson(paneJson("p1")), stale = true)
        val job = async { runner.run(DeepLink.Pane("m1", "gone")) }
        advanceTimeBy(1_500)
        job.await()
        assertEquals(2, nav.stack.size)
    }

    @Test
    fun menuLinkSendsAfterUndoWindowOnly() = runTest {
        port.workspace(workspaceJson(paneJson("p1", menu = menuJson("s1"))))
        val job = async { runner.run(DeepLink.Pane("m1", "p1", PaneAction.Menu("s1", 2))) }
        runCurrent()
        assertTrue(port.commands.calls.isEmpty())
        job.await()
        assertEquals("ws.menu", port.commands.calls.single().first)
    }

    @Test
    fun menuLinkWithStaleSigDoesNotSend() = runTest {
        collectToasts(backgroundScope)
        runCurrent()
        port.workspace(workspaceJson(paneJson("p1", menu = menuJson("other"))))
        runner.run(DeepLink.Pane("m1", "p1", PaneAction.Menu("s1", 2)))
        runCurrent()
        assertTrue(port.commands.calls.isEmpty())
        assertEquals(listOf<UiText>(UiText.Res(R.string.push_menu_stale)), toasts)
    }

    @Test
    fun stopLinkAsksBeforeSending() = runTest {
        port.workspace(workspaceJson(paneJson("p1", rail = "working")))
        val job = async { runner.run(DeepLink.Pane("m1", "p1", PaneAction.Stop)) }
        runCurrent()
        assertTrue(port.commands.calls.isEmpty())
        val ask = surface.active.value!!.stopper.prompt
        assertEquals("p1", ask.request.value?.paneKey)
        ask.answer(true)
        job.await()
        assertEquals("ws.keys", port.commands.calls.single().first)
        assertEquals(listOf("m1" to "p1"), port.stopped)
    }

    @Test
    fun stopLinkCancelledSendsNothing() = runTest {
        port.workspace(workspaceJson(paneJson("p1", rail = "working")))
        val job = async { runner.run(DeepLink.Pane("m1", "p1", PaneAction.Stop)) }
        runCurrent()
        surface.active.value!!.stopper.prompt.answer(false)
        job.await()
        assertTrue(port.commands.calls.isEmpty())
        assertTrue(port.stopped.isEmpty())
    }

    @Test
    fun stopLinkOfflineToasts() = runTest {
        collectToasts(backgroundScope)
        runCurrent()
        port.feeds.value = LinkFeed("Mac", LinkState(LinkStatus.Offline), MachineView(workspace = workspaceJson(paneJson("p1")), stale = false))
        val job = async { runner.run(DeepLink.Pane("m1", "p1", PaneAction.Stop)) }
        advanceTimeBy(1_500)
        job.await()
        runCurrent()
        assertEquals(listOf<UiText>(UiText.Res(R.string.stop_offline)), toasts)
        assertTrue(port.commands.calls.isEmpty())
    }
}

internal class ReadyCommands : MachineCommands {
    val calls = mutableListOf<Pair<String, JsonObject?>>()
    override val link: LinkState = LinkState(LinkStatus.Ready, LinkRoute.Lan)

    override suspend fun run(type: String, fields: JsonObject?, timeoutMillis: Long?): dev.ccm.orrery.remote.remote.command.CommandResult {
        calls += type to fields
        return dev.ccm.orrery.remote.remote.command.CommandResult.Ok(kotlinx.serialization.json.buildJsonObject { })
    }
}
