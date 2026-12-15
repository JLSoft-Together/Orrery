package dev.ccm.orrery.remote.feature.pipeline.di

import dev.ccm.orrery.remote.feature.pipeline.data.PipelineSource
import dev.ccm.orrery.remote.feature.pipeline.data.RemotePipelineSource
import dev.ccm.orrery.remote.remote.command.JsonFetch
import dev.ccm.orrery.remote.remote.host.RemoteHost
import dev.ccm.orrery.remote.remote.machines.MachineRepository

class PipelineModule(host: RemoteHost, machines: MachineRepository, fetch: JsonFetch) {
    val source: PipelineSource = RemotePipelineSource(host, machines, fetch)
}
