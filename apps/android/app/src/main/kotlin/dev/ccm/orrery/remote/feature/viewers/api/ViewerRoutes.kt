package dev.ccm.orrery.remote.feature.viewers.api

import androidx.navigation3.runtime.NavKey
import dev.ccm.orrery.remote.feature.viewers.domain.joinPath
import kotlinx.serialization.Serializable

@Serializable
data class ExplorerRoute(val machineId: String, val root: String) : NavKey

@Serializable
data class FileRoute(val machineId: String, val root: String, val path: String, val line: Int? = null) : NavKey

@Serializable
data class ViewerMenuRoute(val machineId: String, val root: String) : NavKey

fun relativeFileRoute(machineId: String, root: String, relativePath: String): FileRoute =
    FileRoute(machineId, root, joinPath(root, relativePath))
