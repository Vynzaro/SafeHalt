"""Native package smoke tests for the full-screen interface (CI only)."""
import errno
import fcntl
import os
import pathlib
import pty
import select
import signal
import struct
import sys
import termios
import time


class Session:
    def __init__(self, argv, environment):
        self.pid, self.fd = pty.fork()
        self.output = bytearray()
        self.offset = 0
        self.waited = False
        size = struct.pack("HHHH", 32, 115, 0, 0)
        if self.pid == 0:
            fcntl.ioctl(0, termios.TIOCSWINSZ, size)
            os.execvpe(argv[0], argv, environment)
        fcntl.ioctl(self.fd, termios.TIOCSWINSZ, size)

    def read(self, timeout):
        if not select.select([self.fd], [], [], timeout)[0]:
            return False
        try:
            chunk = os.read(self.fd, 65536)
        except OSError as error:
            if error.errno == errno.EIO:
                return False
            raise
        self.output.extend(chunk)
        return bool(chunk)

    def expect(self, text):
        token = text.encode()
        deadline = time.monotonic() + 15
        while time.monotonic() < deadline:
            found = self.output.find(token, self.offset)
            if found >= 0:
                self.offset = found + len(token)
                return
            self.read(0.2)
        raise AssertionError(f"Missing {text!r}; terminal output: {bytes(self.output[-6000:])!r}")

    def send(self, key):
        os.write(self.fd, key)

    def finish(self, expected):
        deadline = time.monotonic() + 15
        while time.monotonic() < deadline:
            self.read(0.1)
            pid, status = os.waitpid(self.pid, os.WNOHANG)
            if pid:
                self.waited = True
                assert os.waitstatus_to_exitcode(status) == expected, bytes(self.output[-4000:])
                return
        raise AssertionError("Terminal session did not finish")

    def close(self):
        os.close(self.fd)
        if not self.waited:
            try:
                os.kill(self.pid, signal.SIGTERM)
            except ProcessLookupError:
                pass
            os.waitpid(self.pid, 0)


def environment(root, monochrome=False):
    env = os.environ.copy()
    env.update(TERM="xterm-256color", COLORTERM="truecolor")
    for key, name in [("XDG_CONFIG_HOME", "config"), ("XDG_DATA_HOME", "data"),
                      ("XDG_STATE_HOME", "state"), ("XDG_CACHE_HOME", "cache")]:
        env[key] = str(root / name)
    if monochrome:
        env["NO_COLOR"] = "1"
    else:
        env.pop("NO_COLOR", None)
    return env


def main():
    package = pathlib.Path(sys.argv[1])
    stage = pathlib.Path(sys.argv[2])
    wizard = stage / "wizard"
    destination = wizard / "bin"
    session = Session(["sh", str(package / "install.sh"), "--dest", str(destination)], environment(wizard))
    try:
        session.expect("Choose installation mode")
        session.send(b"\r")
        session.expect("Terms and scope")
        session.send(b"a")
        session.expect("Exact installation plan")
        session.send(b"i")
        session.expect("Installation complete")
        session.send(b"l")
        session.expect("Engine availability")
        session.send(b"\x1b[B")
        session.expect("passive capability inventory")
        session.send(b"q")
        session.finish(0)
        assert (destination / "safehalt-next").is_file()
        assert (wizard / "config/safehalt/safehalt.conf").is_file()
        assert b"\x1b[?1049h" in session.output
        assert b"\x1b[?1049l" in session.output
    finally:
        session.close()

    declined = stage / "declined"
    session = Session(["sh", str(package / "install.sh"), "--dest", str(declined / "bin")], environment(declined, True))
    try:
        session.expect("Choose installation mode")
        session.send(b"\r")
        session.expect("Terms and scope")
        session.send(b"d")
        session.finish(3)
        assert not declined.exists()
        assert b"\x1b[38;2;" not in session.output
    finally:
        session.close()

    portable = stage / "portable"
    session = Session(["sh", str(package / "install.sh"), "--mode", "portable"], environment(portable))
    try:
        session.expect("Choose installation mode")
        session.send(b"\r")
        session.expect("Terms and scope")
        session.send(b"a")
        session.expect("Persistence: none")
        session.send(b"i")
        session.expect("Installation complete")
        session.send(b"q")
        session.finish(0)
        assert not portable.exists()
    finally:
        session.close()

    print("Full-screen installer, XDG layout, portable mode, cancellation, navigation and terminal restoration verified.")


if __name__ == "__main__":
    main()
