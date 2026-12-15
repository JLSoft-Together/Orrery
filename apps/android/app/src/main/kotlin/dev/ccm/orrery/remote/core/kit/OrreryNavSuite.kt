package dev.ccm.orrery.remote.core.kit

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.Badge
import androidx.compose.material3.BadgedBox
import androidx.compose.material3.Icon
import androidx.compose.material3.NavigationBarItemDefaults
import androidx.compose.material3.NavigationRailItemDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.adaptive.navigationsuite.NavigationSuiteDefaults
import androidx.compose.material3.adaptive.navigationsuite.NavigationSuiteScaffold
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.graphics.vector.ImageVector
import dev.ccm.orrery.remote.core.theme.Orrery

@Immutable
data class NavTab(
    val id: String,
    val icon: ImageVector,
    val selectedIcon: ImageVector,
    val label: String,
    val badge: Int = 0,
    val dot: Boolean = false,
)

@Composable
fun OrreryNavSuite(
    tabs: List<NavTab>,
    selected: Int,
    onSelect: (Int) -> Unit,
    modifier: Modifier = Modifier,
    content: @Composable () -> Unit,
) {
    val colors = Orrery.colors
    val itemColors = NavigationSuiteDefaults.itemColors(
        navigationBarItemColors = NavigationBarItemDefaults.colors(
            selectedIconColor = colors.accentInk,
            selectedTextColor = colors.accentInk,
            indicatorColor = colors.selection,
            unselectedIconColor = colors.inkFaint,
            unselectedTextColor = colors.inkFaint,
        ),
        navigationRailItemColors = NavigationRailItemDefaults.colors(
            selectedIconColor = colors.accentInk,
            selectedTextColor = colors.accentInk,
            indicatorColor = colors.selection,
            unselectedIconColor = colors.inkFaint,
            unselectedTextColor = colors.inkFaint,
        ),
    )
    NavigationSuiteScaffold(
        navigationSuiteItems = {
            tabs.forEachIndexed { index, tab ->
                item(
                    selected = index == selected,
                    onClick = { onSelect(index) },
                    icon = {
                        BadgedBox(
                            badge = {
                                if (tab.badge > 0) {
                                    Badge(containerColor = colors.waiting, contentColor = colors.onAccent) {
                                        Text(if (tab.badge > 99) "99+" else tab.badge.toString(), style = Orrery.type.chip)
                                    }
                                } else if (tab.dot) {
                                    Badge(containerColor = colors.waiting)
                                }
                            },
                        ) {
                            Icon(if (index == selected) tab.selectedIcon else tab.icon, contentDescription = null)
                        }
                    },
                    label = { Text(tab.label, style = Orrery.type.caption, maxLines = 1) },
                    colors = itemColors,
                    modifier = Modifier.testTag("nav-${tab.id}"),
                )
            }
        },
        modifier = modifier,
        containerColor = colors.canvas,
        contentColor = colors.ink,
        navigationSuiteColors = NavigationSuiteDefaults.colors(
            navigationBarContainerColor = colors.surface,
            navigationBarContentColor = colors.ink,
            navigationRailContainerColor = colors.surface,
            navigationRailContentColor = colors.ink,
        ),
    ) {
        Box(Modifier.fillMaxSize()) { content() }
    }
}
