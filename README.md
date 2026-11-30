<p align="center">
  <img src="docs/assets/banner.png" alt="Lucubra" width="800">
</p>

# Lucubra

Lucubra is a study engine that runs on your own computer. Point it at a folder of course material (PDFs, Office files, spreadsheets, EPUBs, CAD drawings, DICOM scans and more) and any AI app that speaks the Model Context Protocol (MCP) can search it, read it, plan your revision and quiz you from it. The AI only pulls in the parts it needs for the task at hand, so a whole semester's notes don't have to fit in one chat, and your files never leave the folder you picked.

> **Beta.** This is 1.0.0-beta.1, pre-release software for testing. Expect rough edges, keep a copy of your original files, and report problems through the issue templates.

## What it does

- Reads a whole folder. It finds every file, works out its format, pulls out the text, and tells you which files it couldn't read.
- Searches your notes. Results point at the exact file and page.
- Lets the AI read in layers: an overview of the whole folder, then a subject, then a unit, instead of loading everything at once.
- Plans and teaches. Study plans that fit your exams, eight teaching styles, practice questions grounded in your own notes, spaced review, mock exams and grade tracking.
- Keeps a plain-text log of every change inside your folder. You can read it, back it up or delete it.
- Works in a synced folder. Each device writes its own log, so Dropbox or OneDrive copies don't fight each other.

The only planned feature missing from this build is an optional vector search.

## Setup

Setup has two parts: install the `lucubra` program and index your folder, then add one entry to your AI app's settings. [Getting started](docs/getting-started.md) walks through it step by step, with a check after each step so you know it worked before you move on. It also has a ready-made prompt if you want an AI coding agent to do the setup for you.

The short version, if you've done this kind of thing before:

```sh
uv tool install --prerelease allow lucubra
lucubra doctor                         # first line must start with "ok       python"
lucubra init   -w <full path to your study folder>
lucubra ingest -w <full path to your study folder>
```

Then add `lucubra` (by its full path) with the arguments `mcp -w <full path to your study folder>` to your AI app, and restart the app completely. Each app has its own page with the exact config:

| App | Starts on plan tier | Page |
|---|---|---|
| Claude Desktop | Free | [docs/hosts/claude-desktop.md](docs/hosts/claude-desktop.md) |
| Claude Code | Paid | [docs/hosts/claude-code.md](docs/hosts/claude-code.md) |
| Codex | Free | [docs/hosts/codex.md](docs/hosts/codex.md) |
| Antigravity | Free | [docs/hosts/antigravity.md](docs/hosts/antigravity.md) |
| Cursor | Free | [docs/hosts/cursor.md](docs/hosts/cursor.md) |
| Windsurf | Free | [docs/hosts/windsurf.md](docs/hosts/windsurf.md) |
| VS Code Copilot | Free | [docs/hosts/vscode-copilot.md](docs/hosts/vscode-copilot.md) |
| LM Studio | Local | [docs/hosts/lm-studio.md](docs/hosts/lm-studio.md) |
| Hermes Agent | Free | [docs/hosts/hermes-agent.md](docs/hosts/hermes-agent.md) |
| Jan or Open WebUI | Local | [docs/hosts/jan-open-webui.md](docs/hosts/jan-open-webui.md) |
| Any other MCP app | Free | [docs/hosts/generic.md](docs/hosts/generic.md) |

In a new chat, ask the assistant to call `lucubra_orient`. It reports what's indexed and suggests what to do next.

Claude Desktop users can also install the `lucubra.mcpb` bundle from the releases page. You still need the `lucubra` program from the steps above to set up your folder first. Pre-built wheels and the bundle are attached to each GitHub pre-release, and `packaging/` has install scripts for Windows (`install.ps1`) and macOS or Linux (`install.sh`).

If something goes wrong, [troubleshooting](docs/troubleshooting.md) lists the messages people actually hit and what each one means.

## Plan tiers and response budgets

Lucubra caps the size of each response so a free plan or a small local model doesn't fill up halfway through a session. The caps depend on the tier:

| Tier | Orientation response | Other responses | Session total before wrap-up |
|---|---|---|---|
| Free | 1,000 tokens | 2,000 tokens | 25,000 tokens |
| Paid | 1,500 tokens | 6,000 tokens | 80,000 tokens |
| Local | 700 tokens | 1,500 tokens | 12,000 tokens |

Lucubra guesses the tier from the app's name, and it can't see what you pay for. If you're on a paid plan and answers feel short, ask the assistant to "use lucubra_profile to set my plan_tier to paid". Each app page shows the details.

## Privacy

Lucubra doesn't connect to the internet on its own. There's no telemetry and no update check. Everything it stores lives in your study folder and in one app-data folder on your computer.

Your material leaves the computer only when your AI app receives it through MCP, and from then on the app decides where it goes. For a cloud AI, that means the provider sees whatever the assistant reads, so don't connect a folder you wouldn't paste into that chat. Read [DATA_HANDLING.md](DATA_HANDLING.md) for every path Lucubra reads and writes, what can leave the machine, how long each item is kept and how to delete it. [PRIVACY.md](PRIVACY.md) is the short version.

## Documentation

- [Getting started](docs/getting-started.md)
- [Troubleshooting](docs/troubleshooting.md)
- [Testing](TESTING.md)
- [Data handling](DATA_HANDLING.md)
- [Architecture decision records](docs/adr/)
- [Accessibility](ACCESSIBILITY.md)
- [Security policy](SECURITY.md)
- [Terms](TERMS.md)
- [Changelog](CHANGELOG.md)

Some code comments mention design documents (SPEC, HOST_MATRIX and BUILD_PLAN) that live outside this repository. The decisions that matter to contributors are in the records under `docs/adr/`.

## Contributing

Contributions are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) covers the development setup, the checks CI runs and the commit conventions. Everyone taking part must follow the [Code of Conduct](CODE_OF_CONDUCT.md).

Use the issue templates for bugs and for problems with a particular AI app. Report security problems privately, as described in [SECURITY.md](SECURITY.md).

## Licence

Lucubra is licensed under the [Apache License, Version 2.0](LICENSE). See [NOTICE](NOTICE) for attribution.
