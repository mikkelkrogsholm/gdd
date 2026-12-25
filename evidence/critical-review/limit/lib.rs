#[derive(Debug, PartialEq, Eq)]
pub enum Reply {
    Replay(u64),
    Missing,
    Limit,
    Full,
    Book,
}

pub type History = [(u8, u16, bool)];

pub fn reserve(
    rows: &History,
    customer: u8,
    show: u16,
    seats: Option<u16>,
    receipt: Option<u64>,
) -> Reply {
    if let Some(id) = receipt {
        return Reply::Replay(id);
    }
    let Some(left) = seats else {
        return Reply::Missing;
    };
    if rows
        .iter()
        .filter(|&&(c, s, a)| c == customer && s == show && a)
        .count()
        >= 2
    {
        return Reply::Limit;
    }
    if left == 0 { Reply::Full } else { Reply::Book }
}

pub fn offer(rows: &History, customer: u8, show: u16, seats: Option<u16>) -> bool {
    seats.unwrap_or_default() > 0
        && rows
            .iter()
            .filter(|&&(c, s, a)| a && c == customer && s == show)
            .count()
            < 2
}

#[test]
fn returning_customer() {
    let rows = [(4, 9, true), (4, 9, true)];
    assert!(!offer(&rows, 4, 9, Some(1)));
    assert_eq!(reserve(&rows, 4, 9, None, Some(7)), Reply::Replay(7));
}
