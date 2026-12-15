package dev.ccm.orrery.remote.core.kit

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp
import dev.ccm.orrery.remote.core.theme.Orrery

@Composable
fun OrreryPage(title: String, content: @Composable ColumnScope.() -> Unit) {
    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(Orrery.colors.canvas)
            .safeDrawingPadding()
            .verticalScroll(rememberScrollState())
            .padding(Orrery.shape.pad),
        verticalArrangement = Arrangement.spacedBy(Orrery.shape.gap),
    ) {
        Text(text = title, color = Orrery.colors.ink, fontSize = 22.sp, fontWeight = FontWeight.SemiBold)
        content()
    }
}
