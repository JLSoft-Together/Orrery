package dev.ccm.orrery.remote.feature.workspace.ui

import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.core.kit.UiState
import dev.ccm.orrery.remote.core.time.AppClock
import dev.ccm.orrery.remote.feature.workspace.data.WorkspaceFeed
import dev.ccm.orrery.remote.feature.workspace.domain.agentPane
import dev.ccm.orrery.remote.feature.workspace.domain.tab
import dev.ccm.orrery.remote.feature.workspace.domain.workspace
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
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class WorkspaceStopTest {
    @After
    fun tearDown() = kotlinx.coroutines.Dispatchers.resetMain()

    private class Probe(val vm: WorkspaceViewModel) {
        val toasts = mutableListOf<UiText>()
    }

    private fun TestScope.probe(source: FakeWorkspaceSource): Probe {
        val dispatcher = StandardTestDispatcher(testScheduler)
        kotlinx.coroutines.Dispatchers.setMain(dispatcher)
        val vm = WorkspaceViewModel("m", source, AppClock { testScheduler.currentTime }, { "text$it" }, work = dispatcher)
        val p = Probe(vm)
        vm.ui.launchIn(backgroundScope)
        vm.runner.toasts.onEach { p.toasts += it.text }.launchIn(backgroundScope)
        runCurrent()
        return p
    }

    private fun Probe.pane(key: String) = (vm.ui.value.body as UiState.Content).value.model.panes.first { it.key == key }

    private fun withMenu(pane: JsonObject, sig: String): JsonObject = JsonObject(
        pane + ("menu" to buildJsonObject {
            put("sig", JsonPrimitive(sig))
            put("kind", JsonPrimitive("permission"))
            put("items", JsonArray(listOf(buildJsonObject { put("index", JsonPrimitive(1)); put("label", JsonPrimitive("Yes")) })))
        }),
    )

    @Test
    fun stopAsksAndSendsEscOnlyAfterConfirm() = runTest {
        val source = FakeWorkspaceSource()
        val p = probe(source)
        p.vm.stop(p.pane("a"))
        runCurrent()
        assertEquals("a", p.vm.stopper.prompt.request.value!!.paneKey)
        assertTrue(source.commandsFake.calls.isEmpty())
        p.vm.stopper.prompt.answer(true)
        runCurrent()
        val (type, fields) = source.commandsFake.calls.single()
        assertEquals("ws.keys", type)
        assertEquals(JsonPrimitive("a"), fields!!["paneKey"])
        assertEquals(JsonPrimitive("stop"), fields["keys"])
        assertEquals(listOf<UiText>(UiText.Res(R.string.chat_stopped)), p.toasts)
    }

    @Test
    fun stopCancelSendsNothing() = runTest {
        val source = FakeWorkspaceSource()
        val p = probe(source)
        p.vm.stop(p.pane("a"))
        runCurrent()
        p.vm.stopper.prompt.answer(false)
        runCurrent()
        assertTrue(source.commandsFake.calls.isEmpty())
        assertTrue(p.toasts.isEmpty())
    }

    @Test
    fun stopOnIdlePaneIsRefusedWithoutAsking() = runTest {
        val source = FakeWorkspaceSource()
        val p = probe(source)
        p.vm.stop(p.pane("c"))
        runCurrent()
        assertNull(p.vm.stopper.prompt.request.value)
        assertEquals(listOf<UiText>(UiText.Res(R.string.stop_not_running)), p.toasts)
    }

    @Test
    fun viewRoleIsGatedBeforeAsking() = runTest {
        val hello = buildJsonObject { put("role", JsonPrimitive("view")) }
        val source = FakeWorkspaceSource(WorkspaceFeed("Mac", READY, viewOf(hello = hello)))
        val p = probe(source)
        p.vm.stop(p.pane("a"))
        runCurrent()
        assertNull(p.vm.stopper.prompt.request.value)
        assertEquals(listOf<UiText>(UiText.Res(R.string.role_no_chat)), p.toasts)
        assertTrue(source.commandsFake.calls.isEmpty())
    }

    @Test
    fun menusAndRailChangesNeverSendByThemselves() = runTest {
        val source = FakeWorkspaceSource()
        probe(source)
        for ((i, rail) in listOf("asked", "working", "asked", "subagents", "asked").withIndex()) {
            val ws = workspace(listOf(tab("t1", listOf(withMenu(agentPane("a", rail = rail), "sig-$i"), agentPane("b", rail = "asked")))))
            source.feed.value = WorkspaceFeed("Mac mini", READY, viewOf(workspace = ws))
            runCurrent()
            advanceTimeBy(5_000)
            runCurrent()
        }
        assertTrue(source.commandsFake.calls.none { it.first == "ws.menu" || it.first == "ws.keys" })
    }
}
