package dev.ccm.orrery.remote.feature.monitor.ui

import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.HelpOutline
import androidx.compose.material.icons.automirrored.rounded.Login
import androidx.compose.material.icons.automirrored.rounded.OpenInNew
import androidx.compose.material.icons.outlined.Cancel
import androidx.compose.material.icons.outlined.ErrorOutline
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.HourglassTop
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.ChipTone
import dev.ccm.orrery.remote.core.kit.OrreryBottomSheet
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryChip
import dev.ccm.orrery.remote.core.kit.ShimmerHost
import dev.ccm.orrery.remote.core.kit.SkeletonBlock
import dev.ccm.orrery.remote.core.kit.quietSize
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.monitor.domain.AdoptPhase
import dev.ccm.orrery.remote.feature.monitor.domain.AdoptPlan
import dev.ccm.orrery.remote.feature.monitor.domain.AdoptReason
import dev.ccm.orrery.remote.feature.monitor.domain.AdoptStage
import dev.ccm.orrery.remote.feature.monitor.domain.AdoptState
import dev.ccm.orrery.remote.feature.monitor.domain.adoptReasonOf

@StringRes
fun adoptPlanTitle(plan: AdoptPlan): Int = when (plan) {
    AdoptPlan.Idle -> R.string.adopt_title_idle
    AdoptPlan.Busy -> R.string.adopt_title_busy
    AdoptPlan.Asking -> R.string.adopt_title_asking
    AdoptPlan.Gone -> R.string.adopt_title_gone
}

@StringRes
fun adoptPlanBody(plan: AdoptPlan, fresh: Boolean = false): Int = when (plan) {
    AdoptPlan.Idle -> if (fresh) R.string.adopt_body_idle_fresh else R.string.adopt_body_idle
    AdoptPlan.Busy -> R.string.adopt_body_busy
    AdoptPlan.Asking -> R.string.adopt_body_asking
    AdoptPlan.Gone -> if (fresh) R.string.adopt_body_gone_fresh else R.string.adopt_body_gone
}

@StringRes
fun adoptPlanConfirm(plan: AdoptPlan): Int = when (plan) {
    AdoptPlan.Idle -> R.string.adopt_confirm_idle
    AdoptPlan.Busy -> R.string.adopt_confirm_busy
    AdoptPlan.Asking -> R.string.adopt_confirm_asking
    AdoptPlan.Gone -> R.string.adopt_confirm_gone
}

@StringRes
fun adoptStageText(stage: AdoptStage): Int = when (stage) {
    AdoptStage.Waiting -> R.string.adopt_stage_waiting
    AdoptStage.Asking -> R.string.adopt_stage_asking
    AdoptStage.Stopping -> R.string.adopt_stage_stopping
    AdoptStage.Open -> R.string.adopt_stage_open
    AdoptStage.Failed, AdoptStage.Unknown -> R.string.adopt_stage_failed
    AdoptStage.Canceled -> R.string.adopt_stage_canceled
}

@StringRes
fun adoptReasonText(code: String?): Int = when (adoptReasonOf(code)) {
    AdoptReason.InPane -> R.string.adopt_err_in_pane
    AdoptReason.Changed -> R.string.adopt_err_changed
    AdoptReason.NoResume -> R.string.adopt_err_no_resume
    AdoptReason.Self -> R.string.adopt_err_self
    AdoptReason.Unavailable -> R.string.adopt_err_unavailable
    AdoptReason.NewTurn -> R.string.adopt_err_new_turn
    AdoptReason.Timeout -> R.string.adopt_err_timeout
    AdoptReason.Stuck -> R.string.adopt_err_stuck
    AdoptReason.Stopping -> R.string.adopt_err_stopping
    AdoptReason.Denied -> R.string.err_role_denied
    AdoptReason.Offline -> R.string.err_offline
    AdoptReason.Internal -> R.string.err_internal
}

@Composable
fun ExternalTag(modifier: Modifier = Modifier) {
    OrreryChip(
        tone = ChipTone.Info,
        label = stringResource(R.string.adopt_tag),
        icon = Icons.AutoMirrored.Rounded.OpenInNew,
        dense = true,
        modifier = modifier.testTag("adopt-tag"),
    )
}

@Composable
fun AdoptButton(terminalId: String, onClick: () -> Unit, modifier: Modifier = Modifier) {
    OrreryButton(
        label = stringResource(R.string.adopt_button),
        onClick = onClick,
        icon = Icons.AutoMirrored.Rounded.Login,
        kind = ButtonKind.Secondary,
        modifier = modifier.testTag("adopt-btn-$terminalId"),
    )
}

@Composable
fun AdoptSheetHost(state: AdoptState?, actions: AdoptActions) {
    if (state == null) return
    OrreryBottomSheet(onDismiss = actions.onClose) {
        AdoptSheetBody(state, actions)
    }
}

private data class AdoptLook(val icon: ImageVector, val tone: Color, @StringRes val head: Int, @StringRes val body: Int?)

@Composable
private fun lookOf(state: AdoptState): AdoptLook {
    val c = Orrery.colors
    val plan = state.offer?.plan ?: AdoptPlan.Idle
    val stage = state.flow?.stage ?: AdoptStage.Waiting
    return when (state.phase) {
        AdoptPhase.Starting -> AdoptLook(Icons.AutoMirrored.Rounded.Login, c.inkMuted, R.string.adopt_button, null)
        AdoptPhase.Ask, AdoptPhase.Confirming -> if (plan == AdoptPlan.Asking) {
            AdoptLook(Icons.AutoMirrored.Rounded.HelpOutline, c.waiting, adoptPlanTitle(plan), adoptPlanBody(plan))
        } else {
            AdoptLook(Icons.AutoMirrored.Rounded.Login, c.accentInk, adoptPlanTitle(plan), adoptPlanBody(plan, state.offer?.fresh == true))
        }
        AdoptPhase.Waiting -> if (stage == AdoptStage.Asking) {
            AdoptLook(Icons.AutoMirrored.Rounded.HelpOutline, c.waiting, adoptStageText(stage), R.string.adopt_body_asking)
        } else {
            AdoptLook(Icons.Rounded.HourglassTop, c.working, adoptStageText(stage), R.string.adopt_waiting_hint)
        }
        AdoptPhase.Opened -> AdoptLook(Icons.Rounded.CheckCircle, c.done, R.string.adopt_stage_open, R.string.adopt_opened_hint)
        AdoptPhase.Failed -> AdoptLook(Icons.Outlined.ErrorOutline, c.error, R.string.adopt_stage_failed, adoptReasonText(state.error))
        AdoptPhase.Canceled -> AdoptLook(Icons.Outlined.Cancel, c.inkMuted, R.string.adopt_stage_canceled, null)
    }
}

@Composable
fun AdoptSheetBody(state: AdoptState, actions: AdoptActions) {
    val c = Orrery.colors
    val space = Orrery.spacing
    val look = lookOf(state)
    Column(
        modifier = Modifier.fillMaxWidth().padding(horizontal = space.xl, vertical = space.sm).quietSize().testTag("adopt-sheet"),
        verticalArrangement = Arrangement.spacedBy(space.sm),
    ) {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(space.md)) {
            Icon(look.icon, contentDescription = null, tint = look.tone, modifier = Modifier.size(24.dp))
            Text(stringResource(look.head), style = Orrery.type.title, color = c.ink, modifier = Modifier.weight(1f).testTag("adopt-head"))
        }
        Text(state.shownTitle, style = Orrery.type.body, color = c.inkMuted, maxLines = 1, overflow = TextOverflow.Ellipsis)
        if (state.phase == AdoptPhase.Starting) {
            ShimmerHost(Modifier.fillMaxWidth().testTag("adopt-loading")) {
                Column(verticalArrangement = Arrangement.spacedBy(space.sm)) {
                    SkeletonBlock(Modifier.fillMaxWidth(), height = 14.dp, radius = 6.dp)
                    SkeletonBlock(Modifier.fillMaxWidth(0.7f), height = 14.dp, radius = 6.dp)
                }
            }
        } else if (look.body != null) {
            Text(stringResource(look.body), style = Orrery.type.body, color = c.ink, modifier = Modifier.testTag("adopt-body"))
        }
        val note = state.error
        if (state.phase == AdoptPhase.Waiting && note != null) {
            Text(stringResource(adoptReasonText(note)), style = Orrery.type.caption, color = c.error, modifier = Modifier.testTag("adopt-note"))
        }
        AdoptSheetActions(state, actions, Modifier.padding(top = space.sm))
    }
}

@Composable
private fun AdoptSheetActions(state: AdoptState, actions: AdoptActions, modifier: Modifier) {
    val space = Orrery.spacing
    Row(modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(space.md, Alignment.End)) {
        when (state.phase) {
            AdoptPhase.Starting, AdoptPhase.Ask, AdoptPhase.Confirming -> {
                val plan = state.offer?.plan ?: AdoptPlan.Idle
                OrreryButton(
                    label = stringResource(R.string.adopt_cancel),
                    onClick = if (state.phase == AdoptPhase.Confirming) null else actions.onClose,
                    kind = ButtonKind.Ghost,
                    expand = false,
                    modifier = Modifier.testTag("adopt-cancel"),
                )
                OrreryButton(
                    label = stringResource(adoptPlanConfirm(plan)),
                    onClick = if (state.phase == AdoptPhase.Ask) actions.onConfirm else null,
                    loading = state.phase == AdoptPhase.Confirming,
                    expand = false,
                    modifier = Modifier.testTag("adopt-confirm"),
                )
            }
            AdoptPhase.Waiting -> {
                OrreryButton(
                    label = stringResource(R.string.adopt_hide),
                    onClick = actions.onClose,
                    kind = ButtonKind.Ghost,
                    expand = false,
                    modifier = Modifier.testTag("adopt-close"),
                )
                OrreryButton(
                    label = stringResource(R.string.adopt_cancel),
                    onClick = actions.onCancel,
                    kind = ButtonKind.Secondary,
                    expand = false,
                    modifier = Modifier.testTag("adopt-stop-wait"),
                )
            }
            AdoptPhase.Opened, AdoptPhase.Failed, AdoptPhase.Canceled -> OrreryButton(
                label = stringResource(R.string.adopt_close),
                onClick = actions.onClose,
                kind = ButtonKind.Ghost,
                expand = false,
                modifier = Modifier.testTag("adopt-close"),
            )
        }
    }
}
