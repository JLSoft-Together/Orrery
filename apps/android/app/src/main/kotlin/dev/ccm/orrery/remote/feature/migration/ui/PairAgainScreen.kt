package dev.ccm.orrery.remote.feature.migration.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.LinkOff
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.OrreryPage
import dev.ccm.orrery.remote.core.kit.OrreryRow
import dev.ccm.orrery.remote.core.theme.Orrery

const val PAIR_AGAIN_TAG = "pair_again"

@Composable
fun PairAgainScreen(viewModel: PairAgainViewModel, onPairAgain: () -> Unit, onLater: () -> Unit) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    PairAgainContent(state, onPairAgain = { viewModel.pairAgain(onPairAgain) }, onLater = onLater)
}

@Composable
fun PairAgainContent(state: PairAgainState, onPairAgain: () -> Unit, onLater: () -> Unit) {
    val colors = Orrery.colors
    OrreryPage(title = stringResource(R.string.migration_repair_title)) {
        Text(text = stringResource(R.string.migration_repair_body), color = colors.inkMuted, fontSize = 15.sp)
        CauseBanner(state.cause)
        Text(
            text = stringResource(R.string.migration_repair_machines),
            color = colors.ink,
            fontSize = 15.sp,
            fontWeight = FontWeight.SemiBold,
            modifier = Modifier.padding(top = Orrery.shape.gap),
        )
        val machines = state.machines
        when {
            machines == null -> repeat(2) {
                Box(Modifier.fillMaxWidth().height(Orrery.shape.touch).background(colors.raised, RoundedCornerShape(Orrery.shape.card)))
            }
            machines.isEmpty() -> OrreryRow(title = stringResource(R.string.migration_repair_no_machines), detail = null)
            else -> machines.forEach { OrreryRow(title = it, detail = stringResource(R.string.migration_repair_machine_detail)) }
        }
        Button(
            onClick = onPairAgain,
            enabled = !state.busy,
            colors = ButtonDefaults.buttonColors(containerColor = colors.accent, contentColor = colors.onAccent),
            modifier = Modifier.fillMaxWidth().height(Orrery.shape.touch).testTag(PAIR_AGAIN_TAG),
        ) {
            if (state.busy) {
                CircularProgressIndicator(modifier = Modifier.size(20.dp), strokeWidth = 2.dp, color = colors.onAccent)
            } else {
                Text(stringResource(R.string.migration_repair_action))
            }
        }
        TextButton(onClick = onLater, modifier = Modifier.fillMaxWidth().height(Orrery.shape.touch)) {
            Text(stringResource(R.string.migration_repair_later), color = colors.inkMuted)
        }
    }
}

@Composable
private fun CauseBanner(cause: RepairCause) {
    val colors = Orrery.colors
    val shape = RoundedCornerShape(Orrery.shape.card)
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .background(colors.surface, shape)
            .border(Orrery.shape.hairline, colors.error, shape)
            .padding(horizontal = Orrery.shape.pad, vertical = Orrery.shape.gap),
        horizontalArrangement = Arrangement.spacedBy(Orrery.shape.gap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Icon(Icons.Outlined.LinkOff, contentDescription = null, tint = colors.error, modifier = Modifier.size(20.dp))
        Text(text = stringResource(causeText(cause)), color = colors.ink, fontSize = 14.sp)
    }
}

private fun causeText(cause: RepairCause): Int = when (cause) {
    RepairCause.KeyMissing -> R.string.migration_repair_reason_key_missing
    RepairCause.Unsupported -> R.string.migration_repair_reason_unsupported
    RepairCause.Missing -> R.string.migration_repair_reason_missing
    RepairCause.Unreadable -> R.string.migration_repair_reason_unreadable
}
