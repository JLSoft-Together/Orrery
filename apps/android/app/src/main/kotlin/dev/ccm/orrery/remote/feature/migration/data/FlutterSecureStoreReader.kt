package dev.ccm.orrery.remote.feature.migration.data

import android.content.Context
import android.content.SharedPreferences
import dev.ccm.orrery.remote.feature.migration.domain.CipherSupport
import dev.ccm.orrery.remote.feature.migration.domain.FlutterSecureFormat
import dev.ccm.orrery.remote.feature.migration.domain.LegacyRead
import dev.ccm.orrery.remote.feature.migration.domain.LegacySource
import java.security.Key
import java.security.KeyStore
import java.security.PrivateKey
import java.security.spec.MGF1ParameterSpec
import javax.crypto.Cipher
import javax.crypto.spec.GCMParameterSpec
import javax.crypto.spec.OAEPParameterSpec
import javax.crypto.spec.PSource

class FlutterSecureStoreReader(private val context: Context) : LegacySource {

    override fun read(): LegacyRead = runCatching { readUnsafe() }.getOrElse { LegacyRead.Failed(it.javaClass.simpleName) }

    private fun prefs(name: String): SharedPreferences = context.getSharedPreferences(name, Context.MODE_PRIVATE)

    private fun marker(name: String): String? =
        prefs(FlutterSecureFormat.CONFIG_PREFS).getString(name, null)
            ?: prefs(FlutterSecureFormat.LEGACY_CONFIG_PREFS).getString(name, null)

    private fun readUnsafe(): LegacyRead {
        val stored = prefs(FlutterSecureFormat.DATA_PREFS).all
            .mapNotNull { (k, v) -> FlutterSecureFormat.userKey(k)?.let { key -> (v as? String)?.let { key to it } } }
        if (stored.isEmpty()) return LegacyRead.Empty
        val support = FlutterSecureFormat.cipherSupport(
            marker(FlutterSecureFormat.KEY_ALGORITHM_MARKER),
            marker(FlutterSecureFormat.STORAGE_ALGORITHM_MARKER),
        )
        if (support is CipherSupport.Unsupported) return LegacyRead.Unsupported(support)
        val aes = unwrapAesKey() ?: return LegacyRead.KeyMissing
        val values = LinkedHashMap<String, String>()
        val failed = ArrayList<String>()
        for ((key, text) in stored) {
            val plain = decrypt(aes, text)
            if (plain == null) failed += key else values[key] = plain
        }
        return LegacyRead.Ok(values, failed)
    }

    private fun unwrapAesKey(): Key? {
        val wrappedText = prefs(FlutterSecureFormat.KEY_PREFS).getString(FlutterSecureFormat.WRAPPED_KEY, null) ?: return null
        val wrapped = FlutterSecureFormat.decodeStored(wrappedText) ?: return null
        val store = KeyStore.getInstance(ANDROID_KEYSTORE).apply { load(null) }
        val private = store.getKey(FlutterSecureFormat.rsaAlias(context.packageName), null) as? PrivateKey ?: return null
        val cipher = Cipher.getInstance(RSA_TRANSFORM, RSA_PROVIDER)
        cipher.init(Cipher.UNWRAP_MODE, private, OAEPParameterSpec("SHA-256", "MGF1", MGF1ParameterSpec.SHA1, PSource.PSpecified.DEFAULT))
        return cipher.unwrap(wrapped, "AES", Cipher.SECRET_KEY)
    }

    private fun decrypt(key: Key, text: String): String? = runCatching {
        val data = FlutterSecureFormat.decodeStored(text) ?: return null
        val (iv, payload) = FlutterSecureFormat.splitIv(data) ?: return null
        val cipher = Cipher.getInstance(AES_TRANSFORM)
        cipher.init(Cipher.DECRYPT_MODE, key, GCMParameterSpec(FlutterSecureFormat.TAG_BITS, iv))
        String(cipher.doFinal(payload), Charsets.UTF_8)
    }.getOrNull()

    private companion object {
        const val ANDROID_KEYSTORE = "AndroidKeyStore"
        const val RSA_TRANSFORM = "RSA/ECB/OAEPPadding"
        const val RSA_PROVIDER = "AndroidKeyStoreBCWorkaround"
        const val AES_TRANSFORM = "AES/GCM/NoPadding"
    }
}
