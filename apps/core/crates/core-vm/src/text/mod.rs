mod fold;
mod fold_table;
pub mod mask_text;
pub mod secret_mask;

pub use fold::{fold, strip_marks};
pub use mask_text::{mask_email, mask_shared, mask_text, mask_token, mask_user_path, MASK};
pub use secret_mask::{find_tokens, mask_log, mask_secrets, TokenHit};
