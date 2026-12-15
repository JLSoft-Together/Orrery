package dev.ccm.orrery.remote.feature.actions.domain

import dev.ccm.orrery.remote.feature.actions.api.MenuOutcome
import dev.ccm.orrery.remote.remote.command.CommandError
import dev.ccm.orrery.remote.remote.command.CommandResult
import dev.ccm.orrery.remote.remote.command.RemoteMenu
import dev.ccm.orrery.remote.remote.command.RemoteMenuItem
import dev.ccm.orrery.remote.remote.command.isStaleMenuError
import dev.ccm.orrery.remote.remote.command.menuItemFor
import kotlin.coroutines.cancellation.CancellationException

suspend fun runMenuAction(
    menu: RemoteMenu?,
    sig: String,
    index: Int,
    undo: suspend (RemoteMenuItem) -> Boolean,
    proceed: () -> Boolean = { true },
    send: suspend (String, Int) -> CommandResult,
): MenuOutcome {
    val item = menuItemFor(menu, sig, index) ?: return MenuOutcome.Stale
    if (undo(item)) return MenuOutcome.Undone
    if (!proceed()) return MenuOutcome.Skipped
    val result = try {
        send(sig, index)
    } catch (error: CancellationException) {
        throw error
    } catch (error: Exception) {
        return MenuOutcome.Failed(CommandError("internal", null, null))
    }
    return when (result) {
        is CommandResult.Ok -> MenuOutcome.Sent
        is CommandResult.Failed -> if (isStaleMenuError(result.error.code)) MenuOutcome.Stale else MenuOutcome.Failed(result.error)
    }
}
