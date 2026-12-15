# Rust TUI learning plan

A learning build: Danil learns Rust by typing a terminal chat client for oodi.
Spec: https://claude.ai/artifact/8E2e9ubrZq5nMErLzVE46z (a draft; its open
questions are not answered by upstream and are decided here where they block).

This file is the only memory between sessions. Read it first, every session.
Private notes (concepts that were hard) are in `plan.local.md`, untracked.

## How a session runs

1. Read `plan.md` and `plan.local.md`. Give the session title:
   `Rust TUI <n>: <what this round builds>`.
2. One round of `/type-it-yourself` per session, about one hour: 3 to 4 typed
   steps. Say the cut before starting.
3. For a new milestone: grill the design, then build and test the reference
   for that milestone only, in the scratchpad, before any typing.
4. At the end: update both plan files, commit, push the branch to `origin`
   (the fork), and give the prompt that starts the next round.

## Teaching rules (these override the skill where they differ)

- Level: strong Python, CS degree, no Rust before this.
- Each step brings at most one or two new Rust concepts. Name the concept,
  show the Python equivalent, then the Rust code.
- Always show the reference; Danil learns by typing it out, not by solving
  blind. (Decided 2026-12-15; replaces "write the body before the reference".)
- Compiler errors are part of the lesson. Explain what the compiler says and
  why, then the fix. Where a step has an instructive error, provoke it on
  purpose (a "break it" chunk) and read the message together.
- Quiz on Rust concepts after each step or round (multiple choice, 2 to 3
  questions, answerable from the code typed). Language questions are wanted.
- Danil types everything that teaches Rust. "Approve" is only for wiring
  (Cargo.toml, fixtures, test files, CI-like chores).
- Claude writes the tests (`tui/src/tests.rs`) before each step, red first.

## Decisions

| Decision | Answer | Why |
| --- | --- | --- |
| Location | Standalone crate `tui/` (package `oodi-tui`) in the fork, branch `rust-tui` | oodi is one 50k-line binary crate: slow checks, needs bun, repo-wide Clippy. Own crate compiles in a second and its errors are about our code |
| Reuse of oodi types | None. Hand-written subset of the wire types, unknown events fall into `ChatEvent::Other`, grown per milestone | Writing the serde types and the transcript fold is the lesson. Cost: can drift from oodi; pinned to oodi 0.0.252 (`e423ec3c`) |
| Warm-up | Two sync rounds before async: A parse and print, B fold into transcript state and render | Borrowing, traits and iterators should not be met first inside tokio |
| Warm-up data | `tui/fixtures/claude-edit.events.jsonl`: `tests/fixtures/chat/claude-edit.jsonl` run once through oodi's Claude driver, saved as `SeqEvent` JSON lines | The repo's fixtures are raw agent lines, not chat events. This is the exact shape `/ws/chat` sends, so warm-up types carry into milestone 1 |
| Milestone 1 output | Plain stdout, no ratatui | Async, WebSocket and auth are enough new things at once |
| Errors | Standard library only in the warm-up (own error enum, `?`, `From`); `anyhow` from milestone 1 | See what the library automates before using it |
| Edition | 2024 (what `cargo new` gives); toolchain 1.99 from the repo's `rust-toolchain.toml` | |
| Upstream | Nothing is opened upstream. Upstream files (`TODO.md`, `src/`, `CHANGELOG.md`, ...) stay untouched | Learning build in a fork |
| Pushing | Branch pushed to the public fork each round; struggles stay in `plan.local.md` | Backup without publishing personal notes |
| Spec open questions | "In the repo?" → separate crate. The others (telling chats apart, worktree spawn, push, pi, deployment) don't block before milestone 5; decide then | |

## Setup (done 2026-12-15)

- `brew "rustup"` in `~/.config/brew/Brewfile`. It is keg-only, so
  `/opt/homebrew/opt/rustup/bin` is on PATH in `~/.zshrc` and
  `~/.config/fish/config.fish`. Open a new shell after the first install.
- Toolchain 1.99 with clippy and rustfmt installs itself from
  `rust-toolchain.toml` on the first `cargo` run inside the repo.
- rust-analyzer comes from mason (`rust_analyzer` in `mason.lua`, enabled in
  `lsp/lspconfig.lua`). mason ships the newest server while the compiler is
  pinned; if the editor and `cargo check` ever disagree, that is why.
- Commands, from `tui/`: `cargo run -- fixtures/claude-edit.events.jsonl`,
  `cargo test`, `cargo clippy`, `cargo fmt`.

## Roadmap

Re-planned after every milestone; only the next round is cut into steps.

| Round | Builds | Sessions | Status |
| --- | --- | --- | --- |
| Setup | Toolchain, branch, plan, fixture, warm-up A reference | Rust TUI 0 | done |
| Warm-up A | Parse one recorded chat and print it | Rust TUI 1, 2 | next |
| Warm-up B | Fold events into transcript state, render it; modules, traits, iterators, borrowing | about 2 | not cut yet |
| Milestone 1 | Read-only attach: `/ws/chat` snapshot and live events to stdout | about 3 | not cut yet |
| TUI warm-up (proposed) | ratatui alone, no network or async: scrolling list of warm-up B's transcript lines, a key to quit | 1 | confirm at the re-plan after milestone 1 |
| Milestone 2 | Talk back: ratatui, input box, prompt, interrupt, reconnect | | |
| Milestone 3 | Permission and question cards | | |
| Milestone 4 | Proper rendering: Markdown, diffs, plan, header | | |
| Milestone 5 | Chat list and spawn | | |
| Milestone 6 | Polish | | |

Why the TUI warm-up and not a Python TUI first (asked 2026-12-15): Textual
is retained-mode and ratatui immediate-mode, so little carries over, and it
would delay the Rust. One isolated ratatui session covers raw mode, the
event loop and layout.

Known for milestone 1, to settle when it is planned: it needs a live oodi
server with a chat to attach to (the installed btmux app, or a build of this
repo, which needs `bun`), and the first async step should be a plain REST
call (`GET /api/panes/{id}/chat`) before the WebSocket.

## Warm-up A: parse one recorded chat and print it

Reference: `tui/reference/` (`main.rs`, `tests.rs`, `Cargo.toml`), built in
the scratchpad on 2026-12-15 and checked there: 10 tests pass, Clippy with
warnings as errors is clean, and it prints the fixture. `SeqEvent` and
`ChatEvent` carry `#[allow(dead_code)]` because warm-up B is the first to
read some fields; explain the warning in step 3 before adding it. Everything lives in `tui/src/main.rs`; modules come in
warm-up B.

Goal output of `cargo run -- fixtures/claude-edit.events.jsonl`: one line per
shown event, `seq  who: text`, and a count on stderr.

| # | Step | New Rust concepts | Mode | Session | Status | Commit |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | `cargo new`, `Cargo.toml` deps, fixture, `tests.rs` | (wiring) | approve | 1 | todo | |
| 1 | `main` reads the path argument and the file, prints its line count | `let` and immutability, `String` vs `&str`, `Option` with `let ... else` | type | 1 | todo | |
| 2 | `struct SeqEvent { seq, at }` from each JSON line, printed with `{:?}` | structs, `derive` (first look at traits), `Result` with `match` | type | 1 | todo | |
| 3 | `enum ChatEvent` tagged by `type`, flattened into `SeqEvent`; `ToolStatus`, `TurnEnd` | enums that carry data, serde attributes | type | 1 | todo | |
| 4 | `describe(&ChatEvent) -> Option<String>` and the printed lines | `match` and exhaustiveness, borrowing with `&` | type | 2 | todo | |
| 5 | `parse(&str) -> Result<Vec<SeqEvent>, ...>` and `load(path)`, `main` loops over `&events` | ownership and moves (provoke "use of moved value"), `Vec`, iterating by reference | type | 2 | todo | |
| 6 | `enum LoadError` with `Display` and `From`, `?` in `load` | error enums, `impl Trait for Type`, the `?` operator | type | 2 | todo | |

Cut: session 1 is steps 0 to 3 (the program prints every event in debug
form); session 2 is steps 4 to 6 (readable lines, real errors).

## Rust concepts covered

None yet. Add a row per concept when its step is reviewed: concept, step,
one-line meaning in Danil's words from the quiz.

## Next session prompt

See the end of the last session's message, repeated here:

```
Rust TUI 1. Read plan.md and plan.local.md at the repo root (branch rust-tui)
and run this session's round of /type-it-yourself: warm-up A, steps 0 to 3.
The design is settled, so skip the grilling. The reference is in
tui/reference/. Follow the teaching rules in plan.md.
```
