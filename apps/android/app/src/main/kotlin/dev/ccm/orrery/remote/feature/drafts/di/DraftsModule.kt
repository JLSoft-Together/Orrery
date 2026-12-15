package dev.ccm.orrery.remote.feature.drafts.di

import dev.ccm.orrery.remote.core.db.ChatDraftDao
import dev.ccm.orrery.remote.core.time.AppClock
import dev.ccm.orrery.remote.feature.drafts.api.DraftsEntry
import dev.ccm.orrery.remote.feature.drafts.data.RoomDraftStore
import dev.ccm.orrery.remote.feature.drafts.domain.DraftKeeper
import dev.ccm.orrery.remote.feature.drafts.domain.DraftStore
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch

class DraftsModule(store: DraftStore, scope: CoroutineScope, clock: AppClock) : DraftsEntry {
    constructor(dao: () -> ChatDraftDao, scope: CoroutineScope, clock: AppClock) : this(RoomDraftStore(dao, clock), scope, clock)

    private val keeper = DraftKeeper(store, scope)

    init {
        scope.launch { keeper.prune(clock.nowMillis()) }
    }

    override suspend fun restore(machineId: String, paneKey: String): String? = keeper.restore(machineId, paneKey)

    override fun update(machineId: String, paneKey: String, text: String) = keeper.update(machineId, paneKey, text)

    override fun flush(machineId: String, paneKey: String) = keeper.flush(machineId, paneKey)

    override fun hold(machineId: String, paneKey: String) = keeper.hold(machineId, paneKey)

    override fun delivered(machineId: String, paneKey: String) = keeper.delivered(machineId, paneKey)

    override fun failed(machineId: String, paneKey: String) = keeper.failed(machineId, paneKey)
}
