/// Whether a query has data. `Query::status_v5` returns it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Status {
    /// No data yet.
    #[default]
    Pending,
    /// The last load failed.
    Error,
    /// Data is ready.
    Success,
}

/// Whether a request is running. `Query::fetch_status` returns it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FetchStatus {
    /// A request is running.
    Fetching,
    /// A request waits for a connection.
    Paused,
    /// No request is running.
    #[default]
    Idle,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Outcome {
    #[default]
    Pending,
    Success,
    Error,
}

impl Outcome {
    pub(crate) fn status(self) -> Status {
        match self {
            Self::Pending => Status::Pending,
            Self::Success => Status::Success,
            Self::Error => Status::Error,
        }
    }
}
