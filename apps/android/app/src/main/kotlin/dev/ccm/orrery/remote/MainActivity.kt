package dev.ccm.orrery.remote

import android.content.Intent
import android.os.Bundle
import androidx.fragment.app.FragmentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.core.nav.AppNav
import dev.ccm.orrery.remote.core.perf.JankTracker
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.core.theme.ProvideTextScale
import dev.ccm.orrery.remote.feature.settings.api.Appearance
import dev.ccm.orrery.remote.feature.pairing.api.PairIntents
import dev.ccm.orrery.remote.feature.share.data.ShareIntentReader
import dev.ccm.orrery.remote.feature.push.data.EXTRA_PUSH_ACTION
import dev.ccm.orrery.remote.feature.push.data.EXTRA_PUSH_PAYLOAD
import dev.ccm.orrery.remote.feature.push.data.PUSH_TAP_ACTION

class MainActivity : FragmentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)
        val graph = (application as App).graph
        graph.lock.attach(this)
        graph.push.attach(this)
        JankTracker.attach(this)
        if (savedInstanceState == null) {
            takePair(intent)
            takeLink(intent)
            takePush(intent)
            takeShare(intent)
        }
        setContent {
            val look by graph.settings.appearance.collectAsStateWithLifecycle(initialValue = Appearance())
            LaunchedEffect(look.language) { graph.settings.applyLanguage(look.language) }
            OrreryTheme(choice = look.theme) {
                ProvideTextScale(look.textScale) {
                    Box(
                        Modifier
                            .fillMaxSize()
                            .background(Orrery.colors.canvas)
                            .windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Horizontal)),
                    ) {
                        graph.lock.Gate {
                            AppNav(graph)
                            val shut by graph.lock.shut.collectAsStateWithLifecycle()
                            if (!shut) graph.push.PausePromptHost()
                            graph.apkInstall.Host(shut)
                        }
                    }
                }
            }
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        takePair(intent)
        takeLink(intent)
        takePush(intent)
        takeShare(intent)
    }

    private fun takeShare(intent: Intent?) {
        if (intent == null || !ShareIntentReader.isShare(intent)) return
        (application as App).graph.lock.lockIfExpired()
        val shared = Intent(intent)
        intent.action = Intent.ACTION_MAIN
        intent.removeExtra(Intent.EXTRA_STREAM)
        intent.removeExtra(Intent.EXTRA_TEXT)
        val inbox = (application as App).graph.share.inbox
        val resolver = contentResolver
        Thread { inbox.offer(ShareIntentReader.read(resolver, shared)) }.start()
    }

    override fun onResume() {
        super.onResume()
        JankTracker.resume()
        (application as App).graph.push.onResume()
    }

    override fun onPause() {
        JankTracker.pause()
        super.onPause()
    }

    private fun takePush(intent: Intent?) {
        val extras = intent?.extras
        if (extras != null && extras.containsKey("google.message_id")) {
            val data = extras.keySet().filter { !it.startsWith("google.") && !it.startsWith("gcm.") && it != "from" && it != "collapse_key" }
                .mapNotNull { k -> extras.getString(k)?.let { k to it } }.toMap()
            extras.keySet().toList().forEach { intent.removeExtra(it) }
            (application as App).graph.push.offerData(data)
            return
        }
        if (intent?.action == "android.service.quicksettings.action.QS_TILE_PREFERENCES") {
            (application as App).graph.push.requestPause()
            intent.action = Intent.ACTION_MAIN
            return
        }
        if (intent?.action != PUSH_TAP_ACTION) return
        (application as App).graph.push.offerTap(intent.getStringExtra(EXTRA_PUSH_PAYLOAD), intent.getStringExtra(EXTRA_PUSH_ACTION))
        intent.action = Intent.ACTION_MAIN
    }

    private fun takePair(intent: Intent?) {
        val graph = (application as App).graph
        PairIntents.take(this, intent)?.let {
            graph.lock.lockIfExpired()
            graph.pairing.links.offer(it)
        }
    }

    private fun takeLink(intent: Intent?) {
        if (intent == null || intent.action != Intent.ACTION_VIEW) return
        val raw = intent.data?.toString() ?: return
        intent.data = null
        (application as App).graph.deepLink.inbox.offerRaw(raw)
    }
}
