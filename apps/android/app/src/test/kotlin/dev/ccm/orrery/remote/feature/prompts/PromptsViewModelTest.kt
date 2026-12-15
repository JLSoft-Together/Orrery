package dev.ccm.orrery.remote.feature.prompts

import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.prompts.domain.PromptDraft
import dev.ccm.orrery.remote.feature.prompts.ui.PromptsStatus
import dev.ccm.orrery.remote.feature.prompts.ui.PromptsViewModel
import dev.ccm.orrery.remote.remote.command.CommandResult
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import kotlinx.serialization.json.JsonPrimitive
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
class PromptsViewModelTest {
    private var rows = listOf(promptJson("a", "A", "b"))

    @After
    fun tearDown() = Dispatchers.resetMain()

    private fun TestScope.vm(source: FakePromptsSource, paneKey: String = "p9"): PromptsViewModel {
        Dispatchers.setMain(StandardTestDispatcher(testScheduler))
        source.commandsFake.responder = { type, _ -> if (type == "prompts.list") listReply(rows, hidden = 3) else okReply() }
        val vm = PromptsViewModel("m", paneKey, source)
        runCurrent()
        return vm
    }

    private fun TestScope.toasts(vm: PromptsViewModel): MutableList<UiText> {
        val out = mutableListOf<UiText>()
        backgroundScope.launch(StandardTestDispatcher(testScheduler)) { vm.runner.toasts.collect { out += it.text } }
        runCurrent()
        return out
    }

    @Test
    fun loadsForItsPaneAndReadsCounters() = runTest {
        val source = FakePromptsSource()
        val vm = vm(source)
        assertEquals(PromptsStatus.Ready, vm.ui.value.status)
        assertEquals("a", vm.ui.value.list.items.single().id)
        assertEquals(3, vm.ui.value.list.hidden)
        assertEquals(JsonPrimitive("p9"), source.commandsFake.of("prompts.list").first().second!!["paneKey"])
    }

    @Test
    fun aDesktopWithoutTheCapAsksNothing() = runTest {
        val source = FakePromptsSource(cap = false)
        val vm = vm(source)
        assertFalse(vm.ui.value.available)
        assertTrue(source.commandsFake.calls.isEmpty())
        source.bus.tryEmit(buildJsonObject { put("t", "prompts") })
        runCurrent()
        assertTrue(source.commandsFake.calls.isEmpty())
    }

    @Test
    fun capArrivingLaterTriggersTheFirstLoad() = runTest {
        val source = FakePromptsSource(cap = false)
        val vm = vm(source)
        source.setHello(cap = true)
        runCurrent()
        assertTrue(vm.ui.value.available)
        assertEquals(1, source.commandsFake.of("prompts.list").size)
    }

    @Test
    fun reloadsOnTheChangedAndHelloEvents() = runTest {
        val source = FakePromptsSource()
        val vm = vm(source)
        rows = listOf(promptJson("a", "A", "b"), promptJson("b", "B", "c"))
        source.bus.tryEmit(buildJsonObject { put("t", "prompts"); put("count", 2) })
        runCurrent()
        assertEquals(2, vm.ui.value.list.items.size)
        source.bus.tryEmit(buildJsonObject { put("t", "hello") })
        runCurrent()
        assertEquals(3, source.commandsFake.of("prompts.list").size)
        source.bus.tryEmit(buildJsonObject { put("t", "other") })
        runCurrent()
        assertEquals(3, source.commandsFake.of("prompts.list").size)
    }

    @Test
    fun aFailedLoadShowsAsFailedAndARetryRecovers() = runTest {
        val source = FakePromptsSource()
        val vm = vm(source)
        source.commandsFake.failWith("offline")
        vm.load()
        runCurrent()
        assertEquals(PromptsStatus.Failed, vm.ui.value.status)
        source.commandsFake.responder = { _, _ -> listReply(rows) }
        vm.load()
        runCurrent()
        assertEquals(PromptsStatus.Ready, vm.ui.value.status)
    }

    @Test
    fun saveSendsTheExactPayloadReloadsAndToasts() = runTest {
        val source = FakePromptsSource()
        val vm = vm(source)
        val toasts = toasts(vm)
        val error = vm.save(PromptDraft(id = "a", title = " A2 ", body = "x", scope = "/w"))
        runCurrent()
        assertNull(error)
        val fields = source.commandsFake.of("prompts.save").single().second!!
        assertEquals(buildJsonObject { put("promptId", "a"); put("title", "A2"); put("body", "x"); put("scope", "/w") }, fields)
        assertEquals(2, source.commandsFake.of("prompts.list").size)
        assertEquals(listOf<UiText>(UiText.Res(R.string.prompts_saved)), toasts)
    }

    @Test
    fun newPromptHasNoPromptId() = runTest {
        val source = FakePromptsSource()
        val vm = vm(source)
        vm.save(PromptDraft(title = "Fix", body = "Fix it\nnow", scope = "/w/api"))
        runCurrent()
        val fields = source.commandsFake.of("prompts.save").single().second!!
        assertFalse(fields.containsKey("promptId"))
        assertEquals(JsonPrimitive("/w/api"), fields["scope"])
    }

    @Test
    fun invalidDraftNeverReachesTheDesktop() = runTest {
        val source = FakePromptsSource()
        val vm = vm(source)
        val error = vm.save(PromptDraft(title = " ", body = "b"))
        assertEquals(UiText.Res(R.string.prompts_err_title), error)
        assertTrue(source.commandsFake.of("prompts.save").isEmpty())
    }

    @Test
    fun deskErrorComesBackAsReadableText() = runTest {
        val source = FakePromptsSource()
        val vm = vm(source)
        source.commandsFake.responder = { type, _ -> if (type == "prompts.list") listReply(rows) else deskError("secret") }
        val error = vm.save(PromptDraft(title = "Env", body = "API_KEY=abc"))
        assertEquals(UiText.Res(R.string.prompts_err_secret), error)
    }

    @Test
    fun writesTheDesktopDidNotFinishFail() = runTest {
        for (reply in listOf(
            CommandResult.Ok(buildJsonObject { put("cancelled", true) }),
            CommandResult.Ok(buildJsonObject { put("confirm", buildJsonObject { put("id", "c1") }) }),
        )) {
            val source = FakePromptsSource()
            val vm = vm(source)
            source.commandsFake.responder = { type, _ -> if (type == "prompts.list") listReply(rows) else reply }
            assertEquals(UiText.Res(R.string.prompts_err_io), vm.save(PromptDraft(title = "a", body = "b")))
        }
    }

    @Test
    fun missingDataReadsAsDenied() = runTest {
        val source = FakePromptsSource()
        val vm = vm(source)
        source.commandsFake.responder = { type, _ -> if (type == "prompts.list") listReply(rows) else CommandResult.Ok(buildJsonObject { }) }
        assertEquals(UiText.Res(R.string.err_denied), vm.save(PromptDraft(title = "a", body = "b")))
    }

    @Test
    fun transportFailureNamesTheMachineOrRoleDenial() = runTest {
        val source = FakePromptsSource()
        val vm = vm(source)
        source.commandsFake.failWith("offline")
        val error = vm.save(PromptDraft(title = "a", body = "b"))
        assertNotNull(error)
    }

    @Test
    fun deleteSendsThePromptIdAndToasts() = runTest {
        val source = FakePromptsSource()
        val vm = vm(source)
        val toasts = toasts(vm)
        vm.delete("b")
        runCurrent()
        assertEquals(buildJsonObject { put("promptId", "b") }, source.commandsFake.of("prompts.delete").single().second)
        assertEquals(listOf<UiText>(UiText.Res(R.string.prompts_deleted)), toasts)
    }

    @Test
    fun deleteErrorBecomesAToast() = runTest {
        val source = FakePromptsSource()
        val vm = vm(source)
        val toasts = toasts(vm)
        source.commandsFake.responder = { type, _ -> if (type == "prompts.list") listReply(rows) else deskError("not-found") }
        vm.delete("b")
        runCurrent()
        assertEquals(listOf<UiText>(UiText.Res(R.string.prompts_err_not_found)), toasts)
    }

    @Test
    fun roleBelowFullIsDeniedForSaveAndDelete() = runTest {
        val source = FakePromptsSource(role = "chat")
        val vm = vm(source)
        val toasts = toasts(vm)
        assertFalse(vm.ui.value.canWrite)
        assertEquals(UiText.Res(R.string.role_need_full), vm.save(PromptDraft(title = "a", body = "b")))
        vm.delete("a")
        assertFalse(vm.requireWrite())
        runCurrent()
        assertTrue(source.commandsFake.of("prompts.save").isEmpty())
        assertTrue(source.commandsFake.of("prompts.delete").isEmpty())
        assertEquals(listOf<UiText>(UiText.Res(R.string.role_need_full), UiText.Res(R.string.role_need_full)), toasts)
    }

    @Test
    fun fullRoleCanWrite() = runTest {
        val vm = vm(FakePromptsSource(role = "full"))
        assertTrue(vm.ui.value.canWrite)
        assertTrue(vm.requireWrite())
    }
}
