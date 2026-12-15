package dev.ccm.orrery.remote.feature.chat.data

import dev.ccm.orrery.remote.remote.command.MachineCommands
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.store.MachineView
import kotlinx.coroutines.flow.Flow
import kotlinx.serialization.json.JsonObject

data class ChatFeed(val machineName: String, val link: LinkState, val view: MachineView)

interface ChatSource {
    fun feed(machineId: String): Flow<ChatFeed>

    fun commands(machineId: String): MachineCommands

    fun events(machineId: String): Flow<JsonObject>

    fun retry(machineId: String)
}
