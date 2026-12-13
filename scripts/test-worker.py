#!/usr/bin/env python3
"""Exercise actual kernel resource enforcement through the isolated worker."""
import socket
import time

PATH = "/run/anvil-worker.sock"


def connect():
    deadline = time.monotonic() + 15
    while time.monotonic() < deadline:
        s = socket.socket(socket.AF_UNIX)
        s.settimeout(3)
        try:
            s.connect(PATH)
            if s.recv(1) == b"Y":
                return s
        except OSError:
            pass
        s.close()
        time.sleep(0.25)
    raise RuntimeError("isolated worker never became ready")


def command(request, expected):
    with connect() as s:
        s.sendall(request)
        s.settimeout(15)
        assert s.recv(1) == expected
    time.sleep(0.5)


command(b"P", bytes([200]))
command(b"D", bytes([203]))
print("PASS: real tmpfs workspace rejected excess writes (ENOSPC)")

with connect() as s:
    s.sendall(b"M")
    assert s.recv(1) == b"Z"
    s.settimeout(15)
    try:
        result = s.recv(1)
    except ConnectionResetError:
        result = b""
    assert result == b"", "worker survived deliberate memory pressure"
command(b"P", bytes([200]))
print("PASS: real cgroup memory pressure terminated worker; fresh probe recovered")

with connect() as first:
    first.sendall(b"R")
    assert 1 <= first.recv(1)[0] <= 99
    with socket.socket(socket.AF_UNIX) as second:
        second.settimeout(1)
        try:
            second.connect(PATH)
            result = second.recv(1)
        except OSError:
            result = b""
        assert result != b"Y", "second worker incorrectly admitted"
    first.sendall(b"C")
    while True:
        reply = first.recv(1)
        assert reply, "worker closed before cancellation acknowledgement"
        if reply[0] >= 200:
            assert reply == bytes([201])
            break
command(b"P", bytes([200]))
print("PASS: exclusive worker, cancellation, and post-exit lock verification")
