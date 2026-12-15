package dev.ccm.orrery.remote

import android.content.Intent
import android.os.Bundle
import androidx.activity.ComponentActivity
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
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.core.theme.ProvideTextScale
import dev.ccm.orrery.remote.feature.settings.api.Appearance
import dev.ccm.orrery.remote.feature.pairing.api.PairIntents

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)
        val graph = (application as App).graph
        if (savedInstanceState == null) takePair(intent)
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
                        AppNav(graph)
                    }
                }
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
