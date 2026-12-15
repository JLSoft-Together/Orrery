package dev.ccm.orrery.remote.core.kit

import androidx.compose.material3.SnackbarDuration
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.SnackbarResult
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.resolve
import dev.ccm.orrery.remote.remote.command.ToastMessage
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.collectLatest

@Composable
fun ToastEffect(toasts: Flow<ToastMessage>, host: SnackbarHostState) {
    val resources = LocalContext.current.resources
    val retryLabel = stringResource(R.string.retry)
    LaunchedEffect(toasts) {
        toasts.collectLatest { toast ->
            host.currentSnackbarData?.dismiss()
            val result = host.showSnackbar(
                message = toast.text.resolve(resources),
                actionLabel = if (toast.retry != null) retryLabel else null,
                duration = if (toast.retry != null) SnackbarDuration.Long else SnackbarDuration.Short,
            )
            if (result == SnackbarResult.ActionPerformed) toast.retry?.invoke()
        }
    }
}
