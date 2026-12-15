package dev.ccm.orrery.remote.feature.sleep.di

import android.content.Context
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.secret.SecureKv
import dev.ccm.orrery.remote.feature.sleep.api.SleepEntry
import dev.ccm.orrery.remote.feature.sleep.data.AlarmDigestScheduler
import dev.ccm.orrery.remote.feature.sleep.domain.NightSummary
import dev.ccm.orrery.remote.feature.sleep.domain.WaitingCount
import dev.ccm.orrery.remote.feature.sleep.domain.isQuietPush
import dev.ccm.orrery.remote.feature.sleep.engine.DigestScheduler
import dev.ccm.orrery.remote.feature.sleep.engine.DigestTexts
import dev.ccm.orrery.remote.feature.sleep.engine.SleepController
import dev.ccm.orrery.remote.feature.sleep.engine.SleepDigest
import dev.ccm.orrery.remote.feature.sleep.engine.readSleepConfig
import dev.ccm.orrery.remote.feature.sleep.ui.SleepTile
import dev.ccm.orrery.remote.feature.sleep.ui.SleepViewModel

class AndroidDigestTexts(private val context: Context) : DigestTexts {
    override val title: String get() = context.getString(R.string.sleep_digest_title)

    override fun body(summary: NightSummary): String {
        val parts = buildList {
            if (summary.done > 0) add(context.getString(R.string.sleep_part_done, summary.done))
            if (summary.error > 0) add(context.getString(R.string.sleep_part_error, summary.error))
            if (summary.waiting > 0) add(context.getString(R.string.sleep_part_waiting, summary.waiting))
        }
        return context.getString(R.string.sleep_digest_body, parts.joinToString(", "))
    }
}

class SleepModule(
    private val kv: SecureKv,
    context: Context,
    now: () -> Long,
    waiting: suspend (Long) -> Map<String, WaitingCount>,
    scheduler: DigestScheduler = AlarmDigestScheduler(context.applicationContext),
) : SleepEntry {
    private val digest = SleepDigest(kv, scheduler, { AndroidDigestTexts(context.applicationContext) }, waiting, now)
    private val controller = SleepController(kv, digest)

    override suspend fun note(kind: String) = digest.note(kind)

    override suspend fun isQuiet(kind: String, at: Long): Boolean = isQuietPush(readSleepConfig(kv), kind, at)

    override suspend fun sync() = controller.sync()

    @Composable
    override fun Tile() {
        val vm: SleepViewModel = viewModel(factory = viewModelFactory { initializer { SleepViewModel(controller) } })
        val config by vm.config.collectAsStateWithLifecycle()
        SleepTile(config, vm::update)
    }
}
