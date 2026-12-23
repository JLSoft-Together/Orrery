package dev.ccm.orrery.remote.feature.terminal.api

interface TerminalActions {
    suspend fun sendKeys(machineId: String, paneKey: String, keys: String, since: Long)

    suspend fun sendMenuChoice(machineId: String, paneKey: String, sig: String, index: Int)

    suspend fun wake(machineId: String, paneKey: String)
}
