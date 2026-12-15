package dev.ccm.orrery.remote.feature.viewers.ui

import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.viewers.domain.ViewerFailure
import dev.ccm.orrery.remote.remote.command.errorMessage
import dev.ccm.orrery.remote.remote.role.isRoleDenied

private val baseCodes = setOf("denied", "busy", "limit", "notFound", "invalid", "timeout", "offline", "rate", "needsAuth", "proto", "internal")

private fun viewerRes(code: String): Int? = when (code) {
    "no-git", "not-repo" -> R.string.v_err_not_repo
    "conflict" -> R.string.v_err_conflict
    "missing" -> R.string.v_err_missing
    "too-large" -> R.string.v_err_too_large
    "exists" -> R.string.v_err_exists
    "not-merged" -> R.string.v_err_not_merged
    "current" -> R.string.v_err_current
    "no-upstream" -> R.string.v_err_no_upstream
    "non-ff" -> R.string.v_err_non_ff
    "auth" -> R.string.v_err_auth
    "nothing" -> R.string.v_err_nothing
    "empty-message" -> R.string.v_err_empty_message
    "pushed" -> R.string.v_err_pushed
    "hook" -> R.string.v_err_hook
    "running" -> R.string.v_err_check_running
    "script" -> R.string.v_err_no_script
    "integration" -> R.string.v_err_no_integration
    "unavailable" -> R.string.v_err_check_off
    else -> null
}

fun viewerErrorText(error: Throwable): UiText {
    if (error !is ViewerFailure) return errorMessage("internal")
    if (isRoleDenied(error.detail)) return UiText.Res(R.string.err_role_denied)
    val res = viewerRes(error.code)
    val base = when {
        res != null -> UiText.Res(res)
        error.code in baseCodes || !error.fromData -> errorMessage(error.code)
        else -> UiText.Res(R.string.v_err_failed)
    }
    val detail = error.detail
    return if (detail.isNullOrEmpty()) base else UiText.Res(R.string.v_err_detail, listOf(base, detail))
}
