package dev.ccm.orrery.remote.remote.session

import dev.ccm.orrery.ffi.RemoteException
import dev.ccm.orrery.ffi.SecureChannel
import dev.ccm.orrery.ffi.SessionStart
import dev.ccm.orrery.ffi.sessionStart as ffiSessionStart

fun RemoteException.toCrypto(): CryptoException = when (this) {
    is RemoteException.Crypto -> CryptoException(CryptoFailure.Crypto)
    is RemoteException.KeyMismatch -> CryptoException(CryptoFailure.KeyMismatch)
    is RemoteException.Unauthorized -> CryptoException(CryptoFailure.Unauthorized)
    is RemoteException.ProtoTooOld -> CryptoException(CryptoFailure.ProtoTooOld, min.toInt())
    is RemoteException.ProtoTooNew -> CryptoException(CryptoFailure.ProtoTooNew, max.toInt())
    is RemoteException.BadMessage -> CryptoException(CryptoFailure.BadMessage)
    is RemoteException.BadPayload -> CryptoException(CryptoFailure.BadPayload)
    is RemoteException.BadKey -> CryptoException(CryptoFailure.BadKey)
    is RemoteException.BadQr -> CryptoException(CryptoFailure.BadQr)
    is RemoteException.Expired -> CryptoException(CryptoFailure.Expired)
    is RemoteException.Frame -> CryptoException(CryptoFailure.Frame)
    is RemoteException.TooLarge -> CryptoException(CryptoFailure.TooLarge)
    is RemoteException.Closed -> CryptoException(CryptoFailure.Closed)
    is RemoteException.Rng -> CryptoException(CryptoFailure.Rng)
    is RemoteException.Busy -> CryptoException(CryptoFailure.Busy)
}

inline fun <T> guardCrypto(body: () -> T): T = try {
    body()
} catch (error: RemoteException) {
    throw error.toCrypto()
}

class RustSecureLink(private val channel: SecureChannel) : SecureLink {
    override val closed: Boolean
        get() = channel.isClosed()

    override fun seal(kind: Int, stream: Int, payload: ByteArray, claim: Boolean): List<ByteArray> =
        guardCrypto { channel.seal(kind.toUByte(), stream.toUInt(), payload, claim) }

    override fun open(ciphertext: ByteArray): InboundFrame? {
        val message = guardCrypto { channel.open(ciphertext) } ?: return null
        return InboundFrame(message.kind.toInt(), message.stream.toInt(), message.payload)
    }
}

private class RustSessionHandshaker(private val start: SessionStart) : SessionHandshaker {
    override val msg1: ByteArray
        get() = start.msg1

    override fun finish(msg2: ByteArray): SecureLink = RustSecureLink(guardCrypto { start.handshake.finish(msg2) })
}

object RustSessionCrypto : SessionCrypto {
    override fun sessionStart(privateKey: ByteArray, desktopKey: ByteArray, deviceId: String): SessionHandshaker =
        RustSessionHandshaker(guardCrypto { ffiSessionStart(privateKey, desktopKey, deviceId) })
}
