package dev.ccm.orrery.remote.feature.testdev.di

import dev.ccm.orrery.remote.feature.testdev.api.ActionAuth
import dev.ccm.orrery.remote.feature.testdev.data.RemoteTestDevSource
import dev.ccm.orrery.remote.feature.testdev.data.TestDevSource
import dev.ccm.orrery.remote.remote.host.RemoteHost

class TestDevModule(host: RemoteHost, val auth: ActionAuth = ActionAuth { true }) {
    val source: TestDevSource = RemoteTestDevSource(host)
}
