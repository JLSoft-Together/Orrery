package dev.ccm.orrery.remote.remote.command

import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.remote.role.DeviceRole

enum class RoleNeed { Chat, Full }

sealed interface GateVerdict {
    data object Allowed : GateVerdict

    data class Denied(val need: RoleNeed) : GateVerdict

    data class MissingCap(val cap: String) : GateVerdict
}

fun roleAllows(role: DeviceRole, need: RoleNeed): Boolean = when (need) {
    RoleNeed.Chat -> role.canChat
    RoleNeed.Full -> role.canFull
}

fun checkGate(role: DeviceRole, need: RoleNeed, cap: String? = null, hasCap: (String) -> Boolean = { true }): GateVerdict = when {
    !roleAllows(role, need) -> GateVerdict.Denied(need)
    cap != null && !hasCap(cap) -> GateVerdict.MissingCap(cap)
    else -> GateVerdict.Allowed
}

fun keysNeed(keys: String): RoleNeed = if (keys in ANSWER_KEYS) RoleNeed.Chat else RoleNeed.Full

fun roleNeedMessage(need: RoleNeed): UiText = when (need) {
    RoleNeed.Chat -> UiText.Res(R.string.role_no_chat)
    RoleNeed.Full -> UiText.Res(R.string.role_need_full)
}

fun gateMessage(verdict: GateVerdict): UiText? = when (verdict) {
    GateVerdict.Allowed -> null
    is GateVerdict.Denied -> roleNeedMessage(verdict.need)
    is GateVerdict.MissingCap -> UiText.Res(R.string.err_proto)
}
