package dev.ccm.orrery.remote.remote.connection

import dev.ccm.orrery.remote.core.secret.MemorySecureKv
import dev.ccm.orrery.remote.core.time.AppClock
import dev.ccm.orrery.remote.remote.discovery.LanDiscovery
import dev.ccm.orrery.remote.remote.discovery.NoDiscovery
import dev.ccm.orrery.remote.remote.machines.KeyStore
import dev.ccm.orrery.remote.remote.machines.Machine
import dev.ccm.orrery.remote.remote.machines.MachineRepository
import dev.ccm.orrery.remote.remote.session.HelloInfo
import dev.ccm.orrery.remote.remote.session.HelloInfoSource
import dev.ccm.orrery.remote.remote.wire.WireConnector
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.runCurrent

const val BASE_MILLIS = 1_765_000_000_000L

@OptIn(ExperimentalCoroutinesApi::class)
class Rig(
    val test: TestScope,
    val discovery: LanDiscovery = NoDiscovery,
    val network: NetworkWatcher = NoNetworkWatcher,
    val helloInfo: HelloInfoSource = HelloInfoSource { HelloInfo.EMPTY },
    serverFactory: (() -> FakeServer)? = null,
) {
    val clock = AppClock { BASE_MILLIS + test.testScheduler.currentTime }
    val net = FakeNet(clock::nowMillis)
    val machines = MachineRepository(null, MemorySecureKv())
    val servers = mutableListOf<FakeServer>()
    val deps = ConnectionDeps(
        crypto = FakeCrypto,
        connector = WireConnector { url, timeout -> net.connect(url, timeout) },
        keys = KeyStore(MemorySecureKv(), { ByteArray(32) { it.toByte() } }),
        machines = machines,
        clock = clock,
        helloInfo = helloInfo,
        discovery = discovery,
        network = network,
    )

    init {
        if (serverFactory != null) {
            val make: (String) -> FakeServer = { serverFactory().also { servers += it } }
            net.lan = make
            net.relay = make
        }
    }

    fun connection(id: String = "m1") = MachineConnection(id, deps, test.backgroundScope)

    fun tick(millis: Long = 20) {
        test.advanceTimeBy(millis)
        test.runCurrent()
    }
}

suspend fun TestScope.rig(
    machines: List<Machine> = listOf(testMachine()),
    discovery: LanDiscovery = NoDiscovery,
    network: NetworkWatcher = NoNetworkWatcher,
    helloInfo: HelloInfoSource = HelloInfoSource { HelloInfo.EMPTY },
    serverFactory: (() -> FakeServer)? = null,
): Rig {
    val rig = Rig(this, discovery, network, helloInfo, serverFactory)
    machines.forEach { rig.machines.save(it) }
    return rig
}

fun plain(): FakeServer = FakeServer()
