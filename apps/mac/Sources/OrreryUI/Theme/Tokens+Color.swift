import SwiftUI
import OrreryBridge

extension TokensDto {
    public var canvasColor: Color { RGBA(rgba8: canvas).color }
    public var bgAColor: Color { RGBA(rgba8: bgA).color }
    public var bgBColor: Color { RGBA(rgba8: bgB).color }
    public var bgCColor: Color { RGBA(rgba8: bgC).color }
    public var sideColor: Color { RGBA(rgba8: side).color }
    public var surfaceColor: Color { RGBA(rgba8: surface).color }
    public var raisedColor: Color { RGBA(rgba8: raised).color }
    public var controlColor: Color { RGBA(rgba8: control).color }
    public var materialColor: Color { RGBA(rgba8: material).color }
    public var materialPopColor: Color { RGBA(rgba8: materialPop).color }
    public var glassEdgeColor: Color { RGBA(rgba8: glassEdge).color }
    public var inkColor: Color { RGBA(rgba8: ink).color }
    public var inkMutedColor: Color { RGBA(rgba8: inkMuted).color }
    public var inkFaintColor: Color { RGBA(rgba8: inkFaint).color }
    public var inkDisabledColor: Color { RGBA(rgba8: inkDisabled).color }
    public var lineColor: Color { RGBA(rgba8: line).color }
    public var lineStrongColor: Color { RGBA(rgba8: lineStrong).color }
    public var hoverColor: Color { RGBA(rgba8: hover).color }
    public var fillColor: Color { RGBA(rgba8: fill).color }
    public var fillStrongColor: Color { RGBA(rgba8: fillStrong).color }
    public var accentColor: Color { RGBA(rgba8: accent).color }
    public var accentInkColor: Color { RGBA(rgba8: accentInk).color }
    public var accentHiColor: Color { RGBA(rgba8: accentHi).color }
    public var onAccentColor: Color { RGBA(rgba8: onAccent).color }
    public var accentSoftColor: Color { RGBA(rgba8: accentSoft).color }
    public var focusColor: Color { RGBA(rgba8: focus).color }
    public var selectionColor: Color { RGBA(rgba8: selection).color }
    public var lineAccentColor: Color { RGBA(rgba8: lineAccent).color }
    public var workingColor: Color { RGBA(rgba8: working).color }
    public var waitingColor: Color { RGBA(rgba8: waiting).color }
    public var idleColor: Color { RGBA(rgba8: idle).color }
    public var doneColor: Color { RGBA(rgba8: done).color }
    public var errorColor: Color { RGBA(rgba8: error).color }
    public var staleColor: Color { RGBA(rgba8: stale).color }
    public var workingSoftColor: Color { RGBA(rgba8: workingSoft).color }
    public var waitingSoftColor: Color { RGBA(rgba8: waitingSoft).color }
    public var errorSoftColor: Color { RGBA(rgba8: errorSoft).color }
    public var doneSoftColor: Color { RGBA(rgba8: doneSoft).color }
    public var warningColor: Color { RGBA(rgba8: warning).color }
    public var warningSoftColor: Color { RGBA(rgba8: warningSoft).color }
    public var favoriteColor: Color { RGBA(rgba8: favorite).color }
    public var peerColor: Color { RGBA(rgba8: peer).color }
    public var peerSoftColor: Color { RGBA(rgba8: peerSoft).color }
    public var diffAddColor: Color { RGBA(rgba8: diffAdd).color }
    public var diffDelColor: Color { RGBA(rgba8: diffDel).color }
    public var diffModColor: Color { RGBA(rgba8: diffMod).color }
    public var diffAddSoftColor: Color { RGBA(rgba8: diffAddSoft).color }
    public var diffDelSoftColor: Color { RGBA(rgba8: diffDelSoft).color }
    public var diffModSoftColor: Color { RGBA(rgba8: diffModSoft).color }
    public var diffAddWellColor: Color { RGBA(rgba8: diffAddWell).color }
    public var diffDelWellColor: Color { RGBA(rgba8: diffDelWell).color }
    public var diffModWellColor: Color { RGBA(rgba8: diffModWell).color }
    public var agentClaudeColor: Color { RGBA(rgba8: agentClaude).color }
    public var agentClaudeInkColor: Color { RGBA(rgba8: agentClaudeInk).color }
    public var agentCodexColor: Color { RGBA(rgba8: agentCodex).color }
    public var agentShellMarkColor: Color { RGBA(rgba8: agentShellMark).color }
    public var agentDeepseekColor: Color { RGBA(rgba8: agentDeepseek).color }
    public var agentBrowserColor: Color { RGBA(rgba8: agentBrowser).color }
    public var agentFileColor: Color { RGBA(rgba8: agentFile).color }
    public var wellColor: Color { RGBA(rgba8: well).color }
    public var wellClearColor: Color { RGBA(rgba8: wellClear).color }
    public var wellInkColor: Color { RGBA(rgba8: wellInk).color }
    public var wellDimColor: Color { RGBA(rgba8: wellDim).color }
    public var wellSelectionColor: Color { RGBA(rgba8: wellSelection).color }
    public var wellLineColor: Color { RGBA(rgba8: wellLine).color }
    public var ansi0Color: Color { RGBA(rgba8: ansi0).color }
    public var ansi1Color: Color { RGBA(rgba8: ansi1).color }
    public var ansi2Color: Color { RGBA(rgba8: ansi2).color }
    public var ansi3Color: Color { RGBA(rgba8: ansi3).color }
    public var ansi4Color: Color { RGBA(rgba8: ansi4).color }
    public var ansi5Color: Color { RGBA(rgba8: ansi5).color }
    public var ansi6Color: Color { RGBA(rgba8: ansi6).color }
    public var ansi7Color: Color { RGBA(rgba8: ansi7).color }
    public var ansi8Color: Color { RGBA(rgba8: ansi8).color }
    public var ansi9Color: Color { RGBA(rgba8: ansi9).color }
    public var ansi10Color: Color { RGBA(rgba8: ansi10).color }
    public var ansi11Color: Color { RGBA(rgba8: ansi11).color }
    public var ansi12Color: Color { RGBA(rgba8: ansi12).color }
    public var ansi13Color: Color { RGBA(rgba8: ansi13).color }
    public var ansi14Color: Color { RGBA(rgba8: ansi14).color }
    public var ansi15Color: Color { RGBA(rgba8: ansi15).color }
    public var synKeywordColor: Color { RGBA(rgba8: synKeyword).color }
    public var synStringColor: Color { RGBA(rgba8: synString).color }
    public var synNumberColor: Color { RGBA(rgba8: synNumber).color }
    public var synCommentColor: Color { RGBA(rgba8: synComment).color }
    public var synTypeColor: Color { RGBA(rgba8: synType).color }
    public var synFuncColor: Color { RGBA(rgba8: synFunc).color }
    public var synVarColor: Color { RGBA(rgba8: synVar).color }
    public var cat1Color: Color { RGBA(rgba8: cat1).color }
    public var cat2Color: Color { RGBA(rgba8: cat2).color }
    public var cat3Color: Color { RGBA(rgba8: cat3).color }
    public var cat4Color: Color { RGBA(rgba8: cat4).color }
    public var cat5Color: Color { RGBA(rgba8: cat5).color }
    public var cat6Color: Color { RGBA(rgba8: cat6).color }
    public var cat7Color: Color { RGBA(rgba8: cat7).color }
    public var cat8Color: Color { RGBA(rgba8: cat8).color }
    public var model1Color: Color { RGBA(rgba8: model1).color }
    public var model2Color: Color { RGBA(rgba8: model2).color }
    public var model3Color: Color { RGBA(rgba8: model3).color }
    public var model4Color: Color { RGBA(rgba8: model4).color }
    public var model5Color: Color { RGBA(rgba8: model5).color }
    public var model6Color: Color { RGBA(rgba8: model6).color }
    public var model7Color: Color { RGBA(rgba8: model7).color }
    public var model8Color: Color { RGBA(rgba8: model8).color }
    public var scrimColor: Color { RGBA(rgba8: scrim).color }
    public var drawerScrimColor: Color { RGBA(rgba8: drawerScrim).color }
    public var gridColor: Color { RGBA(rgba8: grid).color }
    public var flowDotColor: Color { RGBA(rgba8: flowDot).color }
    public var edgeColor: Color { RGBA(rgba8: edge).color }
    public var panelBgColor: Color { RGBA(rgba8: panelBg).color }
    public var chromeLineColor: Color { RGBA(rgba8: chromeLine).color }
    public var chromeFillColor: Color { RGBA(rgba8: chromeFill).color }
    public var tabOnBgColor: Color { RGBA(rgba8: tabOnBg).color }
    public var tabRailColor: Color { RGBA(rgba8: tabRail).color }
    public var paneRingColor: Color { RGBA(rgba8: paneRing).color }
    public var paneHeadTintColor: Color { RGBA(rgba8: paneHeadTint).color }
    public var segTrackColor: Color { RGBA(rgba8: segTrack).color }
    public var segThumbColor: Color { RGBA(rgba8: segThumb).color }
    public var segOnInkColor: Color { RGBA(rgba8: segOnInk).color }

    public func rgba(_ key: String) -> RGBA? {
        switch key {
        case "canvas": RGBA(rgba8: canvas)
        case "bg-a": RGBA(rgba8: bgA)
        case "bg-b": RGBA(rgba8: bgB)
        case "bg-c": RGBA(rgba8: bgC)
        case "side": RGBA(rgba8: side)
        case "surface": RGBA(rgba8: surface)
        case "raised": RGBA(rgba8: raised)
        case "control": RGBA(rgba8: control)
        case "material": RGBA(rgba8: material)
        case "material-pop": RGBA(rgba8: materialPop)
        case "glass-edge": RGBA(rgba8: glassEdge)
        case "ink": RGBA(rgba8: ink)
        case "ink-muted": RGBA(rgba8: inkMuted)
        case "ink-faint": RGBA(rgba8: inkFaint)
        case "ink-disabled": RGBA(rgba8: inkDisabled)
        case "line": RGBA(rgba8: line)
        case "line-strong": RGBA(rgba8: lineStrong)
        case "hover": RGBA(rgba8: hover)
        case "fill": RGBA(rgba8: fill)
        case "fill-strong": RGBA(rgba8: fillStrong)
        case "accent": RGBA(rgba8: accent)
        case "accent-ink": RGBA(rgba8: accentInk)
        case "accent-hi": RGBA(rgba8: accentHi)
        case "on-accent": RGBA(rgba8: onAccent)
        case "accent-soft": RGBA(rgba8: accentSoft)
        case "focus": RGBA(rgba8: focus)
        case "selection": RGBA(rgba8: selection)
        case "line-accent": RGBA(rgba8: lineAccent)
        case "working": RGBA(rgba8: working)
        case "waiting": RGBA(rgba8: waiting)
        case "idle": RGBA(rgba8: idle)
        case "done": RGBA(rgba8: done)
        case "error": RGBA(rgba8: error)
        case "stale": RGBA(rgba8: stale)
        case "working-soft": RGBA(rgba8: workingSoft)
        case "waiting-soft": RGBA(rgba8: waitingSoft)
        case "error-soft": RGBA(rgba8: errorSoft)
        case "done-soft": RGBA(rgba8: doneSoft)
        case "warning": RGBA(rgba8: warning)
        case "warning-soft": RGBA(rgba8: warningSoft)
        case "favorite": RGBA(rgba8: favorite)
        case "peer": RGBA(rgba8: peer)
        case "peer-soft": RGBA(rgba8: peerSoft)
        case "diff-add": RGBA(rgba8: diffAdd)
        case "diff-del": RGBA(rgba8: diffDel)
        case "diff-mod": RGBA(rgba8: diffMod)
        case "diff-add-soft": RGBA(rgba8: diffAddSoft)
        case "diff-del-soft": RGBA(rgba8: diffDelSoft)
        case "diff-mod-soft": RGBA(rgba8: diffModSoft)
        case "diff-add-well": RGBA(rgba8: diffAddWell)
        case "diff-del-well": RGBA(rgba8: diffDelWell)
        case "diff-mod-well": RGBA(rgba8: diffModWell)
        case "agent-claude": RGBA(rgba8: agentClaude)
        case "agent-claude-ink": RGBA(rgba8: agentClaudeInk)
        case "agent-codex": RGBA(rgba8: agentCodex)
        case "agent-shell-mark": RGBA(rgba8: agentShellMark)
        case "agent-deepseek": RGBA(rgba8: agentDeepseek)
        case "agent-browser": RGBA(rgba8: agentBrowser)
        case "agent-file": RGBA(rgba8: agentFile)
        case "well": RGBA(rgba8: well)
        case "well-clear": RGBA(rgba8: wellClear)
        case "well-ink": RGBA(rgba8: wellInk)
        case "well-dim": RGBA(rgba8: wellDim)
        case "well-selection": RGBA(rgba8: wellSelection)
        case "well-line": RGBA(rgba8: wellLine)
        case "ansi-0": RGBA(rgba8: ansi0)
        case "ansi-1": RGBA(rgba8: ansi1)
        case "ansi-2": RGBA(rgba8: ansi2)
        case "ansi-3": RGBA(rgba8: ansi3)
        case "ansi-4": RGBA(rgba8: ansi4)
        case "ansi-5": RGBA(rgba8: ansi5)
        case "ansi-6": RGBA(rgba8: ansi6)
        case "ansi-7": RGBA(rgba8: ansi7)
        case "ansi-8": RGBA(rgba8: ansi8)
        case "ansi-9": RGBA(rgba8: ansi9)
        case "ansi-10": RGBA(rgba8: ansi10)
        case "ansi-11": RGBA(rgba8: ansi11)
        case "ansi-12": RGBA(rgba8: ansi12)
        case "ansi-13": RGBA(rgba8: ansi13)
        case "ansi-14": RGBA(rgba8: ansi14)
        case "ansi-15": RGBA(rgba8: ansi15)
        case "syn-keyword": RGBA(rgba8: synKeyword)
        case "syn-string": RGBA(rgba8: synString)
        case "syn-number": RGBA(rgba8: synNumber)
        case "syn-comment": RGBA(rgba8: synComment)
        case "syn-type": RGBA(rgba8: synType)
        case "syn-func": RGBA(rgba8: synFunc)
        case "syn-var": RGBA(rgba8: synVar)
        case "cat-1": RGBA(rgba8: cat1)
        case "cat-2": RGBA(rgba8: cat2)
        case "cat-3": RGBA(rgba8: cat3)
        case "cat-4": RGBA(rgba8: cat4)
        case "cat-5": RGBA(rgba8: cat5)
        case "cat-6": RGBA(rgba8: cat6)
        case "cat-7": RGBA(rgba8: cat7)
        case "cat-8": RGBA(rgba8: cat8)
        case "model-1": RGBA(rgba8: model1)
        case "model-2": RGBA(rgba8: model2)
        case "model-3": RGBA(rgba8: model3)
        case "model-4": RGBA(rgba8: model4)
        case "model-5": RGBA(rgba8: model5)
        case "model-6": RGBA(rgba8: model6)
        case "model-7": RGBA(rgba8: model7)
        case "model-8": RGBA(rgba8: model8)
        case "scrim": RGBA(rgba8: scrim)
        case "drawer-scrim": RGBA(rgba8: drawerScrim)
        case "grid": RGBA(rgba8: grid)
        case "flow-dot": RGBA(rgba8: flowDot)
        case "edge": RGBA(rgba8: edge)
        case "panel-bg": RGBA(rgba8: panelBg)
        case "chrome-line": RGBA(rgba8: chromeLine)
        case "chrome-fill": RGBA(rgba8: chromeFill)
        case "tab-on-bg": RGBA(rgba8: tabOnBg)
        case "tab-rail": RGBA(rgba8: tabRail)
        case "pane-ring": RGBA(rgba8: paneRing)
        case "pane-head-tint": RGBA(rgba8: paneHeadTint)
        case "seg-track": RGBA(rgba8: segTrack)
        case "seg-thumb": RGBA(rgba8: segThumb)
        case "seg-on-ink": RGBA(rgba8: segOnInk)
        default: nil
        }
    }
}
