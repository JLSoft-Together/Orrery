package dev.ccm.orrery.remote.remote.discovery.data

import android.content.Context
import android.net.nsd.NsdManager
import android.net.nsd.NsdServiceInfo
import android.os.Build
import dev.ccm.orrery.remote.remote.discovery.DiscoveryRules
import dev.ccm.orrery.remote.remote.discovery.LanDiscovery
import dev.ccm.orrery.remote.remote.discovery.LanEndpoint
import java.util.ArrayDeque
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.withTimeoutOrNull

class NsdLanDiscovery(context: Context) : LanDiscovery {
    private val nsd: NsdManager? = context.applicationContext.getSystemService(NsdManager::class.java)

    override suspend fun find(machineId: String, timeoutMillis: Long): LanEndpoint? {
        val manager = nsd ?: return null
        val result = CompletableDeferred<LanEndpoint?>()
        val queue = ArrayDeque<NsdServiceInfo>()
        var resolving = false

        fun resolveNext() {
            val next = synchronized(queue) {
                if (resolving || result.isCompleted) null else queue.pollFirst()?.also { resolving = true }
            } ?: return
            @Suppress("DEPRECATION")
            manager.resolveService(next, object : NsdManager.ResolveListener {
                override fun onResolveFailed(info: NsdServiceInfo, errorCode: Int) {
                    synchronized(queue) { resolving = false }
                    resolveNext()
                }

                override fun onServiceResolved(info: NsdServiceInfo) {
                    synchronized(queue) { resolving = false }
                    endpointOf(info, machineId)?.let { result.complete(it) }
                    resolveNext()
                }
            })
        }

        val listener = object : NsdManager.DiscoveryListener {
            override fun onStartDiscoveryFailed(serviceType: String, errorCode: Int) {
                result.complete(null)
            }

            override fun onStopDiscoveryFailed(serviceType: String, errorCode: Int) = Unit

            override fun onDiscoveryStarted(serviceType: String) = Unit

            override fun onDiscoveryStopped(serviceType: String) = Unit

            override fun onServiceFound(info: NsdServiceInfo) {
                synchronized(queue) { queue.addLast(info) }
                resolveNext()
            }

            override fun onServiceLost(info: NsdServiceInfo) = Unit
        }
        return try {
            manager.discoverServices(DiscoveryRules.SERVICE_TYPE, NsdManager.PROTOCOL_DNS_SD, listener)
            withTimeoutOrNull(timeoutMillis) { result.await() }
        } catch (error: IllegalArgumentException) {
            null
        } finally {
            runCatching { manager.stopServiceDiscovery(listener) }
        }
    }

    private fun endpointOf(info: NsdServiceInfo, machineId: String): LanEndpoint? {
        val attributes = info.attributes.mapValues { (_, value) -> value?.toString(Charsets.UTF_8).orEmpty() }
        if (DiscoveryRules.machineOf(attributes) != machineId) return null
        val addresses = if (Build.VERSION.SDK_INT >= 34) {
            info.hostAddresses.mapNotNull { it.hostAddress }
        } else {
            @Suppress("DEPRECATION")
            listOfNotNull(info.host?.hostAddress)
        }
        val host = DiscoveryRules.pickHost(addresses) ?: return null
        return LanEndpoint(host, info.port)
    }
}
