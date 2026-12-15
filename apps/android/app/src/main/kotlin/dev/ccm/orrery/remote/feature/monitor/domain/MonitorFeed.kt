package dev.ccm.orrery.remote.feature.monitor.domain

import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.flow.flowOn
import kotlinx.serialization.json.JsonObject

data class ParsedMonitor(val projects: List<MonitorProject>, val input: MonitorInput)

class MonitorFeed(private val source: MonitorSource, private val dispatcher: CoroutineDispatcher) {
    val parsed: Flow<ParsedMonitor> = flow {
        var lastSnapshot: JsonObject? = null
        var lastProjects: List<MonitorProject>? = null
        source.input.collect { input ->
            val cached = lastProjects
            val projects = if (cached != null && input.snapshot === lastSnapshot) cached else parseMonitor(input.snapshot)
            lastSnapshot = input.snapshot
            lastProjects = projects
            emit(ParsedMonitor(projects, input))
        }
    }.flowOn(dispatcher)
}
