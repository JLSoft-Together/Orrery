package dev.ccm.orrery.remote.feature.viewers.domain

enum class ViewerTool(val cap: String? = null) {
    Explorer,
    Changes,
    Log,
    Checklist("checklist"),
    Run,
    TestDev("qadev"),
}

fun viewerTools(hasCap: (String) -> Boolean, routed: Set<ViewerTool>): List<ViewerTool> =
    ViewerTool.entries.filter { it in routed && (it.cap == null || hasCap(it.cap)) }
