mod click;
mod composer;
mod hint;
mod hit;
mod keys;
mod parse;
mod question;
mod screen;
mod state;
mod text;

pub use click::{plan_click, ClickOutcome, Predicted, CLICK_PREDICT_MS};
pub use composer::{find_composer, holds_only, Composer};
pub use hint::menu_hint;
pub use hit::{is_plain_click, item_at_row, row_at, row_box, MouseGate, ScreenBox};
pub use keys::{
    menu_layout_key, menu_state_key, plan_confirm_keys, plan_highlight_keys, plan_menu_keys,
    MenuAfter, MenuPlan, KEY_DOWN, KEY_ENTER, KEY_SPACE, KEY_UP,
};
pub use parse::{parse_term_menu, TermCursor, TermMenu, TermMenuItem, TermMenuKind};
pub use question::{menu_question, QUESTION_MAX};
pub use screen::{read_screen, Screen};
pub use state::{
    parse_screen, scan_screen, Gate, MenuState, ScreenAsk, SeenMenu, Tick, HIDDEN_MENU_THROTTLE_MS,
    MENU_THROTTLE_MS,
};
