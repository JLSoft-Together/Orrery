import CoreGraphics

extension Dim {
    public enum Button {
        public static let radius: CGFloat = 8
        public static let gap: CGFloat = 8
        public static let icon: CGFloat = 16
        public static let text: CGFloat = 14
        public static let textSmall: CGFloat = 12
        public static let lg: CGFloat = 36
        public static let lgPadX: CGFloat = 16
        public static let md: CGFloat = 32
        public static let mdPadX: CGFloat = 12
        public static let sm: CGFloat = 28
        public static let smPadX: CGFloat = 10
        public static let xs: CGFloat = 24
        public static let xsPadX: CGFloat = 8
        public static let primaryHover: Double = 0.9
        public static let secondaryHover: Double = 0.8
        public static let dangerDark: Double = 0.6
        public static let disabled: Double = 0.5
        public static let ring: CGFloat = 3
        public static let ringAlpha: Double = 0.5
    }

    public enum Field {
        public static let height: CGFloat = 36
        public static let heightSmall: CGFloat = 28
        public static let padX: CGFloat = 12
        public static let text: CGFloat = 14
        public static let textSmall: CGFloat = 12
        public static let radius: CGFloat = 8
        public static let line: CGFloat = 1
        public static let fillDark: Double = 0.3
        public static let areaMin: CGFloat = 64
        public static let selectLg: CGFloat = 36
        public static let selectMd: CGFloat = 32
        public static let selectSm: CGFloat = 28
        public static let selectRowPadY: CGFloat = 6
    }

    public enum Toggle {
        public static let width: CGFloat = 36
        public static let height: CGFloat = 20
        public static let knob: CGFloat = 14
        public static let widthSmall: CGFloat = 24
        public static let heightSmall: CGFloat = 14
        public static let knobSmall: CGFloat = 10
        public static let off: Double = 0.3
        public static let check: CGFloat = 16
        public static let checkRadius: CGFloat = 4
        public static let radio: CGFloat = 16
        public static let sliderKnob: CGFloat = 16
    }

    public enum Segmented {
        public static let height: CGFloat = 28
        public static let pad: CGFloat = 2
        public static let cell: CGFloat = 24
        public static let radius: CGFloat = 10
    }

    public enum Badge {
        public static let padX: CGFloat = 8
        public static let padY: CGFloat = 2
        public static let text: CGFloat = 12
        public static let textSmall: CGFloat = 11
    }

    public enum Keycap {
        public static let height: CGFloat = 20
        public static let minWidth: CGFloat = 24
        public static let padX: CGFloat = 6
        public static let text: CGFloat = 12
        public static let radius: CGFloat = 4
        public static let textSmall: CGFloat = 11
        public static let padXSmall: CGFloat = 4
    }

    public enum Menu {
        public static let radius: CGFloat = 12
        public static let pad: CGFloat = 6
        public static let minWidth: CGFloat = 176
        public static let gap: CGFloat = 4
        public static let row: CGFloat = 26
        public static let rowText: CGFloat = 13
        public static let rowLine: CGFloat = 16
        public static let rowPadX: CGFloat = 10
        public static let rowRadius: CGFloat = 8
        public static let icon: CGFloat = 15
        public static let iconStroke: CGFloat = 1.5
        public static let disabled: Double = 0.4
        public static let labelText: CGFloat = 11
        public static let ruleInset: CGFloat = 6
    }

    public enum Dialog {
        public static let radius: CGFloat = 10
        public static let pad: CGFloat = 20
        public static let gap: CGFloat = 12
        public static let sm: CGFloat = 420
        public static let md: CGFloat = 480
        public static let lg: CGFloat = 520
        public static let xl: CGFloat = 680
        public static let titleText: CGFloat = 15
        public static let noteText: CGFloat = 13
        public static let button: CGFloat = 32
        public static let close: CGFloat = 16
        public static let closeInset: CGFloat = 16
        public static let scrim: Double = 0.55
        public static let scaleFrom: Double = 0.95
        public static let errorText: CGFloat = 13
    }

    public enum Sheet {
        public static let maxWidth: CGFloat = 560
    }

    public enum Tip {
        public static let text: CGFloat = 12
        public static let padX: CGFloat = 12
        public static let padY: CGFloat = 6
        public static let radius: CGFloat = 8
        public static let arrow: CGFloat = 10
    }

    public enum Toast {
        public static let width: CGFloat = 416
        public static let radius: CGFloat = 10
        public static let margin: CGFloat = 16
        public static let padY: CGFloat = 14
        public static let padX: CGFloat = 16
        public static let icon: CGFloat = 16
        public static let button: CGFloat = 32
        public static let close: CGFloat = 24
    }

    public enum PaletteBox {
        public static let width: CGFloat = 660
        public static let top: Double = 0.2
        public static let radius: CGFloat = 14
        public static let field: CGFloat = 48
        public static let fieldIcon: CGFloat = 20
        public static let listMax: CGFloat = 400
        public static let listMaxMain: CGFloat = 600
        public static let rowPadX: CGFloat = 8
        public static let rowPadY: CGFloat = 12
        public static let rowText: CGFloat = 14
        public static let itemRadius: CGFloat = 10
        public static let itemPadX: CGFloat = 12
        public static let itemPadY: CGFloat = 10
        public static let itemGap: CGFloat = 12
        public static let ringLight: Double = 0.19
        public static let ringDark: Double = 0.16
        public static let chip: CGFloat = 24
        public static let chipText: CGFloat = 11
        public static let chipRadius: CGFloat = 6
        public static let chipPadX: CGFloat = 6
        public static let footPadY: CGFloat = 10
        public static let footText: CGFloat = 10
        public static let emptyPadY: CGFloat = 24
        public static let skeleton: Double = 0.07
    }

    public enum Card {
        public static let radius: CGFloat = 14
        public static let line: Double = 0.5
    }

    public enum Scrollbar {
        public static let lane: CGFloat = 12
        public static let thumb: CGFloat = 6
        public static let thumbMin: CGFloat = 28
        public static let editorLane: CGFloat = 14
        public static let idle: Double = 0.28
        public static let hover: Double = 0.48
        public static let drag: Double = 0.36
    }

    public enum Empty {
        public static let ring: CGFloat = 48
        public static let icon: CGFloat = 24
        public static let titleText: CGFloat = 14
        public static let noteText: CGFloat = 12
        public static let noteMax: CGFloat = 384
        public static let gap: CGFloat = 12
    }

    public enum CodeView {
        public static let row: CGFloat = 19
        public static let text: CGFloat = 14
    }

    public enum Terminal {
        public static let fontSize: CGFloat = 14
        public static let lineHeight: Double = 1.0
        public static let pad: CGFloat = 4
        public static let freqChipMax: CGFloat = 220
    }

    public enum Chat {
        public static let column: CGFloat = 736
        public static let margin: CGFloat = 12
        public static let marginWide: CGFloat = 16
        public static let wideFrom: CGFloat = 640
        public static let text: CGFloat = 14
        public static let line: Double = 1.625
        public static let rowGap: CGFloat = 16
        public static let userMax: Double = 0.8
        public static let userRadius: CGFloat = 14
        public static let userPadX: CGFloat = 14
        public static let userPadY: CGFloat = 10
        public static let userAction: CGFloat = 24
        public static let toolMin: CGFloat = 26
        public static let toolRadius: CGFloat = 8
        public static let toolIcon: CGFloat = 14
        public static let toolGap: CGFloat = 6
        public static let outputMax: CGFloat = 256
        public static let outputRadius: CGFloat = 10
        public static let outputPad: CGFloat = 8
        public static let runMin: CGFloat = 24
        public static let diffMin: CGFloat = 26
        public static let diffMax: CGFloat = 288
        public static let diffIndent: CGFloat = 24
        public static let thinkMin: CGFloat = 24
        public static let thinkMax: CGFloat = 320
        public static let thinkIndent: CGFloat = 22
        public static let cardRadius: CGFloat = 14
        public static let cardPad: CGFloat = 12
    }

    public enum Composer {
        public static let dockPadTop: CGFloat = 8
        public static let dockPadBottom: CGFloat = 16
        public static let radius: CGFloat = 14
        public static let pad: CGFloat = 6
        public static let text: CGFloat = 14
        public static let fieldPadX: CGFloat = 8
        public static let fieldPadY: CGFloat = 4
        public static let fieldMin: CGFloat = 48
        public static let maxLines = 8
        public static let gap: CGFloat = 8
        public static let icon: CGFloat = 16
        public static let stop: CGFloat = 14
        public static let pickRadius: CGFloat = 10
        public static let pickPad: CGFloat = 4
        public static let pickRow: CGFloat = 32
        public static let pickRowRadius: CGFloat = 8
    }

    public enum Question {
        public static let radius: CGFloat = 14
        public static let line: Double = 0.28
        public static let headMin: CGFloat = 36
        public static let headFill: Double = 0.09
        public static let optionRadius: CGFloat = 10
        public static let optionPadX: CGFloat = 12
        public static let optionPadY: CGFloat = 10
        public static let optionGap: CGFloat = 10
        public static let optionFill: Double = 0.05
        public static let optionHover: Double = 0.08
        public static let optionRing: CGFloat = 1.5
        public static let number: CGFloat = 22
        public static let confirm: CGFloat = 32
        public static let confirmMinWidth: CGFloat = 92
    }

    public enum SettingsPage {
        public static let navWidth: CGFloat = 256
        public static let navHead: CGFloat = 48
        public static let navRow: CGFloat = 32
        public static let navRadius: CGFloat = 8
        public static let navPadX: CGFloat = 12
        public static let navGroupGap: CGFloat = 20
        public static let search: CGFloat = 32
        public static let crumb: CGFloat = 48
        public static let column: CGFloat = 720
        public static let columnMargin: CGFloat = 32
        public static let groupGap: CGFloat = 40
        public static let cardRadius: CGFloat = 14
        public static let cardPadX: CGFloat = 20
        public static let rowMin: CGFloat = 44
        public static let rowPadY: CGFloat = 9
        public static let select: CGFloat = 28
        public static let slide: CGFloat = 8
    }
}
