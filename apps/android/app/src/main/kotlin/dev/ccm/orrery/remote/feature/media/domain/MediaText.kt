package dev.ccm.orrery.remote.feature.media.domain

import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.remote.command.errorMessage
import dev.ccm.orrery.remote.remote.role.isRoleDenied

fun mediaErrorText(error: MediaError): UiText = UiText.Res(
    when (error) {
        MediaError.CameraDenied -> R.string.media_camera_denied
        MediaError.Unsupported -> R.string.media_err_unsupported
        MediaError.TooLarge -> R.string.media_err_too_large
        MediaError.Busy -> R.string.media_err_busy
        MediaError.Offline -> R.string.media_err_offline
        MediaError.Denied -> R.string.media_err_denied
        MediaError.Role -> R.string.err_role_denied
        MediaError.Interrupted -> R.string.media_err_interrupted
        MediaError.Failed -> R.string.media_err_failed
    },
)

fun dictationFailText(fail: DictationFail): UiText = UiText.Res(
    when (fail) {
        DictationFail.Denied -> R.string.media_mic_denied
        DictationFail.Unavailable -> R.string.media_mic_unavailable
        DictationFail.OnlineRefused -> R.string.media_mic_refused
        DictationFail.Failed -> R.string.media_mic_unavailable
    },
)

fun deskFailureText(error: DeskFailure): UiText = errorMessage(error.code, isRoleDenied(error.detail))
