package dev.ccm.orrery.remote.feature.machinestate.ui

import androidx.compose.runtime.Immutable
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.machinestate.domain.HandoffTarget
import dev.ccm.orrery.remote.feature.machinestate.domain.MachineState
import dev.ccm.orrery.remote.remote.link.LinkState

@Immutable
sealed interface CardBody {
    data object Loading : CardBody

    data class Error(val message: UiText) : CardBody

    data class Loaded(val state: MachineState) : CardBody
}

@Immutable
data class MachineCardUi(
    val id: String,
    val label: String,
    val link: LinkState,
    val full: Boolean,
    val body: CardBody,
    val sending: Set<String> = emptySet(),
)

@Immutable
data class HandoffPick(val machineId: String, val project: String, val targets: List<HandoffTarget>)

@Immutable
data class MachineStatesUi(
    val cards: List<MachineCardUi> = emptyList(),
    val pick: HandoffPick? = null,
    val refreshing: Boolean = false,
)

data class StateActions(
    val onRetry: (String) -> Unit,
    val onHandoff: (String, String) -> Unit,
    val onPipeline: (String) -> Unit,
)
