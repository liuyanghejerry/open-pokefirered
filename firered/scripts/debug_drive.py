#!/usr/bin/env python3
"""Minimal driver for the firered debug-server JSON-line protocol.

Usage as a library:
    from debug_drive import DebugClient
    d = DebugClient(9100)
    d.cmd(cmd="step_frames", count=40)
    print(d.cmd(cmd="get_state")["data"])

Or run directly against an already-running server for a smoke check:
    python3 scripts/debug_drive.py [--port 9100]
"""
import json
import socket
import time


class DebugClient:
    def __init__(self, port=9100, host="127.0.0.1", connect_timeout=15.0):
        self.host, self.port = host, port
        self.sock = None
        self.f = None
        self._connect(connect_timeout)
        # Long synchronous commands (wait_until with a big frame budget)
        # legitimately take tens of seconds server-side; the connect
        # timeout must not apply to command round trips.
        self.sock.settimeout(180.0)
        self.f = self.sock.makefile("rw")

    def _connect(self, connect_timeout=15.0):
        deadline = time.time() + connect_timeout
        while True:
            try:
                self.sock = socket.create_connection(
                    (self.host, self.port), timeout=5)
                return
            except OSError:
                if time.time() > deadline:
                    raise
                time.sleep(0.2)

    def _reconnect(self):
        """Drop the (possibly wedged) connection and re-open one. The
        server reads requests one line at a time, so closing our side
        makes its reader hit EOF and accept the new connection fast."""
        self.close()
        self._connect(60)
        self.sock.settimeout(180.0)
        self.f = self.sock.makefile("rw")

    def cmd(self, **kw):
        """Send one JSON-line command, return the parsed response.
        Only read-only observations may retry after a lost response. Gameplay
        input and frame advances might already have executed server-side; their
        outcome must be inspected without silently issuing the command again."""
        line = json.dumps(kw) + "\n"
        for attempt in range(2):
            try:
                self.f.write(line)
                self.f.flush()
                # The server writes JSON and its newline separately. On Linux,
                # delayed ACK + Nagle otherwise adds ~40 ms to each request.
                # Arm after sending: sending first can reset quick-ACK mode.
                quick_ack = getattr(socket, "TCP_QUICKACK", None)
                if quick_ack is not None:
                    try:
                        self.sock.setsockopt(socket.IPPROTO_TCP, quick_ack, 1)
                    except OSError:
                        pass  # Optional transport optimization, no command retry.
                resp = self.f.readline()
                if not resp:
                    raise OSError("connection closed by peer")
                return json.loads(resp)
            except OSError as e:
                if kw.get("cmd") not in {"get_state", "get_map", "get_npcs"}:
                    self.close()
                    raise OSError(
                        f"outcome of {kw.get('cmd')!r} is unknown after transport "
                        "failure; command was not replayed") from e
                if attempt:
                    self.close()
                    raise
                print(f"[debug-drive] transport stall ({e!r}), "
                      f"reconnecting and retrying read-only request: {kw.get('cmd')}",
                      flush=True)
                self._reconnect()

    def close(self):
        # A makefile retains its own socket reference. Closing only sock
        # leaves the old server reader connected and blocks the next client.
        try:
            if self.f is not None:
                self.f.close()
        except OSError:
            pass
        finally:
            try:
                if self.sock is not None:
                    self.sock.close()
            except OSError:
                pass

    # ── convenience helpers ─────────────────────────────────────────
    def press(self, button):
        return self.cmd(cmd="press", button=button)

    def press_sequence(self, buttons):
        return self.cmd(cmd="press_sequence", buttons=list(buttons))

    def step(self, count):
        """Synchronously advance `count` frames; returns when done."""
        return self.cmd(cmd="step_frames", count=count)

    def drive(self, buttons, frames=None):
        """Queue buttons then step exactly len(buttons) (or `frames`) frames."""
        self.press_sequence(buttons)
        return self.step(frames if frames is not None else len(buttons))

    def state(self):
        return self.cmd(cmd="get_state")["data"]

    def npcs(self):
        return self.cmd(cmd="get_npcs")["data"]

    def map(self):
        return self.cmd(cmd="get_map")["data"]


if __name__ == "__main__":
    import argparse

    p = argparse.ArgumentParser()
    p.add_argument("--port", type=int, default=9100)
    args = p.parse_args()

    d = DebugClient(args.port)
    st = d.state()
    print("map={map} pos=({x},{y}) mode={mode} money={money}".format(**st))
    print("party:", st["party"])
    print("bag:", st["bag"])
    print("npcs:", [(n["script"], n["x"], n["y"]) for n in d.npcs()])
    d.close()
