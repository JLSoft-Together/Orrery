package dev.ccm.orrery.remote.remote.connection

import dev.ccm.orrery.remote.core.time.AppClock
import dev.ccm.orrery.remote.remote.discovery.LanDiscovery
import dev.ccm.orrery.remote.remote.discovery.NoDiscovery
import dev.ccm.orrery.remote.remote.machines.KeyStore
import dev.ccm.orrery.remote.remote.machines.MachineRepository
import dev.ccm.orrery.remote.remote.session.HelloInfo
import dev.ccm.orrery.remote.remote.session.HelloInfoSource
import dev.ccm.orrery.remote.remote.session.SessionCrypto
import dev.ccm.orrery.remote.remote.wire.WireConnector
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.emptyFlow

fun interface NetworkWatcher {
    fun changes(): Flow<String>
}

object NoNetworkWatcher : NetworkWatcher {
    override fun changes(): Flow<String> = emptyFlow()
}

data class ConnectionConfig(
    val lanBudgetMillis: Long = 1_500,
    val pairLanBudgetMillis: Long = 3_000,
    val relayConnectTimeoutMillis: Long = 8_000,
    val handshakeTimeoutMillis: Long = 5_000,
    val backgroundGraceMillis: Long = 30_000,
    val keepaliveMillis: Long = 5_000,
    val idlePingAfterMillis: Long = 4_000,
    val deadAfterMillis: Long = 10_000,
    val firstPingAfterMillis: Long = 3_000,
    val backoffMillis: List<Long> = listOf(1_000, 2_000, 4_000, 8_000, 16_000, 30_000),
    val lanPort: Int = 4320,
    val proto: Int = 1,
    val appName: String = "orrery-remote",
    val platform: String = "android",
) {
    fun delayFor(failures: Int): Long {
        val index = if (failures <= 0) 0 else failures - 1
        return backoffMillis[index.coerceAtMost(backoffMillis.size - 1)]
    }
}

class ConnectionDeps(
    val crypto: SessionCrypto,
    val connector: WireConnector,
    val keys: KeyStore,
    val machines: MachineRepository,
    val clock: AppClock,
    val helloInfo: HelloInfoSource = HelloInfoSource { HelloInfo.EMPTY },
    val discovery: LanDiscovery = NoDiscovery,
    val network: NetworkWatcher = NoNetworkWatcher,
    val config: ConnectionConfig = ConnectionConfig(),
)
