use super::*;
use crate::ui::kit::log_graph::{CURVE_STEPS, DOT_R, LANE_W, Seg, color_slot, lane_x, segments};
use core_vm::graph::{GraphEdge, GraphRow, Half, MAX_LANES};

fn edge(from: usize, to: usize, color: u32, half: Half) -> GraphEdge {
    GraphEdge { from, to, color, half }
}

#[test]
fn lane_geometry_matches_the_spec() {
    assert_eq!(lane_x(0), 8.0);
    assert_eq!(lane_x(2), 32.0);
    assert_eq!(graph_width(1), 16.0);
    assert_eq!(graph_width(3), 40.0);
    assert_eq!(graph_width(0), 16.0);
    assert_eq!(graph_width(500), graph_width(MAX_LANES));
    assert_eq!(lane_x(500), lane_x(MAX_LANES - 1));
    assert_eq!((LANE_W, DOT_R, ROW_H), (12.0, 3.5, 24.0));
}

#[test]
fn colors_wrap_over_eight_slots() {
    assert_eq!(color_slot(0), 0);
    assert_eq!(color_slot(7), 7);
    assert_eq!(color_slot(8), 0);
    assert_eq!(color_slot(19), 3);
}

#[test]
fn segments_split_at_the_row_middle_and_drop_duplicates() {
    let row = GraphRow {
        lane: 1,
        color: 1,
        edges: vec![edge(0, 0, 0, Half::Top), edge(0, 0, 8, Half::Top), edge(1, 1, 1, Half::Top), edge(1, 0, 1, Half::Bottom), edge(1, 1, 1, Half::Bottom)],
        width: 2,
    };
    let segs = segments(&row, 24.0);
    assert_eq!(segs.len(), 4);
    assert_eq!((segs[0].y0, segs[0].y1), (0.0, 12.0));
    assert_eq!((segs[2].y0, segs[2].y1), (12.0, 24.0));
    assert!(!segs[2].straight() && segs[1].straight());
}

#[test]
fn a_curve_runs_from_the_start_lane_to_the_end_lane() {
    let seg = Seg { x0: 8.0, y0: 12.0, x1: 20.0, y1: 24.0, slot: 0 };
    let pts = seg.points();
    assert_eq!(pts.len(), CURVE_STEPS + 1);
    assert_eq!(pts[0], (8.0, 12.0));
    let last = pts[CURVE_STEPS];
    assert!((last.0 - 20.0).abs() < 1e-4 && (last.1 - 24.0).abs() < 1e-4);
    assert!(pts.windows(2).all(|w| w[1].0 >= w[0].0 && w[1].1 >= w[0].1));
}

#[test]
fn author_and_date_columns_hide_when_narrow() {
    let g = graph_width(2);
    assert_eq!(columns_for(300.0, g), Columns { author: false, date: false });
    assert_eq!(columns_for(g + SUBJECT_MIN + f32::from(Size::LOG_AUTHOR), g), Columns { author: true, date: false });
    assert_eq!(columns_for(g + SUBJECT_MIN + f32::from(Size::LOG_AUTHOR) + f32::from(Size::LOG_DATE), g), Columns { author: true, date: true });
    assert_eq!(columns_for(2000.0, g), Columns { author: true, date: true });
}

#[test]
fn every_documented_key_maps() {
    assert_eq!(key_of("j", false, false, false), Some(LogKey::Down));
    assert_eq!(key_of("k", false, false, false), Some(LogKey::Up));
    assert_eq!(key_of("down", false, false, false), Some(LogKey::Down));
    assert_eq!(key_of("up", false, false, false), Some(LogKey::Up));
    assert_eq!(key_of("pagedown", false, false, false), Some(LogKey::PageDown));
    assert_eq!(key_of("pageup", false, false, false), Some(LogKey::PageUp));
    assert_eq!(key_of("home", false, false, false), Some(LogKey::Home));
    assert_eq!(key_of("end", false, false, false), Some(LogKey::End));
    assert_eq!(key_of("enter", false, false, false), Some(LogKey::Open));
    assert_eq!(key_of("c", true, false, false), Some(LogKey::CopyHash));
    assert_eq!(key_of("up", false, true, false), Some(LogKey::CommitPrev));
    assert_eq!(key_of("down", false, true, false), Some(LogKey::CommitNext));
    assert_eq!(key_of("f7", false, false, false), Some(LogKey::HunkNext));
    assert_eq!(key_of("f7", false, false, true), Some(LogKey::HunkPrev));
    assert_eq!(key_of("]", false, false, false), Some(LogKey::FileNext));
    assert_eq!(key_of("[", false, false, false), Some(LogKey::FilePrev));
    assert_eq!(key_of("escape", false, false, false), Some(LogKey::Escape));
}

#[test]
fn modified_or_unknown_keys_do_not_map() {
    assert_eq!(key_of("c", false, false, false), None);
    assert_eq!(key_of("j", true, false, false), None);
    assert_eq!(key_of("down", true, false, false), None);
    assert_eq!(key_of("x", false, false, false), None);
}

#[test]
fn selection_moves_clamp_at_both_ends() {
    assert_eq!(move_target(LogKey::Down, None, 5, 3), Some(0));
    assert_eq!(move_target(LogKey::Down, Some(1), 5, 3), Some(2));
    assert_eq!(move_target(LogKey::Down, Some(4), 5, 3), Some(4));
    assert_eq!(move_target(LogKey::Up, Some(0), 5, 3), Some(0));
    assert_eq!(move_target(LogKey::PageDown, Some(1), 5, 3), Some(4));
    assert_eq!(move_target(LogKey::PageUp, Some(2), 5, 3), Some(0));
    assert_eq!(move_target(LogKey::Home, Some(3), 5, 3), Some(0));
    assert_eq!(move_target(LogKey::End, Some(0), 5, 3), Some(4));
    assert_eq!(move_target(LogKey::Down, Some(0), 0, 3), None);
    assert_eq!(move_target(LogKey::Open, Some(0), 5, 3), None);
}

#[test]
fn page_size_leaves_one_row_of_overlap() {
    assert_eq!(page_size(480.0), 19);
    assert_eq!(page_size(10.0), 1);
    assert_eq!(page_size(0.0), 1);
}

#[test]
fn more_rows_are_requested_near_the_end_only() {
    assert!(!wants_more(10, 500));
    assert!(wants_more(460, 500));
    assert!(wants_more(0, 30));
    assert!(!wants_more(0, 0));
}

#[test]
fn hashes_shorten_to_eight_characters() {
    assert_eq!(short_hash("0123456789abcdef"), "01234567");
    assert_eq!(short_hash("ab"), "ab");
}

#[test]
fn split_and_side_clamp_to_the_documented_ranges() {
    assert_eq!(clamp_split(0.05), 0.2);
    assert_eq!(clamp_split(0.95), 0.8);
    assert_eq!(clamp_split(0.5), 0.5);
    assert_eq!(clamp_split(f32::NAN), SPLIT_DEFAULT);
    assert_eq!(clamp_side_px(50.0), 200.0);
    assert_eq!(clamp_side_px(5000.0), 720.0);
    assert_eq!(clamp_side_px(340.0), 340.0);
    assert_eq!(split_from_drag(300.0, 1000.0), 0.3);
    assert_eq!(split_from_drag(10.0, 1000.0), 0.2);
    assert_eq!(split_from_drag(10.0, 0.0), SPLIT_DEFAULT);
}

#[test]
fn day_text_accepts_only_real_iso_dates_or_empty() {
    for ok in ["", "  ", "2026-12-17", "2024-02-29", "2000-02-29", "2026-01-31"] {
        assert!(valid_day(ok), "{ok}");
    }
    for bad in ["2026-13-01", "2026-00-10", "2026-02-29", "1900-02-29", "2026-04-31", "2026-1-01", "26-12-17", "2026/12/17", "abcd-ef-gh", "2026-12-1x", "0000-01-01"] {
        assert!(!valid_day(bad), "{bad}");
    }
}
