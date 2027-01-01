// One line of a work item's row, with its size.

use crate::domain::status::size_of;

pub fn line(title: &str, asks_for: usize, touches: usize) -> String {
    format!("{}: {:?}", title, size_of(asks_for, touches))
}
