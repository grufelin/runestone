"""Drive one Rune debug window through its Unix inspection socket."""

import json
import socket
import subprocess
import tempfile
import time
from contextlib import contextmanager
from pathlib import Path


class Window:
    def __init__(self, path):
        self.path = str(path)

    def call(self, method, **params):
        request = dict(jsonrpc="2.0", id=1, method=method, params=params)
        with socket.socket(socket.AF_UNIX) as client:
            client.settimeout(10)
            client.connect(self.path)
            client.sendall(json.dumps(request).encode() + b"\n")
            with client.makefile("rb") as stream:
                reply = json.loads(stream.readline())
        if "error" in reply:
            raise RuntimeError(reply["error"])
        return reply["result"]

    def elements(self):
        return self.call("tree")["tree"]["elements"]

    def wait(self, key, present=True, timeout=5):
        deadline = time.monotonic() + timeout
        while True:
            elements = self.elements()
            match = next((el for el in elements if el.get("key") == key), None)
            if bool(match) == present:
                return match
            if time.monotonic() >= deadline:
                keys = [el["key"] for el in elements if el.get("key")]
                raise AssertionError(f"expected {key=} {present=}, saw {keys}")
            time.sleep(0.04)

    def input(self, *events):
        return self.call("input", events=events, awaitFrame=True)

    def tap(self, key):
        self.input(dict(type="tap", key=key))

    def key(self, name):
        self.input(dict(type="key", name=name))


@contextmanager
def launch(binary, *args):
    with tempfile.TemporaryDirectory(prefix="rune-") as directory:
        path = Path(directory) / "window.sock"
        process = subprocess.Popen([binary, *args, "--inspect-socket", path])
        try:
            deadline = time.monotonic() + 30
            while not path.exists():
                if process.poll() is not None or time.monotonic() >= deadline:
                    raise RuntimeError(f"window failed to start, status {process.poll()}")
                time.sleep(0.05)
            window = Window(path)
            window.call("hello")
            yield window
        finally:
            process.terminate()
            try:
                process.wait(timeout=4)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait()
