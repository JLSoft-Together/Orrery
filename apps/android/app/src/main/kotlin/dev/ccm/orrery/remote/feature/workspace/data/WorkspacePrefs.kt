package dev.ccm.orrery.remote.feature.workspace.data

import androidx.datastore.core.DataStore
import androidx.datastore.preferences.core.Preferences
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.emptyPreferences
import androidx.datastore.preferences.core.stringPreferencesKey
import java.io.IOException
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.catch
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map

interface WorkspacePrefs {
    fun lastTab(machineId: String): Flow<String?>

    suspend fun setLastTab(machineId: String, tabKey: String)
}

class DataStoreWorkspacePrefs(private val store: DataStore<Preferences>) : WorkspacePrefs {
    private val data: Flow<Preferences> = store.data.catch { if (it is IOException) emit(emptyPreferences()) else throw it }

    override fun lastTab(machineId: String): Flow<String?> =
        data.map { it[stringPreferencesKey(TAB_PREFIX + machineId)] }.distinctUntilChanged()

    override suspend fun setLastTab(machineId: String, tabKey: String) {
        store.edit { it[stringPreferencesKey(TAB_PREFIX + machineId)] = tabKey }
    }

    companion object {
        const val FILE = "workspace_prefs"
        private const val TAB_PREFIX = "ws.tab."
    }
}
