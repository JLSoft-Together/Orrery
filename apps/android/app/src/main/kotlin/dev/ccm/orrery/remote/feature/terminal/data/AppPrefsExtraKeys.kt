package dev.ccm.orrery.remote.feature.terminal.data

import dev.ccm.orrery.remote.core.prefs.AppPrefs
import dev.ccm.orrery.remote.feature.terminal.domain.ExtraKey
import dev.ccm.orrery.remote.feature.terminal.domain.ExtraKeysConfig
import dev.ccm.orrery.remote.feature.terminal.domain.ExtraKeysStore
import dev.ccm.orrery.remote.feature.terminal.domain.PaneKeyKind
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.launch

class AppPrefsExtraKeys(private val prefs: AppPrefs, private val scope: CoroutineScope) : ExtraKeysStore {
    override fun observe(kind: PaneKeyKind): Flow<List<String>?> = prefs.extraKeys(kind.id).map { ExtraKeysConfig.decode(it) }

    override fun write(kind: PaneKeyKind, keys: List<ExtraKey>?) {
        scope.launch { prefs.setExtraKeys(kind.id, keys?.let { ExtraKeysConfig.encode(it) }) }
    }
}
