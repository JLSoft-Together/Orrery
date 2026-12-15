package dev.ccm.orrery.remote.feature.push.data

import android.Manifest
import android.os.Build
import androidx.activity.ComponentActivity
import androidx.activity.result.ActivityResultLauncher
import androidx.activity.result.contract.ActivityResultContracts
import androidx.lifecycle.DefaultLifecycleObserver
import androidx.lifecycle.LifecycleOwner
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

class NotificationPermission {
    private var launcher: ActivityResultLauncher<String>? = null
    private var waiting: CompletableDeferred<Boolean>? = null

    fun attach(activity: ComponentActivity) {
        val registered = activity.registerForActivityResult(ActivityResultContracts.RequestPermission()) { ok ->
            waiting?.complete(ok)
            waiting = null
        }
        launcher = registered
        activity.lifecycle.addObserver(object : DefaultLifecycleObserver {
            override fun onDestroy(owner: LifecycleOwner) {
                if (launcher === registered) launcher = null
                waiting?.complete(false)
                waiting = null
            }
        })
    }

    suspend fun ask(): Boolean = withContext(Dispatchers.Main) {
        if (Build.VERSION.SDK_INT < 33) return@withContext true
        val l = launcher ?: return@withContext false
        val wait = waiting ?: CompletableDeferred<Boolean>().also {
            waiting = it
            l.launch(Manifest.permission.POST_NOTIFICATIONS)
        }
        wait.await()
    }
}
