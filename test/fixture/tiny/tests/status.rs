// What `size_of` is held to.

use tiny::domain::status::{size_of, Size};

#[test]
fn one_ask_and_one_touch_is_the_smallest() {
    assert_eq!(size_of(1, 1), Size::XS);
}

#[test]
fn two_asks_is_too_big() {
    assert_eq!(size_of(2, 1), Size::L);
}
