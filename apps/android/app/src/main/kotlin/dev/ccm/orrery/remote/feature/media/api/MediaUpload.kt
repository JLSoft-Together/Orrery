package dev.ccm.orrery.remote.feature.media.api

import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.remote.store.MachineView

sealed interface UploadOutcome {
    data class Done(val path: String) : UploadOutcome

    data class Failed(val message: UiText) : UploadOutcome
}

interface MediaUpload {
    fun supports(view: MachineView): Boolean

    suspend fun upload(machineId: String, root: String, bytes: ByteArray): UploadOutcome
}
