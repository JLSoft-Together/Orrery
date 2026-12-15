package dev.ccm.orrery.remote.remote.connection.data

import android.content.Context
import android.net.ConnectivityManager
import android.net.Network
import android.net.NetworkCapabilities
import dev.ccm.orrery.remote.remote.connection.MachineConnection
import dev.ccm.orrery.remote.remote.connection.NetworkWatcher
import kotlinx.coroutines.channels.awaitClose
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.callbackFlow
import kotlinx.coroutines.flow.distinctUntilChanged

private val transportNames = listOf(
    NetworkCapabilities.TRANSPORT_BLUETOOTH to "bluetooth",
    NetworkCapabilities.TRANSPORT_ETHERNET to "ethernet",
    NetworkCapabilities.TRANSPORT_CELLULAR to "mobile",
    NetworkCapabilities.TRANSPORT_VPN to "vpn",
    NetworkCapabilities.TRANSPORT_WIFI to "wifi",
)

fun networkSignature(capabilities: NetworkCapabilities?): String {
    if (capabilities == null) return MachineConnection.NETWORK_NONE
    val active = transportNames.filter { (transport, _) -> capabilities.hasTransport(transport) }.map { it.second }
    return if (active.isEmpty()) "other" else active.sorted().joinToString("+")
}

class AndroidNetworkWatcher(context: Context) : NetworkWatcher {
    private val manager: ConnectivityManager? = context.applicationContext.getSystemService(ConnectivityManager::class.java)

    override fun changes(): Flow<String> = callbackFlow {
        val cm = manager
        if (cm == null) {
            awaitClose()
            return@callbackFlow
        }
        trySend(networkSignature(cm.activeNetwork?.let { cm.getNetworkCapabilities(it) }))
        val callback = object : ConnectivityManager.NetworkCallback() {
            override fun onCapabilitiesChanged(network: Network, capabilities: NetworkCapabilities) {
                trySend(networkSignature(capabilities))
            }

            override fun onLost(network: Network) {
                trySend(MachineConnection.NETWORK_NONE)
            }
        }
        cm.registerDefaultNetworkCallback(callback)
        awaitClose { runCatching { cm.unregisterNetworkCallback(callback) } }
    }.distinctUntilChanged()
}
