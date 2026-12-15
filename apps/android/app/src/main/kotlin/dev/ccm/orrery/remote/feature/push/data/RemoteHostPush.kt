package dev.ccm.orrery.remote.feature.push.data

import dev.ccm.orrery.remote.feature.push.domain.PushConfig
import dev.ccm.orrery.remote.feature.push.domain.PushConfigUpdate
import dev.ccm.orrery.remote.feature.push.domain.PushHost
import dev.ccm.orrery.remote.feature.push.domain.PushSession
import dev.ccm.orrery.remote.remote.host.RemoteHost
import dev.ccm.orrery.remote.remote.session.RemoteSession
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.filter
import kotlinx.coroutines.flow.flatMapLatest
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.merge
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

private class ConnectionSession(override val machineId: String, private val session: RemoteSession) : PushSession {
    override suspend fun send(type: String, fields: JsonObject) {
        session.request(type, fields)
    }
}

@OptIn(ExperimentalCoroutinesApi::class)
class RemoteHostPush(private val host: RemoteHost) : PushHost {
    override val readySessions: Flow<PushSession> = host.all.flatMapLatest { bundles ->
        merge(*bundles.map { (id, b) -> b.connection.readySessions.map { ConnectionSession(id, it) as PushSession } }.toTypedArray())
    }

    override fun readyNow(): List<PushSession> = host.all.value.mapNotNull { (id, b) ->
        val session = b.connection.session
        if (b.connection.isReady && session != null) ConnectionSession(id, session) else null
    }

    override val configs: Flow<PushConfigUpdate> = host.all.flatMapLatest { bundles ->
        merge(
            *bundles.map { (id, b) ->
                b.connection.events
                    .filter { (it["t"] as? JsonPrimitive)?.content == "push.config" }
                    .map { PushConfigUpdate(id, PushConfig.tryParse(it)) }
            }.toTypedArray(),
        )
    }
}
