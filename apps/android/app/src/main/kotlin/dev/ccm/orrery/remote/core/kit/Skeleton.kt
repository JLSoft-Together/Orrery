package dev.ccm.orrery.remote.core.kit

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

private val LineFractions = floatArrayOf(0.92f, 0.7f, 0.84f, 0.46f, 0.78f, 0.6f)

@Composable
fun SkeletonLines(
    modifier: Modifier = Modifier,
    count: Int = 9,
    lineHeight: Dp = 12.dp,
    gap: Dp = 12.dp,
    padding: PaddingValues = PaddingValues(16.dp),
) {
    ShimmerHost(modifier) {
        BoxWithConstraints(Modifier.fillMaxWidth().padding(padding)) {
            val w = maxWidth
            val rows = if (constraints.hasBoundedHeight) {
                ((maxHeight - 32.dp) / (lineHeight + gap)).toInt().coerceIn(1, count)
            } else {
                count
            }
            Column {
                for (i in 0 until rows) {
                    SkeletonBlock(width = w * LineFractions[i % LineFractions.size], height = lineHeight, radius = lineHeight / 3)
                    Spacer(Modifier.height(gap))
                }
            }
        }
    }
}

@Composable
fun SkeletonRows(
    modifier: Modifier = Modifier,
    count: Int = 5,
    rowHeight: Dp = 72.dp,
    padding: PaddingValues = PaddingValues(16.dp),
) {
    ShimmerHost(modifier) {
        BoxWithConstraints(Modifier.fillMaxWidth().padding(padding)) {
            val w = maxWidth
            val rows = if (constraints.hasBoundedHeight) {
                ((maxHeight - 32.dp) / (rowHeight + 12.dp)).toInt().coerceIn(1, count)
            } else {
                count
            }
            Column {
                for (i in 0 until rows) {
                    SkeletonBlock(modifier = Modifier.fillMaxWidth(), height = rowHeight, radius = 14.dp)
                    Spacer(Modifier.height(12.dp))
                }
            }
        }
    }
}
