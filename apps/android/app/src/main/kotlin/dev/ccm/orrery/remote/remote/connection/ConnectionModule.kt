package dev.ccm.orrery.remote.remote.connection

import android.content.Context
import dev.ccm.orrery.remote.core.time.AppClock
import dev.ccm.orrery.remote.remote.connection.data.AndroidNetworkWatcher
import dev.ccm.orrery.remote.remote.discovery.data.NsdLanDiscovery
import dev.ccm.orrery.remote.remote.machines.KeyStore
import dev.ccm.orrery.remote.remote.machines.MachineRepository
import dev.ccm.orrery.remote.remote.session.CachedHelloInfo
import dev.ccm.orrery.remote.remote.session.RustSessionCrypto
import dev.ccm.orrery.remote.remote.session.data.readAndroidHelloInfo
import dev.ccm.orrery.remote.remote.wire.OkHttpWireSocket
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.withContext

class ConnectionModule(
    context: Context,
    keys: KeyStore,
    machines: MachineRepository,
    clock: AppClock,
    io: CoroutineDispatcher = Dispatchers.IO,
    val scope: CoroutineScope = CoroutineScope(SupervisorJob() + Dispatchers.Default.limitedParallelism(1)),
) {
    private val appContext = context.applicationContext
    private val connections = LinkedHashMap<String, MachineConnection>()

    val deps: ConnectionDeps = ConnectionDeps(
        crypto = RustSessionCrypto,
        connector = OkHttpWireSocket.connector(),
        keys = keys,
        machines = machines,
        clock = clock,
        helloInfo = CachedHelloInfo({ withContext(io) { readAndroidHelloInfo(appContext) } }),
        discovery = NsdLanDiscovery(appContext),
        network = AndroidNetworkWatcher(appContext),
    )

    fun connection(machineId: String): MachineConnection = synchronized(connections) {
        connections.getOrPut(machineId) { MachineConnection(machineId, deps, scope) }
    }

    fun active(): List<MachineConnection> = synchronized(connections) { connections.values.toList() }

    suspend fun release(machineId: String) {
        val removed = synchronized(connections) { connections.remove(machineId) }
        removed?.dispose()
    }

    fun goBackground() = active().forEach { it.goBackground() }

    suspend fun goForeground() = active().forEach { it.goForeground() }
}
