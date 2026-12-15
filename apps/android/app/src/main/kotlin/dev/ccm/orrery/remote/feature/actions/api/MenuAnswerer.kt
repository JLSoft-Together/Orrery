package dev.ccm.orrery.remote.feature.actions.api

import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.actions.domain.runMenuAction
import dev.ccm.orrery.remote.remote.command.CommandError
import dev.ccm.orrery.remote.remote.command.MachineCommands
import dev.ccm.orrery.remote.remote.command.RemoteMenu
import dev.ccm.orrery.remote.remote.command.commandMessage
import dev.ccm.orrery.remote.remote.command.sendMenuChoice
import kotlinx.coroutines.withTimeoutOrNull

const val MENU_UNDO_MILLIS = 3_000L

sealed interface MenuOutcome {
    data object Sent : MenuOutcome

    data object Stale : MenuOutcome

    data object Undone : MenuOutcome

    data object Skipped : MenuOutcome

    data class Failed(val error: CommandError) : MenuOutcome
}

fun menuOutcomeMessage(outcome: MenuOutcome, machineName: String?): UiText? = when (outcome) {
    MenuOutcome.Stale -> UiText.Res(R.string.push_menu_stale)
    is MenuOutcome.Failed -> commandMessage(outcome.error, machineName)
    MenuOutcome.Sent, MenuOutcome.Undone, MenuOutcome.Skipped -> null
}

class MenuAnswerer(
    private val commands: MachineCommands,
    private val machineName: () -> String?,
    private val toast: (UiText) -> Unit,
    private val undoMillis: Long = MENU_UNDO_MILLIS,
) {
    val undo = PromptGate<UiText>()

    suspend fun answer(paneKey: String, menu: RemoteMenu?, sig: String, index: Int, proceed: () -> Boolean = { true }): MenuOutcome {
        val outcome = runMenuAction(
            menu = menu,
            sig = sig,
            index = index,
            undo = { item -> withTimeoutOrNull(undoMillis) { undo.ask(UiText.Res(R.string.chat_picked, listOf(item.label))) } == true },
            proceed = proceed,
            send = { s, i -> commands.sendMenuChoice(paneKey, s, i) },
        )
        menuOutcomeMessage(outcome, machineName())?.let(toast)
        return outcome
    }
}
