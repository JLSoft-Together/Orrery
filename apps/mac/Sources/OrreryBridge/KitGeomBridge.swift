import Foundation
@preconcurrency import OrreryFFI

public typealias QrMatrixDto = OrreryFFI.QrMatrixDto
public typealias QrRunDto = OrreryFFI.QrRunDto
public typealias MdBlockDto = OrreryFFI.MdBlockDto
public typealias MdSpanDto = OrreryFFI.MdSpanDto
public typealias MdItemDto = OrreryFFI.MdItemDto
public typealias ChartSpecDto = OrreryFFI.ChartSpecDto
public typealias ChartGeomDto = OrreryFFI.ChartGeomDto
public typealias ChartKindDto = OrreryFFI.ChartKindDto
public typealias AltRowDto = OrreryFFI.AltRowDto
public typealias PtDto = OrreryFFI.PtDto
public typealias RectDto = OrreryFFI.RectDto
public typealias GaugeGeomDto = OrreryFFI.GaugeGeomDto
public typealias GaugeLevelDto = OrreryFFI.GaugeLevelDto
public typealias HeatCellDto = OrreryFFI.HeatCellDto

public enum KitGeomBridge {
    public static func qr(_ text: String) -> QrMatrixDto? { OrreryFFI.kitQrMatrix(text: text) }

    public static func quietSize(width: Int, module: Float, quiet: Int) -> Float {
        OrreryFFI.kitQrQuietSize(width: UInt32(clamping: width), module: module, quiet: UInt32(clamping: quiet))
    }

    public static func markdown(_ src: String) -> [MdBlockDto] { OrreryFFI.kitMarkdownLayout(src: src) }

    public static func chartLayout(_ spec: ChartSpecDto) -> ChartGeomDto { OrreryFFI.kitChartLayout(spec: spec) }

    public static func chartHit(_ spec: ChartSpecDto, x: Double) -> Int? {
        OrreryFFI.kitChartHitIndex(spec: spec, x: x).map(Int.init)
    }

    public static func chartAlt(_ spec: ChartSpecDto, names: [String]) -> [AltRowDto] {
        OrreryFFI.kitChartAltRows(spec: spec, seriesNames: names)
    }

    public static func sparkline(_ values: [Double], width: Double, height: Double) -> [PtDto] {
        OrreryFFI.kitSparkline(values: values, width: width, height: height)
    }

    public static func gauge(value: Double, max: Double, width: Double, height: Double) -> GaugeGeomDto {
        OrreryFFI.kitGauge(value: value, max: max, width: width, height: height)
    }

    public static func heatmap(_ values: [Double], columns: Int, cell: Double, gap: Double) -> [HeatCellDto] {
        OrreryFFI.kitHeatmap(values: values, columns: UInt32(clamping: columns), cell: cell, gap: gap)
    }

    public static func heatmapSize(count: Int, columns: Int, cell: Double, gap: Double) -> CGSize {
        let s = OrreryFFI.kitHeatmapSize(count: UInt32(clamping: count), columns: UInt32(clamping: columns), cell: cell, gap: gap)
        return CGSize(width: s.w, height: s.h)
    }
}
