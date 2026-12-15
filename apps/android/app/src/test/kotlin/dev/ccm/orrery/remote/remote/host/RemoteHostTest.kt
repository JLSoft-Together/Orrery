package dev.ccm.orrery.remote.remote.host

import dev.ccm.orrery.remote.remote.cache.MachineCache
import dev.ccm.orrery.remote.remote.cache.MemoryCacheBlobStore
import dev.ccm.orrery.remote.remote.connection.plain
import dev.ccm.orrery.remote.remote.connection.rig
import dev.ccm.orrery.remote.remote.connection.testMachine
import dev.ccm.orrery.remote.remote.link.LinkStatus
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class RemoteHostTest {
    @Test
    fun startConnectsAndFeedsTheStore() = runTest {
        val r = rig(serverFactory = ::plain)
        val dispatcher = StandardTestDispatcher(testScheduler)
        val blobs = MemoryCacheBlobStore()
        val host = RemoteHost(r.machines, MachineCache(blobs, dispatcher), backgroundScope, r.clock, { r.connection(it) }, storeDispatcher = dispatcher)
        host.init()
        host.startAll()
        r.tick()
        val bundle = host.find("m1")!!
        assertEquals(LinkStatus.Ready, bundle.connection.states.value.status)
        assertEquals(1L, bundle.store.view.value.seq)
        assertFalse(bundle.store.view.value.stale)
        assertEquals(setOf("m1"), host.live.value)
        host.setLocked(true)
        r.tick()
        assertEquals(LinkStatus.Idle, bundle.connection.states.value.status)
        assertTrue(bundle.store.view.value.stale)
        host.setLocked(false)
        r.tick()
        assertEquals(LinkStatus.Ready, bundle.connection.states.value.status)
        host.forget("m1")
        r.tick()
        assertNull(host.find("m1"))
        assertTrue(r.machines.all.isEmpty())
        assertTrue(r.servers.last().commands.any { it["t"].toString().contains("push.unregister") })
        host.dispose()
    }

    @Test
    fun setLiveDisconnectsMachinesThatLeave() = runTest {
        val r = rig(machines = listOf(testMachine(), testMachine(id = "m2")), serverFactory = ::plain)
        val dispatcher = StandardTestDispatcher(testScheduler)
        val host = RemoteHost(r.machines, MachineCache(MemoryCacheBlobStore(), dispatcher), backgroundScope, r.clock, { r.connection(it) }, storeDispatcher = dispatcher)
        host.init()
        host.startAll(setOf("m1", "m2"))
        r.tick()
        host.setLive(setOf("m2"))
        r.tick()
        assertEquals(LinkStatus.Idle, host.find("m1")!!.connection.states.value.status)
        assertEquals(LinkStatus.Ready, host.find("m2")!!.connection.states.value.status)
        host.dispose()
    }
}
