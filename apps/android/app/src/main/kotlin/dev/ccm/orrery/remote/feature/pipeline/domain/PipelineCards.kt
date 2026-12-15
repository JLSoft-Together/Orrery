package dev.ccm.orrery.remote.feature.pipeline.domain

enum class PipelineColumn { Waiting, Running, Todo, Done }

enum class ReasonKind { Gate, Failed, Stopped, Agent, Partial, Blocked }

enum class CardType { Phase, Wp }

data class PipelineCard(
    val id: String,
    val project: String,
    val type: CardType,
    val label: String,
    val column: PipelineColumn,
    val reason: ReasonKind? = null,
    val reasonNote: String? = null,
    val pane: String? = null,
    val note: String? = null,
    val diff: WpDiff? = null,
    val mergeN: String? = null,
    val mergePane: String? = null,
) {
    val canMerge: Boolean
        get() = mergeN != null && mergePane != null

    val isProblem: Boolean
        get() = reason == ReasonKind.Failed || reason == ReasonKind.Blocked
}

private fun rank(card: PipelineCard): Int = when (card.reason) {
    ReasonKind.Failed -> 0
    ReasonKind.Gate -> 1
    else -> 2
}

fun buildCards(projects: List<PipelineProject>): List<PipelineCard> {
    val cards = ArrayList<PipelineCard>()
    for (project in projects) {
        for (pipeline in project.pipelines) cards += phaseCards(project, pipeline)
        cards += wpCards(project)
    }
    return PipelineColumn.entries.flatMap { column ->
        val inColumn = cards.filter { it.column == column }
        val byRank = if (column == PipelineColumn.Waiting) compareBy<PipelineCard> { rank(it) } else compareBy<PipelineCard> { 0 }
        inColumn.sortedWith(byRank.thenBy { it.project }.thenBy { it.id })
    }
}

private fun phaseCards(project: PipelineProject, pipeline: PipelineInfo): List<PipelineCard> {
    val first = pipeline.phases.firstOrNull { it.state != PhaseState.Done }
    val gated = pipeline.status == "waiting"
    return pipeline.phases.map { phase ->
        val id = "${project.name}#${pipeline.id}#${phase.id}"
        fun card(column: PipelineColumn, reason: ReasonKind? = null, reasonNote: String? = null, withPane: Boolean = false) = PipelineCard(
            id = id,
            project = project.name,
            type = CardType.Phase,
            label = phase.id,
            column = column,
            reason = reason,
            reasonNote = reasonNote,
            note = phase.note,
            pane = if (withPane) project.pane else null,
        )
        val current = phase === first
        when {
            phase.state == PhaseState.Done -> card(PipelineColumn.Done)
            phase.state == PhaseState.Failed -> card(PipelineColumn.Waiting, ReasonKind.Failed, phase.note.orEmpty())
            gated && current -> card(
                PipelineColumn.Waiting,
                ReasonKind.Gate,
                listOf(pipeline.gate, pipeline.gateNote).filter { !it.isNullOrEmpty() }.joinToString(": "),
                withPane = true,
            )
            pipeline.status == "stopped" && current -> card(PipelineColumn.Waiting, ReasonKind.Stopped, withPane = true)
            phase.state == PhaseState.Running -> card(PipelineColumn.Running, withPane = true)
            else -> card(PipelineColumn.Todo)
        }
    }
}

private fun wpCards(project: PipelineProject): List<PipelineCard> = project.wps.map { wp ->
    val diff = wp.diff
    val mergeable = diff != null && diff.mergeable
    fun card(column: PipelineColumn, reason: ReasonKind? = null, merge: Boolean = false) = PipelineCard(
        id = "${project.name}@wp${wp.n}",
        project = project.name,
        type = CardType.Wp,
        label = "WP-${wp.n}",
        column = column,
        reason = reason,
        pane = wp.pane,
        diff = diff,
        mergeN = if (merge) wp.n else null,
        mergePane = if (merge) project.pane ?: wp.pane else null,
    )
    when {
        (diff?.merged ?: false) || wp.report == "DONE" -> card(PipelineColumn.Done, merge = mergeable)
        wp.report == "PARTIAL" || wp.report == "BLOCKED" -> card(
            PipelineColumn.Waiting,
            if (wp.report == "PARTIAL") ReasonKind.Partial else ReasonKind.Blocked,
            merge = mergeable && wp.report == "PARTIAL",
        )
        wp.pane != null && wp.waiting -> card(PipelineColumn.Waiting, ReasonKind.Agent)
        wp.pane != null -> card(PipelineColumn.Running)
        else -> card(PipelineColumn.Todo)
    }
}
