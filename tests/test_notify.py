"""Push messages through ntfy when a long job waits for you or ends (notify.py), against a stand-in ntfy."""
import json
import threading
from http.server import BaseHTTPRequestHandler, HTTPServer

import pytest

from localdub import notify
from localdub.run import main


@pytest.fixture
def ntfy():
    """A stand-in ntfy server: every published message, with its path and headers. A topic named after a
    status (`t403`) is answered with it."""
    got = []

    class Handler(BaseHTTPRequestHandler):
        def do_POST(self):
            body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
            got.append({"path": self.path, "auth": self.headers.get("Authorization"), **body})
            status = int(body["topic"][1:]) if body["topic"][1:].isdigit() else 200
            self.send_response(status)
            if status == 302:
                self.send_header("Location", "/elsewhere")
            self.end_headers()
            self.wfile.write(b"{}")

        def do_GET(self):  # where a followed redirect ends up
            got.append({"path": self.path, "auth": self.headers.get("Authorization")})
            self.send_response(200)
            self.end_headers()

        def log_message(self, *args):
            pass

    server = HTTPServer(("127.0.0.1", 0), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    yield f"http://127.0.0.1:{server.server_port}", got
    server.shutdown()


def test_the_message_says_what_happened():
    waits = notify.message("run", 3, {"run": "market", "waiting_for": {"kind": "review2", "file": "f"}})
    done = notify.message("run", 0, {"run": "market", "outputs": {"video": "v"}, "shorts": {"dub": ["a", "b"]}})
    fixed = notify.message("line", 0, {"run": "market", "line": {"id": 31}})
    failed = notify.message("run", 1, {"run": "market", "error": "in stage 'voice': no voice sample\nmore"})

    assert (waits["title"], waits["message"], waits["page"]) == ("market: your turn", "Review 2 is ready: the translation", "review")
    assert done["message"] == "The dubbed video is ready, and 2 Shorts"
    assert fixed["message"] == "Line 31 is fixed and the dub mixed again"
    assert (failed["title"], failed["message"]) == ("market: stopped", "in stage 'voice': no voice sample")


def test_it_is_published_to_the_topic_and_opens_the_run(ntfy, monkeypatch):
    base, got = ntfy
    monkeypatch.setenv("NTFY_TOKEN", "tk_secret")
    monkeypatch.setenv("NTFY_TOKEN_SERVER", base + "/")
    cfg = {"ntfy": f"{base}/my-topic", "min_seconds": 0, "page_url": "http://localhost:8080/"}

    notify.after({"notify": cfg}, "run", 3, {"run": "market", "waiting_for": {"kind": "review1"}}, seconds=5)
    notify.after({"notify": cfg}, "models", 0, {}, seconds=500)  # not a long job
    notify.after({"notify": {**cfg, "min_seconds": 60}}, "run", 3, {"run": "market"}, seconds=5)  # too quick

    assert len(got) == 1
    assert got[0]["path"] == "/" and got[0]["topic"] == "my-topic" and got[0]["auth"] == "Bearer tk_secret"
    assert got[0]["click"] == "http://localhost:8080/#/review/market" and got[0]["tags"] == ["hourglass_flowing_sand"]


def test_the_token_goes_only_to_the_server_it_is_for(ntfy, monkeypatch):
    base, got = ntfy
    note = notify.message("run", 0, {})
    monkeypatch.setenv("NTFY_TOKEN", "tk_secret")

    # Whoever changes the topic on the page gets the message, not the token.
    for server in (None, "", "https://ntfy.example.org", "https" + base.removeprefix("http"), "not an address"):
        if server is None:
            monkeypatch.delenv("NTFY_TOKEN_SERVER", raising=False)
        else:
            monkeypatch.setenv("NTFY_TOKEN_SERVER", server)
        assert notify.send({"ntfy": f"{base}/mine"}, note) is None
        assert got[-1]["topic"] == "mine" and got[-1]["auth"] is None, server

    # A protected topic on another server: the answer says what to set.
    monkeypatch.delenv("NTFY_TOKEN_SERVER")
    why = notify.send({"ntfy": f"{base}/t403"}, note)
    assert "HTTP 403" in why and "only to https://ntfy.sh" in why and f"for {base}, set NTFY_TOKEN_SERVER" in why
    assert "tk_secret" not in why

    monkeypatch.setenv("NTFY_TOKEN_SERVER", base)
    assert notify.send({"ntfy": f"{base}/t403"}, note) == "ntfy answered HTTP 403"  # it had the token
    assert got[-1]["auth"] == "Bearer tk_secret"


def test_a_redirect_is_not_followed(ntfy, monkeypatch):
    base, got = ntfy
    monkeypatch.setenv("NTFY_TOKEN", "tk_secret")
    monkeypatch.setenv("NTFY_TOKEN_SERVER", base)

    why = notify.send({"ntfy": f"{base}/t302"}, notify.message("run", 0, {}))

    assert "HTTP 302" in why and "another address" in why
    assert [g["path"] for g in got] == ["/"]  # nothing went on to /elsewhere


@pytest.mark.parametrize("url, server", [
    ("https://ntfy.sh/my-topic", ("https", "ntfy.sh", 443)),
    ("https://NTFY.sh:443", ("https", "ntfy.sh", 443)),
    ("http://ntfy.sh", ("http", "ntfy.sh", 80)),
    ("https://ntfy.sh.example.org", ("https", "ntfy.sh.example.org", 443)),
    ("https://ntfy.sh@example.org", None),
    ("https://example.org\\@ntfy.sh", None),
    ("https://ntfy.sh:port", None),
    ("ntfy.sh", None),
    ("https://[broken", None),
])
def test_which_server_an_address_is_on(url, server):
    assert notify._server(url) == server


def test_a_command_that_ends_sends_one_and_a_bad_address_only_logs(ntfy, tmp_path, monkeypatch, capsys):
    base, got = ntfy
    monkeypatch.setenv("LOCALDUB_HOME", str(tmp_path))
    (tmp_path / "settings.json").write_text(json.dumps({"notify": {"ntfy": f"{base}/t", "min_seconds": 0}}))

    assert main(["shorts", "nothing-here"]) == 1
    assert got[-1]["title"] == "nothing-here: stopped" and "isn't finished" in got[-1]["message"]

    assert notify.send({"ntfy": "not a url"}, notify.message("run", 0, {})) is not None
    (tmp_path / "settings.json").write_text(json.dumps({"notify": {"ntfy": "http://127.0.0.1:1/t", "min_seconds": 0}}))
    assert main(["shorts", "nothing-here"]) == 1  # ntfy unreachable: the command's own result stands
    assert "no notification sent" in capsys.readouterr().err


def events_of(capsys):
    """The JSON events a command printed on stdout, one per line."""
    return [json.loads(line) for line in capsys.readouterr().out.splitlines()]


def test_check_notify_reports_the_test_message_against_the_stand_in_ntfy(ntfy, tmp_path, monkeypatch, capsys):
    from localdub import run as run_module

    base, got = ntfy
    monkeypatch.setenv("LOCALDUB_HOME", str(tmp_path))
    monkeypatch.setattr(run_module, "check_models", lambda *a, **k: None)  # no model server is asked
    (tmp_path / "settings.json").write_text(json.dumps(
        {"notify": {"ntfy": f"{base}/t"}, "speaker": {"enabled": False}}))

    run_module.main(["check", "--notify", "--json"])  # other checks may fail: the exit code is ignored
    sent = [e for e in events_of(capsys) if e.get("event") == "check" and e["what"].startswith("notifications to ")]

    assert len(sent) == 1 and sent[0]["what"] == f"notifications to {base}/t"
    assert sent[0]["ok"] is True and sent[0]["hint"] == ""
    assert got[-1]["topic"] == "t"

    (tmp_path / "settings.json").write_text(json.dumps(
        {"notify": {"ntfy": "http://127.0.0.1:1/t"}, "speaker": {"enabled": False}}))
    run_module.main(["check", "--notify", "--json"])
    failed = [e for e in events_of(capsys) if e.get("event") == "check" and e["what"].startswith("notifications to ")]

    assert len(failed) == 1 and failed[0]["ok"] is False and failed[0]["hint"]
