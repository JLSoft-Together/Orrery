package dev.ccm.orrery.remote.feature.workspace.di

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.EmptyState
import dev.ccm.orrery.remote.core.kit.OrreryTopBar

@Composable
fun ComingSoon(title: String, onBack: (() -> Unit)?, modifier: Modifier = Modifier) {
    Column(modifier.fillMaxSize()) {
        if (onBack != null) OrreryTopBar(title = title, onBack = onBack, backDescription = stringResource(R.string.back))
        EmptyState(title = title, body = stringResource(R.string.workspace_soon_body))
    }
}
