// The size of a work item, from what it asks for. No IO: everything it needs is handed in.

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Size {
    XS,
    S,
    M,
    L,
}

pub fn size_of(asks_for: usize, touches: usize) -> Size {
    if asks_for > 1 || touches > 8 {
        Size::L
    } else if touches > 3 {
        Size::M
    } else if touches == 1 {
        Size::XS
    } else {
        Size::S
    }
}
