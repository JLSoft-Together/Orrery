package dev.ccm.orrery.remote.feature.viewers.data

import dev.ccm.orrery.remote.feature.viewers.FakeViewerCommands
import dev.ccm.orrery.remote.feature.viewers.ROOT
import dev.ccm.orrery.remote.feature.viewers.cmdFail
import dev.ccm.orrery.remote.feature.viewers.confirmReply
import dev.ccm.orrery.remote.feature.viewers.dataFail
import dev.ccm.orrery.remote.feature.viewers.domain.ViewerFailure
import dev.ccm.orrery.remote.feature.viewers.domain.ViewerReply
import dev.ccm.orrery.remote.feature.viewers.okReply
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Assert.fail
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class ViewerApiTest {
    private val commands = FakeViewerCommands()
    private val bus = MutableSharedFlow<JsonObject>(extraBufferCapacity = 16)

    private fun TestScope.api() = ViewerApi(commands, bus, backgroundScope)

    @Test
    fun callReturnsDataFromReply() = runTest {
        commands.on("fs.list") { okReply(buildJsonObject { put("x", 1) }) }
        val reply = api().call("fs.list")
        assertEquals(JsonPrimitive(1), (reply as ViewerReply.Done).map["x"])
    }

    @Test
    fun confirmReplyIsPending() = runTest {
        commands.on("git.discard") { confirmReply() }
        assertEquals(ViewerReply.Pending, api().call("git.discard"))
    }

    @Test
    fun dataOkFalseBecomesFailureWithCode() = runTest {
        commands.on("fs.write") { dataFail("conflict") }
        try {
            api().call("fs.write")
            fail()
        } catch (error: ViewerFailure) {
            assertEquals("conflict", error.code)
            assertTrue(error.fromData)
        }
    }

    @Test
    fun commandFailureKeepsCodeAndDetail() = runTest {
        commands.on("fs.read") { cmdFail("limit", "role") }
        try {
            api().call("fs.read")
            fail()
        } catch (error: ViewerFailure) {
            assertEquals("limit", error.code)
            assertEquals("role", error.detail)
        }
    }

    @Test
    fun watchIsReferenceCountedPerRoot() = runTest {
        val api = api()
        api.watch("fs", ROOT)
        api.watch("fs", ROOT.lowercase())
        runCurrent()
        assertEquals(1, commands.count("fs.watch"))
        assertEquals(ROOT, commands.fieldsOf("fs.watch")!!["root"]!!.let { (it as JsonPrimitive).content })
        api.unwatch("fs", ROOT)
        runCurrent()
        assertEquals(0, commands.count("fs.unwatch"))
        api.unwatch("fs", ROOT)
        runCurrent()
        assertEquals(1, commands.count("fs.unwatch"))
    }

    @Test
    fun watchesOfDifferentKindsAreIndependent() = runTest {
        val api = api()
        api.watch("fs", ROOT)
        api.watch("git", ROOT)
        runCurrent()
        assertEquals(listOf("fs.watch", "git.watch"), commands.types())
    }

    @Test
    fun helloReplaysActiveWatches() = runTest {
        val api = api()
        api.watch("fs", ROOT)
        api.watch("git", ROOT)
        runCurrent()
        bus.emit(buildJsonObject { put("t", "hello") })
        runCurrent()
        assertEquals(2, commands.count("fs.watch"))
        assertEquals(2, commands.count("git.watch"))
    }

    @Test
    fun helloAfterAllUnwatchedSendsNothing() = runTest {
        val api = api()
        api.watch("fs", ROOT)
        api.unwatch("fs", ROOT)
        runCurrent()
        val before = commands.calls.size
        bus.emit(buildJsonObject { put("t", "hello") })
        runCurrent()
        assertEquals(before, commands.calls.size)
    }

    @Test
    fun unmatchedUnwatchIsIgnored() = runTest {
        val api = api()
        api.unwatch("fs", ROOT)
        runCurrent()
        assertEquals(0, commands.calls.size)
    }
}
