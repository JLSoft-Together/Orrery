use orrery_win::window::bounds::*;

fn rect(x: i32, y: i32, w: u32, h: u32) -> PhysRect {
    PhysRect { x, y, w, h }
}

fn mon(x: i32, y: i32, w: u32, h: u32, scale: f32, primary: bool) -> Monitor {
    Monitor { rect: rect(x, y, w, h), scale, primary }
}

fn saved(r: PhysRect, maximized: bool) -> Saved {
    Saved { rect: r, maximized }
}

fn two() -> Vec<Monitor> {
    vec![mon(0, 0, 1920, 1080, 1.0, true), mon(1920, 0, 3840, 2160, 1.5, false)]
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

#[test]
fn a_window_on_the_unplugged_monitor_falls_back_to_the_primary_centre() {
    let s = saved(rect(2400, 100, 1500, 900), false);
    let both = place(Some(&s), &two(), DEFAULT_SIZE);
    assert!(both.restored);
    let only_primary = place(Some(&s), &two()[..1], DEFAULT_SIZE);
    assert!(!only_primary.restored);
    let b = only_primary.bounds.expect("bounds");
    assert!(near(b.w, 1360.0) && near(b.h, 860.0));
    assert!(near(b.x, 280.0) && near(b.y, 110.0));
    assert!(!only_primary.maximized);
}

#[test]
fn a_saved_window_uses_the_scale_of_the_monitor_holding_its_top_left() {
    let s = saved(rect(2400, 150, 1500, 900), false);
    let p = place(Some(&s), &two(), DEFAULT_SIZE);
    let b = p.bounds.expect("bounds");
    assert!(near(b.x, 1600.0) && near(b.y, 100.0) && near(b.w, 1000.0) && near(b.h, 600.0));
    let on_primary = place(Some(&saved(rect(100, 100, 1500, 900), true)), &two(), DEFAULT_SIZE);
    let b = on_primary.bounds.expect("bounds");
    assert!(near(b.x, 100.0) && near(b.w, 1500.0));
    assert!(on_primary.maximized);
}

#[test]
fn negative_coordinates_on_a_left_monitor_are_kept() {
    let monitors = vec![mon(-2560, -200, 2560, 1440, 1.0, false), mon(0, 0, 1920, 1080, 1.0, true)];
    let s = saved(rect(-2400, -150, 1200, 800), false);
    assert!(on_screen(&s.rect, &monitors));
    let b = place(Some(&s), &monitors, DEFAULT_SIZE).bounds.expect("bounds");
    assert!(near(b.x, -2400.0) && near(b.y, -150.0));
    assert!(!on_screen(&rect(-2600, -150, 100, 800), &monitors[1..]));
}

#[test]
fn the_title_bar_may_sit_8_px_above_the_monitor_but_not_9() {
    let m = vec![mon(0, 0, 1920, 1080, 1.0, true)];
    assert!(on_screen(&rect(100, -8, 800, 600), &m));
    assert!(!on_screen(&rect(100, -9, 800, 600), &m));
    let p = place(Some(&saved(rect(100, -8, 800, 600), false)), &m, DEFAULT_SIZE);
    assert!(p.restored);
    assert!(near(p.bounds.expect("bounds").y, -8.0));
}

#[test]
fn a_portrait_monitor_checks_height_and_edges() {
    let monitors = vec![mon(0, 0, 1920, 1080, 1.0, true), mon(1920, -400, 1080, 1920, 1.0, false)];
    assert!(on_screen(&rect(2000, 1500, 900, 400), &monitors));
    assert!(!on_screen(&rect(2000, 1520, 900, 400), &monitors));
    assert!(!on_screen(&rect(3000, 100, 900, 400), &monitors));
    assert!(on_screen(&rect(1000, 100, 1500, 400), &monitors));
    let c = centered((1360.0, 860.0), &monitors[1]);
    assert!(near(c.w, 1080.0) && near(c.h, 860.0));
    assert!(near(c.x, 1920.0) && near(c.y, -400.0 + (1920.0 - 860.0) / 2.0));
}

#[test]
fn default_size_is_clamped_to_a_small_monitor_and_scaled_ones_use_logical_size() {
    let small = vec![mon(0, 0, 1280, 720, 1.0, true)];
    let b = place(None, &small, DEFAULT_SIZE).bounds.expect("bounds");
    assert!(near(b.w, 1280.0) && near(b.h, 720.0) && near(b.x, 0.0) && near(b.y, 0.0));
    let hidpi = vec![mon(0, 0, 3840, 2160, 2.0, true)];
    let b = place(None, &hidpi, DEFAULT_SIZE).bounds.expect("bounds");
    assert!(near(b.x, 280.0) && near(b.y, 110.0));
}

#[test]
fn the_primary_flag_wins_over_list_order_and_no_monitor_means_no_bounds() {
    let monitors = vec![mon(1920, 0, 1920, 1080, 1.0, false), mon(0, 0, 1920, 1080, 1.0, true)];
    let b = place(None, &monitors, DEFAULT_SIZE).bounds.expect("bounds");
    assert!(near(b.x, 280.0));
    assert!(place(None, &[], DEFAULT_SIZE).bounds.is_none());
    assert!(place(Some(&saved(rect(0, 0, 900, 700), false)), &[], DEFAULT_SIZE).bounds.is_none());
}

#[test]
fn tiny_saved_sizes_are_ignored_like_the_tauri_shell() {
    let m = vec![mon(0, 0, 1920, 1080, 1.0, true)];
    for r in [rect(10, 10, 419, 900), rect(10, 10, 900, 479), rect(10, 10, 0, 0)] {
        assert!(!place(Some(&saved(r, false)), &m, DEFAULT_SIZE).restored);
    }
    assert!(place(Some(&saved(rect(10, 10, 420, 480), false)), &m, DEFAULT_SIZE).restored);
}

#[test]
fn physical_and_logical_round_trip_at_fractional_scales() {
    for scale in [1.0f32, 1.25, 1.5, 1.75, 2.0] {
        let p = rect(-1234, 567, 1500, 900);
        assert_eq!(to_physical(&to_logical(&p, scale), scale), p);
    }
    assert_eq!(to_logical(&rect(10, 10, 10, 10), 0.0).w, 10.0);
    assert_eq!(to_logical(&rect(10, 10, 10, 10), f32::NAN).w, 10.0);
}

#[test]
fn saving_never_overwrites_the_normal_size_while_maximized() {
    let prev = saved(rect(100, 100, 1300, 800), false);
    let cur = rect(0, 0, 1920, 1080);
    assert_eq!(merge_save(Some(&prev), Some(cur), true), saved(prev.rect, true));
    assert_eq!(merge_save(Some(&prev), Some(cur), false), saved(cur, false));
    assert_eq!(merge_save(Some(&saved(prev.rect, true)), Some(cur), false), saved(cur, false));
    assert_eq!(merge_save(Some(&prev), None, true), saved(prev.rect, true));
    assert_eq!(merge_save(None, Some(cur), true), saved(cur, true));
    assert_eq!(merge_save(Some(&saved(PhysRect::default(), false)), Some(cur), true), saved(cur, true));
}

#[test]
fn only_the_last_burst_of_changes_passes_the_debounce() {
    let d = Debounce::default();
    let a = d.bump();
    let b = d.bump();
    let c = d.clone().bump();
    assert!(!d.is_latest(a) && !d.is_latest(b) && d.is_latest(c));
    assert_eq!(SAVE_DEBOUNCE_MS, 500);
}

#[test]
fn monitor_lookup_prefers_the_one_containing_the_corner() {
    let m = two();
    assert_eq!(monitor_for(&rect(1919, 10, 800, 600), &m).map(|x| x.scale), Some(1.0));
    assert_eq!(monitor_for(&rect(1920, 10, 800, 600), &m).map(|x| x.scale), Some(1.5));
    assert!(monitor_for(&rect(9000, 10, 800, 600), &m).is_none());
    assert_eq!(primary(&m).map(|x| x.rect.x), Some(0));
}
