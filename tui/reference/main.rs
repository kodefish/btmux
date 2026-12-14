use std::fmt;

use serde::Deserialize;

#[cfg(test)]
mod tests;

/// An event with its place in the chat.
// Some fields are first read in warm-up B.
#[allow(dead_code)]
#[derive(Deserialize, Debug)]
struct SeqEvent {
    seq: u64,
    /// Unix milliseconds.
    at: u64,
    #[serde(flatten)]
    event: ChatEvent,
}

/// One thing that happened in a chat. A subset of oodi's `ChatEvent`.
#[allow(dead_code)]
#[derive(Deserialize, Debug)]
#[serde(tag = "type", rename_all = "snake_case")]
enum ChatEvent {
    UserMessage {
        text: String,
    },
    AssistantDelta {
        id: String,
        text: String,
    },
    AssistantMessage {
        id: String,
        text: String,
    },
    ToolCall {
        id: String,
        title: String,
    },
    ToolUpdate {
        id: String,
        status: ToolStatus,
        output: Option<String>,
    },
    Permission {
        request_id: String,
        title: String,
    },
    RequestDone {
        request_id: String,
    },
    TurnStarted,
    TurnEnded {
        reason: TurnEnd,
    },
    /// Any event this client doesn't know yet.
    #[serde(other)]
    Other,
}

#[derive(Deserialize, Debug, Clone, Copy, PartialEq)]
#[serde(rename_all = "snake_case")]
enum ToolStatus {
    Pending,
    Running,
    Completed,
    Failed,
}

#[derive(Deserialize, Debug, Clone, Copy, PartialEq)]
#[serde(rename_all = "snake_case")]
enum TurnEnd {
    Done,
    Interrupted,
    Error,
    Limit,
    UsageLimit,
    Superseded,
}

/// Why a chat file could not be loaded.
#[derive(Debug)]
enum LoadError {
    Io(std::io::Error),
    Parse {
        line: usize,
        source: serde_json::Error,
    },
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            LoadError::Io(e) => write!(f, "cannot read the file: {e}"),
            LoadError::Parse { line, source } => write!(f, "line {line}: {source}"),
        }
    }
}

impl From<std::io::Error> for LoadError {
    fn from(e: std::io::Error) -> Self {
        LoadError::Io(e)
    }
}

/// Parses a chat: one JSON event per line, blank lines skipped.
fn parse(text: &str) -> Result<Vec<SeqEvent>, LoadError> {
    let mut events = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        match serde_json::from_str(line) {
            Ok(event) => events.push(event),
            Err(source) => {
                return Err(LoadError::Parse {
                    line: index + 1,
                    source,
                });
            }
        }
    }
    Ok(events)
}

fn load(path: &str) -> Result<Vec<SeqEvent>, LoadError> {
    let text = std::fs::read_to_string(path)?;
    parse(&text)
}

/// One line of text for an event, or None for events not shown.
fn describe(event: &ChatEvent) -> Option<String> {
    match event {
        ChatEvent::UserMessage { text } => Some(format!("you: {text}")),
        ChatEvent::AssistantMessage { text, .. } => Some(format!("agent: {text}")),
        ChatEvent::ToolCall { title, .. } => Some(format!("tool: {title}")),
        ChatEvent::ToolUpdate { status, output, .. } => match (status, output) {
            (ToolStatus::Completed, Some(output)) => Some(format!("  done: {output}")),
            (ToolStatus::Failed, Some(output)) => Some(format!("  failed: {output}")),
            (ToolStatus::Failed, None) => Some("  failed".to_string()),
            _ => None,
        },
        ChatEvent::Permission { title, .. } => Some(format!("asks: {title}")),
        ChatEvent::TurnStarted => Some("--- turn started".to_string()),
        ChatEvent::TurnEnded { reason } => Some(format!("--- turn ended: {reason:?}")),
        ChatEvent::AssistantDelta { .. } | ChatEvent::RequestDone { .. } | ChatEvent::Other => None,
    }
}

fn main() {
    let Some(path) = std::env::args().nth(1) else {
        eprintln!("usage: oodi-tui <chat.jsonl>");
        std::process::exit(2);
    };
    let events = match load(&path) {
        Ok(events) => events,
        Err(e) => {
            eprintln!("{path}: {e}");
            std::process::exit(1);
        }
    };
    for event in &events {
        if let Some(line) = describe(&event.event) {
            println!("{:>4}  {line}", event.seq);
        }
    }
    eprintln!("{} events", events.len());
}
