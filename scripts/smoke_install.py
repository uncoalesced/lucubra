# SPDX-License-Identifier: Apache-2.0
# Engineered by uncoalesced
"""Smoke test for an installed Lucubra (M9 clean-install gate).

Runs the installed `lucubra` against a fresh workspace: version, init, doctor,
then an MCP stdio session that lists the tools and checks that the embedded
domain packs load (a programme of "MBBS" selects the medicine pack). Set
LUCUBRA_DATA_DIR to keep app state where you want it; by default it goes to a
temporary folder next to the workspace.

With --full it then runs a whole study journey against the server, the way an
AI app would: index a Markdown note and a real PDF (which needs the Python
workers), search and read them from the command line and over MCP, onboard,
classify, plan, accept the plan, practise, run a session and check the files
Lucubra writes. It stops at the first failed check and prints what it got.

    python scripts/smoke_install.py [--exe PATH] [--expect-version X.Y.Z] [--full] [--keep]
"""

from __future__ import annotations

import argparse
import datetime
import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

EXPECTED_TOOLS = 11
EXPECTED_PROMPTS = 5


def run(cmd: list[str], env: dict[str, str]) -> str:
    out = subprocess.run(cmd, capture_output=True, text=True, env=env, timeout=600)
    if out.returncode != 0:
        raise SystemExit(f"{' '.join(cmd)} failed ({out.returncode}): {out.stderr.strip()}")
    return out.stdout.strip()


def check(ok: bool, step: str, got: object) -> None:
    if not ok:
        raise SystemExit(f"FAIL {step}\n  got: {got}")
    print(f"ok   {step}")


class Mcp:
    def __init__(self, exe: str, workspace: Path, env: dict[str, str]) -> None:
        self.proc = subprocess.Popen(
            [exe, "mcp", "-w", str(workspace)],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
            text=True,
            encoding="utf-8",
            env=env,
        )
        self.next_id = 0

    def send(self, method: str, params: dict | None = None, notify: bool = False) -> dict | None:
        msg: dict = {"jsonrpc": "2.0", "method": method}
        if params is not None:
            msg["params"] = params
        if not notify:
            self.next_id += 1
            msg["id"] = self.next_id
        assert self.proc.stdin and self.proc.stdout
        self.proc.stdin.write(json.dumps(msg) + "\n")
        self.proc.stdin.flush()
        if notify:
            return None
        while True:
            line = self.proc.stdout.readline()
            if not line:
                raise SystemExit(f"MCP server closed before answering {method}")
            reply = json.loads(line)
            if reply.get("id") == self.next_id:
                if "error" in reply:
                    raise SystemExit(f"{method} failed: {reply['error']}")
                return reply["result"]

    def tool(self, name: str, args: dict) -> dict:
        result = self.send("tools/call", {"name": name, "arguments": args})
        assert result is not None
        envelope = json.loads(result["content"][0]["text"])
        if not envelope.get("ok", True) or result.get("isError"):
            raise SystemExit(f"FAIL {name} {json.dumps(args)}\n  got: {envelope}")
        return envelope

    def initialize(self, client: str) -> None:
        self.send(
            "initialize",
            {
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": {"name": client, "version": "1"},
            },
        )
        self.send("notifications/initialized", notify=True)

    def close(self) -> None:
        if self.proc.stdin:
            self.proc.stdin.close()
        try:
            self.proc.wait(timeout=20)
        except subprocess.TimeoutExpired:
            self.proc.kill()


def text_pdf(lines: list[str]) -> bytes:
    """A one-page PDF with real text, so extraction goes through the Python worker."""
    body = (
        "BT /F1 12 Tf 72 720 Td 16 TL "
        + " ".join(
            "(" + line.replace("\\", "\\\\").replace("(", "\\(").replace(")", "\\)") + ") '"
            for line in lines
        )
        + " ET"
    )
    objs = [
        b"<< /Type /Catalog /Pages 2 0 R >>",
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] "
        b"/Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>",
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>",
        b"<< /Length %d >>\nstream\n%s\nendstream" % (len(body), body.encode("latin-1")),
    ]
    out = bytearray(b"%PDF-1.4\n")
    offsets = []
    for i, obj in enumerate(objs, start=1):
        offsets.append(len(out))
        out += b"%d 0 obj\n%s\nendobj\n" % (i, obj)
    xref = len(out)
    out += b"xref\n0 %d\n0000000000 65535 f \n" % (len(objs) + 1)
    out += b"".join(b"%010d 00000 n \n" % o for o in offsets)
    out += b"trailer\n<< /Size %d /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n" % (len(objs) + 1, xref)
    return bytes(out)


def full_journey(exe: str, workspace: Path, env: dict[str, str]) -> None:
    print("--- full journey")
    doctor = run([exe, "doctor"], env).splitlines()
    check(doctor[0].startswith("ok       python"), "doctor finds the Python workers", doctor[0])

    inbox = workspace / "inbox"
    (inbox / "cells.md").write_text(
        "# Cell structure\n\nMitochondria release energy through respiration.\n"
        "Ribosomes build proteins from amino acids.\n",
        encoding="utf-8",
    )
    (inbox / "light.pdf").write_bytes(
        text_pdf(
            [
                "Photosynthesis converts light energy into chemical energy.",
                "Chlorophyll in the chloroplast absorbs red and blue light.",
                "The Calvin cycle fixes carbon dioxide into sugar.",
            ]
        )
    )

    ingest = run([exe, "ingest", "-w", str(workspace)], env)
    check("waiting for a Python worker" not in ingest, "ingest has a Python worker", ingest)
    summary = next((ln for ln in ingest.splitlines() if ln.startswith("extraction:")), "")
    check(
        summary.startswith("extraction: 2 done now") and "0 failed" in summary,
        "ingest reads the note and the PDF",
        summary,
    )
    hits = run([exe, "search", "-w", str(workspace), "chlorophyll"], env)
    check("light.pdf" in hits, "command-line search finds text inside the PDF", hits)

    mcp = Mcp(exe, workspace, env)
    try:
        mcp.initialize("claude-ai")
        tools = mcp.send("tools/list", {})
        prompts = mcp.send("prompts/list", {})
        assert tools is not None and prompts is not None
        check(len(tools["tools"]) == EXPECTED_TOOLS, "11 tools listed", len(tools["tools"]))
        check(
            len(prompts["prompts"]) == EXPECTED_PROMPTS,
            "5 prompts listed",
            [p["name"] for p in prompts["prompts"]],
        )

        orient = mcp.tool("lucubra_orient", {})
        host = orient["data"]["host"]
        check(host["id"] == "claude-desktop", "orient detects the host", host)
        check(orient.get("next") == "onboard", "orient suggests onboarding", orient.get("next"))

        found = mcp.tool("lucubra_search", {"query": "Calvin cycle"})["data"]["hits"]
        check(bool(found), "search over MCP finds the PDF", found)
        page = mcp.tool(
            "lucubra_read",
            {
                "action": "chunk",
                "file_hash": found[0]["file_hash"],
                "locator": found[0]["locator"],
            },
        )
        check("Calvin" in json.dumps(page["data"]), "read returns the page text", page["data"])

        exam_day = (datetime.date.today() + datetime.timedelta(days=30)).isoformat()
        for field, value in [
            ("level", "bachelors"),
            ("programme", "BSc Biology"),
            ("term_system", "semester"),
            ("current_term", "Semester 1"),
            ("subjects", [{"slug": "bio", "title": "BIO101 Biology"}]),
            ("exams", [{"id": "bio-final", "subject": "bio", "date": exam_day}]),
        ]:
            mcp.tool("lucubra_profile", {"action": "answer", "field": field, "value": value})
        print("ok   onboarding answers accepted")
        mcp.tool(
            "lucubra_submit",
            {
                "action": "classification",
                "classifications": [
                    {"path": "inbox/cells.md", "subject": "bio", "unit": "cells"},
                    {"path": "inbox/light.pdf", "subject": "bio", "unit": "photosynthesis"},
                ],
            },
        )
        print("ok   files classified into bio/cells and bio/photosynthesis")

        proposal = mcp.tool("lucubra_plan", {"action": "propose", "days": 7})
        plan_id = proposal["data"].get("plan_id")
        check(bool(plan_id), "plan proposed", proposal["data"])
        mcp.tool(
            "lucubra_plan", {"action": "accept", "plan_id": plan_id, "overcommit_confirmed": True}
        )
        scripts = sorted((workspace / "sessions").glob("SCRIPT_*.md"))
        check(bool(scripts), "accepting the plan writes study scripts", scripts)
        ics = workspace / "schedule" / "lucubra-plan.ics"
        check(ics.is_file() and "BEGIN:VCALENDAR" in ics.read_text("utf-8"), "calendar file", ics)

        created = mcp.tool(
            "lucubra_submit",
            {
                "action": "items",
                "unit": "bio/photosynthesis",
                "mode": "extended",
                "items": [
                    {
                        "type": "true_false",
                        "prompt": "The Calvin cycle fixes carbon dioxide into sugar.",
                        "answer": "true",
                    }
                ],
            },
        )
        item_id = created["data"]["created"][0]["item_id"]
        print("ok   practice item stored")
        queue = mcp.tool("lucubra_practice", {"action": "next", "mode": "extended", "limit": 5})
        check(
            any(q.get("item_id") == item_id for q in queue["data"]["queue"]),
            "practice queue offers the item",
            queue["data"],
        )
        graded = mcp.tool(
            "lucubra_practice", {"action": "answer", "item_id": item_id, "response": "true"}
        )
        check(graded["data"].get("correct") is True, "answer graded correct", graded["data"])

        mcp.tool("lucubra_session", {"action": "start", "units": ["bio/photosynthesis"]})
        mcp.tool(
            "lucubra_session",
            {"action": "step", "unit": "bio/photosynthesis", "minutes": 20},
        )
        ended = mcp.tool("lucubra_session", {"action": "end", "summary": "Light reactions done."})
        check(ended["data"].get("status") == "ended", "session ends", ended["data"])
        handoffs = sorted((workspace / "sessions").glob("SESSION_*.md"))
        check(bool(handoffs), "session handoff file written", handoffs)
        check((workspace / "dashboard" / "index.html").is_file(), "dashboard written", "missing")

        status = mcp.tool("lucubra_status", {})
        check(status.get("ok", True), "status answers", status)
    finally:
        mcp.close()

    log = run([exe, "status", "-w", str(workspace)], env)
    check("unreadable lines: 0" in log, "event log is clean", log)
    print("full journey ok")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", default="lucubra", help="lucubra executable (default: on PATH)")
    parser.add_argument("--expect-version", help="fail unless --version prints this version")
    parser.add_argument("--full", action="store_true", help="also run the whole study journey")
    parser.add_argument("--keep", action="store_true", help="keep the temporary workspace")
    args = parser.parse_args()
    exe = shutil.which(args.exe) or args.exe

    base = Path(tempfile.mkdtemp(prefix="lucubra-smoke-"))
    env = dict(os.environ)
    env.setdefault("LUCUBRA_DATA_DIR", str(base / "appdata"))
    workspace = base / "workspace"
    workspace.mkdir()
    try:
        version = run([exe, "--version"], env)
        print(version)
        if args.expect_version and version != f"lucubra {args.expect_version}":
            raise SystemExit(f"expected lucubra {args.expect_version}, got {version!r}")
        run([exe, "init", "-w", str(workspace)], env)
        print("init ok")
        print(run([exe, "doctor", "-w", str(workspace)], env).splitlines()[0])

        mcp = Mcp(exe, workspace, env)
        try:
            mcp.initialize("lucubra-smoke")
            listed = mcp.send("tools/list", {})
            assert listed is not None
            names = sorted(t["name"] for t in listed["tools"])
            if len(names) != EXPECTED_TOOLS:
                raise SystemExit(f"expected {EXPECTED_TOOLS} tools, got {len(names)}: {names}")
            print(f"tools: {len(names)}")
            mcp.tool("lucubra_profile", {"action": "answer", "field": "programme", "value": "MBBS"})
            status = mcp.tool("lucubra_status", {})
            pack = (status["data"].get("domain_pack") or {}).get("id")
            if pack != "medicine":
                raise SystemExit(f"domain packs did not load: domain_pack is {pack!r}")
            print("domain packs: ok (medicine)")
        finally:
            mcp.close()
        print("smoke install ok")

        if args.full:
            journey = base / "journey"
            journey.mkdir()
            run([exe, "init", "-w", str(journey)], env)
            full_journey(exe, journey, env)
    finally:
        if args.keep:
            print(f"kept: {base}")
        else:
            shutil.rmtree(base, ignore_errors=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
