package dev.ccm.orrery.remote.feature.checklist.domain

import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText

fun checkViewText(view: CheckView): Int = when (view) {
    CheckView.None -> R.string.v_cl_none
    CheckView.Idle -> R.string.v_cl_idle
    CheckView.Running -> R.string.v_cl_running
    CheckView.Pass -> R.string.v_cl_pass
    CheckView.Fail -> R.string.v_cl_fail
    CheckView.Stale -> R.string.v_cl_stale
}

fun checklistFailureText(code: String, detail: String?, roleDenied: Boolean): UiText {
    if (roleDenied) return UiText.Res(R.string.err_role_denied)
    val base = UiText.Res(
        when (code) {
            "denied" -> R.string.err_denied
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
            "timeout" -> R.string.err_timeout
            "busy" -> R.string.err_busy
            "running" -> R.string.v_err_check_running
            "script" -> R.string.v_err_no_script
            "integration" -> R.string.v_err_no_integration
            "unavailable" -> R.string.v_err_check_off
            else -> R.string.v_err_failed
        },
    )
    return if (detail.isNullOrEmpty()) base else UiText.Res(R.string.media_err_detail, listOf(base, detail))
}
