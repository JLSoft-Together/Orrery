package dev.ccm.orrery.remote.feature.terminal.data

import dev.ccm.orrery.remote.feature.terminal.di.TerminalModule
import dev.ccm.orrery.remote.feature.terminal.domain.TerminalStatus
import dev.ccm.orrery.remote.remote.cache.CacheEntry
import dev.ccm.orrery.remote.remote.command.HostCommands
import dev.ccm.orrery.remote.remote.cache.MachineCache
import dev.ccm.orrery.remote.remote.cache.MemoryCacheBlobStore
import dev.ccm.orrery.remote.remote.connection.json
import dev.ccm.orrery.remote.remote.connection.plain
import dev.ccm.orrery.remote.remote.connection.rig
import dev.ccm.orrery.remote.remote.host.RemoteHost
import dev.ccm.orrery.remote.remote.session.stringOf
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.JsonObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class TerminalHostWiringTest {
    @Test
    fun hostSuspendsAndResumesPanesAndTheCachedTailOpensFirst() = runTest {
        val r = rig(serverFactory = ::plain)
        val dispatcher = StandardTestDispatcher(testScheduler)
        val cache = MachineCache(MemoryCacheBlobStore(), dispatcher)
        cache.save("m1", CacheEntry(savedAt = 1, seq = 1, wsRev = 0, snapshot = JsonObject(emptyMap()), tails = mapOf("paneA" to "cached line".toByteArray())))
        lateinit var host: RemoteHost
        val terminal = TerminalModule({ host.bundle(it) }, backgroundScope, { HostCommands(host).of(it) }, dispatcher)
        host = RemoteHost(r.machines, cache, backgroundScope, r.clock, { r.connection(it) }, storeDispatcher = dispatcher, ptyFactory = terminal.ptyFactory)
        host.init()
        host.startAll()
        r.tick()
        val session = terminal.sessions.open("m1", "s1", "paneA", 80, 24)
        r.tick()
        assertEquals("cached line", session.frames.value.screenText().first())
        val server = r.servers.last()
        fun count(type: String) = server.commands.count { it.stringOf("t") == type }
        assertEquals(1, count("pty.attach"))
        host.setForeground(false)
        r.tick()
        assertEquals(1, count("pty.detach"))
        host.setForeground(true)
        r.tick()
        assertEquals(2, count("pty.attach"))
        server.pushJson(json("t" to "pty.snapshot", "stream" to 1, "cols" to 40, "rows" to 5, "data" to "fresh"))
        server.pushJson(json("t" to "pty.exit", "stream" to 1, "code" to 3))
        r.tick()
        assertEquals(listOf("fresh", "", "", "", ""), session.frames.value.screenText())
        assertEquals(TerminalStatus(40, 5, exited = true, exitCode = 3), session.status.value)
        host.setLocked(true)
        r.tick()
        session.input("x".toByteArray())
        assertEquals(0, server.ptyInput.size)
        host.setLocked(false)
        r.tick()
        assertTrue(r.servers.last().commands.any { it.stringOf("t") == "pty.attach" })
        session.close()
        host.dispose()
    }
}
