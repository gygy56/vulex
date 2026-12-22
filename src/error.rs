use std::fmt;

/// Error shown to the user when a network tool fails.
///
/// The network modules translate library errors into this type, so that tools
/// and the UI never depend on `hickory` or `rdap` error types.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolError {
    NotFound(&'static str),
    Timeout,
    Network(String),
    UnexpectedResponse(String),
    /// The task stopped without producing a result (it panicked).
    Internal,
}

impl fmt::Display for ToolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound(what) => f.write_str(what),
            Self::Timeout => f.write_str("The request timed out"),
            Self::Network(details) => write!(f, "Network error: {details}"),
            Self::UnexpectedResponse(details) => write!(f, "Unexpected response: {details}"),
            Self::Internal => f.write_str("The task stopped unexpectedly"),
        }
    }
}

impl std::error::Error for ToolError {}
