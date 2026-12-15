package dev.ccm.orrery.remote.remote.session

import dev.ccm.orrery.ffi.generateStaticKey
import dev.ccm.orrery.remote.core.secret.MemorySecureKv
import dev.ccm.orrery.remote.core.time.SystemClock
import dev.ccm.orrery.remote.remote.connection.ConnectionDeps
import dev.ccm.orrery.remote.remote.connection.MachineConnection
import dev.ccm.orrery.remote.remote.link.LinkRoute
import dev.ccm.orrery.remote.remote.link.LinkStatus
import dev.ccm.orrery.remote.remote.machines.KeyStore
import dev.ccm.orrery.remote.remote.machines.MachineRepository
import dev.ccm.orrery.remote.remote.pairing.Pairing
import dev.ccm.orrery.remote.remote.pairing.RustPairCrypto
import dev.ccm.orrery.remote.remote.wire.OkHttpWireSocket
import java.io.File
import java.util.concurrent.TimeUnit
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.async
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Test

class GatewayIntegrationTest {
    private val repo = File(System.getProperty("orrery.repo") ?: "../../..")
    private val crate = File(repo, "apps/mobile/rust")
    private val binary = File(crate, "target/debug/examples/fake_gateway")

    private fun ensureGateway(): Boolean {
        if (binary.canExecute()) return true
        val cargo = runCatching { ProcessBuilder("cargo", "--version").start().waitFor() == 0 }.getOrDefault(false)
        if (!cargo) return false
        val build = ProcessBuilder("cargo", "build", "--example", "fake_gateway", "-j", "4").directory(crate).inheritIO().start()
        return build.waitFor(600, TimeUnit.SECONDS) && build.exitValue() == 0 && binary.canExecute()
    }


    @Test
    fun pairsThenConnectsOverOkHttpAndRoundTripsARequest() = runBlocking {
        assumeTrue("cargo or fake_gateway missing", ensureGateway())
        val process = ProcessBuilder(binary.path, "0", "300").redirectErrorStream(false).start()
        val scope = CoroutineScope(SupervisorJob() + Dispatchers.Default.limitedParallelism(1))
        try {
            val info = Json.parseToJsonElement(process.inputStream.bufferedReader().readLine()).jsonObject
            val port = info["port"]!!.jsonPrimitive.content.toInt()
            val machineId = info["machine"]!!.jsonPrimitive.content
            val keys = KeyStore(MemorySecureKv(), { generateStaticKey() })
            val machines = MachineRepository(null, MemorySecureKv())
            val routes = mutableListOf<LinkRoute>()
            val pairing = Pairing(RustPairCrypto, OkHttpWireSocket.connector(), keys, machines, "JVM test", SystemClock)
            val paired = pairing.pair(info["qr"]!!.jsonPrimitive.content) { routes += it }
            assertEquals(machineId, paired.id)
            assertEquals("127.0.0.1" to port, paired.lastHost to paired.lastPort)
            assertEquals("https://relay.example.dev", paired.relayUrl)
            assertEquals(listOf(LinkRoute.Lan), routes)
            assertEquals(paired, machines.get(machineId))
            val deps = ConnectionDeps(RustSessionCrypto, OkHttpWireSocket.connector(), keys, machines, SystemClock)
            val conn = MachineConnection(machineId, deps, scope)
            val hello = scope.async(start = CoroutineStart.UNDISPATCHED) { conn.events.first { it.stringOf("t") == "hello" } }
            conn.connect()
            withTimeout(10_000) { conn.states.first { it.status == LinkStatus.Ready } }
            assertEquals(LinkRoute.Lan, conn.state.route)
            assertEquals("Fake Desktop", withTimeout(5_000) { hello.await() }.stringOf("name"))
            val reply = conn.session!!.request("resync")
            assertTrue(reply.isOk())
            val echo = scope.async(start = CoroutineStart.UNDISPATCHED) { conn.pty.first() }
            conn.session!!.sendPtyInput(3, "hi".toByteArray())
            val chunk = withTimeout(5_000) { echo.await() }
            assertEquals(3, chunk.stream)
            assertEquals("echo:hi", chunk.bytes.toString(Charsets.UTF_8))
            assertEquals("Fake Desktop", machines.get(machineId)!!.name)
            conn.dispose()
        } finally {
            scope.cancel()
            process.destroy()
            process.waitFor(5, TimeUnit.SECONDS)
        }
    }
}
