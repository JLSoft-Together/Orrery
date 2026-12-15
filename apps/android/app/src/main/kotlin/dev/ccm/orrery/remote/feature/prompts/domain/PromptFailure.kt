package dev.ccm.orrery.remote.feature.prompts.domain

import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.remote.command.CommandError
import dev.ccm.orrery.remote.remote.command.commandMessage

data class PromptFailure(val code: String, val command: CommandError? = null)

fun promptFailureText(failure: PromptFailure, machineName: String?): UiText {
    failure.command?.let { return commandMessage(it, machineName) }
    val id = when (failure.code) {
        "secret" -> R.string.prompts_err_secret
        ERR_INVALID_TITLE -> R.string.prompts_err_title
        ERR_INVALID_BODY -> R.string.prompts_err_body
        "too-many" -> R.string.prompts_err_full
        "not-found" -> R.string.prompts_err_not_found
        "denied" -> R.string.err_denied
        else -> R.string.prompts_err_io
    }
    return UiText.Res(id)
}
