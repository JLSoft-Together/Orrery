package dev.ccm.orrery.remote.feature.workspace.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ShimmerHost
import dev.ccm.orrery.remote.core.kit.SkeletonBlock

@Composable
fun WorkspaceSkeleton(grid: Boolean, modifier: Modifier = Modifier) {
    val label = stringResource(R.string.workspace_loading)
    ShimmerHost(modifier.fillMaxSize().testTag("workspace-skeleton").semantics { contentDescription = label }) {
        Column(Modifier.fillMaxSize()) {
            Row(Modifier.height(48.dp).padding(horizontal = 20.dp), horizontalArrangement = Arrangement.spacedBy(16.dp)) {
                SkeletonBlock(Modifier.padding(vertical = 14.dp), width = 84.dp, height = 20.dp)
                SkeletonBlock(Modifier.padding(vertical = 14.dp), width = 64.dp, height = 20.dp)
                SkeletonBlock(Modifier.padding(vertical = 14.dp), width = 72.dp, height = 20.dp)
            }
            Row(Modifier.padding(horizontal = 16.dp, vertical = 8.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                SkeletonBlock(width = 96.dp, height = 40.dp, radius = 20.dp)
                SkeletonBlock(width = 96.dp, height = 40.dp, radius = 20.dp)
                SkeletonBlock(width = 96.dp, height = 40.dp, radius = 20.dp)
            }
            if (grid) {
                Column(Modifier.padding(horizontal = 16.dp, vertical = 4.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    repeat(3) {
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                            SkeletonBlock(Modifier.weight(1f), height = GridCardHeight, radius = 10.dp)
                            SkeletonBlock(Modifier.weight(1f), height = GridCardHeight, radius = 10.dp)
                        }
                    }
                }
            } else {
                SkeletonBlock(Modifier.fillMaxWidth().padding(start = 16.dp, top = 8.dp, end = 16.dp), height = SINGLE_CARD_HEIGHT, radius = 10.dp)
            }
        }
    }
}

val SINGLE_CARD_HEIGHT = 292.dp
