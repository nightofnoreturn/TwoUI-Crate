//! Core selection controls (`Switch`, `CheckBox`, `RadioButton`, `RatingBar`, `ToggleButton`)
//! and badges.

mod badge;
mod check_radio;
mod rating_toggle;
mod switch;

pub use badge::paint_badge;
pub use check_radio::{TwoUiCheckBox, TwoUiRadioButton};
pub use rating_toggle::{snap_rating, TwoUiRatingBar, TwoUiToggleButton};
pub use switch::TwoUiSwitch;
