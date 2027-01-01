// The status report a person reads. It reads nothing itself: the domain is asked.

use crate::domain::status::{size_of, Size};

pub fn report(asks_for: usize, touches: usize) -> String {
    let size = size_of(asks_for, touches);
    match size {
        Size::XS => "XS".to_string(),
        Size::S => "S".to_string(),
        Size::M => "M".to_string(),
        Size::L => "L".to_string(),
    }
}
