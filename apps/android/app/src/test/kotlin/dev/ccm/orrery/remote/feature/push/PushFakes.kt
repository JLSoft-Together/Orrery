package dev.ccm.orrery.remote.feature.push

import dev.ccm.orrery.remote.feature.push.domain.PushConfig
import dev.ccm.orrery.remote.feature.push.domain.PushConfigUpdate
import dev.ccm.orrery.remote.feature.push.domain.PushGateway
import dev.ccm.orrery.remote.feature.push.domain.PushHost
import dev.ccm.orrery.remote.feature.push.domain.PushNotice
import dev.ccm.orrery.remote.feature.push.domain.PushNotifier
import dev.ccm.orrery.remote.feature.push.domain.PushPermission
import dev.ccm.orrery.remote.feature.push.domain.PushSession
import dev.ccm.orrery.remote.feature.push.domain.PushTexts
import dev.ccm.orrery.remote.feature.push.domain.PushTokenChange
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.serialization.json.JsonObject

object FakeTexts : PushTexts {
    override fun fixed(kind: String): Pair<String, String> = "T:$kind" to "B:$kind"
    override fun titleWithMachine(machine: String, title: String): String = "$machine: $title"
    override val channel = "Orrery"
    override val runningChannel = "Running"
    override val quietChannel = "Quiet"
    override val alertsChannel = "Alerts"
    override val actionOpen = "Open"
    override val actionStop = "Stop"
    override val actionInstall = "Install"
    override val stoppedTitle = "Stopped"
    override val stoppedBody = "Stopped body"
}

class FakeGateway(var granted: Boolean = true, var tokenValue: String? = "tok1") : PushGateway {
    override var activeProject: String? = null
    val refresh = MutableSharedFlow<PushTokenChange>(extraBufferCapacity = 4)
    var deleted = 0

    override suspend fun open(config: PushConfig): Boolean {
        if (activeProject == null) activeProject = config.projectId
        return activeProject == config.projectId
    }

    override suspend fun permission() = if (granted) PushPermission.Granted else PushPermission.Denied
    override suspend fun requestPermission() = permission()
    override suspend fun token(): String? = tokenValue
    override suspend fun deleteToken() {
        deleted++
    }

    override val tokenRefresh = refresh
    override val sealing = true
}

class FakeSession(override val machineId: String, var fail: Boolean = false) : PushSession {
    val sent = mutableListOf<Pair<String, JsonObject>>()

    override suspend fun send(type: String, fields: JsonObject) {
        if (fail) error("offline")
        sent += type to fields
    }
}

class FakeHost : PushHost {
    val ready = MutableSharedFlow<PushSession>(extraBufferCapacity = 8)
    val updates = MutableSharedFlow<PushConfigUpdate>(extraBufferCapacity = 8)
    val now = mutableListOf<PushSession>()
    override val readySessions = ready
    override fun readyNow(): List<PushSession> = now
    override val configs = updates
}

class FakeNotifier(var failSealed: Boolean = false) : PushNotifier {
    val shown = mutableListOf<PushNotice>()
    val cleared = mutableListOf<String>()
    override suspend fun ready() = true
    override suspend fun show(notice: PushNotice) {
        if (failSealed && notice.sealed) error("boom")
        shown += notice
    }

    override suspend fun clearMachine(machine: String) {
        cleared += machine
    }
}

val sampleConfig = PushConfig("AIzaKey_1", "1:123:android:abc", "123", "orrery-demo")

fun String.hex(): ByteArray = ByteArray(length / 2) { i -> substring(i * 2, i * 2 + 2).toInt(16).toByte() }
