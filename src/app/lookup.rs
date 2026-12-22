//! Life cycle of one lookup tool: idle, loading, then result.

use std::time::Instant;

use crate::{error::ToolError, report::Report};

#[derive(Debug, Default)]
pub enum LookupState {
    #[default]
    Idle,
    Loading {
        target: String,
        since: Instant,
    },
    Done {
        target: String,
        result: Result<Report, ToolError>,
    },
}

/// Each tool owns one, so results and errors never leak between screens.
#[derive(Debug, Default)]
pub struct Lookup {
    pub state: LookupState,
    pub scroll: usize,
    latest_id: u64,
}

impl Lookup {
    /// Drops the previous result and returns the id of the new request.
    pub fn start(&mut self, target: &str) -> u64 {
        self.latest_id += 1;
        self.scroll = 0;
        self.state = LookupState::Loading {
            target: target.to_string(),
            since: Instant::now(),
        };
        self.latest_id
    }

    /// Ignores answers to anything but the latest request.
    pub fn finish(&mut self, id: u64, result: Result<Report, ToolError>) {
        if id != self.latest_id {
            return;
        }
        if let LookupState::Loading { target, .. } = &mut self.state {
            let target = std::mem::take(target);
            self.state = LookupState::Done { target, result };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_stale_answers() {
        let mut lookup = Lookup::default();
        let old = lookup.start("old.com");
        let new = lookup.start("new.com");

        lookup.finish(old, Err(ToolError::Timeout));
        assert!(matches!(lookup.state, LookupState::Loading { .. }));

        lookup.finish(new, Ok(Report(Vec::new())));
        assert!(matches!(&lookup.state, LookupState::Done { target, .. } if target == "new.com"));
    }
}
