package dev.ccm.orrery.remote.feature.push.engine

import dev.ccm.orrery.remote.core.secret.SecureKv
import dev.ccm.orrery.remote.feature.push.domain.PUSH_CONFIGS_KEY
import dev.ccm.orrery.remote.feature.push.domain.PUSH_CONTENT_KEY
import dev.ccm.orrery.remote.feature.push.domain.PUSH_ENABLED_KEY
import dev.ccm.orrery.remote.feature.push.domain.PUSH_MUTE_KEY
import dev.ccm.orrery.remote.feature.push.domain.PUSH_PENDING_KEY
import dev.ccm.orrery.remote.feature.push.domain.PUSH_SEAL_LEVEL
import dev.ccm.orrery.remote.feature.push.domain.PUSH_SEAL_OK_KEY
import dev.ccm.orrery.remote.feature.push.domain.PushConfig
import dev.ccm.orrery.remote.feature.push.domain.PushConfigUpdate
import dev.ccm.orrery.remote.feature.push.domain.PushException
import dev.ccm.orrery.remote.feature.push.domain.PushGateway
import dev.ccm.orrery.remote.feature.push.domain.PushHost
import dev.ccm.orrery.remote.feature.push.domain.PushPermission
import dev.ccm.orrery.remote.feature.push.domain.PushResult
import dev.ccm.orrery.remote.feature.push.domain.PushSession
import dev.ccm.orrery.remote.feature.push.domain.PushState
import dev.ccm.orrery.remote.feature.push.domain.PushTokenChange
import dev.ccm.orrery.remote.feature.push.domain.pushGroups
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject

class PushService(
    private val gateway: PushGateway,
    private val kv: SecureKv,
    private val host: PushHost,
    private val scope: CoroutineScope,
    private val now: () -> Long,
    private val locale: () -> String,
    private val platform: String = "android",
    waiting: WaitingSink = NoWaitingSink,
    private val serial: CoroutineDispatcher = Dispatchers.Default.limitedParallelism(1),
) {
    private val mutable = MutableStateFlow(PushState())
    val state: StateFlow<PushState> = mutable.asStateFlow()

    val pause = PushPause(kv, waiting, scope, now) {
        publish()
        syncAll()
    }

    private val configs = LinkedHashMap<String, PushConfig?>()
    private val sessions = LinkedHashMap<String, PushSession>()
    private val pending = LinkedHashSet<String>()
    private val toggle = Mutex()
    private var token: String? = null
    private var candidate: String? = null
    private var enabled = false
    private var revoked = false
    private var error: String? = null
    private var mute: Set<String> = setOf("error")
    private var content = true

    private fun isForeign(machineId: String): Boolean {
        val config = configs[machineId]
        val active = gateway.activeProject
        return config != null && active != null && config.projectId != active
    }

    private fun publish() {
        mutable.value = PushState(
            enabled = enabled && !revoked,
            configured = configs.values.any { it != null },
            usable = configs.entries.any { it.value != null && !isForeign(it.key) },
            foreign = configs.keys.count(::isForeign),
            revoked = revoked,
            error = error,
            muted = mute,
            content = content,
            pausedUntil = pause.until,
        )
    }

    private fun fail(e: Throwable) {
        error = (e as? PushException)?.code ?: "error"
        publish()
    }

    suspend fun init() = withContext(serial) {
        enabled = kv.read(PUSH_ENABLED_KEY) == "on"
        content = kv.read(PUSH_CONTENT_KEY) != "off"
        kv.read(PUSH_MUTE_KEY)?.let { raw ->
            mute = runCatching { (Json.parseToJsonElement(raw) as JsonArray).mapNotNull { (it as? JsonPrimitive)?.content }.toSet() }.getOrDefault(setOf("error"))
        }
        load()
        pause.load()
        publish()
        scope.launch(serial) { gateway.tokenRefresh.collect { onRefresh(it) } }
        scope.launch(serial) { host.readySessions.collect { onSession(it) } }
        scope.launch(serial) { host.configs.collect { onConfig(it) } }
        host.readyNow().forEach { sessions[it.machineId] = it }
        if (!enabled) return@withContext
        val config = configs.values.firstOrNull { it != null } ?: return@withContext
        try {
            if (!gateway.open(config)) return@withContext
            checkPermission()
            syncAll()
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            fail(e)
        }
    }

    private suspend fun load() {
        kv.read(PUSH_CONFIGS_KEY)?.let { raw ->
            val obj = runCatching { Json.parseToJsonElement(raw) as JsonObject }.getOrNull()
            obj?.forEach { (k, v) -> configs[k] = PushConfig.tryParse(v) }
        }
        kv.read(PUSH_PENDING_KEY)?.let { raw ->
            runCatching { (Json.parseToJsonElement(raw) as JsonArray).mapNotNull { (it as? JsonPrimitive)?.content } }.getOrNull()?.let { pending.addAll(it) }
        }
    }

    private suspend fun saveConfigs() = kv.write(
        PUSH_CONFIGS_KEY,
        buildJsonObject { configs.forEach { (k, v) -> put(k, v?.toJson() ?: JsonNull) } }.toString(),
    )

    private suspend fun savePending() = kv.write(PUSH_PENDING_KEY, buildJsonArray { pending.forEach { add(JsonPrimitive(it)) } }.toString())

    fun configFor(machineId: String?): PushConfig? {
        gateway.activeProject?.let { active -> return configs.values.firstOrNull { it?.projectId == active } }
        return configs[machineId ?: candidate] ?: configs.values.firstOrNull { it != null }
    }

    suspend fun refreshPermission() = withContext(serial) {
        pause.check()
        if (!enabled || gateway.activeProject == null) return@withContext
        try {
            checkPermission()
            if (!revoked) syncAll()
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            fail(e)
        }
    }

    private suspend fun checkPermission() {
        val next = gateway.permission() != PushPermission.Granted
        if (next != revoked) {
            revoked = next
            publish()
        }
    }

    private suspend fun onRefresh(change: PushTokenChange) {
        token = change.token
        if (!(enabled && !revoked)) return
        configs.filter { it.value?.projectId == change.projectId }.keys.toList().forEach { register(it) }
    }

    private suspend fun onSession(session: PushSession) {
        sessions[session.machineId] = session
        if (session.machineId in pending && !enabled) {
            if (send(session, "push.unregister", JsonObject(emptyMap()))) {
                pending.remove(session.machineId)
                savePending()
            }
            return
        }
        register(session.machineId)
    }

    private suspend fun onConfig(update: PushConfigUpdate) {
        if (update.config != null) candidate = update.machineId
        if (!(configs.containsKey(update.machineId) && configs[update.machineId] == update.config)) {
            configs[update.machineId] = update.config
            saveConfigs()
            publish()
        }
        register(update.machineId)
    }

    private suspend fun send(session: PushSession, type: String, fields: JsonObject): Boolean = try {
        session.send(type, fields)
        true
    } catch (e: CancellationException) {
        throw e
    } catch (e: Exception) {
        false
    }

    private suspend fun register(machineId: String) {
        configs[machineId] ?: return
        val session = sessions[machineId] ?: return
        if (!(enabled && !revoked) || isForeign(machineId)) return
        try {
            val t = token ?: gateway.token().also { token = it } ?: return
            val paused = pause.active
            val fields = buildJsonObject {
                put("token", JsonPrimitive(t))
                put("platform", JsonPrimitive(platform))
                put("locale", JsonPrimitive(if (locale() == "vi") "vi" else "en"))
                put("mute", buildJsonArray { pushGroups.filter { paused || it in mute }.forEach { add(JsonPrimitive(it)) } })
                pause.until?.let { put("pauseUntil", JsonPrimitive(it)) }
                put("content", JsonPrimitive(content))
                if (gateway.sealing) {
                    put("seal", JsonPrimitive(PUSH_SEAL_LEVEL))
                    put("sealOk", JsonPrimitive(kv.read(PUSH_SEAL_OK_KEY) == "on"))
                }
            }
            send(session, "push.register", fields)
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            fail(e)
        }
    }

    suspend fun syncAll() {
        for (id in (sessions.keys + configs.keys).toSet()) register(id)
    }

    suspend fun setContent(on: Boolean) = withContext(serial) {
        if (content == on) return@withContext
        content = on
        publish()
        kv.write(PUSH_CONTENT_KEY, if (on) "on" else "off")
        syncAll()
    }

    suspend fun setGroup(group: String, on: Boolean) = withContext(serial) {
        if (group !in pushGroups || (group !in mute) == on) return@withContext
        mute = if (on) mute - group else mute + group
        publish()
        kv.write(PUSH_MUTE_KEY, buildJsonArray { mute.forEach { add(JsonPrimitive(it)) } }.toString())
        syncAll()
    }

    suspend fun setEnabled(on: Boolean, machineId: String? = null): PushResult = withContext(serial) { toggle.withLock {
        if (on == enabled) return@withLock if (on) PushResult.On else PushResult.Off
        if (!on) return@withLock turnOff()
        val config = configFor(machineId) ?: return@withLock PushResult.Unavailable
        try {
            if (!gateway.open(config)) return@withLock PushResult.Unavailable
            error = null
            if (gateway.requestPermission() != PushPermission.Granted) return@withLock PushResult.Denied
            token = gateway.token() ?: return@withLock PushResult.Unavailable
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            fail(e)
            return@withLock PushResult.Unavailable
        }
        enabled = true
        revoked = false
        pending.clear()
        savePending()
        kv.write(PUSH_ENABLED_KEY, "on")
        publish()
        syncAll()
        PushResult.On
    } }

    private suspend fun turnOff(): PushResult {
        enabled = false
        kv.write(PUSH_ENABLED_KEY, "off")
        for (id in configs.keys) {
            val session = sessions[id]
            if (session == null || !send(session, "push.unregister", JsonObject(emptyMap()))) pending.add(id)
        }
        savePending()
        try {
            if (gateway.activeProject != null) gateway.deleteToken()
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            fail(e)
        }
        token = null
        publish()
        return PushResult.Off
    }

    suspend fun pauseOneHour() = withContext(serial) { pause.start() }

    suspend fun resumeNow() = withContext(serial) { pause.stop() }

    fun sessionOpen(machineId: String?): Boolean = machineId != null && host.readyNow().any { it.machineId == machineId }
}
