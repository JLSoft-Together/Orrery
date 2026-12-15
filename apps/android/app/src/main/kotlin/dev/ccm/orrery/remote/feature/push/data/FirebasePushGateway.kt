package dev.ccm.orrery.remote.feature.push.data

import android.Manifest
import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import androidx.core.app.NotificationManagerCompat
import androidx.core.content.ContextCompat
import com.google.android.gms.tasks.Task
import com.google.firebase.FirebaseApp
import com.google.firebase.FirebaseOptions
import com.google.firebase.messaging.FirebaseMessaging
import dev.ccm.orrery.remote.feature.push.domain.PushConfig
import dev.ccm.orrery.remote.feature.push.domain.PushException
import dev.ccm.orrery.remote.feature.push.domain.PushGateway
import dev.ccm.orrery.remote.feature.push.domain.PushPermission
import dev.ccm.orrery.remote.feature.push.domain.PushTokenChange
import kotlin.coroutines.resume
import kotlin.coroutines.resumeWithException
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.suspendCancellableCoroutine

private suspend fun <T> Task<T>.await(): T? = suspendCancellableCoroutine { cont ->
    addOnCompleteListener { task ->
        val e = task.exception
        if (e != null) cont.resumeWithException(PushException(e.javaClass.simpleName)) else cont.resume(task.result)
    }
}

class FirebasePushGateway(
    private val context: Context,
    private val askPermission: suspend () -> Boolean,
) : PushGateway {
    private val refresh = MutableSharedFlow<PushTokenChange>(extraBufferCapacity = 4)

    @Volatile
    private var project: String? = FirebaseBoot.current(context)?.projectId

    override val activeProject: String? get() = project

    override val tokenRefresh: SharedFlow<PushTokenChange> = refresh.asSharedFlow()

    override val sealing: Boolean = true

    fun onNewToken(token: String) {
        project?.let { refresh.tryEmit(PushTokenChange(it, token)) }
    }

    override suspend fun open(config: PushConfig): Boolean {
        if (project == null) {
            try {
                project = FirebaseBoot.init(context, config)
            } catch (e: Exception) {
                throw PushException("init")
            }
        }
        return project == config.projectId
    }

    private fun granted(): Boolean {
        if (Build.VERSION.SDK_INT >= 33 &&
            ContextCompat.checkSelfPermission(context, Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED
        ) {
            return false
        }
        return NotificationManagerCompat.from(context).areNotificationsEnabled()
    }

    override suspend fun permission(): PushPermission = if (granted()) PushPermission.Granted else PushPermission.Denied

    override suspend fun requestPermission(): PushPermission {
        if (granted()) return PushPermission.Granted
        if (Build.VERSION.SDK_INT >= 33) askPermission()
        return permission()
    }

    private fun messaging(): FirebaseMessaging {
        if (project == null) throw PushException("not-open")
        return FirebaseMessaging.getInstance()
    }

    override suspend fun token(): String? = messaging().token.await()

    override suspend fun deleteToken() {
        messaging().deleteToken().await()
    }
}

object FirebaseBoot {
    private const val PREFS = "orrery_push_boot"
    private const val KEY = "config"

    fun current(context: Context): PushConfig? = FirebaseApp.getApps(context).firstOrNull()?.options?.let {
        val project = it.projectId ?: return null
        PushConfig(it.apiKey, it.applicationId, it.gcmSenderId.orEmpty(), project)
    }

    fun init(context: Context, config: PushConfig): String {
        FirebaseApp.getApps(context).firstOrNull()?.let { return it.options.projectId.orEmpty() }
        val options = FirebaseOptions.Builder()
            .setApiKey(config.apiKey)
            .setApplicationId(config.appId)
            .setGcmSenderId(config.senderId)
            .setProjectId(config.projectId)
            .build()
        FirebaseApp.initializeApp(context, options)
        context.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit().putString(KEY, config.toJson().toString()).apply()
        return config.projectId
    }

    fun restore(context: Context) {
        if (FirebaseApp.getApps(context).isNotEmpty()) return
        val raw = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE).getString(KEY, null) ?: return
        val config = try {
            PushConfig.tryParse(kotlinx.serialization.json.Json.parseToJsonElement(raw))
        } catch (e: Exception) {
            null
        } ?: return
        try {
            init(context, config)
        } catch (e: Exception) {
            return
        }
    }
}
