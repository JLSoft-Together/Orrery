package dev.ccm.orrery.remote.feature.home.ui

import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.OrreryPage
import dev.ccm.orrery.remote.core.kit.OrreryRow

@Composable
fun HomeScreen(protoVersion: Int?, onTerminalSpike: () -> Unit, onMigrationSpike: () -> Unit) {
    OrreryPage(title = stringResource(R.string.app_name)) {
        val ffi = if (protoVersion != null) stringResource(R.string.home_ffi_ok, protoVersion) else stringResource(R.string.home_ffi_missing)
        OrreryRow(title = stringResource(R.string.home_ffi_title), detail = ffi)
        OrreryRow(title = stringResource(R.string.home_terminal_spike), detail = stringResource(R.string.home_terminal_spike_detail), onClick = onTerminalSpike)
        OrreryRow(title = stringResource(R.string.home_migration_spike), detail = stringResource(R.string.home_migration_spike_detail), onClick = onMigrationSpike)
    }
}
