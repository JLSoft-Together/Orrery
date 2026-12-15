package dev.ccm.orrery.remote.feature.viewers.ui

import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.viewers.domain.ViewerFailure
import org.junit.Assert.assertEquals
import org.junit.Test

class ViewerTextTest {
    @Test
    fun viewerCodesMapToViewerStrings() {
        assertEquals(UiText.Res(R.string.v_err_conflict), viewerErrorText(ViewerFailure("conflict", fromData = true)))
        assertEquals(UiText.Res(R.string.v_err_not_repo), viewerErrorText(ViewerFailure("no-git", fromData = true)))
        assertEquals(UiText.Res(R.string.v_err_check_off), viewerErrorText(ViewerFailure("unavailable", fromData = true)))
    }

    @Test
    fun baseCodesUseCommonStrings() {
        assertEquals(UiText.Res(R.string.err_denied), viewerErrorText(ViewerFailure("denied")))
        assertEquals(UiText.Res(R.string.err_timeout), viewerErrorText(ViewerFailure("timeout")))
        assertEquals(UiText.Res(R.string.err_busy), viewerErrorText(ViewerFailure("busy", fromData = true)))
    }

    @Test
    fun unknownDataCodeIsFailedButUnknownCommandCodeIsInternal() {
        assertEquals(UiText.Res(R.string.v_err_failed), viewerErrorText(ViewerFailure("weird", fromData = true)))
        assertEquals(UiText.Res(R.string.err_internal), viewerErrorText(ViewerFailure("weird")))
    }

    @Test
    fun roleDeniedWins() {
        assertEquals(UiText.Res(R.string.err_role_denied), viewerErrorText(ViewerFailure("denied", "role")))
    }

    @Test
    fun detailIsAppended() {
        assertEquals(
            UiText.Res(R.string.v_err_detail, listOf(UiText.Res(R.string.v_err_hook), "lint failed")),
            viewerErrorText(ViewerFailure("hook", "lint failed", fromData = true)),
        )
    }

    @Test
    fun nonViewerThrowableIsInternal() {
        assertEquals(UiText.Res(R.string.err_internal), viewerErrorText(IllegalStateException("x")))
    }
}
