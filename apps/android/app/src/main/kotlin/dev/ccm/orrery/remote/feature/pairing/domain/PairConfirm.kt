package dev.ccm.orrery.remote.feature.pairing.domain

import dev.ccm.orrery.remote.remote.link.LinkRoute
import dev.ccm.orrery.remote.remote.machines.Machine
import dev.ccm.orrery.remote.remote.pairing.PairAddressRules
import dev.ccm.orrery.remote.remote.pairing.QrData

enum class PairSourceKind { Usb, Device, Web }

sealed interface PairAddress {
    data object None : PairAddress

    data object Usb : PairAddress

    data class Ip(val ip: String) : PairAddress
}

data class PairConfirmInfo(
    val machineName: String,
    val source: PairSourceKind,
    val address: PairAddress,
    val blocked: Boolean,
)

data class PairRequest(val qr: String, val fromShell: Boolean, val fromLink: Boolean = false)

interface PairGateway {
    fun decode(qr: String): QrData?

    suspend fun phoneAddresses(): List<String>

    suspend fun pair(qr: String, onRoute: (LinkRoute) -> Unit): Machine

    suspend fun onPaired(machine: Machine)
}

object PairConfirmRules {
    fun needsSubnetCheck(request: PairRequest, info: QrData): Boolean =
        request.fromLink || !PairAddressRules.hasLoopback(info)

    fun build(request: PairRequest, info: QrData, phoneIps: List<String>?): PairConfirmInfo {
        val ip = PairAddressRules.firstIp(info, skipLoopback = !request.fromLink)
        val address = when {
            ip != null -> PairAddress.Ip(ip)
            PairAddressRules.hasLoopback(info) -> PairAddress.Usb
            else -> PairAddress.None
        }
        val source = when {
            request.fromShell -> PairSourceKind.Usb
            request.fromLink -> PairSourceKind.Web
            else -> PairSourceKind.Device
        }
        val blocked = phoneIps != null && needsSubnetCheck(request, info) &&
            !PairAddressRules.lanMatchesPhone(PairAddressRules.lanHosts(info), phoneIps)
        return PairConfirmInfo(info.name, source, address, blocked)
    }
}

class PairRequestGate(private val nowMillis: () -> Long, private val windowMillis: Long = DEDUPE_MILLIS) {
    private var last: PairRequest? = null
    private var lastAt: Long = 0

    @Synchronized
    fun accept(request: PairRequest): Boolean {
        val now = nowMillis()
        if (request == last && now - lastAt < windowMillis) return false
        last = request
        lastAt = now
        return true
    }

    companion object {
        const val DEDUPE_MILLIS = 2_000L
    }
}
