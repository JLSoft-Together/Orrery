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

@Serializable
data class ChangesRoute(val machineId: String, val root: String) : NavKey

@Serializable
data class DiffRoute(
    val machineId: String,
    val root: String,
    val path: String,
    val type: String = "git.diff",
    val extra: Map<String, String> = emptyMap(),
) : NavKey

@Serializable
data class DiffPagerRoute(val machineId: String, val root: String, val paths: List<String>, val initial: Int) : NavKey

@Serializable
data class RunRoute(val machineId: String, val root: String) : NavKey

@Serializable
data class RunLogRoute(val machineId: String, val sessionId: String, val title: String, val cwd: String) : NavKey

@Serializable
data class LogRoute(val machineId: String, val root: String) : NavKey

@Serializable
data class BranchesRoute(val machineId: String, val root: String) : NavKey

@Serializable
data class CommitRoute(val machineId: String, val root: String, val hash: String) : NavKey
