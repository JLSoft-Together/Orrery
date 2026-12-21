package dev.ccm.orrery.remote.core.kit

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.getBoundsInRoot
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.unit.dp
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h640dp-xxhdpi")
class NavBarInsetsTest {
    @get:Rule
    val rule = createComposeRule()

    private fun list(insets: WindowInsets) {
        rule.setContent {
            LazyColumn(
                Modifier.fillMaxSize().testTag("list"),
                contentPadding = navBarContentPadding(bottom = 8.dp, insets = insets),
            ) {
                items(20) { index -> Box(Modifier.fillMaxWidth().height(60.dp).testTag("row-$index")) }
            }
        }
    }

    @Test
    fun lastRowClearsTheNavigationBar() {
        list(WindowInsets(bottom = 48.dp))
        rule.onNodeWithTag("list").performScrollToIndex(19)
        val rootBottom = rule.onRoot().getBoundsInRoot().bottom
        val rowBottom = rule.onNodeWithTag("row-19").getBoundsInRoot().bottom
        assertTrue(rowBottom <= rootBottom - 56.dp)
    }

    @Test
    fun noInsetKeepsOnlyTheBasePadding() {
        list(WindowInsets(0, 0, 0, 0))
        rule.onNodeWithTag("list").performScrollToIndex(19)
        val rootBottom = rule.onRoot().getBoundsInRoot().bottom
        val rowBottom = rule.onNodeWithTag("row-19").getBoundsInRoot().bottom
        assertEquals(rootBottom - 8.dp, rowBottom)
    }
}
