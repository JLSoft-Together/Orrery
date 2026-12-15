package dev.ccm.orrery.remote.feature.migration.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.res.stringResource
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.OrreryPage
import dev.ccm.orrery.remote.core.kit.OrreryRow

@Composable
fun MigrationSpikeScreen(viewModel: MigrationSpikeViewModel) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    OrreryPage(title = stringResource(R.string.home_migration_spike)) {
        when (val s = state) {
            MigrationUiState.Loading -> OrreryRow(title = stringResource(R.string.migration_loading), detail = null)
            is MigrationUiState.Ready -> {
                val r = s.report
                OrreryRow(title = stringResource(R.string.migration_verdict), detail = r.verdict.name)
                OrreryRow(title = stringResource(R.string.migration_store), detail = "${r.storeState}, ${r.decrypted} / ${r.decrypted + r.failedKeys.size}, ${r.tookMs} ms")
                OrreryRow(title = stringResource(R.string.migration_identity), detail = "static=${r.staticKeyValid} pub=${r.publicKeyPrefix ?: "-"} device=${r.deviceIdPresent}")
                OrreryRow(title = stringResource(R.string.migration_machines), detail = "${r.liveMachines} / ${r.machines}, token ${r.machinesWithToken}")
                OrreryRow(title = stringResource(R.string.migration_keys), detail = r.secureKeys.joinToString(", ").ifEmpty { "-" }, onClick = viewModel::refresh)
            }
        }
    }
}
