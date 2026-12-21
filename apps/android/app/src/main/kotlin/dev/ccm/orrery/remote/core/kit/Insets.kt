package dev.ccm.orrery.remote.core.kit

import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.runtime.Composable
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

@Composable
fun navBarContentPadding(
    start: Dp = 0.dp,
    top: Dp = 0.dp,
    end: Dp = 0.dp,
    bottom: Dp = 0.dp,
    insets: WindowInsets = WindowInsets.navigationBars,
): PaddingValues {
    return PaddingValues(start = start, top = top, end = end, bottom = bottom + insets.asPaddingValues().calculateBottomPadding())
}

@Composable
fun navBarContentPadding(all: Dp, insets: WindowInsets = WindowInsets.navigationBars): PaddingValues =
    navBarContentPadding(all, all, all, all, insets)
