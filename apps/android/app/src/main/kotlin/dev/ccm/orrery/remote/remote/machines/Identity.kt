package dev.ccm.orrery.remote.remote.machines

import dev.ccm.orrery.remote.core.secret.SecureKv
import java.security.SecureRandom
import java.util.Base64
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock

class PhoneIdentity(val privateKey: ByteArray, val deviceId: String)

class KeyStore(
    private val kv: SecureKv,
    private val generateKey: () -> ByteArray,
    private val random: SecureRandom = SecureRandom(),
) {
    private val lock = Mutex()
    private var cached: PhoneIdentity? = null

    suspend fun load(): PhoneIdentity = lock.withLock {
        cached?.let { return@withLock it }
        var key = kv.read(KEY_NAME)
        var id = kv.read(DEVICE_ID_NAME)
        if (key == null || id == null) {
            key = Base64.getUrlEncoder().encodeToString(generateKey())
            id = Base64.getUrlEncoder().encodeToString(ByteArray(16).also { random.nextBytes(it) }).replace("=", "")
            kv.write(KEY_NAME, key)
            kv.write(DEVICE_ID_NAME, id)
        }
        PhoneIdentity(Base64.getUrlDecoder().decode(key), id).also { cached = it }
    }

    companion object {
        const val KEY_NAME = "remote.static_key"
        const val DEVICE_ID_NAME = "remote.device_id"
    }
}

const val LAST_MACHINE_KEY = "remote.last_machine"

class LastMachineStore(private val kv: SecureKv) {
    suspend fun read(): String? = kv.read(LAST_MACHINE_KEY)

    suspend fun write(id: String) = kv.write(LAST_MACHINE_KEY, id)
}

fun launchMachineId(machines: List<Machine>, last: String?, chatReady: ((String) -> Boolean)? = null): String? {
    val usable = machines.filter { !it.revoked }
    val pick = when {
        last != null && usable.any { it.id == last } -> last
        usable.size == 1 -> usable.first().id
        else -> null
    } ?: return null
    if (chatReady != null && !chatReady(pick)) return null
    return pick
}

const val MAX_DEVICE_NAME = 40

fun friendlyDeviceName(fallback: String, manufacturer: String?, model: String?): String {
    val maker = manufacturer.orEmpty().trim()
    var name = model.orEmpty().trim()
    if (name.isEmpty()) return fallback
    if (maker.isNotEmpty() && !name.lowercase().startsWith(maker.lowercase())) {
        name = maker.substring(0, 1).uppercase() + maker.substring(1) + " " + name
    }
    name = name.replace(Regex("[\\u0000-\\u001f\\u007f]"), "").trim()
    if (name.codePointCount(0, name.length) > MAX_DEVICE_NAME) {
        val cut = name.codePoints().limit(MAX_DEVICE_NAME.toLong()).toArray()
        name = String(cut, 0, cut.size).trim()
    }
    return name.ifEmpty { fallback }
}
