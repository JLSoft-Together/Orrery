package dev.ccm.orrery.remote.feature.terminal.data

import dev.ccm.orrery.remote.feature.terminal.api.TerminalActions
import dev.ccm.orrery.remote.remote.command.CommandResult
import dev.ccm.orrery.remote.remote.command.MachineCommands
import dev.ccm.orrery.remote.remote.command.sendKeys
import dev.ccm.orrery.remote.remote.command.sendMenuChoice
import dev.ccm.orrery.remote.remote.command.wakePane
import dev.ccm.orrery.remote.remote.wire.RemoteCommandException

class RemoteTerminalActions(private val commands: (machineId: String) -> MachineCommands) : TerminalActions {
    override suspend fun sendKeys(machineId: String, paneKey: String, keys: String, since: Long) {
        commands(machineId).sendKeys(paneKey, keys, since).orThrow()
    }

    override suspend fun sendMenuChoice(machineId: String, paneKey: String, sig: String, index: Int) {
        commands(machineId).sendMenuChoice(paneKey, sig, index).orThrow()
    }

    override suspend fun wake(machineId: String, paneKey: String) {
        commands(machineId).wakePane(paneKey).orThrow()
    }
}

private fun CommandResult.orThrow() {
    if (this is CommandResult.Failed) throw RemoteCommandException(error.code, error.detail)
}
