package dev.ccm.orrery.remote.feature.settings.data

import dev.ccm.orrery.remote.core.prefs.AppPrefs
import dev.ccm.orrery.remote.core.prefs.ViewPrefsRepository
import dev.ccm.orrery.remote.feature.settings.domain.DesktopLook
import dev.ccm.orrery.remote.feature.settings.domain.LookPrefs
import dev.ccm.orrery.remote.feature.settings.domain.PairedRow
import dev.ccm.orrery.remote.feature.settings.domain.SettingsSource
import dev.ccm.orrery.remote.remote.host.RemoteHost
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.machines.MachineRepository
import dev.ccm.orrery.remote.remote.store.MachineView
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.flatMapLatest
import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.flow.map
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

@OptIn(ExperimentalCoroutinesApi::class)
class RemoteSettingsSource(
    private val host: RemoteHost,
    private val repository: MachineRepository,
    private val viewPrefs: ViewPrefsRepository,
    private val appPrefs: AppPrefs,
) : SettingsSource {
    override val look: Flow<LookPrefs> = combine(viewPrefs.prefs, appPrefs.textScale) { v, scale ->
        LookPrefs(theme = v.theme, language = v.language, followDesktop = v.followDesktop, textScale = scale)
    }.distinctUntilChanged()

    override val desktop: Flow<DesktopLook> = combine(host.live, host.all) { live, bundles ->
        live.firstOrNull()?.let { bundles[it] }
    }.flatMapLatest { bundle ->
        bundle?.store?.view?.map { lookOf(it.hello) } ?: flowOf(DesktopLook())
    }.distinctUntilChanged()

    override fun machines(current: String): Flow<List<PairedRow>> =
        combine(repository.flow, host.all) { list, bundles -> list to bundles }.flatMapLatest { (list, bundles) ->
            if (list.isEmpty()) {
                flowOf(emptyList())
            } else {
                val parts = list.map { machine ->
                    val bundle = bundles[machine.id]
                    if (bundle == null) {
                        flowOf(PairedRow(machine.id, machine.displayName, LinkState(), null, machine.revoked, machine.id == current))
                    } else {
                        combine(bundle.connection.states, bundle.store.view.map { it.role.takeIf { _ -> it.hello != null } }.distinctUntilChanged()) { link, role ->
                            PairedRow(machine.id, machine.displayName, link, role, machine.revoked, machine.id == current)
                        }
                    }
                }
                combine(parts) { it.toList() }
            }
        }.distinctUntilChanged()

    override fun setTheme(value: String) = viewPrefs.setTheme(value)

    override fun setLanguage(value: String) = viewPrefs.setLanguage(value)

    override fun setFollowDesktop(value: Boolean) = viewPrefs.setFollowDesktop(value)

    override suspend fun setTextScale(value: Float) = appPrefs.setTextScale(value)

    override suspend fun forget(id: String) = host.forget(id)

    private fun lookOf(hello: JsonObject?): DesktopLook {
        val mode = ((hello?.get("theme") as? JsonObject)?.get("mode") as? JsonPrimitive)?.takeIf { it.isString }?.content
        val locale = (hello?.get("locale") as? JsonPrimitive)?.takeIf { it.isString }?.content
        return DesktopLook(mode, locale)
    }
}
