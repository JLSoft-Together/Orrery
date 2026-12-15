package dev.ccm.orrery.remote.feature.viewers.ui

import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.draft.ChatDrafts
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.viewers.FakeViewerSource
import dev.ccm.orrery.remote.feature.viewers.ROOT
import dev.ccm.orrery.remote.feature.viewers.arr
import dev.ccm.orrery.remote.feature.viewers.cmdFail
import dev.ccm.orrery.remote.feature.viewers.confirmReply
import dev.ccm.orrery.remote.feature.viewers.okReply
import dev.ccm.orrery.remote.feature.viewers.roleHello
import dev.ccm.orrery.remote.feature.viewers.ui.run.RunLogViewModel
import dev.ccm.orrery.remote.feature.viewers.ui.run.RunViewModel
import dev.ccm.orrery.remote.remote.store.MachineView
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.cancel
import kotlinx.coroutines.launch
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
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class RunViewModelTest {
    @After
    fun tearDown() = Dispatchers.resetMain()

    private fun TestScope.setup(role: String = "full"): FakeViewerSource {
        Dispatchers.setMain(StandardTestDispatcher(testScheduler))
        val source = FakeViewerSource(backgroundScope)
        source.view.value = MachineView(hello = roleHello(role))
        source.commands.on("run.configs") {
            okReply(arr(buildJsonObject { put("id", "c1"); put("name", "Debug"); put("type", "flutter") }, buildJsonObject { put("id", "c2"); put("name", "Release"); put("type", "gradle") }))
        }
        source.commands.on("run.devices") {
            okReply(arr(buildJsonObject { put("id", "d0"); put("name", "Off"); put("state", "offline") }, buildJsonObject { put("id", "d1"); put("name", "Pixel"); put("state", "ready") }))
        }
        source.commands.on("run.sessions") {
            okReply(
                arr(
                    buildJsonObject { put("id", "s1"); put("configName", "Debug"); put("state", "running"); put("cwd", ROOT) },
                    buildJsonObject { put("id", "sx"); put("configName", "Other"); put("state", "running"); put("cwd", "C:\\other") },
                ),
            )
        }
        return source
    }

    private fun sessionEvent(id: String, state: String) = buildJsonObject {
        put("t", "run.event")
        put("event", buildJsonObject { put("type", "session"); put("session", buildJsonObject { put("id", id); put("configName", "Debug"); put("state", state); put("cwd", ROOT) }) })
    }

    @Test
    fun loadFillsConfigsDevicesAndMySessionsAndPicksDefaults() = runTest {
        val source = setup()
        val vm = RunViewModel("m", ROOT, source)
        runCurrent()
        val ui = vm.ui.value
        assertFalse(ui.loading)
        assertEquals(listOf("c1", "c2"), ui.configs.map { it.id })
        assertEquals("c1", ui.configId)
        assertEquals("d1", ui.deviceId)
        assertEquals(listOf("s1"), ui.board.sessions.keys.toList())
        assertEquals(listOf("run.configs", "run.devices", "run.sessions"), source.commands.types())
        assertEquals(ROOT, (source.commands.fieldsOf("run.configs")!!["root"] as JsonPrimitive).content)
        vm.viewModelScope.cancel()
    }

    @Test
    fun loadFailureShowsAnErrorAndRetryRecovers() = runTest {
        val source = setup()
        source.commands.on("run.configs") { cmdFail("offline") }
        val vm = RunViewModel("m", ROOT, source)
        runCurrent()
        assertNotNull(vm.ui.value.error)
        source.commands.handlers.remove("run.configs")
        source.commands.on("run.configs") { okReply(arr(buildJsonObject { put("id", "c1") })) }
        vm.load()
        runCurrent()
        assertNull(vm.ui.value.error)
        assertEquals(1, vm.ui.value.configs.size)
        vm.viewModelScope.cancel()
    }

    @Test
    fun sessionEventsUpdateTheBoardLive() = runTest {
        val source = setup()
        val vm = RunViewModel("m", ROOT, source)
        runCurrent()
        source.bus.emit(sessionEvent("s1", "stopping"))
        source.bus.emit(sessionEvent("s2", "building"))
        runCurrent()
        assertEquals("stopping", vm.ui.value.board.sessions.getValue("s1").state)
        assertTrue(vm.ui.value.board.sessions.containsKey("s2"))
        vm.viewModelScope.cancel()
    }

    @Test
    fun startSendsConfigAndDeviceAndReloadsWhenTheSessionIsNew() = runTest {
        val source = setup()
        source.commands.on("run.start") { okReply(buildJsonObject { put("sessionId", "s9") }) }
        val vm = RunViewModel("m", ROOT, source)
        runCurrent()
        vm.pickConfig("c2")
        vm.pickDevice("d0")
        assertEquals("d1", vm.ui.value.deviceId)
        vm.start()
        runCurrent()
        val fields = source.commands.fieldsOf("run.start")!!
        assertEquals("c2", (fields["configId"] as JsonPrimitive).content)
        assertEquals("d1", (fields["deviceId"] as JsonPrimitive).content)
        assertEquals(ROOT, (fields["root"] as JsonPrimitive).content)
        assertFalse(vm.ui.value.starting)
        assertEquals(2, source.commands.count("run.sessions"))
        vm.viewModelScope.cancel()
    }

    @Test
    fun startWithNoDeviceSendsNull() = runTest {
        val source = setup()
        source.commands.on("run.devices") { okReply(JsonArray(emptyList())) }
        source.commands.on("run.start") { okReply(buildJsonObject { put("sessionId", "s1") }) }
        val vm = RunViewModel("m", ROOT, source)
        runCurrent()
        vm.start()
        runCurrent()
        assertEquals("null", source.commands.fieldsOf("run.start")!!["deviceId"].toString())
        assertEquals(1, source.commands.count("run.sessions"))
        vm.viewModelScope.cancel()
    }

    @Test
    fun viewRoleCannotStartStopOrReload() = runTest {
        val source = setup(role = "view")
        val vm = RunViewModel("m", ROOT, source)
        val toasts = mutableListOf<UiText>()
        backgroundScope.launch(StandardTestDispatcher(testScheduler)) { vm.toasts.collect { toasts += it.text } }
        runCurrent()
        assertFalse(vm.ui.value.full)
        vm.start()
        vm.stop(vm.ui.value.board.sessions.getValue("s1"))
        vm.reload(vm.ui.value.board.sessions.getValue("s1"), hot = true)
        runCurrent()
        assertEquals(0, source.commands.count("run.start") + source.commands.count("run.stop") + source.commands.count("run.reload"))
        assertEquals(3, toasts.size)
        vm.viewModelScope.cancel()
    }

    @Test
    fun stopAndReloadSendTheSessionAndHotFlag() = runTest {
        val source = setup()
        val vm = RunViewModel("m", ROOT, source)
        runCurrent()
        val s1 = vm.ui.value.board.sessions.getValue("s1")
        vm.reload(s1, hot = false)
        vm.stop(s1)
        runCurrent()
        val reload = source.commands.fieldsOf("run.reload")!!
        assertEquals("s1", (reload["sessionId"] as JsonPrimitive).content)
        assertEquals("false", (reload["hot"] as JsonPrimitive).content)
        assertEquals("s1", (source.commands.fieldsOf("run.stop")!!["sessionId"] as JsonPrimitive).content)
        vm.viewModelScope.cancel()
    }

    @Test
    fun aConfirmReplyTellsTheOwnerToConfirmOnTheComputer() = runTest {
        val source = setup()
        source.commands.on("run.start") { confirmReply() }
        val vm = RunViewModel("m", ROOT, source)
        val toasts = mutableListOf<UiText>()
        backgroundScope.launch(StandardTestDispatcher(testScheduler)) { vm.toasts.collect { toasts += it.text } }
        runCurrent()
        vm.start()
        runCurrent()
        assertTrue(UiText.Res(R.string.v_wait_confirm) in toasts)
        assertFalse(vm.ui.value.starting)
        assertEquals(1, source.commands.count("run.sessions"))
        vm.viewModelScope.cancel()
    }

    private fun chunkJson(vararg rows: Pair<Int, String>, last: Int, more: Boolean = false): JsonObject = buildJsonObject {
        put("known", true)
        put("last", last)
        put("more", more)
        put("lines", buildJsonArray { for ((n, text) in rows) add(buildJsonObject { put("n", n); put("text", text); put("stream", if (n % 2 == 0) "build" else "app") }) })
    }

    private fun logEvent(id: String) = buildJsonObject {
        put("t", "run.event")
        put("event", buildJsonObject { put("type", "log"); put("sessionId", id) })
    }

    private fun panes(vararg keys: String): MachineView = MachineView(
        hello = roleHello("full"),
        workspace = buildJsonObject {
            put(
                "tabs",
                buildJsonArray {
                    add(
                        buildJsonObject {
                            put("key", "t1")
                            put(
                                "panes",
                                buildJsonArray {
                                    for (key in keys) add(buildJsonObject { put("key", key); put("kind", "term"); put("agent", "claude"); put("cwd", ROOT); put("title", "agent $key") })
                                },
                            )
                        },
                    )
                },
            )
        },
    )

    @Test
    fun logPullsAllPagesWhileMoreAndWatchesTheRoot() = runTest {
        val source = setup()
        var calls = 0
        source.commands.on("run.log") { f ->
            calls++
            if (f!!.containsKey("since")) okReply(chunkJson(3 to "c", last = 3)) else okReply(chunkJson(1 to "a", 2 to "b", last = 2, more = true))
        }
        val vm = RunLogViewModel("m", "s1", ROOT, source, ChatDrafts()) { "prompt" }
        runCurrent()
        assertEquals(2, calls)
        assertEquals(listOf("a", "b", "c"), vm.ui.value.lines.map { it.text })
        assertFalse(vm.ui.value.loading)
        assertEquals(1, source.commands.count("run.watch"))
        vm.pickStream("build")
        assertEquals(listOf("b"), vm.ui.value.visible.map { it.text })
        vm.pickStream(null)
        vm.onCleared()
        runCurrent()
        assertEquals(1, source.commands.count("run.unwatch"))
    }

    @Test
    fun logEventsAreDebouncedThenPullSinceTheLastLine() = runTest {
        val source = setup()
        source.commands.on("run.log") { f ->
            if (f!!.containsKey("since")) okReply(chunkJson(2 to "b", last = 2)) else okReply(chunkJson(1 to "a", last = 1))
        }
        val vm = RunLogViewModel("m", "s1", ROOT, source, ChatDrafts()) { "prompt" }
        runCurrent()
        assertEquals(1, source.commands.count("run.log"))
        source.bus.emit(logEvent("s1"))
        source.bus.emit(logEvent("s1"))
        source.bus.emit(logEvent("other"))
        runCurrent()
        advanceTimeBy(200)
        runCurrent()
        assertEquals(1, source.commands.count("run.log"))
        advanceTimeBy(100)
        runCurrent()
        assertEquals(2, source.commands.count("run.log"))
        assertEquals("1", (source.commands.fieldsOf("run.log")!!["since"] as JsonPrimitive).content)
        assertEquals(listOf("a", "b"), vm.ui.value.lines.map { it.text })
        vm.viewModelScope.cancel()
    }

    @Test
    fun logErrorKeepsLinesAndDeniedMeansUnsupported() = runTest {
        val source = setup()
        source.commands.on("run.log") { cmdFail("denied") }
        val vm = RunLogViewModel("m", "s1", ROOT, source, ChatDrafts()) { "prompt" }
        runCurrent()
        val error = vm.ui.value.error!!
        assertEquals(UiText.Res(R.string.run_log_unsupported), vm.errorText(error))
        assertFalse(vm.ui.value.loading)
        vm.viewModelScope.cancel()
    }

    private fun crashSource(source: FakeViewerSource) {
        source.commands.on("run.log") {
            okReply(chunkJson(1 to "start", 2 to "FATAL EXCEPTION: main", 3 to "at a.B.c(B.java:1)", last = 3))
        }
    }

    @Test
    fun sendCrashWithOneAgentFillsTheDraftAndOpensItsChat() = runTest {
        val source = setup()
        crashSource(source)
        source.view.value = panes("p1")
        val drafts = ChatDrafts()
        val vm = RunLogViewModel("m", "s1", ROOT, source, drafts) { "please fix" }
        var opened: String? = null
        val toasts = mutableListOf<UiText>()
        backgroundScope.launch(StandardTestDispatcher(testScheduler)) { vm.opens.collect { opened = it } }
        backgroundScope.launch(StandardTestDispatcher(testScheduler)) { vm.toasts.collect { toasts += it.text } }
        runCurrent()
        assertTrue(vm.ui.value.hasCrash)
        vm.sendCrash()
        runCurrent()
        assertEquals("please fix\n\n```\nFATAL EXCEPTION: main\nat a.B.c(B.java:1)\n```", drafts.peek("m", "p1"))
        assertEquals("p1", opened)
        assertTrue(UiText.Res(R.string.run_log_crash_filled) in toasts)
        assertEquals(0, source.commands.count("ws.send"))
        vm.viewModelScope.cancel()
    }

    @Test
    fun sendCrashWithoutAgentToastsAndWithSeveralAsksWhich() = runTest {
        val source = setup()
        crashSource(source)
        val drafts = ChatDrafts()
        val vm = RunLogViewModel("m", "s1", ROOT, source, drafts) { "fix" }
        val toasts = mutableListOf<UiText>()
        backgroundScope.launch(StandardTestDispatcher(testScheduler)) { vm.toasts.collect { toasts += it.text } }
        runCurrent()
        vm.sendCrash()
        runCurrent()
        assertTrue(UiText.Res(R.string.run_log_no_agent) in toasts)
        source.view.value = panes("p1", "p2")
        runCurrent()
        vm.sendCrash()
        runCurrent()
        assertEquals(listOf("p1", "p2"), vm.pick.value!!.map { it.key })
        vm.pickPane("p2")
        runCurrent()
        assertNotNull(drafts.peek("m", "p2"))
        assertNull(drafts.peek("m", "p1"))
        assertNull(vm.pick.value)
        vm.viewModelScope.cancel()
    }
}
