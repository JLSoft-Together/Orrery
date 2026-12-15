package dev.ccm.orrery.remote.feature.actions.api

import dev.ccm.orrery.remote.remote.command.AuthOutcome
import dev.ccm.orrery.remote.remote.command.DangerRules
import dev.ccm.orrery.remote.remote.command.DangerVerdict
import dev.ccm.orrery.remote.remote.command.guardDanger

data class DangerAsk(val text: String, val rule: String)

class DangerController(private val authenticator: (suspend (DangerAsk) -> AuthOutcome)? = null) {
    val prompt = PromptGate<DangerAsk>()

    suspend fun check(rules: DangerRules, text: String): DangerVerdict = guardDanger(rules, text) { rule ->
        val ask = DangerAsk(text, rule)
        authenticator?.invoke(ask) ?: if (prompt.ask(ask)) AuthOutcome.Success else AuthOutcome.Cancelled
    }
}
