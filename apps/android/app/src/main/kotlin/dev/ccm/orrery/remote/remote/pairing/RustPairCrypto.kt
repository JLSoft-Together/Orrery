package dev.ccm.orrery.remote.remote.pairing

import dev.ccm.orrery.ffi.PairingStart
import dev.ccm.orrery.remote.remote.discovery.LanEndpoint
import dev.ccm.orrery.remote.remote.session.RustSecureLink
import dev.ccm.orrery.remote.remote.session.guardCrypto
import dev.ccm.orrery.ffi.decodeQr as ffiDecodeQr
import dev.ccm.orrery.ffi.pairStart as ffiPairStart

private const val DEFAULT_QR_PORT = 4320

private class RustPairHandshake(private val start: PairingStart) : PairHandshake {
    override val msg1: ByteArray
        get() = start.msg1

    override fun finish(msg2: ByteArray): PairResult {
        val done = guardCrypto { start.handshake.finish(msg2) }
        return PairResult(done.machineId, done.desktopKey, done.msg3, RustSecureLink(done.channel))
    }
}

object RustPairCrypto : PairCrypto {
    override fun decodeQr(text: String): QrData {
        val qr = guardCrypto { ffiDecodeQr(text) }
        val routes = readQrRoutes(text)
        val host = qr.host
        val port = qr.port?.toInt()
        val lan = if (routes.lan.isNotEmpty() || host == null) routes.lan else listOf(LanEndpoint(host, port ?: DEFAULT_QR_PORT))
        return QrData(
            machine = qr.machine,
            name = qr.name,
            mkey = qr.mkey,
            exp = qr.exp.toLong(),
            host = host,
            port = port,
            relay = qr.relay,
            lan = lan,
            ticket = routes.ticket,
        )
    }

    override fun pairStart(privateKey: ByteArray, qrText: String, deviceId: String, deviceName: String, nowSeconds: Long): PairHandshake =
        RustPairHandshake(guardCrypto { ffiPairStart(privateKey, qrText, deviceId, deviceName, nowSeconds.toULong()) })
}
