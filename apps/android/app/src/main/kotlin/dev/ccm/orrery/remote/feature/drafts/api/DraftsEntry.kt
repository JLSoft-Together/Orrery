package dev.ccm.orrery.remote.feature.drafts.api

interface DraftsEntry {
    suspend fun restore(machineId: String, paneKey: String): String?

    fun update(machineId: String, paneKey: String, text: String)

    fun flush(machineId: String, paneKey: String)

    fun hold(machineId: String, paneKey: String)

    fun delivered(machineId: String, paneKey: String)

    fun failed(machineId: String, paneKey: String)
}
