package dev.ccm.orrery.remote.feature.workspace.di

import android.content.Context
import androidx.datastore.core.handlers.ReplaceFileCorruptionHandler
import androidx.datastore.preferences.core.PreferenceDataStoreFactory
import androidx.datastore.preferences.core.emptyPreferences
import androidx.datastore.preferences.preferencesDataStoreFile
import dev.ccm.orrery.remote.core.prefs.ViewPrefsRepository
import dev.ccm.orrery.remote.feature.workspace.data.DataStoreWorkspacePrefs
import dev.ccm.orrery.remote.feature.workspace.data.RemoteWorkspaceSource
import dev.ccm.orrery.remote.feature.workspace.data.WorkspaceSource
import dev.ccm.orrery.remote.remote.host.RemoteHost
import dev.ccm.orrery.remote.remote.machines.MachineRepository
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.SupervisorJob

class WorkspaceModule(
    host: RemoteHost,
    machines: MachineRepository,
    viewPrefs: ViewPrefsRepository,
    context: Context,
    io: CoroutineDispatcher,
) {
    private val store = PreferenceDataStoreFactory.create(
        corruptionHandler = ReplaceFileCorruptionHandler { emptyPreferences() },
        scope = CoroutineScope(io + SupervisorJob()),
    ) { context.applicationContext.preferencesDataStoreFile(DataStoreWorkspacePrefs.FILE) }

    val source: WorkspaceSource = RemoteWorkspaceSource(host, machines, DataStoreWorkspacePrefs(store), viewPrefs)
}
