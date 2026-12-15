package dev.ccm.orrery.remote.feature.migration.data

import android.content.Context
import dev.ccm.orrery.remote.core.log.AppLog
import dev.ccm.orrery.remote.feature.migration.domain.FlutterSecureFormat
import dev.ccm.orrery.remote.feature.migration.domain.LegacyCleaner
import java.security.KeyStore

class FlutterLegacyCleaner(private val context: Context) : LegacyCleaner {
    override fun delete(): Boolean {
        var ok = true
        for (name in PREFS) {
            val gone = runCatching { context.deleteSharedPreferences(name) }.getOrDefault(false)
            if (!gone) {
                ok = false
                AppLog.w(TAG, "legacy prefs not deleted")
            }
        }
        val alias = FlutterSecureFormat.rsaAlias(context.packageName)
        val keyGone = runCatching {
            val store = KeyStore.getInstance(ANDROID_KEYSTORE).apply { load(null) }
            if (store.containsAlias(alias)) store.deleteEntry(alias)
            !store.containsAlias(alias)
        }.getOrDefault(false)
        if (!keyGone) {
            ok = false
            AppLog.w(TAG, "legacy key not deleted")
        }
        return ok
    }

    private companion object {
        const val TAG = "migration"
        const val ANDROID_KEYSTORE = "AndroidKeyStore"
        val PREFS = listOf(
            FlutterSecureFormat.DATA_PREFS,
            FlutterSecureFormat.KEY_PREFS,
            FlutterSecureFormat.CONFIG_PREFS,
            FlutterSecureFormat.LEGACY_CONFIG_PREFS,
        )
    }
}
