# SPDX-License-Identifier: GPL-3.0-only
"""Exercise all release decisions locally without creating a tag or publishing files."""
import hashlib
import io
import json
from pathlib import Path
import subprocess
import tarfile
import tempfile
import unittest
from unittest.mock import patch
import zipfile

import release


class ReleaseChecks(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.root = Path(scratch.name)
        self.version = release.tomllib.loads(Path("bridge/Cargo.toml").read_text())["package"]["version"]
        self.plan = {"version": self.version, "source": "a" * 40, "run": 4567}

    def test_build_identity(self):
        plan = self.root / "plan.json"
        plan.write_text(json.dumps(self.plan))
        build = {"head_sha": self.plan["source"], "head_branch": "development",
                 "head_repository": {"full_name": release.REPOSITORY},
                 "path": ".github/workflows/build.yml", "conclusion": "success"}
        jobs = {"total_count": 16, "jobs": [{"conclusion": "success"} for _ in range(16)]}

        def reply(path):
            return jobs if "/jobs?" in path else build

        def command(*args):
            if args[0] == "git":
                return str(plan)
            return "0.5.0"

        with patch.object(release, "CANDIDATE", plan), patch.object(release, "api", side_effect=reply), \
                patch.object(release, "command", side_effect=command), patch.object(subprocess, "run"), \
                patch.dict(release.os.environ, GITHUB_REPOSITORY=release.REPOSITORY,
                           GITHUB_REF="refs/heads/development"):
            self.assertEqual(release.candidate(), (self.version, "a" * 40, 4567))
            jobs["jobs"][-1]["conclusion"] = "skipped"
            with self.assertRaisesRegex(ValueError, "skipped"):
                release.candidate()
            build["head_sha"] = "b" * 40
            with self.assertRaisesRegex(ValueError, "requested revision"):
                release.candidate()

    def test_downloads(self):
        files = release.downloads("0.5.0")
        self.assertEqual(len(set(files.values())), 5)
        self.assertEqual(sum(name.endswith(".pkg") for name in files.values()), 2)
        text = release.notes("0.5.0", "a" * 40, 4567)
        for name in files.values():
            self.assertIn(f"/releases/download/v0.5.0/{name}", text)

    def test_only_a_queue_cancellation_can_resume_on_another_mac(self):
        source = self.plan["source"]
        build = self.plan["run"]
        completed = [{"name": "Build and test on " + cpu, "conclusion": "success"}
                     for cpu in ("x86_64", "arm64")]
        completed += [{"name": f"Platform {n}", "conclusion": "success"} for n in range(11)]
        image = {"name": "macos / " + release.ASSEMBLE, "conclusion": "cancelled", "steps": []}
        skipped = {"name": release.INSTALL + "Mac", "conclusion": "skipped"}
        original = completed + [image, skipped]
        mac = {"head_sha": "b" * 40, "head_branch": "development", "event": "push",
               "head_repository": {"full_name": release.REPOSITORY},
               "path": release.MAC_WORKFLOW, "conclusion": "success"}
        jobs = [{"name": release.ASSEMBLE, "labels": ["macos-15-intel"], "conclusion": "success"}]
        jobs += [{"name": release.INSTALL + runner + " Mac", "labels": [runner], "conclusion": "success"}
                 for runner in ("macos-15-intel", "xcode-27")]
        with patch.object(release, "api", return_value=mac), patch.object(release, "jobs_for", return_value=jobs), \
                patch.object(release, "command", return_value=json.dumps(self.plan)) as request, \
                patch.object(subprocess, "run"):
            def check():
                return release.verify_mac_recovery(source, build, original, 4568)

            self.assertEqual(check(), (4568, mac["head_sha"]))
            self.assertIn("/runs/4568", release.notes(self.version, source, build, check()))
            for item, field, value in [(image, "steps", [{"name": "Build"}]),
                                       (completed[0], "conclusion", "failure"), (jobs[2], "conclusion", "skipped"),
                                       (jobs[1], "labels", ["xcode-27"]), (mac, "conclusion", "failure"),
                                       (mac, "path", "elsewhere.yml")]:
                with patch.dict(item, {field: value}), self.assertRaises(ValueError):
                    check()
            request.return_value = json.dumps(dict(self.plan, source="c" * 40))
            with self.assertRaisesRegex(ValueError, "different inputs"):
                check()

    def test_only_one_copy_of_each_download_after_a_retry(self):
        names = {"installer": [], "source": []}
        rows = [{"name": n} for n in ["source", "installer", "screenshots", "screenshots"]]
        response = {"total_count": len(rows), "artifacts": rows}
        self.assertEqual(release.package_inputs(response, names).keys(), names.keys())
        for change in (rows[:1], rows + rows[:1]):
            with self.assertRaisesRegex(ValueError, "duplicated or missing"):
                release.package_inputs({"total_count": len(change), "artifacts": change}, names)
        with self.assertRaisesRegex(ValueError, "Incomplete"):
            release.package_inputs(dict(response, total_count=99), names)

    def test_archive_parts(self):
        base = "Runtime-Sources.tar"
        for number in [1, 3]:
            (self.root / f"{base}.part{number:03}").write_bytes(b"test")
        with self.assertRaisesRegex(ValueError, "parts"):
            release.mac_parts(self.root, base)
        (self.root / f"{base}.part002").write_bytes(b"missing piece")
        self.assertEqual(len(release.mac_parts(self.root, base)), 3)
        (self.root / base).write_bytes(b"duplicate")
        with self.assertRaises(ValueError):
            release.mac_parts(self.root, base)

    def test_checksums_and_unexpected_files(self):
        item = self.root / "program.pkg"
        item.write_bytes(b"original")
        release.write_checksums(self.root / "SHA256SUMS", {item.name: release.sha256(item)})
        release.verify_files(self.root, [item.name], True)
        with self.assertRaisesRegex(ValueError, "unexpected"):
            release.verify_files(self.root, [item.name])
        item.write_bytes(b"modified")
        with self.assertRaisesRegex(ValueError, "Checksum mismatch"):
            release.verify_files(self.root, [item.name], True)

    def test_runtime_source_inventories(self):
        files = {"RUNTIME-SOURCES.json": b"{}", "BUILDING.txt": b"Build instructions",
                 "sources/Qt/example.tar.xz": b"source", "runtime-manifest-arm64.json": b"[]"}
        files["SHA256SUMS"] = "".join(f"{hashlib.sha256(data).hexdigest()}  {name}\n"
                                      for name, data in files.items()).encode()
        windows = self.root / "Windows.zip"
        mac = self.root / "Mac.tar"

        def pack():
            with zipfile.ZipFile(windows, "w") as archive:
                for name, data in files.items():
                    archive.writestr(name, data)
            with tarfile.open(mac, "w") as archive:
                for name, data in files.items():
                    entry = tarfile.TarInfo(f"Mac/{name}")
                    entry.size = len(data)
                    archive.addfile(entry, io.BytesIO(data))

        pack()
        release.verify_runtime_sources([windows])
        release.verify_runtime_sources([mac], "arm64")
        pieces = [self.root / f"Mac.tar.part{n:03}" for n in (1, 2)]
        pieces[0].write_bytes(mac.read_bytes()[:777])
        pieces[1].write_bytes(mac.read_bytes()[777:])
        release.verify_runtime_sources(pieces, "arm64")
        with self.assertRaisesRegex(ValueError, "x86_64"):
            release.verify_runtime_sources([mac], "x86_64")
        files["sources/Qt/example.tar.xz"] = b"changed"
        pack()
        for paths, cpu in [([windows], None), ([mac], "arm64")]:
            with self.assertRaisesRegex(ValueError, "inventory"):
                release.verify_runtime_sources(paths, cpu)

    def test_draft_visibility_and_identity(self):
        title, tag, commit = "Pretty Finder™ 0.5.0", "v0.5.0", self.plan["source"]
        row = dict(id=45, name=title, tag_name=tag, target_commitish=commit, prerelease=False)
        with patch.object(release.time, "sleep") as pause, patch.object(release, "api") as lookup:
            lookup.side_effect = [[], [], [row]]
            self.assertEqual(release.release_record(tag, title, commit, after_create=True), row)
            self.assertEqual(pause.call_count, 2)
            lookup.side_effect = None
            lookup.return_value = []
            self.assertIsNone(release.release_record(tag, title, commit))
            with self.assertRaisesRegex(ValueError, "not listed"):
                release.release_record(tag, title, commit, after_create=True)
            lookup.return_value = row
            self.assertEqual(release.release_record(tag, title, commit, 45), row)
            lookup.assert_called_with("releases/45")
            for change in (dict(id=46), dict(name="Other"), dict(tag_name="v9"),
                           dict(target_commitish="b" * 40), dict(prerelease=True)):
                lookup.return_value = dict(row, **change)
                with self.assertRaises(ValueError):
                    release.release_record(tag, title, commit, 45)

    def test_draft_must_list_every_upload(self):
        assets = [{"name": "first", "size": 10, "digest": "sha256:" + "a" * 64, "state": "uploaded"}]
        files = {"first": (10, "a" * 64)}
        with patch.object(release.time, "sleep") as pause:
            responses = iter([[], assets])
            release.verify_draft_files(files, lambda: next(responses))
            pause.assert_called_once_with(2)
            with self.assertRaisesRegex(ValueError, "Missing"):
                release.verify_draft_files(files, lambda: [])
            pause.reset_mock()
            with self.assertRaisesRegex(ValueError, "different contents"):
                release.verify_draft_files(files, lambda: [dict(assets[0], size=20)])
            pause.assert_not_called()

    def test_uploaded_bytes(self):
        files = {"first": (10, "a" * 64), "second": (13, "b" * 64)}
        assets = [{"name": name, "size": size, "digest": "sha256:" + digest, "state": "uploaded"}
                  for name, (size, digest) in files.items()]
        release.verify_uploaded(files, assets)
        release.verify_uploaded(files, assets[:1], complete=False)
        for incomplete in [assets[1:], assets * 2, assets + [dict(assets[0], name="third")]]:
            with self.assertRaises(ValueError):
                release.verify_uploaded(files, incomplete)
        for change in ({"size": 0}, {"digest": "sha256:" + "d"*64}, {"state": "starter"}):
            with self.assertRaisesRegex(ValueError, "different contents"):
                release.verify_uploaded(files, [dict(assets[0], **change), assets[1]])

    def test_freebsd_package(self):
        revision = self.plan["source"]
        version = self.plan["version"]
        package = self.root / "prettyfinder.pkg"
        record = {"commit": revision, "machine": "amd64", "operating_system": "15.1-RELEASE-p2",
                  "version": version, "corresponding_source": release.source_name(version, revision)}
        deps = ["sqlite3", "qt6-base", "qt6-svg", "qt6-translations", "poppler-utils"]
        record["managed_packages"] = [f"{name} 2" for name in deps]
        binary = b"\x7fELF\x02\x01\x01\x09" + b"\x00" * 10 + b"\x3e\x00"
        docs = "usr/local/share/doc/prettyfinder/"
        parts = {"usr/local/bin/prettyfinder": binary, "usr/local/bin/prettyfinder-worker": binary,
                 docs + "BUILD-ENVIRONMENT.json": json.dumps(record).encode(),
                 docs + "LICENSES/AcWrd2Tx.txt": Path("bridge/acwrd2tx/LICENSE").read_bytes(),
                 docs + "LICENSE": b"GPL", docs + "NOTICE.md": b"Credits"}
        manifest = {"name": "prettyfinder", "origin": "deskutils/prettyfinder", "abi": "FreeBSD:15:amd64",
                    "prefix": "/usr/local", "version": version, "files": {"/"+p: "" for p in parts},
                    "deps": {name: {"version": "2"} for name in deps}}
        inventory = self.root / "CONTENTS.sha256"
        checksums = {p: hashlib.sha256(data).hexdigest() for p, data in parts.items()}
        release.write_checksums(inventory, checksums)
        for name in ["+COMPACT_MANIFEST", "+MANIFEST"]:
            parts[name] = json.dumps(manifest).encode()
        with tarfile.open(self.root / "payload.tar", "w") as archive:
            for name, data in parts.items():
                member = tarfile.TarInfo(name)
                member.size = len(data)
                archive.addfile(member, io.BytesIO(data))
        subprocess.run(["zstd", "-q", self.root / "payload.tar", "-o", package], check=True)
        release.verify_freebsd(package, inventory, version, revision, "15.1")
        with self.assertRaisesRegex(ValueError, "build record"):
            release.verify_freebsd(package, inventory, version, "b" * 40, "15.1")
        checksums["usr/local/bin/acwrd2tx"] = "a" * 64
        release.write_checksums(inventory, checksums)
        with self.assertRaisesRegex(ValueError, "extra command"):
            release.verify_freebsd(package, inventory, version, revision, "15.1")


if __name__ == "__main__":
    unittest.main()
