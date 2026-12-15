package dev.ccm.orrery.remote.remote.ffi

import dev.ccm.orrery.ffi.QrInfo
import dev.ccm.orrery.ffi.decodeQr
import dev.ccm.orrery.ffi.pushOpen
import dev.ccm.orrery.ffi.staticPublicKey

class RemoteFfi {
    fun protoVersion(): Int = dev.ccm.orrery.ffi.protoVersion().toInt()

    fun publicKeyOf(privateKey: ByteArray): ByteArray? =
        runCatching { staticPublicKey(privateKey) }.getOrNull()

    fun decodePairCode(text: String): QrInfo? = runCatching { decodeQr(text) }.getOrNull()

    fun openPush(privateKey: ByteArray, desktopKey: ByteArray, machine: String, kind: String, sealed: String): ByteArray? =
        pushOpen(privateKey, desktopKey, machine, kind, sealed)
}
