# Troubleshooting

Start with the three quick checks below, then find your symptom. Most of the messages quoted here were copied from a real run on Windows 11 against a copy of a real study folder. If nothing here fits, file a report with the host-report form in [TESTING.md](../TESTING.md).

## Quick checks

```sh
lucubra --version
lucubra doctor
lucubra status -w <folder>
```

| Check | Healthy output |
|---|---|
| `lucubra --version` | `lucubra 1.0.0-beta.1` |
| `lucubra doctor` | First line starts with `ok       python`. `missing  oda` and `missing  blender` are normal unless you have `.dwg` or `.blend` files |
| `lucubra status -w <folder>` | `events skipped: 0` and `unreadable lines: 0` |

Healthy `doctor` output looks like this:

```text
ok       python -> C:\Users\you\AppData\Roaming\uv\tools\lucubra\Scripts\python.exe
missing  oda (DWG converter (ODA File Converter or LibreDWG dwg2dxf))
         install: Install ODA File Converter (https://www.opendesign.com/guestfiles/oda_file_converter) or LibreDWG (`dwg2dxf`) and add it to PATH (or set LUCUBRA_ODA_PATH).
missing  blender (Blender (headless .blend reader))
         install: Install Blender (https://www.blender.org/download/) and add `blender` to PATH (or set LUCUBRA_BLENDER_PATH).
```

## The install fails

`uv tool install --prerelease allow lucubra` ends with `No solution found` or says `lucubra` isn't in the package registry: the release hasn't reached PyPI yet. Download the wheel for your system from the [releases page](https://github.com/uncoalesced/lucubra/releases) and run `uv tool install path/to/the-file.whl`.

Without `--prerelease allow`, uv refuses the beta and reports that no version matches. Add the flag.

## `lucubra` is not recognised after installing

`lucubra : The term 'lucubra' is not recognized` (PowerShell) or `command not found` (macOS, Linux) means the folder uv installs programs into isn't on your `PATH`. Run `uv tool update-shell`, close the terminal, and open a new one. `uv tool dir --bin` prints that folder if you'd rather add it yourself.

## Python worker not found

Symptoms:

```text
missing  python (Python worker interpreter)
```

```text
worker unavailable: no Python found next to lucubra; set LUCUBRA_PYTHON to the interpreter
waiting for a Python worker: 2 files; they are extracted on the next ingest with a worker
```

`ingest` still exits successfully, but PDF, DOCX and PPTX files stay unread. In your AI app they show up as pending files that never return search results.

Lucubra looks for the interpreter in three places: the `LUCUBRA_PYTHON` variable, the folder the `lucubra` program sits in, and uv's tool folder (`%APPDATA%\uv\tools\lucubra` on Windows, `~/.local/share/uv/tools/lucubra` elsewhere). A normal `uv tool install` is found automatically. You usually land here because the program was installed some other way, for example with pipx or with a custom `UV_TOOL_DIR` that your AI app doesn't see.

Point Lucubra at the interpreter of the environment Lucubra was installed into:

```powershell
$env:LUCUBRA_PYTHON = "$(uv tool dir)\lucubra\Scripts\python.exe"
lucubra doctor
```

On macOS and Linux the interpreter is `$(uv tool dir)/lucubra/bin/python`. Once `doctor` shows `ok       python`, put the same variable in your AI app's `env` block (see the next section), because the app doesn't read your shell's variables.

If `LUCUBRA_PYTHON` names a file that doesn't exist (a placeholder copied from an example, say), Lucubra ignores it and carries on looking in the other two places, and `doctor` shows the interpreter it actually picked. If the file exists but is the wrong interpreter, you'll see something like:

```text
worker unavailable: worker at C:\Python311\python.exe did not answer a ping (worker_crashed: ...)
```

That interpreter is missing Lucubra's packages (`pypdfium2`, `python-docx`, `python-pptx`, `pdfplumber`, `ezdxf`, `pydicom`). Point the variable at the one inside the environment Lucubra was installed into.

## A host starts the server with an empty environment

Many AI apps, and the MCP Inspector, start servers with almost no environment variables, so anything you set in your terminal is gone. Two signs of this: the server uses a different data directory from the one you set (on Windows it quietly falls back to `%LOCALAPPDATA%\lucubra`), or the workers are missing in the app even though `doctor` is fine in your terminal.

Put every `LUCUBRA_*` variable you rely on in the app's `env` setting, next to `command` and `args`. The variables are `LUCUBRA_DATA_DIR`, `LUCUBRA_PYTHON`, `LUCUBRA_ODA_PATH`, `LUCUBRA_LIBREDWG_PATH`, `LUCUBRA_BLENDER_PATH` and `LUCUBRA_LOG`. With the Inspector, pass each one with `-e`:

```sh
npx -y @modelcontextprotocol/inspector --cli -e LUCUBRA_DATA_DIR=<data dir> <lucubra> mcp -w <folder> --method tools/list
```

Use absolute paths, and use the same data directory and folder you used for `lucubra ingest`. The search index lives in the data directory, so a different one looks like an empty index.

## Not a Lucubra workspace

```text
lucubra: E:\path\to\folder is not a Lucubra workspace; run `lucubra init` there first
```

Every command that opens a folder prints this, with exit status 1, when the folder was never set up. That includes `lucubra mcp`, so in an AI app it looks like a server that fails to start or disconnects straight away. Run `lucubra init -w <folder>`, and check that the `-w` path in your app config is absolute and points at the same folder.

## Search returns "results: 0"

`lucubra search` succeeds but prints only `results: 0`. Usually it's one of these:

1. The index is empty. `lucubra reset` and `lucubra rebuild` delete the search index along with the rest of the cache, and say nothing about it. Run `lucubra ingest -w <folder>` again.
2. The data directory changed. The index lives inside `LUCUBRA_DATA_DIR`, so a different data directory means an empty index.
3. The material is scanned. Photos and scanned pages have no text until the AI reads and transcribes them in a conversation. In one real study folder, 185 of 305 files were like that. `lucubra_orient` reports them as `needs_vision_files`.
4. The word isn't there. Search matches whole words by default: `entrepreneur` found nothing where `entrepreneurship` did. Try `--substring` (three or more characters per term) or a related word.

## Ingest takes a long time

The first ingest of 305 files with 480 scanned pages took between 98 and 108 seconds. Most of that is rendering scanned pages to images. Later runs skip files that are already indexed and finish in about a second. Run the first one in a terminal: an AI app may give up on a tool call long before it ends.

## Some files are never read

`scan` prints a format for each file. Files shown as `[unknown]` (`.mp4` and `.svg`, for example) are skipped, and `ingest` doesn't mention them. Convert them to PDF, DOCX or images if you want them included.

Revit (`.rvt`) and SketchUp (`.skp`) files can't be read at all. Export a PDF, IFC, DWG or images into `inbox/` instead.

A file that failed because it timed out or crashed the worker is tried again on the next `ingest`. After three such failures it's held, so one stubborn file doesn't slow every run; split or re-export it, and the changed file is tried afresh. Other failures, such as a corrupt or password-protected file, stay failed until the file changes.

## Lots of "conflict-named file left in place" lines

`init` and `project` list every file whose name looks like a sync-conflict copy. Browser duplicate downloads (`report (1).pdf`) and names ending in a number in brackets (`GST notes (06032026).pdf`) match too, so a big folder can print dozens of these. They're only warnings. Nothing is moved or deleted, and the final `state-hash:` line means the command finished.

## Command-line errors

| Message | Meaning |
|---|---|
| `lucubra: unknown argument 'foo'` followed by the command list | Mistyped command. Exit status 2 |
| `error: the following required arguments were not provided: <QUERY>...` | A required argument, such as the search words, is missing. Exit status 2 |
| `reset cancelled` | You didn't type `reset` at the prompt. Add `--yes` to skip it |

## The AI app doesn't show Lucubra

Work down this list. Most problems are one of the first three.

1. Use full paths: the full path to the `lucubra` program as the command, and the full path to your folder after `-w`.
2. Quit the app completely and start it again. Claude Desktop has to be quit from the tray or menu bar icon. Closing the window isn't enough.
3. Check the config file's syntax. A stray comma, or a single backslash in a Windows path inside JSON (it has to be `\\`), makes the app ignore the whole file without telling you.
4. Run the exact command and arguments from the config in a terminal. It should sit silently waiting for input; stop it with `Ctrl+C`. Any error it prints is what the app sees.
5. Read the app's MCP log. Each app page says where it is. Adding `"LUCUBRA_LOG": "debug"` to `env` makes Lucubra log more.
6. Compare the key names with your app's page. They differ: `mcpServers` for most apps, `servers` for older VS Code files, `[mcp_servers.<name>]` for Codex, `mcp_servers:` for Hermes.

## Answers are cut short

A response that doesn't fit its budget ends with `"truncated": true` and a `next_offset`, and the assistant should ask for the next part. If you pay for your AI plan and answers still feel short, Lucubra probably thinks you're on Free. Claude Desktop, Codex, Antigravity, Cursor, Windsurf, VS Code and Hermes all start on Free. Tell it once:

> Use the Lucubra tool lucubra_profile to set my plan_tier to paid.

or, as a raw tool call:

```json
{"name": "lucubra_profile", "arguments": {"action": "set", "field": "plan_tier", "value": "paid"}}
```

The budgets are:

| Tier | Orientation | Any other response | Wrap-up nudge after |
|---|---|---|---|
| Free | 1,000 tokens | 2,000 tokens | 25,000 tokens |
| Paid | 1,500 tokens | 6,000 tokens | 80,000 tokens |
| Local | 700 tokens | 1,500 tokens | 12,000 tokens |

## Tool errors in a conversation

A failed tool call returns `"ok": false`, a `code`, and a `fix` line that the assistant is told to follow. For example, a read with a made-up reference:

```text
{"ok":false,"code":"not_found","fix":"no file matches file_hash 'nope'; call lucubra_search or lucubra_ingest first", ...}
```

Real references look like `F:<first 8 characters of the file hash>/p:<page>` (or `h:`, `s:`, `x:`) and come from `lucubra_search`. If the assistant invents one, ask it to search again.

## The Inspector reports schema warnings

`tools/list --strict` in the MCP Inspector exits with status 6 and reports 7 errors and 112 warnings across the 11 tools (bare `true` item schemas and `"type": ["x", "null"]` arrays). Without `--strict` it prints a one-line summary and exits normally. These are known, and they only matter for apps that convert tool schemas into a stricter format. If an app connects but loses tools or arguments, mention it in your report.

## Disk space

480 scanned PDF pages produced 419 MB of rendered images, next to a 7 MB search index. By default these go into the data directory on your system drive. To put them elsewhere, set `LUCUBRA_DATA_DIR` before the first ingest, and give every AI app the same value.

## Start over

`lucubra reset -w <folder>` clears the derived state and keeps your files and event log (see [getting started](getting-started.md#reset)). Run `lucubra ingest -w <folder>` afterwards. To remove everything, delete `<folder>/.lucubra/` and the data directory, then run `uv tool uninstall lucubra`.
