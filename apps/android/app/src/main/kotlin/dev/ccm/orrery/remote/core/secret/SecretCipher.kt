package dev.ccm.orrery.remote.core.secret

import javax.crypto.Cipher
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

interface SecretCipher {
    fun seal(plain: ByteArray, aad: ByteArray): ByteArray

    fun open(blob: ByteArray, aad: ByteArray): ByteArray
}

class AesGcmSecretCipher(private val key: () -> SecretKey) : SecretCipher {
    override fun seal(plain: ByteArray, aad: ByteArray): ByteArray {
        val cipher = Cipher.getInstance(TRANSFORM)
        cipher.init(Cipher.ENCRYPT_MODE, key())
        cipher.updateAAD(aad)
        val body = cipher.doFinal(plain)
        val iv = cipher.iv
        check(iv != null && iv.size == IV_LEN) { "unexpected iv" }
        return iv + body
    }

    override fun open(blob: ByteArray, aad: ByteArray): ByteArray {
        require(blob.size > IV_LEN + TAG_BYTES) { "blob too short" }
        val cipher = Cipher.getInstance(TRANSFORM)
        cipher.init(Cipher.DECRYPT_MODE, key(), GCMParameterSpec(TAG_BITS, blob, 0, IV_LEN))
        cipher.updateAAD(aad)
        return cipher.doFinal(blob, IV_LEN, blob.size - IV_LEN)
    }

    companion object {
        const val TRANSFORM = "AES/GCM/NoPadding"
        const val IV_LEN = 12
        const val TAG_BITS = 128
        const val TAG_BYTES = TAG_BITS / 8
    }
}
