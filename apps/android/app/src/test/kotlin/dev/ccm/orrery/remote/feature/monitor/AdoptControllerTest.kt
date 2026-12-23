package dev.ccm.orrery.remote.feature.monitor

import dev.ccm.orrery.remote.feature.monitor.domain.AdoptCall
import dev.ccm.orrery.remote.feature.monitor.domain.AdoptController
import dev.ccm.orrery.remote.feature.monitor.domain.AdoptPhase
import dev.ccm.orrery.remote.feature.monitor.domain.AdoptPlan
import dev.ccm.orrery.remote.feature.monitor.domain.AdoptReply
import dev.ccm.orrery.remote.feature.monitor.domain.MonitorInput
import dev.ccm.orrery.remote.feature.monitor.domain.externalIdsFlow
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus
import dev.ccm.orrery.remote.remote.role.DeviceRole
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class AdoptControllerTest {
    private fun ok(text: String) = AdoptReply.Ok(json(text))

    private fun ask(plan: String) = ok("""{"ok":true,"plan":"$plan","terminalId":"t1","title":"Fix","stamp":77}""")

    private fun op(fields: JsonObject) = fields["op"]?.jsonPrimitive?.content

    private fun TestScope.controller(call: AdoptCall) = AdoptController(call, "t1", "T", backgroundScope)

    @Test
    fun startConfirmWithStampThenWaitUntilOpen() = runTest(UnconfinedTestDispatcher()) {
        val sent = mutableListOf<JsonObject>()
        val stages = ArrayDeque(listOf("waiting", "stopping", "open"))
        val c = controller { fields, _ ->
            sent.add(fields)
            when (op(fields)) {
                "start" -> ask("idle")
                "confirm" -> ok("""{"ok":true,"flow":"f1","stage":"waiting"}""")
                else -> ok("""{"ok":true,"flow":"f1","stage":"${stages.removeFirst()}"}""")
            }
        }
        c.start()
        assertEquals(AdoptPhase.Ask, c.state.value.phase)
        assertEquals(AdoptPlan.Idle, c.state.value.offer?.plan)
        c.confirm()
        runCurrent()
        assertEquals(AdoptPhase.Opened, c.state.value.phase)
        assertEquals(json("""{"op":"start","terminalId":"t1"}"""), sent[0])
        assertEquals(json("""{"op":"confirm","terminalId":"t1","stamp":77}"""), sent[1])
        assertEquals(json("""{"op":"wait","flow":"f1","ms":8000}"""), sent[2])
    }

    @Test
    fun gonePlanOpensAtOnce() = runTest(UnconfinedTestDispatcher()) {
        val c = controller { fields, _ -> if (op(fields) == "start") ask("gone") else ok("""{"ok":true,"flow":"f1","stage":"open"}""") }
        c.start()
        c.confirm()
        assertEquals(AdoptPhase.Opened, c.state.value.phase)
    }

    @Test
    fun refusalOnStartAndFailedFlowShowReasons() = runTest(UnconfinedTestDispatcher()) {
        val refused = controller { _, _ -> AdoptReply.Err("inPane") }
        refused.start()
        assertEquals(AdoptPhase.Failed, refused.state.value.phase)
        assertEquals("inPane", refused.state.value.error)
        val failed = controller { fields, _ ->
            if (op(fields) == "start") ask("idle") else ok("""{"ok":true,"flow":"f1","stage":"failed","reason":"newTurn"}""")
        }
        failed.start()
        failed.confirm()
        assertEquals(AdoptPhase.Failed, failed.state.value.phase)
        assertEquals("newTurn", failed.state.value.error)
    }

    @Test
    fun confirmOnlyFromAskAndCancelInAskIsLocal() = runTest(UnconfinedTestDispatcher()) {
        val sent = mutableListOf<JsonObject>()
        val c = controller { fields, _ ->
            sent.add(fields)
            ask("busy")
        }
        c.confirm()
        assertTrue(sent.isEmpty())
        c.start()
        c.cancel()
        assertEquals(AdoptPhase.Canceled, c.state.value.phase)
        assertEquals(1, sent.size)
    }

    @Test
    fun cancelWhileWaitingSendsTheFlowId() = runTest(UnconfinedTestDispatcher()) {
        val sent = mutableListOf<JsonObject>()
        val hold = CompletableDeferred<AdoptReply>()
        val c = controller { fields, _ ->
            sent.add(fields)
            when (op(fields)) {
                "start" -> ask("busy")
                "confirm" -> ok("""{"ok":true,"flow":"f9","stage":"waiting"}""")
                "wait" -> hold.await()
                else -> ok("""{"ok":true,"flow":"f9","stage":"canceled"}""")
            }
        }
        c.start()
        c.confirm()
        assertEquals(AdoptPhase.Waiting, c.state.value.phase)
        c.cancel()
        assertEquals(AdoptPhase.Canceled, c.state.value.phase)
        assertEquals(json("""{"op":"cancel","flow":"f9"}"""), sent.last())
        hold.complete(ok("""{"ok":true,"flow":"f9","stage":"waiting"}"""))
        runCurrent()
        assertEquals(AdoptPhase.Canceled, c.state.value.phase)
    }

    @Test
    fun cancelRefusedOnceStoppingKeepsWaitingWithANote() = runTest(UnconfinedTestDispatcher()) {
        val hold = CompletableDeferred<AdoptReply>()
        val c = controller { fields, _ ->
            when (op(fields)) {
                "start" -> ask("idle")
                "confirm" -> ok("""{"ok":true,"flow":"f1","stage":"stopping"}""")
                "wait" -> hold.await()
                else -> AdoptReply.Err("stopping")
            }
        }
        c.start()
        c.confirm()
        c.cancel()
        assertEquals(AdoptPhase.Waiting, c.state.value.phase)
        assertEquals("stopping", c.state.value.error)
    }

    @Test
    fun waitTimeoutsRetryThenFail() = runTest(UnconfinedTestDispatcher()) {
        var waits = 0
        val c = controller { fields, _ ->
            when (op(fields)) {
                "start" -> ask("busy")
                "confirm" -> ok("""{"ok":true,"flow":"f1","stage":"waiting"}""")
                else -> {
                    waits++
                    AdoptReply.Err("timeout")
                }
            }
        }
        c.start()
        c.confirm()
        runCurrent()
        assertEquals(AdoptPhase.Failed, c.state.value.phase)
        assertEquals(3, waits)
    }

    @Test
    fun externalListOnlyForChatAndFullAndRefreshesOnStatusChange() = runTest(UnconfinedTestDispatcher()) {
        val role = MutableStateFlow(DeviceRole.View)
        val ready = LinkState(LinkStatus.Ready)
        val input = MutableStateFlow(MonitorInput(snapshot = json("""{"terminals":[{"id":"t1","status":"idle"}]}"""), link = ready))
        var lists = 0
        val call = AdoptCall { _, _ ->
            lists++
            ok("""{"ok":true,"external":["t1"]}""")
        }
        val seen = mutableListOf<Set<String>>()
        backgroundScope.launch { externalIdsFlow(input, role, call).collect { seen.add(it) } }
        assertEquals(0, lists)
        assertEquals(listOf(emptySet<String>()), seen)
        role.value = DeviceRole.Chat
        assertEquals(1, lists)
        assertEquals(setOf("t1"), seen.last())
        input.value = input.value.copy(latencyMs = 40)
        assertEquals(1, lists)
        input.value = input.value.copy(snapshot = json("""{"terminals":[{"id":"t1","status":"working"}]}"""))
        assertEquals(2, lists)
        role.value = DeviceRole.View
        assertEquals(emptySet<String>(), seen.last())
    }
}
