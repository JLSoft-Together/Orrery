package dev.ccm.orrery.remote.feature.settings.ui

import dev.ccm.orrery.remote.feature.settings.domain.DesktopLook
import dev.ccm.orrery.remote.feature.settings.domain.LookPrefs
import dev.ccm.orrery.remote.feature.settings.domain.PairedRow
import dev.ccm.orrery.remote.feature.settings.domain.SettingsSource
import dev.ccm.orrery.remote.remote.link.LinkRoute
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus
import dev.ccm.orrery.remote.remote.role.DeviceRole
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow

class FakeSettingsSource(machines: List<PairedRow> = emptyList()) : SettingsSource {
    val prefs = MutableStateFlow(LookPrefs())
    val rows = MutableStateFlow(machines)
    val calls = mutableListOf<String>()

    override val look: Flow<LookPrefs> = prefs
    override val desktop: Flow<DesktopLook> = MutableStateFlow(DesktopLook())

    override fun machines(current: String): Flow<List<PairedRow>> = rows

    override fun setTheme(value: String) {
        calls += "theme:$value"
        prefs.value = prefs.value.copy(theme = value)
    }

    override fun setLanguage(value: String) {
        calls += "language:$value"
        prefs.value = prefs.value.copy(language = value)
    }

    override fun setFollowDesktop(value: Boolean) {
        calls += "follow:$value"
        prefs.value = prefs.value.copy(followDesktop = value)
    }

    override suspend fun setTextScale(value: Float) {
        calls += "scale:$value"
        prefs.value = prefs.value.copy(textScale = value)
    }

    override suspend fun forget(id: String) {
        calls += "forget:$id"
        rows.value = rows.value.filterNot { it.id == id }
    }
}

val READY = LinkState(LinkStatus.Ready, LinkRoute.Lan)

fun twoMachines() = listOf(
    PairedRow("a", "Studio Mac", READY, DeviceRole.Full, revoked = false, current = true),
    PairedRow("b", "Office PC", LinkState(LinkStatus.Offline), DeviceRole.Chat, revoked = false, current = false),
)
