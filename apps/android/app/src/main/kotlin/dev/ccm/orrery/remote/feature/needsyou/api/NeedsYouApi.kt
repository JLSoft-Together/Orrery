package dev.ccm.orrery.remote.feature.needsyou.api

import androidx.navigation3.runtime.NavKey
import kotlinx.serialization.Serializable

@Serializable
data object NeedsYouRoute : NavKey

interface NeedsYouEntry {
    fun setBadge(count: Int)

    fun start()
}
