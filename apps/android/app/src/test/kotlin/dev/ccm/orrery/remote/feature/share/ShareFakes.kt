package dev.ccm.orrery.remote.feature.share

import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.media.api.MediaUpload
import dev.ccm.orrery.remote.feature.media.api.UploadOutcome
import dev.ccm.orrery.remote.feature.share.data.ShareMachine
import dev.ccm.orrery.remote.feature.share.data.ShareSource
import dev.ccm.orrery.remote.remote.link.LinkStatus
import dev.ccm.orrery.remote.remote.store.MachineView
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

class FakeShareSource(initial: List<ShareMachine> = emptyList()) : ShareSource {
    val list = MutableStateFlow(initial)
    var connected: Set<String>? = null
    var restored: Set<String>? = null
    val focused = mutableListOf<String>()
    var previous: Set<String> = setOf("home")

    override val machines: Flow<List<ShareMachine>> = list

    override fun connect(ids: Set<String>): Set<String> {
        connected = ids
        return previous
    }

    override fun restore(previous: Set<String>) {
        restored = previous
    }

    override fun focus(machineId: String) {
        focused += machineId
    }
}

class FakeUpload(var outcome: UploadOutcome = UploadOutcome.Done("up/a b.png"), var supported: Boolean = true) : MediaUpload {
    val calls = mutableListOf<Triple<String, String, Int>>()

    override fun supports(view: MachineView): Boolean = supported

    override suspend fun upload(machineId: String, root: String, bytes: ByteArray): UploadOutcome {
        calls += Triple(machineId, root, bytes.size)
        return outcome
    }
}

fun agentView(vararg keys: String, chat: Boolean = true, project: String? = "C:\\work\\alpha"): MachineView = MachineView(
    hello = buildJsonObject { put("role", "full"); if (chat) put("chat", 1) },
    workspace = buildJsonObject {
        put(
            "tabs",
            buildJsonArray {
                add(
                    buildJsonObject {
                        put("key", "t1")
                        if (project != null) put("project", project)
                        put(
                            "panes",
                            buildJsonArray {
                                for (key in keys) add(buildJsonObject { put("key", key); put("kind", "term"); put("agent", "claude"); put("title", "Agent $key"); put("branch", "main") })
                            },
                        )
                    },
                )
            },
        )
    },
)

fun shareMachine(id: String, status: LinkStatus = LinkStatus.Ready, view: MachineView = agentView("p1", "p2")) = ShareMachine(id, "Machine $id", status, view)

val failedUpload = UploadOutcome.Failed(UiText.Plain("nope"))
