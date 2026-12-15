package dev.ccm.orrery.remote.remote.connection

import dev.ccm.orrery.remote.core.time.AppClock
import dev.ccm.orrery.remote.remote.session.HelloInfo
import dev.ccm.orrery.remote.remote.session.RemoteSession
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withTimeoutOrNull
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject

val HELLO_CAPS = listOf("chat", "clip")

private const val OFFLINE_CODE_WAIT_MILLIS = 500L

fun helloFields(config: ConnectionConfig, info: HelloInfo): JsonObject = buildJsonObject {
    put("proto", JsonPrimitive(config.proto))
    put("app", JsonPrimitive(config.appName))
    put("platform", JsonPrimitive(config.platform))
    put("caps", JsonArray(HELLO_CAPS.map { JsonPrimitive(it) }))
    info.toJson().forEach { (key, value) -> put(key, value) }
}

suspend fun sendHello(session: RemoteSession, config: ConnectionConfig, info: HelloInfo): JsonObject =
    session.request("hello", helloFields(config, info))

fun startKeepalive(
    scope: CoroutineScope,
    session: RemoteSession,
    config: ConnectionConfig,
    clock: AppClock,
    onRtt: (Long) -> Unit,
    onDead: () -> Unit,
): Job = scope.launch {
    if (!session.viaRelay) {
        session.onRtt = { rtt -> if (!session.isClosed) onRtt(rtt) }
        launch {
            delay(config.firstPingAfterMillis)
            if (!session.isClosed) session.sendKeepalive()
        }
    }
    while (true) {
        delay(config.keepaliveMillis)
        if (session.isClosed) return@launch
        when (LinkRules.beat(clock.nowMillis(), session.lastActivityMillis, config)) {
            LinkRules.Beat.Dead -> {
                onDead()
                scope.launch { session.close() }
                return@launch
            }
            LinkRules.Beat.Ping -> session.sendKeepalive()
            LinkRules.Beat.Quiet -> Unit
        }
    }
}

suspend fun closeCodeAfterOffline(session: RemoteSession): Int? =
    withTimeoutOrNull(OFFLINE_CODE_WAIT_MILLIS) { session.closed.await() }
