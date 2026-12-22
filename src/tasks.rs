//! Runs tools on the Tokio runtime without ever blocking the UI.

use std::{
    collections::HashMap,
    future::Future,
    io,
    sync::mpsc::{self, Receiver, Sender},
    time::Duration,
};

use tokio::{
    runtime::Runtime,
    task::{AbortHandle, JoinSet},
    time::timeout,
};

use crate::{error::ToolError, report::Report, tools::ToolKind, validation::DomainName};

/// Upper bound for a whole lookup. The IANA discovery done by the `rdap` crate
/// has no timeout of its own and could otherwise load forever.
const DEADLINE: Duration = Duration::from_secs(20);

#[derive(Debug, PartialEq, Eq)]
pub struct Job {
    pub tool: ToolKind,
    /// Identifies the request, so that late answers can be ignored.
    pub id: u64,
    pub target: DomainName,
}

pub struct Outcome {
    pub tool: ToolKind,
    pub id: u64,
    pub result: Result<Report, ToolError>,
}

pub struct TaskRunner {
    runtime: Runtime,
    sender: Sender<Outcome>,
    receiver: Receiver<Outcome>,
    running: HashMap<ToolKind, AbortHandle>,
}

impl TaskRunner {
    pub fn new() -> io::Result<Self> {
        let (sender, receiver) = mpsc::channel();
        Ok(Self {
            runtime: Runtime::new()?,
            sender,
            receiver,
            running: HashMap::new(),
        })
    }

    /// Starts a job and cancels the previous one of the same tool.
    pub fn spawn(&mut self, job: Job) {
        let Job { tool, id, target } = job;
        let sender = self.sender.clone();

        let handle = self.runtime.spawn(async move {
            let result = supervise(DEADLINE, tool.run(target)).await;
            // Sending only fails when the application is closing.
            let _ = sender.send(Outcome { tool, id, result });
        });

        if let Some(previous) = self.running.insert(tool, handle.abort_handle()) {
            previous.abort();
        }
    }

    pub fn try_recv(&self) -> Option<Outcome> {
        self.receiver.try_recv().ok()
    }
}

/// Turns a timeout or a panic into an error, so a lookup always ends.
async fn supervise<F>(limit: Duration, work: F) -> Result<Report, ToolError>
where
    F: Future<Output = Result<Report, ToolError>> + Send + 'static,
{
    // Dropping a `JoinSet` aborts its tasks: cancellation reaches the work too.
    let mut set = JoinSet::new();
    set.spawn(work);

    match timeout(limit, set.join_next()).await {
        Ok(Some(Ok(result))) => result,
        Ok(_) => Err(ToolError::Internal),
        Err(_) => Err(ToolError::Timeout),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_stuck_task_times_out() {
        let result = supervise(Duration::from_millis(10), std::future::pending()).await;
        assert_eq!(result, Err(ToolError::Timeout));
    }

    #[tokio::test]
    async fn a_panicking_task_still_ends() {
        let result = supervise(DEADLINE, async { panic!("expected by this test") }).await;
        assert_eq!(result, Err(ToolError::Internal));
    }
}
