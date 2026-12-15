package dev.ccm.orrery.remote.remote.store

import dev.ccm.orrery.remote.remote.caps.hasDesktopCap
import dev.ccm.orrery.remote.remote.role.DeviceRole
import dev.ccm.orrery.remote.remote.role.roleOfHello
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject

data class ConfirmAsk(
    val cid: String,
    val title: String,
    val detail: String? = null,
    val ok: String,
    val cancel: String,
    val receivedAt: Long,
)

data class MachineView(
    val revision: Long = 0,
    val snapshot: JsonObject? = null,
    val seq: Long = 0,
    val workspace: JsonObject? = null,
    val wsRev: Long = 0,
    val confirms: List<ConfirmAsk> = emptyList(),
    val hello: JsonObject? = null,
    val trimmed: SnapshotTrim? = null,
    val limit: SizeLimit? = null,
    val stale: Boolean = true,
    val fromCache: Boolean = false,
    val updatedAt: Long? = null,
    val chatLast: Map<String, ChatLast> = emptyMap(),
) {
    val tabs: JsonArray
        get() = workspace?.get("tabs") as? JsonArray ?: EMPTY

    val role: DeviceRole
        get() = roleOfHello(hello)

    val chatEnabled: Boolean
        get() = chatEnabledOf(hello)

    fun hasCap(name: String): Boolean = hasDesktopCap(hello, name)

    private companion object {
        val EMPTY = JsonArray(emptyList())
    }
}

data class StoreState(
    val view: MachineView = MachineView(),
    val resyncPending: Boolean = false,
    val wsGetPending: Boolean = false,
)

sealed interface StoreEffect {
    data object Resync : StoreEffect

    data object WsGet : StoreEffect

    data object Save : StoreEffect

    data class ArmConfirm(val cid: String) : StoreEffect
}

class Step(val state: StoreState, val effects: List<StoreEffect> = emptyList())
