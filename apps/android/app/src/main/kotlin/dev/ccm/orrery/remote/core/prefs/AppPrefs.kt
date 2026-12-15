package dev.ccm.orrery.remote.core.prefs

import androidx.datastore.core.DataStore
import androidx.datastore.preferences.core.Preferences
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.emptyPreferences
import androidx.datastore.preferences.core.floatPreferencesKey
import androidx.datastore.preferences.core.stringPreferencesKey
import dev.ccm.orrery.remote.core.theme.ThemeChoice
import java.io.IOException
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.catch
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map

class AppPrefs(private val store: DataStore<Preferences>) {
    private val data: Flow<Preferences> = store.data.catch { if (it is IOException) emit(emptyPreferences()) else throw it }

    val theme: Flow<ThemeChoice> = data.map { parseTheme(it[THEME]) }.distinctUntilChanged()

    val textScale: Flow<Float> = data.map { clampTextScale(it[TEXT_SCALE] ?: DEFAULT_TEXT_SCALE) }.distinctUntilChanged()

    fun extraKeys(kind: String): Flow<String?> = data.map { it[stringPreferencesKey("term.keys.$kind")] }.distinctUntilChanged()

    suspend fun setExtraKeys(kind: String, csv: String?) {
        store.edit { if (csv == null) it.remove(stringPreferencesKey("term.keys.$kind")) else it[stringPreferencesKey("term.keys.$kind")] = csv }
    }

    fun quickPins(machineId: String): Flow<String?> = data.map { it[stringPreferencesKey("quick.pins.$machineId")] }.distinctUntilChanged()

    suspend fun setQuickPins(machineId: String, joined: String?) {
        val key = stringPreferencesKey("quick.pins.$machineId")
        store.edit { if (joined == null) it.remove(key) else it[key] = joined }
    }

    suspend fun setTheme(choice: ThemeChoice) {
        store.edit { it[THEME] = choice.name.lowercase() }
    }

    suspend fun setTextScale(scale: Float) {
        store.edit { it[TEXT_SCALE] = clampTextScale(scale) }
    }

    companion object {
        const val FILE = "app_prefs"
        const val DEFAULT_TEXT_SCALE = 1f
        const val MIN_TEXT_SCALE = 0.85f
        const val MAX_TEXT_SCALE = 1.4f
        private val THEME = stringPreferencesKey("ui.theme")
        private val TEXT_SCALE = floatPreferencesKey("ui.text_scale")

        fun parseTheme(raw: String?): ThemeChoice = when (raw) {
            "light" -> ThemeChoice.Light
            "dark" -> ThemeChoice.Dark
            else -> ThemeChoice.System
        }

        fun clampTextScale(scale: Float): Float =
            if (scale.isNaN()) DEFAULT_TEXT_SCALE else scale.coerceIn(MIN_TEXT_SCALE, MAX_TEXT_SCALE)
    }
}
