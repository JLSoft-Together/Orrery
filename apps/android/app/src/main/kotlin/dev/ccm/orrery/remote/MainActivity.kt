package dev.ccm.orrery.remote

import android.content.Intent
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.runtime.getValue
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.core.nav.AppNav
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.core.theme.ThemeChoice
import dev.ccm.orrery.remote.feature.pairing.api.PairIntents

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)
        val graph = (application as App).graph
        if (savedInstanceState == null) takePair(intent)
        setContent {
            val theme by graph.prefs.theme.collectAsStateWithLifecycle(initialValue = ThemeChoice.System)
            OrreryTheme(choice = theme) {
                AppNav(graph)
            }
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        takePair(intent)
    }

    private fun takePair(intent: Intent?) {
        PairIntents.take(this, intent)?.let { (application as App).graph.pairing.links.offer(it) }
    }
}
