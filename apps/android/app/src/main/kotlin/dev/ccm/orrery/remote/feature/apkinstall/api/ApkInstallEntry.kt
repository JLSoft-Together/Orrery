package dev.ccm.orrery.remote.feature.apkinstall.api

import androidx.compose.runtime.Composable

interface ApkInstallEntry {
    fun offer(raw: String?, machine: String?, auto: Boolean): Boolean

    @Composable
    fun Host(shut: Boolean)
}
