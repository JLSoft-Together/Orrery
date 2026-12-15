package dev.ccm.orrery.remote.core.kit

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import dev.ccm.orrery.remote.core.theme.Orrery

data class Choice(val key: String, val label: String)

@Composable
fun ChoiceSheet(
    title: String,
    choices: List<Choice>,
    selected: String,
    onPick: (String) -> Unit,
    onDismiss: () -> Unit,
) {
    OrreryBottomSheet(onDismiss = onDismiss) {
        Column(
            modifier = Modifier.padding(horizontal = Orrery.shape.pad, vertical = Orrery.spacing.sm),
            verticalArrangement = Arrangement.spacedBy(Orrery.shape.gap),
        ) {
            Text(title, style = Orrery.type.title, modifier = Modifier.padding(bottom = Orrery.spacing.xs))
            for (choice in choices) {
                ListRow(
                    title = choice.label,
                    selected = choice.key == selected,
                    onClick = { onPick(choice.key) },
                    trailing = if (choice.key == selected) {
                        { Icon(Icons.Rounded.Check, contentDescription = null, tint = Orrery.colors.accentInk) }
                    } else {
                        null
                    },
                    modifier = Modifier.testTag("pick-${choice.key}"),
                )
            }
        }
    }
}
