package dev.ccm.orrery.remote.feature.machinestate.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onRoot
import com.github.takahirom.roborazzi.captureRoboImage
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.core.kit.OrreryTopBar
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.machinestate.domain.parseMachineState
import dev.ccm.orrery.remote.feature.pipeline.PIPELINE_READY
import dev.ccm.orrery.remote.feature.pipeline.jsonOf
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

private const val NOW = 1_765_800_000_000L + 12 * 60_000L

private val STATE = parseMachineState(
    jsonOf(
        """{"at":1765800000,"panes":4,"projects":[
        {"name":"Orrery","branch":"master","ahead":2,"behind":1,"handoff":{"name":"HANDOFF-2026-12-15-1000.md","at":1765800000000},"pipeline":3,"agents":["p1"]},
        {"name":"mobile-rewrite","branch":"wp/mc-e2","ahead":0,"behind":0,"agents":[]}]}""",
    ),
)!!

private fun statesUi(full: Boolean = true) = MachineStatesUi(
    cards = listOf(
        MachineCardUi("m1", "Fake Desktop", PIPELINE_READY, full, CardBody.Loaded(STATE)),
        MachineCardUi("m2", "Studio Mac", LinkState(LinkStatus.Offline), true, CardBody.Error(UiText.Res(R.string.err_offline))),
        MachineCardUi("m3", "Windows PC", PIPELINE_READY, true, CardBody.Loading),
    ),
)

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h900dp-xxhdpi")
class MachineStateShotsPhoneTest {
    @get:Rule
    val rule = createComposeRule()

    @Test
    fun statesLight() = shoot(rule, "states_light_en", false)
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w1000dp-h700dp-xxhdpi")
class MachineStateShotsTabletTest {
    @get:Rule
    val rule = createComposeRule()

    @Test
    fun statesTabletLight() = shoot(rule, "states_tablet_light_en", false)
}

private fun shoot(rule: androidx.compose.ui.test.junit4.ComposeContentTestRule, name: String, dark: Boolean) {
    rule.mainClock.autoAdvance = false
    rule.setContent {
        OrreryTheme(darkTheme = dark) {
            Column(Modifier.fillMaxSize().background(Orrery.colors.canvas)) {
                OrreryTopBar(title = stringResource(R.string.ms_title), onBack = {}, backDescription = "")
                MachineStatesBody(statesUi(), NOW, StateActions({}, { _, _ -> }, {}), {}, Modifier.weight(1f))
            }
        }
    }
    rule.mainClock.advanceTimeBy(500)
    rule.onRoot().captureRoboImage("src/test/screenshots/machinestate_$name.png")
}
