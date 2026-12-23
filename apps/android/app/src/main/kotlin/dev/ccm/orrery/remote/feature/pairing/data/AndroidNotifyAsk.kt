package dev.ccm.orrery.remote.feature.pairing.data

import android.Manifest
import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import androidx.core.content.ContextCompat
import androidx.core.content.edit
import dev.ccm.orrery.remote.feature.pairing.domain.NotifyAsk
import dev.ccm.orrery.remote.feature.pairing.domain.shouldAskNotify
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

class AndroidNotifyAsk(private val context: Context) : NotifyAsk {
    private val prefs by lazy { context.getSharedPreferences(PREFS, Context.MODE_PRIVATE) }

    override suspend fun needed(): Boolean = withContext(Dispatchers.IO) {
        val granted = Build.VERSION.SDK_INT < 33 ||
            ContextCompat.checkSelfPermission(context, Manifest.permission.POST_NOTIFICATIONS) == PackageManager.PERMISSION_GRANTED
        shouldAskNotify(Build.VERSION.SDK_INT, granted, prefs.getBoolean(KEY, false))
    }

    override fun markAsked() {
        prefs.edit { putBoolean(KEY, true) }
    }

    private companion object {
        const val PREFS = "orrery_pair_v1"
        const val KEY = "notify.asked.v1"
    }
}
