package dev.ccm.orrery.remote.feature.media.api

import dev.ccm.orrery.remote.feature.media.domain.insertPath

fun insertMediaPath(text: String, path: String): String = insertPath(text, path)
