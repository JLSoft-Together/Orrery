package dev.ccm.orrery.remote.feature.apkinstall.api

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

data class ReleasePackage(val url: String, val size: Long, val sha256: String, val version: String)

interface ApkInstallEntry {
    fun offer(raw: String?, machine: String?, auto: Boolean): Boolean

    @Composable
    fun Host(shut: Boolean)

    @Composable
    fun ReleasePanel(release: ReleasePackage, onStarted: () -> Unit, modifier: Modifier = Modifier)
}
