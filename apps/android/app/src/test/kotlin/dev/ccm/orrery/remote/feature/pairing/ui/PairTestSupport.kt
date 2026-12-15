package dev.ccm.orrery.remote.feature.pairing.ui

import dev.ccm.orrery.remote.feature.pairing.domain.PairGateway
import dev.ccm.orrery.remote.remote.link.LinkRoute
import dev.ccm.orrery.remote.remote.machines.Machine
import dev.ccm.orrery.remote.remote.pairing.FakePairCrypto
import dev.ccm.orrery.remote.remote.pairing.PairException
import dev.ccm.orrery.remote.remote.pairing.PairFailure
import dev.ccm.orrery.remote.remote.pairing.QrData
import kotlinx.coroutines.CompletableDeferred

class FakeGateway(var phone: List<String> = listOf("192.168.1.5")) : PairGateway {
    val codes = mutableListOf<String>()
    val paired = mutableListOf<String>()
    var failure: PairFailure? = null
    var hold: CompletableDeferred<Unit>? = null
    var listener: ((LinkRoute) -> Unit)? = null

    override fun decode(qr: String): QrData? = runCatching { FakePairCrypto.decodeQr(qr) }.getOrNull()

    override suspend fun phoneAddresses(): List<String> = phone

    override suspend fun pair(qr: String, onRoute: (LinkRoute) -> Unit): Machine {
        codes += qr
        listener = onRoute
        onRoute(LinkRoute.Lan)
        hold?.await()
        failure?.let { throw PairException(it) }
        return Machine(id = "machine-x", name = "Studio PC", mkey = ByteArray(32), pairedAt = 1)
    }

    override suspend fun onPaired(machine: Machine) {
        paired += machine.id
    }
}

val LAN_QR: String = FakePairCrypto.qrText(name = "Studio PC", lan = listOf("192.168.1.20:4320"))
