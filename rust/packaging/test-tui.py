"""Native package smoke tests for the full-screen interface (CI only)."""
import errno
import fcntl
import os
import pathlib
import pty
import re
import select
import signal
import struct
import sys
import termios
import time


def visible_text(output):
    """Reconstruct text cells from the ANSI cursor updates emitted by Ratatui."""
    rows, columns = 32, 115
    screen = [[" "] * columns for _ in range(rows)]
    row = column = 0
    text = bytes(output).decode("utf-8", errors="replace")
    index = 0
    while index < len(text):
        character = text[index]
        if character == "\x1b":
            match = re.match(r"\x1b\[([0-?]*)([ -/]*)([@-~])", text[index:])
            if not match:
                index += 2
                continue
            params, _, command = match.groups()
            values = [int(part) if part.isdigit() else 0 for part in params.split(";")]
            first = values[0] or 1
            if command in ("H", "f"):
                row = first - 1
                column = (values[1] if len(values) > 1 else 1) - 1
            elif command == "G":
                column = first - 1
            elif command == "d":
                row = first - 1
            elif command == "A":
                row -= first
            elif command == "B":
                row += first
            elif command == "C":
                column += first
            elif command == "D":
                column -= first
            elif (command == "J" and values[0] == 2) or (command == "h" and params == "?1049"):
                screen = [[" "] * columns for _ in range(rows)]
                row = column = 0
            elif command == "K" and 0 <= row < rows:
                for position in range(max(0, column), columns):
                    screen[row][position] = " "
            row = max(0, min(rows - 1, row))
            column = max(0, min(columns, column))
            index += len(match.group(0))
            continue
        if character == "\r":
            column = 0
        elif character == "\n":
            row = min(rows - 1, row + 1)
        elif character.isprintable() and row < rows and column < columns:
            screen[row][column] = character
            column += 1
        index += 1
    return "\n".join("".join(line) for line in screen)


class Session:
    def __init__(self, argv, environment):
        self.pid, self.fd = pty.fork()
        self.output = bytearray()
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
        deadline = time.monotonic() + 15
        while time.monotonic() < deadline:
            if text in visible_text(self.output):
                return
            self.read(0.2)
        raise AssertionError(f"Missing {text!r}; visible terminal:\n{visible_text(self.output)}")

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
        session.expect("Install mode")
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
        session.send(b"\x1b[<0;4;11M")
        session.expect("Live passive sample")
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
        session.expect("Install mode")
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
        session.expect("Install mode")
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
