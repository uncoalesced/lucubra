# SPDX-License-Identifier: Apache-2.0
# Engineered by uncoalesced
"""Tests for the worker line protocol."""

import io
import json
import os
import subprocess
import sys

import lucubra_workers
from lucubra_workers.limits import apply_memory_limit


def run(lines: str) -> list[dict]:
    out = io.StringIO()
    lucubra_workers.serve(io.StringIO(lines), out)
    return [json.loads(line) for line in out.getvalue().splitlines()]


def test_ping_returns_ok_with_request_id():
    assert run('{"id": "r1", "op": "ping"}\n') == [
        {"id": "r1", "ok": True, "worker": lucubra_workers.__version__}
    ]


def test_unknown_op_is_reported_and_does_not_stop_the_loop():
    responses = run('{"id": "r1", "op": "nope"}\n\n{"id": "r2", "op": "ping"}\n')
    assert responses[0]["ok"] is False
    assert responses[0]["error"]["code"] == "unknown_op"
    assert responses[1] == {"id": "r2", "ok": True, "worker": lucubra_workers.__version__}


def test_invalid_json_and_non_object_are_bad_requests():
    responses = run("not json\n[1, 2]\n")
    assert [r["error"]["code"] for r in responses] == ["bad_request", "bad_request"]
    assert all(r["id"] is None for r in responses)


def test_apply_memory_limit_in_subprocess():
    env = os.environ.copy()
    env["LUCUBRA_WORKER_MEM_MB"] = "2048"
    proc = subprocess.run(
        [
            sys.executable,
            "-c",
            "from lucubra_workers.limits import apply_memory_limit; print(apply_memory_limit())",
        ],
        env=env,
        capture_output=True,
        text=True,
        check=True,
    )
    assert proc.stdout.strip() in {"True", "False"}
    assert apply_memory_limit(0) is False


def test_worker_survives_lone_surrogate_in_output():
    # ezdxf decodes odd bytes with surrogateescape; the reply must still be written.
    script = (
        "import runpy, lucubra_workers\n"
        "lucubra_workers.handle = lambda r: "
        "{'id': r.get('id'), 'ok': True, 'text': 'a' + chr(0xDCFF)}\n"
        "runpy.run_module('lucubra_workers', run_name='__main__')\n"
    )
    env = os.environ.copy()
    paths = [os.path.abspath("python"), env.get("PYTHONPATH")]
    env["PYTHONPATH"] = os.pathsep.join(filter(None, paths))
    proc = subprocess.run(
        [sys.executable, "-c", script],
        input=b'{"id": 1, "op": "ping"}\n{"id": 2, "op": "ping"}\n',
        env=env,
        capture_output=True,
        check=True,
    )
    replies = [json.loads(line) for line in proc.stdout.decode("utf-8").splitlines()]
    assert [r["id"] for r in replies] == [1, 2]
    assert replies[0]["text"] == "a?"
