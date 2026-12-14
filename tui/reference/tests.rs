//! Tests for the warm-up. Claude writes these; they pin what each step builds.

use super::*;

const FIXTURE: &str = include_str!("../fixtures/claude-edit.events.jsonl");

// Step 2: a struct from JSON.
#[test]
fn reads_seq_and_time() {
    let event: SeqEvent =
        serde_json::from_str(r#"{"seq": 7, "at": 1797300000000, "type": "turn_started"}"#).unwrap();
    assert_eq!(event.seq, 7);
    assert_eq!(event.at, 1_797_300_000_000);
}

// Step 3: an enum from the "type" field.
#[test]
fn reads_the_event_by_its_type() {
    let event: SeqEvent = serde_json::from_str(
        r#"{"seq": 1, "at": 0, "type": "user_message", "text": "hi", "images": 0}"#,
    )
    .unwrap();
    assert!(matches!(event.event, ChatEvent::UserMessage { text } if text == "hi"));
}

#[test]
fn unknown_events_become_other() {
    let event: SeqEvent =
        serde_json::from_str(r#"{"seq": 1, "at": 0, "type": "from_the_future", "x": 1}"#).unwrap();
    assert!(matches!(event.event, ChatEvent::Other));
}

#[test]
fn reads_nested_enums() {
    let event: SeqEvent = serde_json::from_str(
        r#"{"seq": 1, "at": 0, "type": "tool_update", "id": "t1", "status": "completed", "output": "hi"}"#,
    )
    .unwrap();
    let ChatEvent::ToolUpdate { status, output, .. } = event.event else {
        panic!("not a tool update: {event:?}");
    };
    assert_eq!(status, ToolStatus::Completed);
    assert_eq!(output.as_deref(), Some("hi"));
}

// Step 4: match.
#[test]
fn describes_what_is_shown() {
    let user = ChatEvent::UserMessage {
        text: "hi".to_string(),
    };
    assert_eq!(describe(&user).as_deref(), Some("you: hi"));
    let ended = ChatEvent::TurnEnded {
        reason: TurnEnd::Done,
    };
    assert_eq!(describe(&ended).as_deref(), Some("--- turn ended: Done"));
}

#[test]
fn deltas_are_not_shown() {
    let delta = ChatEvent::AssistantDelta {
        id: "m1".to_string(),
        text: "h".to_string(),
    };
    assert_eq!(describe(&delta), None);
}

// Step 5: a function that returns what it parsed.
#[test]
fn parses_the_whole_recording() {
    let events = parse(FIXTURE).unwrap();
    assert_eq!(events.len(), FIXTURE.lines().count());
    assert_eq!(events[0].seq, 1);
    assert!(matches!(events[0].event, ChatEvent::UserMessage { .. }));
    assert!(matches!(
        events.last().unwrap().event,
        ChatEvent::TurnEnded {
            reason: TurnEnd::Done
        }
    ));
}

#[test]
fn blank_lines_are_skipped() {
    let events = parse("\n{\"seq\": 1, \"at\": 0, \"type\": \"turn_started\"}\n\n").unwrap();
    assert_eq!(events.len(), 1);
}

// Step 6: errors that say where.
#[test]
fn a_bad_line_is_reported_with_its_number() {
    let text = "{\"seq\": 1, \"at\": 0, \"type\": \"turn_started\"}\nnot json\n";
    let error = parse(text).unwrap_err();
    assert!(matches!(error, LoadError::Parse { line: 2, .. }));
    assert!(error.to_string().starts_with("line 2: "));
}

#[test]
fn a_missing_file_is_an_io_error() {
    let error = load("/no/such/chat.jsonl").unwrap_err();
    assert!(matches!(error, LoadError::Io(_)));
}
