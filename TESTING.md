# Beta tester guide

Thanks for testing Lucubra `1.0.0-beta.1`. What we want to find out is simple: does it install, connect and behave on your computer, with your AI app and your plan? And when it doesn't, we need enough detail to reproduce it. A full pass takes about 20 minutes once Lucubra is installed.

## Privacy

Whatever your AI app reads through Lucubra is sent to that app's provider as part of the conversation: search results, page text and page images. Test with material you'd be fine sharing with them, and don't connect a folder with exams, personal documents or anything confidential. Lucubra itself keeps your files on your computer and sends nothing over the network. Apps that run a local model (LM Studio, Jan) keep everything on your computer.

Don't paste secrets, tokens or personal data into a bug report. Lucubra's logs include file paths, so read them before you attach them.

## What you need

- A computer and one of the AI apps listed below. You don't need Python installed; `uv` fetches it.
- A folder of 10 to 30 study files: some PDFs, a DOCX or PPTX, and ideally one scanned page or photo. Bigger folders work, but the first indexing run takes minutes (about 100 seconds for 305 files with 480 scanned pages).
- The name of your AI plan (Free, Pro, Plus, Max, Team and so on). Lucubra behaves differently by plan.

## Setup checklist

Follow [getting started](docs/getting-started.md) steps 1 to 7. Each step ends with a check; tick it here when it passes. Stop at the first one that fails and report that, because everything after it depends on it.

- [ ] Step 2: `lucubra --version` prints a version. Write it down, along with how you installed it.
- [ ] Step 3: the first line of `lucubra doctor` starts with `ok       python`.
- [ ] Step 4: `lucubra init -w <folder>` ends with a `state-hash:` line.
- [ ] Step 5: `lucubra ingest -w <folder>` shows more than 0 files `done now` and no `waiting for a Python worker` line.
- [ ] Step 5: `lucubra search -w <folder> <a word from your notes>` prints `results:` with a number above 0.
- [ ] Step 6: the exact command from your app config, run in a terminal, waits silently until you press `Ctrl+C`.
- [ ] Step 6: you saved the config and fully quit and restarted the app.
- [ ] Step 7: the app lists a `lucubra` server with 11 tools.

If an AI agent did the setup for you, say so in your report, and still tick these yourself.

## The 20-minute script

Use one conversation for steps 2 to 8. Copy the prompts as written, and note how long each step takes and anything that surprised you.

1. Setup, 5 minutes. The checklist above.
2. Orient, 2 minutes. Type: "Call lucubra_orient and tell me exactly what it returned." You should get `"ok": true`, the number of indexed files, and a `host` block. Note `host.id` (for example `claude-desktop`) and `tier`. If `host.id` says `generic` but your app has its own page, that's a detection bug and worth reporting.
3. Onboarding, 2 minutes. Use the `onboard` prompt if your app shows MCP prompts, or type: "Start Lucubra onboarding for my study folder." Answer its questions. Note whether it asked in chat or in a form, and whether it asked you to upload anything Lucubra already has. It shouldn't.
4. Search, 2 minutes. Type: "Use Lucubra to search my notes for <a topic from your files>." You should get a short list of hits with file names. Note whether they're the right files.
5. Read, 2 minutes. Type: "Open the first result and summarise it in five lines." The summary has to match your file. Note whether the assistant called `lucubra_read` and whether the text was cut off (`truncated`).
6. Plan tier, 1 minute. On a paid plan, type: "Use the Lucubra tool lucubra_profile to set my plan_tier to paid, then call lucubra_orient again." You should see `"updated": ["plan_tier"]` and then `"tier": "paid"`. On a free plan, skip this and say so.
7. Quiz, 4 minutes. Use the `quiz` prompt or type: "Quiz me on <topic> from my notes with Lucubra. Ask five questions, one at a time." Answer two. Each question should come from your files, and the assistant should be able to say where. Note any question that isn't in your notes.
8. Wrap-up, 2 minutes. Use the `wrap-up` prompt or type: "Wrap up this Lucubra session." You should get a summary of at most 150 words and a tool result with `"status": "ended"`. A handoff file should appear in `<folder>/sessions/`.
9. Check the folder, 1 minute. Run `lucubra status -w <folder>` and confirm `unreadable lines: 0`.

If you have time: ask the assistant to read a photographed page with no text on it. Lucubra renders it to an image, and the assistant should transcribe it and save the result. Note whether your app could read the image, how long it took, and whether your plan's usage limit got in the way.

## Testing with an AI agent

A coding agent (Claude Code, Codex, Cursor and so on) can do most of a test pass for you, front to back. It can't click around inside your AI app, though, so the conversation steps of the script above stay with you. The split looks like this:

| Part | Who | What it covers |
|---|---|---|
| A. Setup | Agent | Getting-started steps 1 to 6, with every check |
| B. Server test | Agent | `scripts/smoke_install.py --full`: a whole study journey against the installed `lucubra`, the same calls an AI app makes |
| C. Developer tests | Agent, optional | The full Rust and Python test suites. Only for contributors; needs the Rust toolchain |
| D. In-app steps | You | Steps 2 to 8 of the 20-minute script, in your AI app |

Part B builds its own small study folder in a temporary directory: a Markdown note and a real PDF. It never touches your notes. Then it checks, in order:

- the Python workers are found
- both files are indexed and searchable
- the server lists 11 tools and 5 prompts, and `lucubra_orient` names your app
- search and read work over MCP
- onboarding, classification, a 7-day plan and accepting it, which writes the study scripts and the calendar file
- a practice question and its grading
- a study session from start to end, including the handoff file and the dashboard
- a clean event log at the end

It stops at the first check that fails and prints what it got instead.

Paste this into the agent, with your folder and app filled in:

```text
Run a full beta test of Lucubra (https://github.com/uncoalesced/lucubra) on
this computer and report back.
Study folder: <FULL PATH TO MY STUDY FOLDER>
AI app: <e.g. Claude Desktop> on plan <e.g. Free>

Part A - setup. Follow docs/getting-started.md steps 1 to 6 exactly.
After each step, run its check and show me the real output. If a check
fails, stop and tell me; don't work around it.

Part B - server test. Clone the repository (or download it as a zip) into a
temporary folder, then from inside it run:
    uv run --no-project python scripts/smoke_install.py --full
It uses the `lucubra` on PATH and its own temporary study folder. Show me its
whole output. Every line must start with "ok"; the last line must be
"full journey ok". If it prints FAIL, stop and show me that part.

Part C - only if I say "include developer tests": in the cloned repository run
    uv sync --locked
    cargo test --workspace --no-fail-fast
    uv run pytest
and give me the pass and fail counts. On Windows, if only the `corpus` test
fails with "landed outside notes/", set TMP and TEMP to the long form of the
temp folder (no "~1" in the path) and run it again.

Rules:
- Don't edit Lucubra's code, docs or tests, and don't change my study files.
- In the AI app's config add only the "lucubra" entry, after backing the file up.
- Use full absolute paths everywhere.
- Don't file GitHub issues yourself.

At the end, fill in the "What to record" table from TESTING.md with what you
saw (leave the in-app rows empty), and list steps 2 to 8 of "The 20-minute
script" for me to do myself in the AI app after a full restart.
```

When the agent finishes, restart your AI app, run steps 2 to 8 yourself, fill in the rows the agent left empty, and file the report. Say in the report that an agent did parts A to C.

## What to record

For every run, passed or failed:

| Item | Example |
|---|---|
| App and version | Claude Desktop 1.x, Cursor 2.x |
| Plan | Free, Pro, Max, Team, free local model |
| Operating system | Windows 11, macOS 15, Ubuntu 24.04 |
| Lucubra version and how you installed it | `lucubra 1.0.0-beta.1`, `uv tool install` |
| Who did the setup | You, or an AI agent (which one) |
| Model, if your app lets you choose | The name shown in the app |
| `host.id` and `tier` from `lucubra_orient` | `claude-desktop`, `free` |
| Steps that passed | 1, 2, 3, 4, 5, 7, 8 |
| Steps that failed | Step 5 |
| What you did and what you expected | One line each |
| The exact error | Copy and paste it rather than retyping. A screenshot is fine if you can't copy it |
| How long the slow steps took | Ingest 100 s, quiz step 4 min |
| Whether it happens every time | Yes, 3 of 3 |

Where to find logs:

- Lucubra writes its server log to standard error. Add `LUCUBRA_LOG=debug` to the app's `env` block for more detail.
- Your app keeps the MCP log. Each app page says where. Claude Desktop writes `mcp-server-lucubra.log` in its logs folder.
- The output of `lucubra status -w <folder>` and `lucubra doctor` is always worth pasting.

## Filing the report

1. Open <https://github.com/uncoalesced/lucubra/issues/new?template=host-report.yml>.
2. Fill in every field of the form from the table above.
3. Read any logs for personal information before attaching them.
4. File one issue per app and plan. Tested two apps? File two reports.
5. File successful runs too. A clean pass on an app tells us as much as a failure.

If you can't reach GitHub, send the same details to whoever invited you.

## Known issues

You don't need to report these again unless they behave differently for you.

- `lucubra reset` and `lucubra rebuild` clear the search index without saying so, and search returns `results: 0` until you run `lucubra ingest` again.
- Files in formats Lucubra doesn't know (`.mp4`, `.svg`) are skipped without a message.
- Paid plans start on Free budgets (answers capped at 2,000 tokens) until you set `plan_tier`.
- Photos and scans have no searchable text until the assistant transcribes them. In one real study folder, 185 of 305 files were like that.
