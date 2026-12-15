package dev.ccm.orrery.remote.feature.migration.domain

import java.util.Base64

sealed interface CipherSupport {
    data object Supported : CipherSupport
    data class Unsupported(val keyAlgorithm: String?, val storageAlgorithm: String?) : CipherSupport
}

object FlutterSecureFormat {
    const val DATA_PREFS = "FlutterSecureStorage"
    const val KEY_PREFS = "FlutterSecureKeyStorage"
    const val CONFIG_PREFS = "FlutterSecureStorageConfiguration:FlutterSecureStorage"
    const val LEGACY_CONFIG_PREFS = "FlutterSecureStorageConfiguration"
    const val KEY_PREFIX = "VGhpcyBpcyB0aGUgcHJlZml4IGZvciBhIHNlY3VyZSBzdG9yYWdlCg"
    const val WRAPPED_KEY = "AESVGhpcyBpcyB0aGUga2V5IGZvciBhIHNlY3VyZSBzdG9yYWdlIEFFUyBLZXkK"
    const val KEY_ALGORITHM_MARKER = "FlutterSecureSAlgorithmKey"
    const val STORAGE_ALGORITHM_MARKER = "FlutterSecureSAlgorithmStorage"
    const val RSA_OAEP = "RSA_ECB_OAEPwithSHA_256andMGF1Padding"
    const val AES_GCM = "AES_GCM_NoPadding"
    const val IV_LEN = 12
    const val TAG_BITS = 128
    const val MACHINES_FILE = "machines.json"

    fun rsaAlias(packageName: String): String = "$packageName.FlutterSecureStoragePluginKeyOAEP"

    fun userKey(prefKey: String): String? {
        val head = "${KEY_PREFIX}_"
        return if (prefKey.startsWith(head)) prefKey.substring(head.length) else null
    }

    fun cipherSupport(keyAlgorithm: String?, storageAlgorithm: String?): CipherSupport {
        if (keyAlgorithm == null || storageAlgorithm == null) return CipherSupport.Supported
        val keyOk = keyAlgorithm == RSA_OAEP
        val storageOk = storageAlgorithm == AES_GCM || storageAlgorithm == "AES_GCM_NoPadding_BIOMETRIC"
        return if (keyOk && storageOk) CipherSupport.Supported else CipherSupport.Unsupported(keyAlgorithm, storageAlgorithm)
    }

    fun decodeStored(text: String): ByteArray? = runCatching { Base64.getMimeDecoder().decode(text) }.getOrNull()

    fun splitIv(data: ByteArray): Pair<ByteArray, ByteArray>? {
        if (data.size <= IV_LEN) return null
        return data.copyOfRange(0, IV_LEN) to data.copyOfRange(IV_LEN, data.size)
    }

    fun decodeUrlKey(text: String): ByteArray? = runCatching {
        Base64.getUrlDecoder().decode(text.trim().trimEnd('=').let { it + "=".repeat((4 - it.length % 4) % 4) })
    }.getOrNull()
}
