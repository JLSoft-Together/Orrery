package dev.ccm.orrery.remote.feature.migration.data

import android.content.Context
import android.content.SharedPreferences
import dev.ccm.orrery.remote.feature.migration.domain.Tombstone
import dev.ccm.orrery.remote.feature.migration.domain.TombstoneStore

class PrefsTombstoneStore(private val context: Context) : TombstoneStore {
    private val prefs: SharedPreferences by lazy { context.getSharedPreferences(FILE, Context.MODE_PRIVATE) }

    override fun read(): Tombstone? {
        if (!prefs.contains(AT)) return null
        return Tombstone(
            state = prefs.getString(STATE, null),
            atMillis = prefs.getLong(AT, 0),
            count = prefs.getInt(COUNT, 0),
            kept = prefs.getInt(KEPT, 0),
            attempts = prefs.getInt(ATTEMPTS, 0),
            repair = prefs.getBoolean(REPAIR, false),
        )
    }

    override fun write(tombstone: Tombstone) {
        val ok = prefs.edit()
            .putString(STATE, tombstone.state)
            .putLong(AT, tombstone.atMillis)
            .putInt(COUNT, tombstone.count)
            .putInt(KEPT, tombstone.kept)
            .putInt(ATTEMPTS, tombstone.attempts)
            .putBoolean(REPAIR, tombstone.repair)
            .commit()
        check(ok) { "tombstone write failed" }
    }

    companion object {
        const val FILE = "orrery_migration_v1"
        private const val STATE = "secure.state"
        private const val AT = "secure.at"
        private const val COUNT = "secure.count"
        private const val KEPT = "secure.kept"
        private const val ATTEMPTS = "secure.attempts"
        private const val REPAIR = "secure.repair"
    }
}
