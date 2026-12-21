use crate::vm::git_remote::OpError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fetch<T> {
    Idle,
    Loading,
    Ready(T),
    Failed(OpError),
}

impl<T> Fetch<T> {
    pub fn ready(&self) -> Option<&T> {
        match self {
            Fetch::Ready(t) => Some(t),
            _ => None,
        }
    }

    pub fn error(&self) -> Option<&OpError> {
        match self {
            Fetch::Failed(e) => Some(e),
            _ => None,
        }
    }

    pub fn loading(&self) -> bool {
        matches!(self, Fetch::Loading)
    }

    pub fn from_result(r: Result<T, OpError>) -> Fetch<T> {
        match r {
            Ok(t) => Fetch::Ready(t),
            Err(e) => Fetch::Failed(e),
        }
    }
}
