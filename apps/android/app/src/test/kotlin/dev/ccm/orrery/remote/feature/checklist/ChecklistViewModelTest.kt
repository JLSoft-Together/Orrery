package dev.ccm.orrery.remote.feature.checklist

import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.core.kit.UiState
import dev.ccm.orrery.remote.feature.checklist.domain.CheckView
import dev.ccm.orrery.remote.feature.checklist.domain.ChecklistData
import dev.ccm.orrery.remote.feature.checklist.ui.ChecklistViewModel
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.put
import org.junit.After
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.cancel
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class ChecklistViewModelTest {
    @After
    fun tearDown() = Dispatchers.resetMain()

    private class Rig(val vm: ChecklistViewModel, val source: FakeChecklistSource, val toasts: MutableList<UiText>)

    private fun TestScope.rig(role: String = "full", responder: ((String, kotlinx.serialization.json.JsonObject?) -> dev.ccm.orrery.remote.remote.command.CommandResult)? = null): Rig {
        Dispatchers.setMain(StandardTestDispatcher(testScheduler))
        val source = FakeChecklistSource(role)
        if (responder != null) source.fake.responder = responder
        val vm = ChecklistViewModel("m", ROOT, source) { it.toString() }
        val toasts = mutableListOf<UiText>()
        backgroundScope.launch(StandardTestDispatcher(testScheduler)) { vm.runner.toasts.collect { toasts += it.text } }
        runCurrent()
        return Rig(vm, source, toasts)
    }

    private fun Rig.data(): ChecklistData = (vm.ui.value.body as UiState.Content).value

    @Test
    fun loadsItemsForTheRoot() = runTest {
        val rig = rig(responder = { _, _ -> reply(listData(items = listOf(item("t1", "Write tests", false)), state = "pass")) })
        assertEquals("Write tests", rig.data().items.single().text)
        assertEquals(CheckView.Pass, rig.data().view)
        assertEquals(JsonPrimitive(ROOT), rig.source.fake.of("checklist.get").single()["dir"])
    }

    @Test
    fun aFailedFirstLoadShowsAnErrorAndRetryReloads() = runTest {
        val rig = rig(responder = { _, _ -> transport("offline") })
        assertTrue(rig.vm.ui.value.body is UiState.Error)
        rig.source.fake.responder = { _, _ -> reply(listData()) }
        rig.vm.load()
        runCurrent()
        assertTrue(rig.vm.ui.value.body is UiState.Content)
    }

    @Test
    fun tickingSendsAToggleThenReloadsWithTheNewState() = runTest {
        var toggled = false
        val rig = rig(
            responder = { type, _ ->
                if (type == "checklist.toggle") toggled = true
                reply(listData(items = listOf(item("t1", "Write tests", toggled)), state = "pass"))
            },
        )
        assertEquals(1, rig.data().open)
        rig.vm.toggle(rig.data().items.single(), true)
        runCurrent()
        val toggle = rig.source.fake.of("checklist.toggle").single()
        assertEquals(JsonPrimitive(ROOT), toggle["dir"])
        assertEquals(JsonPrimitive("t1"), toggle["id"])
        assertEquals(JsonPrimitive(true), toggle["done"])
        assertTrue(rig.data().ready)
    }

    @Test
    fun aViewOrChatPhoneCannotToggleOrRun() = runTest {
        for (role in listOf("view", "chat")) {
            val rig = rig(role = role)
            assertFalse(rig.vm.ui.value.canFull)
            rig.vm.toggle(item1(), true)
            rig.vm.run()
            runCurrent()
            assertEquals(0, rig.source.fake.count("checklist.toggle"))
            assertEquals(0, rig.source.fake.count("checklist.run"))
            assertEquals(2, rig.toasts.count { it == UiText.Res(R.string.role_need_full) })
        }
    }

    private fun item1() = dev.ccm.orrery.remote.feature.checklist.domain.ChecklistItem("t1", "a", false, false)

    @Test
    fun runTellsWhenItStartedAndSendsTheDir() = runTest {
        val rig = rig(responder = { type, _ -> if (type == "checklist.run") reply(kotlinx.serialization.json.buildJsonObject { put("ok", true); put("started", true) }) else reply(listData()) })
        rig.vm.run()
        runCurrent()
        assertEquals(JsonPrimitive(ROOT), rig.source.fake.of("checklist.run").single()["dir"])
        assertTrue(UiText.Res(R.string.v_cl_run_started) in rig.toasts)
        assertFalse(rig.vm.ui.value.starting)
    }

    @Test
    fun aDesktopAlreadyRunningACheckReportsIt() = runTest {
        val rig = rig(responder = { type, _ -> if (type == "checklist.run") failed("running") else reply(listData()) })
        rig.vm.run()
        runCurrent()
        assertTrue(UiText.Res(R.string.v_err_check_running) in rig.toasts)
    }

    @Test
    fun aRunWaitingForThePhoneConfirmOnlyAsksThenReloadsAfterTheConfirmCloses() = runTest {
        val rig = rig(responder = { type, _ ->
            if (type == "checklist.run") {
                dev.ccm.orrery.remote.remote.command.CommandResult.Ok(kotlinx.serialization.json.buildJsonObject { put("confirm", "c1") })
            } else {
                reply(listData(state = "running"))
            }
        })
        rig.vm.run()
        runCurrent()
        assertTrue(UiText.Res(R.string.v_wait_confirm) in rig.toasts)
        assertFalse(UiText.Res(R.string.v_cl_run_started) in rig.toasts)
        val before = rig.source.fake.count("checklist.get")
        rig.source.confirms(1)
        runCurrent()
        rig.source.confirms(0)
        runCurrent()
        advanceTimeBy(900)
        runCurrent()
        assertTrue(rig.source.fake.count("checklist.get") > before)
        rig.vm.viewModelScope.cancel()
    }

    @Test
    fun aCheckStillRunningAfterTenMinutesKeepsBeingPolledAtTheSlowRate() = runTest {
        val rig = rig(responder = { _, _ -> reply(listData(state = "running")) })
        advanceTimeBy(11 * 60_000L)
        runCurrent()
        val before = rig.source.fake.count("checklist.get")
        advanceTimeBy(2 * 60_000L)
        runCurrent()
        val gained = rig.source.fake.count("checklist.get") - before
        rig.vm.viewModelScope.cancel()
        assertTrue("gained $gained", gained in 3..5)
    }

    @Test
    fun pollingStopsWhenTheCheckFinishes() = runTest {
        var state = "running"
        val rig = rig(responder = { _, _ -> reply(listData(state = state)) })
        advanceTimeBy(3_100)
        runCurrent()
        state = "pass"
        advanceTimeBy(3_100)
        runCurrent()
        val settled = rig.source.fake.count("checklist.get")
        advanceTimeBy(60_000)
        runCurrent()
        assertEquals(settled, rig.source.fake.count("checklist.get"))
    }

    @Test
    fun runIsOffWithoutAScript() = runTest {
        val rig = rig(responder = { _, _ -> reply(listData(script = "")) })
        assertFalse(rig.data().canRun)
    }
}
