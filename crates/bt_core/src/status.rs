//! BT execution status — the alphabet of behavior trees.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Success,
    Failure,
    Running,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statuses_are_distinct() {
        assert_ne!(Status::Success, Status::Failure);
        assert_ne!(Status::Success, Status::Running);
        assert_ne!(Status::Failure, Status::Running);
    }
}
