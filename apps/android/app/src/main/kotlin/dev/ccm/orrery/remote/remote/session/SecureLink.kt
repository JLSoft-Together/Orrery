package dev.ccm.orrery.remote.remote.session

enum class CryptoFailure {
    Crypto,
    KeyMismatch,
    Unauthorized,
    ProtoTooOld,
    ProtoTooNew,
    BadMessage,
    BadPayload,
    BadKey,
    BadQr,
    Expired,
    Frame,
    TooLarge,
    Closed,
    Rng,
    Busy,
}

class CryptoException(val failure: CryptoFailure, val value: Int = 0) : Exception("crypto $failure")

class InboundFrame(val kind: Int, val stream: Int, val payload: ByteArray)

interface SecureLink {
    val closed: Boolean

    fun seal(kind: Int, stream: Int, payload: ByteArray, claim: Boolean = false): List<ByteArray>

    fun open(ciphertext: ByteArray): InboundFrame?
}

interface SessionHandshaker {
    val msg1: ByteArray

    fun finish(msg2: ByteArray): SecureLink
}

fun interface SessionCrypto {
    fun sessionStart(privateKey: ByteArray, desktopKey: ByteArray, deviceId: String): SessionHandshaker
}
