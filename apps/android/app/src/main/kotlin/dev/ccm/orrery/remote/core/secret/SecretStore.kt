package dev.ccm.orrery.remote.core.secret

import android.content.SharedPreferences
import dev.ccm.orrery.remote.core.log.AppLog
import java.util.Base64
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

interface SecretBlobs {
    fun get(name: String): String?

    fun put(name: String, value: String)

    fun remove(name: String)
}

class MemorySecretBlobs : SecretBlobs {
    val data: MutableMap<String, String> = mutableMapOf()

    override fun get(name: String): String? = synchronized(data) { data[name] }

    override fun put(name: String, value: String) {
        synchronized(data) { data[name] = value }
    }

    override fun remove(name: String) {
        synchronized(data) { data.remove(name) }
    }
}

class PrefsSecretBlobs(private val prefs: () -> SharedPreferences) : SecretBlobs {
    override fun get(name: String): String? = prefs().getString(name, null)

    override fun put(name: String, value: String) {
        check(prefs().edit().putString(name, value).commit()) { "secret write failed" }
    }

    override fun remove(name: String) {
        check(prefs().edit().remove(name).commit()) { "secret delete failed" }
    }

    companion object {
        const val FILE = "orrery_secret_v1"
    }
}

class SecretStore(
    private val cipher: SecretCipher,
    private val blobs: SecretBlobs,
    private val io: CoroutineDispatcher = Dispatchers.IO,
) : SecureKv {
    override suspend fun read(key: String): String? = withContext(io) {
        val text = blobs.get(key) ?: return@withContext null
        runCatching {
            val blob = Base64.getDecoder().decode(text)
            String(cipher.open(blob, aad(key)), Charsets.UTF_8)
        }.onFailure { AppLog.w(TAG, "unreadable entry ${maskSecretKey(key)}", it) }.getOrNull()
    }

    override suspend fun write(key: String, value: String) = withContext(io) {
        val blob = cipher.seal(value.toByteArray(Charsets.UTF_8), aad(key))
        blobs.put(key, Base64.getEncoder().encodeToString(blob))
    }

    override suspend fun delete(key: String) = withContext(io) {
        blobs.remove(key)
    }

    private fun aad(key: String): ByteArray = "orrery.secret.v1:$key".toByteArray(Charsets.UTF_8)

    private companion object {
        const val TAG = "secret"
    }
}

class GatedSecureKv(private val inner: SecureKv, private val ready: suspend () -> Unit) : SecureKv {
    override suspend fun read(key: String): String? {
        ready()
        return inner.read(key)
    }

    override suspend fun write(key: String, value: String) {
        ready()
        inner.write(key, value)
    }

    override suspend fun delete(key: String) {
        ready()
        inner.delete(key)
    }
}

class ReadyGate {
    private val done = CompletableDeferred<Unit>()

    val isOpen: Boolean
        get() = done.isCompleted

    fun open() {
        done.complete(Unit)
    }

    suspend fun await() = done.await()
}

fun maskSecretKey(key: String): String {
    val dot = key.lastIndexOf('.')
    return if (key.startsWith("remote.relay_token.") && dot > 0) key.substring(0, dot + 1) + "*" else key
}
