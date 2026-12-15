package dev.ccm.orrery.remote.feature.testdev.api

import androidx.navigation3.runtime.NavKey
import kotlinx.serialization.Serializable

@Serializable
data class TestDevRoute(val machineId: String) : NavKey

fun interface ActionAuth {
    suspend fun authorize(): Boolean
}
