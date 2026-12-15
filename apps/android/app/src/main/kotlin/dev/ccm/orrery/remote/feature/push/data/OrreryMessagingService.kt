package dev.ccm.orrery.remote.feature.push.data

import com.google.firebase.messaging.FirebaseMessagingService
import com.google.firebase.messaging.RemoteMessage
import dev.ccm.orrery.remote.feature.push.api.PushOwner
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeoutOrNull

class OrreryMessagingService : FirebaseMessagingService() {
    private val entry get() = (application as? PushOwner)?.pushEntry

    override fun onMessageReceived(message: RemoteMessage) {
        val push = entry ?: return
        val data = message.data.toMap()
        val shown = message.notification != null
        runBlocking { withTimeoutOrNull(HANDLE_MILLIS) { push.onMessage(data, shown) } }
    }

    override fun onNewToken(token: String) {
        entry?.onNewToken(token)
    }

    companion object {
        const val HANDLE_MILLIS = 9_000L
    }
}
