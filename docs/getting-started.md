# Getting started with Lucubra

This guide takes you from a fresh computer to your first study conversation. Set aside about 15 minutes, plus however long the first indexing run takes on your folder (a few hundred files took about two minutes on a normal laptop).

Lucubra has two halves, and both have to work:

1. A command-line program, `lucubra`, that you install once and that reads your study folder.
2. An entry in your AI app's settings (Claude Desktop, Cursor and so on) that tells the app how to start `lucubra`.

Most failed setups go wrong in the gap between those two, so every step below ends with a check. If a check doesn't match, stop there and look the message up in [troubleshooting](troubleshooting.md). Carrying on past a failed check almost never fixes it, and it makes the real problem harder to find.

If you'd rather have an AI coding agent do this for you, skip to [Let an AI agent set it up](#let-an-ai-agent-set-it-up). Read the warning there first.

## Before you start

You need:

- Windows 10 or 11, macOS, or Linux.
- An AI app that can run a local MCP server. The [app list](#step-6-connect-your-ai-app) has a page for each supported one.
- Free disk space roughly equal to the size of your scanned PDFs and photos. Lucubra renders scanned pages to images so the AI can read them.
- A study folder. Any folder of notes works, for example `C:\Users\you\Documents\Study` or `~/Documents/Study`.

You don't need to install Python yourself. The installer, `uv`, fetches one.

## Step 1: Install uv

[uv](https://docs.astral.sh/uv/) is the tool that installs Lucubra and keeps it in its own isolated environment. Skip this step if `uv --version` already prints a version.

Windows (PowerShell):

```powershell
powershell -ExecutionPolicy ByPass -c "irm https://astral.sh/uv/install.ps1 | iex"
```

macOS or Linux:

```sh
curl -LsSf https://astral.sh/uv/install.sh | sh
```

Close the terminal and open a new one, so it picks up the new `PATH`.

You should see a version when you run:

```sh
uv --version
```

## Step 2: Install Lucubra

```sh
uv tool install --prerelease allow lucubra
```

`--prerelease allow` is needed because 1.0.0-beta.1 is a pre-release. Without it, uv says it can't find a matching version.

Then make sure the folder uv puts programs in is on your `PATH`:

```sh
uv tool update-shell
```

Close the terminal and open a new one again.

You should see `lucubra 1.0.0-beta.1` when you run:

```sh
lucubra --version
```

If the install fails with `No solution found` or `not found in the package registry`, the release isn't on PyPI yet. Download the wheel for your system from the [releases page](https://github.com/uncoalesced/lucubra/releases) and install that file instead:

```sh
uv tool install path/to/lucubra-1.0.0b1-<your platform>.whl
```

## Step 3: Check the extraction workers

Lucubra reads PDFs and Office files with a few Python helpers that the install brought along. Check that it can find them:

```sh
lucubra doctor
```

The first line has to start with `ok       python`:

```text
ok       python -> C:\Users\you\AppData\Roaming\uv\tools\lucubra\Scripts\python.exe
missing  oda (DWG converter (ODA File Converter or LibreDWG dwg2dxf))
missing  blender (Blender (headless .blend reader))
```

The `missing oda` and `missing blender` lines are fine. You only need those tools for AutoCAD `.dwg` and Blender `.blend` files.

If the first line says `missing  python`, fix it now: see [Python worker not found](troubleshooting.md#python-worker-not-found). Without the workers, PDFs and Word files are never read, and nothing will tell you so later on.

## Step 4: Set up your study folder

Use the full path to your folder. A short path like `Study` or `.` causes trouble later, because your AI app doesn't start in the same folder as your terminal.

Windows:

```powershell
lucubra init -w "C:\Users\you\Documents\Study"
```

macOS or Linux:

```sh
lucubra init -w ~/Documents/Study
```

You should see a few lines ending in `state-hash:` followed by a long hex string:

```text
workspace: C:\Users\you\Documents\Study
device: d-8d8b0a4c
projections: 1 written, 0 unchanged
state-hash: f16fbe8c8b043f8075b62cd5250666ae225dbfe86a80e5f229734eec211d01e6
```

`init` adds a few folders (`inbox/`, `subjects/`, `sessions/` and others), a hidden `.lucubra/` folder and an `AGENTS.md` file. It never moves or deletes your own files, and running it twice is safe. Lines that say `conflict-named file left in place` are warnings about file names like `notes (1).pdf`. Nothing is moved.

## Step 5: Index your material

Copy your notes into the folder if they aren't there yet. Anywhere inside it is fine; files dropped in `inbox/` count as new arrivals. Then run:

```sh
lucubra ingest -w "C:\Users\you\Documents\Study"
```

Do this in the terminal, not by asking the AI. A first run over hundreds of files takes minutes, and most AI apps give up on a tool call long before that.

It ends with lines like these:

```text
extraction: 295 done now, 0 already indexed, 0 failed or pending earlier
vision: 480 pages rendered, 0 already cached
```

Check two things:

- `done now` is more than 0.
- There is no line saying `waiting for a Python worker`. If there is, step 3 isn't really fixed.

Then try a search with a word you know is in your notes:

```sh
lucubra search -w "C:\Users\you\Documents\Study" photosynthesis
```

You should see `results:` with a number above 0. Scanned pages and photos have no searchable text until the AI reads them in a conversation, so if all your notes are scans, `results: 0` is expected at this point.

## Step 6: Connect your AI app

First, get the full path of the `lucubra` program. AI apps start programs without your terminal's settings, so a bare `lucubra` often isn't found.

Windows:

```powershell
(Get-Command lucubra).Source
```

macOS or Linux:

```sh
command -v lucubra
```

Every app needs the same two things: that path as the command, and `mcp -w <your study folder>` as the arguments. For an app that uses a JSON file, the entry looks like this (Windows paths need doubled backslashes inside JSON):

```json
{
  "mcpServers": {
    "lucubra": {
      "command": "C:\\Users\\you\\.local\\bin\\lucubra.exe",
      "args": ["mcp", "-w", "C:\\Users\\you\\Documents\\Study"]
    }
  }
}
```

If the file already lists other servers, add only the `"lucubra": { ... }` part inside the existing `mcpServers`. The exact file location and format for your app are on its page:

| App | Page |
|---|---|
| Claude Desktop (Free and paid) | [claude-desktop.md](hosts/claude-desktop.md) |
| Claude Code | [claude-code.md](hosts/claude-code.md) |
| Codex (CLI, IDE, ChatGPT desktop Codex tab) | [codex.md](hosts/codex.md) |
| Antigravity | [antigravity.md](hosts/antigravity.md) |
| Cursor | [cursor.md](hosts/cursor.md) |
| Windsurf | [windsurf.md](hosts/windsurf.md) |
| VS Code with GitHub Copilot | [vscode-copilot.md](hosts/vscode-copilot.md) |
| LM Studio | [lm-studio.md](hosts/lm-studio.md) |
| Hermes Agent | [hermes-agent.md](hosts/hermes-agent.md) |
| Jan and Open WebUI | [jan-open-webui.md](hosts/jan-open-webui.md) |
| Anything else | [generic.md](hosts/generic.md) |

Then quit the app completely and start it again. For Claude Desktop that means quitting from the tray or menu bar icon. Closing the window leaves it running with the old settings.

Before you open the app, it's worth running the exact command from your config in a terminal:

```powershell
& "C:\Users\you\.local\bin\lucubra.exe" mcp -w "C:\Users\you\Documents\Study"
```

It should sit there silently, waiting. That means it works; press `Ctrl+C` to stop it. If it prints an error instead, that's exactly what your AI app sees, and the app will usually just show the server as failed without saying why.

## Step 7: Your first conversation

In your AI app, the Lucubra server should be listed with 11 tools. Start with:

> Call lucubra_orient and tell me what it returned.

You should get back `"ok": true`, how many of your files are indexed, and a `host` block naming your app. On a fresh folder it suggests onboarding next. Say:

> Start Lucubra onboarding for my study folder.

The assistant asks a few questions about your course and exams. After that you can ask it to plan your week, teach a unit or quiz you from your notes.

If you pay for your AI plan, tell Lucubra once, or its answers will be shorter than they need to be:

> Use the Lucubra tool lucubra_profile to set my plan_tier to paid.

Everything Lucubra hands the AI, including page text and page images, is sent to that AI's provider as part of the conversation. Don't connect a folder with anything you wouldn't paste into that chat yourself.

## Let an AI agent set it up

You can hand this to Claude Code, Codex, Cursor or a similar coding agent. Agents are good at the typing. Where they go wrong is skipping a failed check or "fixing" a problem by editing things they shouldn't, and that's how a setup can look finished and still not work. So give the agent the rules along with the task. Paste this, with your own folder and app filled in:

```text
Set up Lucubra (https://github.com/uncoalesced/lucubra) on this computer.
Study folder: <FULL PATH TO MY STUDY FOLDER>
AI app to connect: <e.g. Claude Desktop>

Follow docs/getting-started.md in that repository step by step.
Rules:
- After each step, run its check and show me the actual output.
  If the output doesn't match what the guide says, stop and tell me.
  Don't skip a step and don't move on past a failed check.
- Use full absolute paths everywhere, both in commands and in the app config.
- `lucubra doctor` must print a first line starting with "ok       python"
  before you index anything.
- Run `lucubra ingest` yourself in the terminal. Don't ask the AI app to do it.
- In the app's config file, add only the "lucubra" entry. Don't remove or
  change other entries. Back the file up first.
- Before you finish, run the exact command and arguments from the app config
  in a terminal and confirm it waits silently (then stop it with Ctrl+C).
- Don't edit Lucubra's own files, don't install other MCP servers, and don't
  change my study files.
At the end, tell me which steps passed, show the config entry you added,
and tell me to fully quit and restart the app.
```

When it's done, do step 7 yourself. The agent can't see inside your AI app.

## What it reads

| Format | What happens |
|---|---|
| PDF | Text pages are indexed. Pages with almost no text (scans, photographed notes) are rendered to images for the AI to read |
| DOCX, PPTX | Text, tables and speaker notes |
| XLSX, CSV and related | Sheet summaries and ranges |
| JPG, JPEG, PNG | Rendered for the AI to read. No text is indexed until the AI transcribes them |
| Markdown, plain text, EPUB | Indexed as text |
| DXF, IFC, DICOM, STL and similar | Metadata and structure. `lucubra doctor` lists the extra tools some of these need |

Anything else (`.mp4`, `.svg` and so on) shows up in `scan` as `[unknown]` and is skipped. Two optional programs widen the list: ODA File Converter or LibreDWG for `.dwg` (`LUCUBRA_ODA_PATH` or `LUCUBRA_LIBREDWG_PATH`), and Blender for `.blend` (`LUCUBRA_BLENDER_PATH`).

If your folder lives in Google Drive, OneDrive or Dropbox, files that are online-only are counted but never downloaded.

## Everyday commands

```sh
lucubra scan -w <folder>       # find new and changed files (doesn't read them)
lucubra ingest -w <folder>     # scan, then read everything not yet indexed
lucubra status -w <folder>     # quick health check: look for "unreadable lines: 0"
lucubra search -w <folder> "input tax credit"
lucubra search -w <folder> --substring taxab --limit 5
lucubra project -w <folder>    # rebuild AGENTS.md, subject indexes and unit cards
lucubra doctor -w <folder>     # check tools, and retry files that were waiting on one
```

`ingest` prints a progress line every 50 files. `search` prints a reference like `F:b5721a5a/p:1` for each hit; that's what the AI passes to `lucubra_read` to open the page. `--substring` matches inside words and needs at least three characters per term. If you've edited a generated file such as a unit card, `project` keeps your version.

## The five prompts

Apps that show MCP prompts (usually behind a `/` or `+` menu) list these. In apps that don't, type the request on the right.

| Prompt | What it does | Or type |
|---|---|---|
| `onboard` | Looks at your folder, asks the missing profile questions, checks `inbox/` | "Start Lucubra onboarding for my study folder." |
| `study` | Agrees on study blocks, then teaches with checkpoints. Optional `subject`, `unit`, `style` | "Use Lucubra to start a study session on GST unit 1." |
| `plan` | Looks at your exams and commitments and proposes a schedule. Optional `days`, `focus` | "Use Lucubra to plan my next 7 days." |
| `quiz` | Practice questions from your own notes. Optional `subject`, `unit`, `mode` | "Quiz me on GST from my notes with Lucubra." |
| `wrap-up` | Writes a short summary and closes the session. Optional `reason` | "Wrap up this Lucubra session." |

The assistant should call `lucubra_orient` at the start of every conversation. It reports what's indexed, which pages still need the AI to read them, your profile, and what to do next.

## Dashboard and daily check-in

Lucubra keeps track of how you study: sessions and minutes per week against your plan, time per subject, mastery per unit, how well you're retaining things, how ready you are for each exam, how closely you followed the plan, and how long you usually focus.

You can see it in three places:

- `dashboard/index.html` in your folder, rebuilt after every session. It's a single file with no scripts and no network requests, so any browser opens it.
- The companion page: run `lucubra serve -w <folder>`, open the address it prints, and choose **Open the dashboard**.
- In conversation. The assistant reads the same numbers from `lucubra_status` and can chart them.

The companion page also has a daily check-in for sleep and energy. You can tell the assistant instead, for example "log my check-in: 7 hours, quality 4, energy 3". The sleep and retention view stays hidden until there are 30 days with both a check-in and review data. When it does appear, it says how many days it's based on, and that it shows a pattern in your data, not a cause.

## Teaching styles, study scripts and preferences

There are eight teaching styles: tutor, tester, explainer, socratic, drill, viva, exam simulation and revision. Each one sets the order of a session. The tutor style, for example, goes explain, check, advance, recap. Ask for a style when you start, or switch partway ("quiz me instead"); the new style kicks in from the next step.

When you accept a plan, Lucubra writes a study script for each day into `sessions/`, named after the date and the first unit. A script lists the timed blocks and breaks, links each unit card, and has 3 to 5 recall questions per block with the answers at the end. When the session ends, the handoff file compares the minutes you planned with the minutes you did.

You can also tell it how you like to learn: one question at a time, a block and break length, plain-language explanations, text that reads well aloud, or the language for explanations. The assistant saves these with `lucubra_profile` and Lucubra writes them to `PREFERENCES.md`. You can edit that file yourself. Your version is copied to `.lucubra/preserved/` before Lucubra rewrites it.

## Grades, a target CGPA and closing a term

Tell the assistant your grading scheme (a 10-point credit-weighted scheme is the default, and you can give your own mark bands), each subject's credits, and your results as they come in. `lucubra_status` then shows your SGPA per term and your CGPA.

Give it a target CGPA and it works out the grade and minimum marks each remaining subject needs this term. If the target is out of reach it says so, and shows the best CGPA you can still get. While a target is set, the planner gives more weight to subjects with more credits, since that's where an improvement moves your CGPA most.

At the end of a term:

```sh
lucubra term close -w <folder> --term "Semester 5"
```

This copies the generated files (indexes, unit cards, study scripts and the calendar file) into `archive/semester-5/` and leaves your own notes alone. A subject you failed carries over to the next term with its mastery and practice questions. Review cards for the other subjects retire, unless you add `--keep <subject>` to keep them on a slow schedule, say for a cumulative exam later. You can close a term only once.

## Past papers, mock tests and trusted sources

Give the assistant your past papers. It records each question with its year and marks under a unit, and `lucubra_status` shows how often each unit has come up, for example "asked in 4 of the last 5 years". That's a record of past papers, not a prediction. Units that come up often get a bit more planning time, and exam simulations follow the mix of units and question types in your papers.

Ask for a mock test ("make me a 3-hour mock paper for contracts") and Lucubra writes it to `exports/` as Markdown and as an HTML page you can print or save as PDF from your browser. Answer on paper, photograph the sheets into `inbox/`, and ask the assistant to mark it. Lucubra marks multiple-choice and other closed questions itself; written answers are marked against their rubrics. Check the assistant's reading of your handwriting before you confirm the marks.

`SOURCES.md` in your folder lists sites you trust, one per line, such as your university portal:

```text
- https://exams.myuniversity.edu (past papers)
```

The assistant checks this list before searching the web. Lucubra itself only downloads a file when you ask, only over HTTPS, and only from a listed site or its subdomains. It refuses anything else, including a listed site that redirects somewhere unlisted. Downloads land in `inbox/`.

## Reminders

Reminders are off until you turn them on, one type at a time: study blocks, review days and exam countdown. Each type you turn on adds alarms to `schedule/lucubra-plan.ics`; import or subscribe to that file in your calendar app. Review days are the days your review cards fall due.

In Claude Desktop and Claude Code, once a reminder is on, the assistant can also set up a scheduled task at your study time.

## Easier-to-read font

The companion page has an **Easier-to-read font** link. It switches to a font already on your device with wider letter, word and line spacing. Nothing is downloaded.

## Domain packs

Nine domain packs come built in: Commerce and finance, Computer science and IT, Mechanical and civil engineering, Electronics, Architecture, Medicine, Sciences and mathematics, Humanities and law, and Languages. The one used is picked from the programme in your profile. A pack adds question templates for the subject, study methods for its exam types (OSCE stations in Medicine, design juries in Architecture), one or two optional onboarding questions, and suggestions for MCP servers that work with the subject's software.

So if your folder has `.blend`, `.kicad_pcb` or `.ipynb` files, `lucubra_status` names an MCP server that would let the assistant work in that program. Lucubra only suggests it. It never installs or starts one, and it doesn't drive the software itself.

## Studying from your phone

You need a computer once to install Lucubra and build the study pack, and again whenever the pack should be rebuilt. Build it with the assistant (`lucubra_export` with action `pack`) or with **Rebuild the pack** on the companion page. The files go into `packs/`.

On your phone, add `packs/` to a Claude project or skill, a ChatGPT project, or a Gemini Gem from Google Drive, and study with that. At the end of a session the assistant writes a handoff block. Save it as a `.md` or `.txt` file in your folder's `inbox/` through a synced drive, and Lucubra picks it up the next time it runs on the computer.

If Hermes Agent runs on your computer, your phone can also reach the full engine through Hermes's messaging gateway (Telegram, WhatsApp and others). Lucubra keeps each reply under the 4096-character message limit. See [Hermes Agent](hosts/hermes-agent.md).

## Where data lives

| Data | Location |
|---|---|
| Your files | Your study folder, untouched |
| Event log, preserved edits, conflict copies | `<folder>/.lucubra/` (small text files, safe to sync) |
| Generated indexes | `<folder>/AGENTS.md`, `<folder>/subjects/` |
| State cache, search index, rendered page images, device id | The data directory, outside your folder |

The data directory is your system's local app-data folder for `lucubra`. Everything in it can be rebuilt from your study folder, so it never holds the only copy of anything you wrote.

Environment variables:

| Variable | Purpose |
|---|---|
| `LUCUBRA_DATA_DIR` | Move the data directory |
| `LUCUBRA_PYTHON` | Python interpreter for the extraction workers. Normally found automatically |
| `LUCUBRA_ODA_PATH`, `LUCUBRA_LIBREDWG_PATH` | DWG converter |
| `LUCUBRA_BLENDER_PATH` | Blender |
| `LUCUBRA_LOG` | Log detail for `lucubra mcp`, written to standard error. For example `LUCUBRA_LOG=debug` |

Many AI apps start servers with an almost empty environment. If you set any of these, put them in the `env` block of the app's config too, not only in your shell.

## Reset

```sh
lucubra reset -w <folder>          # asks you to type 'reset'
lucubra reset -w <folder> --yes
```

`reset` deletes your folder's state cache in the data directory and any generated file you haven't edited, then regenerates the generated files. It never touches your sources, notes, the event log, preserved edits or conflict copies. The search index lives in that cache too, so run `lucubra ingest` again afterwards. `lucubra rebuild -w <folder>` does the same to the cache and prints the new state hash.

To remove Lucubra completely, delete `<folder>/.lucubra/` and the data directory by hand, then run `uv tool uninstall lucubra`.
