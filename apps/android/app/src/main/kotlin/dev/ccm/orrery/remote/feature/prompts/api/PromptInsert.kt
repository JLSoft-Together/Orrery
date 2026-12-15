package dev.ccm.orrery.remote.feature.prompts.api

import dev.ccm.orrery.remote.feature.prompts.domain.COMPOSER_LIMIT
import dev.ccm.orrery.remote.feature.prompts.domain.insertAtCursor

data class PromptInsertion(val text: String, val cursor: Int)

fun insertPromptText(text: String, selStart: Int, selEnd: Int, insert: String, limit: Int = COMPOSER_LIMIT): PromptInsertion? =
    insertAtCursor(text, selStart, selEnd, insert, limit)?.let { PromptInsertion(it.text, it.cursor) }
