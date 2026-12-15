package dev.ccm.orrery.remote.feature.home.api

import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus
import kotlinx.coroutines.flow.Flow

data class SwitchRow(val id: String, val label: String, val link: LinkState, val waiting: Int, val current: Boolean) {
    val status: LinkStatus
        get() = link.status
}

interface MachineSwitcher {
    fun rows(current: String): Flow<List<SwitchRow>>

    suspend fun switchTo(id: String)
}
