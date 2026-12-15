package dev.ccm.orrery.remote.feature.pairing.data

import dev.ccm.orrery.remote.feature.pairing.domain.PairGateway
import dev.ccm.orrery.remote.remote.link.LinkRoute
import dev.ccm.orrery.remote.remote.machines.Machine
import dev.ccm.orrery.remote.remote.pairing.PairCrypto
import dev.ccm.orrery.remote.remote.pairing.Pairing
import dev.ccm.orrery.remote.remote.pairing.QrData
import java.net.Inet4Address
import java.net.NetworkInterface
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.withContext

fun phoneIpv4Addresses(): List<String> = try {
    NetworkInterface.getNetworkInterfaces()?.toList().orEmpty()
        .filter { runCatching { it.isUp && !it.isLoopback }.getOrDefault(false) }
        .flatMap { iface -> iface.inetAddresses.toList().filterIsInstance<Inet4Address>().mapNotNull { it.hostAddress } }
} catch (error: Exception) {
    emptyList()
}

class PairingGatewayImpl(
    private val pairing: Pairing,
    private val crypto: PairCrypto,
    private val io: CoroutineDispatcher,
    private val paired: suspend (Machine) -> Unit,
    private val addresses: () -> List<String> = ::phoneIpv4Addresses,
) : PairGateway {
    override fun decode(qr: String): QrData? = runCatching { crypto.decodeQr(qr.trim()) }.getOrNull()

    override suspend fun phoneAddresses(): List<String> = withContext(io) { addresses() }

    override suspend fun pair(qr: String, onRoute: (LinkRoute) -> Unit): Machine = withContext(io) { pairing.pair(qr, onRoute) }

    override suspend fun onPaired(machine: Machine) = paired(machine)
}
