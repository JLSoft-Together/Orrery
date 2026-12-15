package dev.ccm.orrery.remote

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import dev.ccm.orrery.remote.core.nav.AppNav
import dev.ccm.orrery.remote.core.theme.OrreryTheme

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)
        val graph = (application as App).graph
        setContent {
            OrreryTheme {
                AppNav(graph)
            }
        }
    }
}
