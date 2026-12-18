use orrery_win::ui::fonts::TERM_SIZE;
use orrery_win::vm::prefs::FONT_DEFAULT;

#[test]
fn the_fallback_terminal_size_matches_the_saved_default() {
    assert_eq!(TERM_SIZE, f32::from(FONT_DEFAULT));
}

#[test]
fn the_two_page_measures_have_their_own_tokens() {
    use orrery_win::ui::tokens::Size;
    assert_eq!(f32::from(Size::TREEMAP_FULL_H), f32::from(Size::TREEMAP_H) * 2.0);
    assert_eq!(f32::from(Size::ORBIT_EDIT_W), 352.0);
}
