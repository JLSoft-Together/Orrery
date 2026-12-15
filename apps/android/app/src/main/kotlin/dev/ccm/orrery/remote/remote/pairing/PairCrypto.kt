package dev.ccm.orrery.remote.remote.pairing

import dev.ccm.orrery.remote.remote.discovery.LanEndpoint
import dev.ccm.orrery.remote.remote.session.SecureLink

class QrData(
    val machine: String,
    val name: String,
    val mkey: ByteArray,
    val exp: Long,
    val host: String? = null,
    val port: Int? = null,
    val relay: String? = null,
    val lan: List<LanEndpoint> = emptyList(),
    val ticket: String? = null,
)

class PairResult(val machineId: String, val desktopKey: ByteArray, val msg3: ByteArray, val link: SecureLink)

interface PairHandshake {
    val msg1: ByteArray

    fun finish(msg2: ByteArray): PairResult
}

interface PairCrypto {
    fun decodeQr(text: String): QrData

    fun pairStart(privateKey: ByteArray, qrText: String, deviceId: String, deviceName: String, nowSeconds: Long): PairHandshake
}
