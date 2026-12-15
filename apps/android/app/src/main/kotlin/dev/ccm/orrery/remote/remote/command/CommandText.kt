package dev.ccm.orrery.remote.remote.command

import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.remote.link.labelRes

fun errorMessage(code: String, roleDenied: Boolean = false): UiText {
    if (roleDenied) return UiText.Res(R.string.err_role_denied)
    val id = when (code) {
        "denied" -> R.string.err_denied
        "busy" -> R.string.err_busy
        "limit" -> R.string.err_limit
        "notFound" -> R.string.err_not_found
        "invalid" -> R.string.err_invalid
        "timeout" -> R.string.err_timeout
        "offline" -> R.string.err_offline
        "rate" -> R.string.err_rate
        "needsAuth" -> R.string.err_needs_auth
        "proto" -> R.string.err_proto
        else -> R.string.err_internal
    }
    return UiText.Res(id)
}

fun connFailureMessage(machineName: String, failure: ConnFailure): UiText = when (failure.kind) {
    ConnFailureKind.PhoneOffline -> UiText.Res(R.string.conn_phone_offline, listOf(machineName))
    ConnFailureKind.PeerSilent -> UiText.Res(R.string.conn_silent, listOf(machineName))
    ConnFailureKind.Unreachable -> UiText.Res(R.string.conn_unreachable, listOf(machineName))
    ConnFailureKind.LinkDown -> failure.reason.labelRes()
        ?.let { UiText.Res(R.string.conn_link_down, listOf(machineName, UiText.Res(it))) }
        ?: UiText.Res(R.string.conn_unreachable, listOf(machineName))
}

fun commandMessage(error: CommandError, machineName: String?): UiText {
    val failure = error.failure
    if (failure != null && machineName != null) return connFailureMessage(machineName, failure)
    return errorMessage(error.code, error.roleDenied)
}
