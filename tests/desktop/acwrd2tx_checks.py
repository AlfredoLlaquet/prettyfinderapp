# SPDX-License-Identifier: GPL-3.0-only
"""Exercise the embedded reader and the desktop's search controls on an installed worker."""

import argparse
import json
import os
from pathlib import Path
from queue import Empty, Queue
import struct
import subprocess
from tempfile import TemporaryDirectory
from threading import Thread


def dos_document(text):
    """Build a Word for DOS revision 4 file with separate character and paragraph runs."""
    body = text.encode("cp437")
    if not 0 < len(body) <= 128:
        raise ValueError("This sample holds 1 to 128 bytes of text.")
    data = bytearray(6 * 128)
    data[:6] = bytes.fromhex("31 be 00 00 00 ab")
    end = 128 + len(body)
    struct.pack_into("<I6H", data, 14, end, 3, 4, 4, 5, 5, 5)
    data[30:38] = b"TEST.STY"
    data[98:101] = b"tty"
    data[106] = 6
    data[116:121] = bytes([4, 1, 4, 0, 4])
    data[124] = 5
    struct.pack_into("<H", data, 126, 437)
    data[128:end] = body
    data[end:256] = b"\xdc" * (256 - end)
    for start, limit in [(256, end), (384, end + 1)]:
        struct.pack_into("<IIH", data, start, 128, limit, 0xffff)
        data[start + 127] = 1
    return bytes(data)


def edited_windows_document():
    """The current opening follows a discarded one on disk and contains a Word field."""
    data = bytearray(384)
    data[:4] = bytes([0x9b, 0xa5, 33, 0])
    data[6] = 2
    data[10] = 0x24
    original = b"Deleted. Done.\r\n"
    opening = b"\x13code\x14Hello\x15 "
    data.extend(original)
    struct.pack_into("<II", data, 24, 384, len(data))
    new_start = len(data)
    data.extend(opening)
    struct.pack_into("<I", data, 52, len(opening) + 7)
    # Word's piece table orders the two live fragments regardless of their positions on disk.
    struct.pack_into("<IH", data, 0x112, len(data), 36)
    data.extend(bytes([1, 2, 0, 0, 0, 2, 28, 0]))
    data.extend(struct.pack("<III", 0, len(opening), len(opening) + 7))
    for start in [new_start, 393]:
        data.extend(struct.pack("<HIH", 512, start, 0))
    struct.pack_into("<I", data, 32, len(data))
    data.extend(b"Outside the declared file.\r\n")
    return bytes(data)


def request(worker, operation, **payload):
    result = subprocess.run([str(worker), operation], input=json.dumps(payload).encode() + b"\n",
                            env=dict(os.environ, PATH=""), capture_output=True, timeout=30, check=True)
    events = [json.loads(line) for line in result.stdout.splitlines()]
    assert events and events[-1]["type"] == "done", (events, result.stderr)
    return events


def verify_documents(worker, root):
    dos = root / "-búsqueda 風.doc"
    edited = root / "Edits.doc"
    files = {dos: dos_document("First page.\r\n\r\n  Café\tniño café.  \r\n"),
             edited: edited_windows_document()}
    for path, data in files.items():
        path.write_bytes(data)
    for query, source, paragraphs, offset in [
        ("niño café", dos, ["First page.", "  Café\tniño café.  "], 7),
        ("Hello Done.", edited, ["Hello Done."], 0),
    ]:
        events = request(worker, "search", folder=str(root), query=query)
        summary = events[-1]
        assert summary["count"] == 1 and summary["errors"] == 0, events
        assert summary["warnings"] == summary["documentsScanned"] == 2, events
        warnings = [event for event in events if event["type"] == "warning"]
        assert {Path(warning["path"]) for warning in warnings} == set(files), warnings
        assert all(w["code"] == "word_recovery" and w["message"] for w in warnings), warnings
        hit, = [event for event in events if event["type"] == "match"]
        assert Path(hit["path"]) == source, hit
        assert hit["text"][hit["start"]:hit["start"] + hit["length"]] == query, hit
        assert (hit["blockStart"], hit["blockLength"]) == (offset, len(query)), hit
        selection = {key: hit[key] for key in ["path", "location", "blockStart", "blockLength", "revision"]}
        preview = request(worker, "preview", **selection)
        assert [block["text"] for block in preview[0]["blocks"]] == paragraphs, preview
        assert preview[0]["index"] + 1 == hit["location"]["paragraph"] == len(paragraphs), hit
        copied = request(worker, "preview", copyMatch=True, **selection)
        assert "".join(e["text"] for e in copied if e["type"] == "matchText") == query, copied

    # A qualified recovery still needs a warning even when no current paragraph matches.
    events = request(worker, "search", folder=str(root), query="Deleted|code|Outside|TEST.STY", regex=True)
    assert events[-1]["count"] == events[-1]["errors"] == 0 and events[-1]["warnings"] == 2, events
    assert all(path.read_bytes() == data for path, data in files.items())
    for path in files:
        path.unlink()

    protected = bytearray(edited_windows_document())
    protected[11] = 1
    (root / "encrypted.doc").write_bytes(protected)
    (root / "unknown.doc").write_bytes(b"Unrecognized data")
    (root / "truncated.doc").write_bytes(edited_windows_document()[:400])
    with (root / "oversized.doc").open("wb") as stream:
        stream.truncate((64 << 20) + 1)
    events = request(worker, "search", folder=str(root), query="Deleted")
    errors = {Path(e["path"]).stem: e["code"] for e in events if e["type"] == "error"}
    assert errors == {"encrypted": "encrypted_document", "unknown": "unsupported_document",
                      "truncated": "corrupt_document", "oversized": "resource_limit"}, events
    assert events[-1]["count"] == events[-1]["documentsScanned"] == 0, events
    assert events[-1]["errors"] == 4 and not events[-1].get("warnings"), events


def verify_controls(worker, root, action):
    # Bound the queue so that even a fast worker cannot finish before we ask it to pause.
    total = 12000
    (root / "matching.txt").write_bytes(b"needle\n" * total)
    events = Queue(maxsize=32)
    process = subprocess.Popen([str(worker), "search-live"], stdin=subprocess.PIPE, stdout=subprocess.PIPE)

    def read_output():
        for line in process.stdout:
            events.put(json.loads(line))
        events.put(None)

    def send(data):
        process.stdin.write(data + b"\n")
        process.stdin.flush()

    def receive():
        event = events.get(timeout=15)
        assert event and event["type"] != "error", event
        return event

    def read_until(kind):
        while True:
            event = receive()
            if event["type"] == kind:
                return event
            if event["type"] == "match":
                numbers.append(event["location"]["line"])
            else:
                assert event["type"] == "progress", event

    numbers = []
    reader = Thread(target=read_output, daemon=True)
    reader.start()
    try:
        send(json.dumps({"folder": str(root), "query": "needle", "pathPattern": "*.txt"}).encode())
        numbers.append(read_until("match")["location"]["line"])
        send(b"pause")
        read_until("paused")
        try:
            event = events.get(timeout=0.1)
        except Empty:
            pass
        else:
            raise AssertionError(f"Search sent an event while paused: {event}")
        if action == "disconnect":
            process.stdin.close()
        else:
            send(action.encode())
        if action == "resume":
            assert receive()["type"] == "resumed"
        summary = read_until("done")
        assert summary["count"] == len(numbers) and not summary["errors"], summary
        if action == "resume":
            assert not summary.get("canceled") and numbers == list(range(1, total + 1)), summary
        else:
            assert summary["canceled"] and 0 < len(numbers) < total, summary
        assert process.wait(timeout=10) == 0
    finally:
        if process.poll() is None:
            process.kill()
            process.wait(timeout=10)
        process.stdin.close()
        reader.join(timeout=1)
        process.stdout.close()


def verify_acwrd2tx(worker):
    with TemporaryDirectory() as temporary:
        root = Path(temporary)
        verify_documents(worker, root)
        for action in ("resume", "cancel", "disconnect"):
            verify_controls(worker, root, action)
    print("Embedded Word reader, recovery warnings, previews, copying and search controls passed")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--worker", type=Path, required=True)
    verify_acwrd2tx(parser.parse_args().worker.resolve())
