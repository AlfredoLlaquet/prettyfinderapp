#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
"""Collect the tested downloads and compare every draft asset before publication."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import time
import tomllib
import zipfile

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
from installer_artifacts import read_checksums, sha256, write_checksums

REPOSITORY = "AlfredoLlaquet/prettyfinderapp"
API = f"repos/{REPOSITORY}"
CANDIDATE = Path(".github/release.json")
DIST = Path("dist")
RECEIPT = "PrettyFinder-build.sigstore.json"
MAC_INSTALLER = "macos-packages-universal-installer"
MAC_REQUEST = ".github/mac-source.json"
MAC_WORKFLOW = ".github/workflows/mac-installer.yml"
ASSEMBLE = "Combine the Intel and Apple silicon builds into a universal disk image"
INSTALL = "Test the downloaded disk image on a clean "
FAMILIES = {"14.4": "14", "15.1": "15"}


def require(ok, message):
    if not ok:
        raise ValueError(message)


def command(*args):
    return subprocess.check_output(args, text=True).strip()


def api(path):
    return json.loads(command("gh", "api", f"{API}/{path}"))


def jobs_for(run):
    page = api(f"actions/runs/{run}/jobs?per_page=100")
    require(page["total_count"] == len(page["jobs"]), "Incomplete list of test jobs.")
    return page["jobs"]


def verify_mac_recovery(revision, run, original, recovery):
    """Only a cancellation before disk assembly can be completed in a separate run."""
    completed = [j for j in original if j["conclusion"] == "success"]
    cancelled = [j for j in original if j["conclusion"] == "cancelled"]
    skipped = [j for j in original if j["conclusion"] == "skipped"]
    require(len(original) == 15 and len(completed) == 13 and len(cancelled) == len(skipped) == 1
            and cancelled[0]["name"].endswith(ASSEMBLE) and not cancelled[0]["steps"]
            and INSTALL in skipped[0]["name"]
            and all(any(j["name"].endswith("Build and test on " + cpu) for j in completed)
                    for cpu in ("arm64", "x86_64")), "Unexpected failure in the original build.")
    require(type(recovery) is int and recovery > 0 and recovery != run, "Invalid Mac packaging run.")
    mac = api(f"actions/runs/{recovery}")
    commit = mac["head_sha"]
    require(mac["head_repository"]["full_name"] == REPOSITORY and mac["path"] == MAC_WORKFLOW
            and mac["head_branch"] == "development" and mac["conclusion"] == "success"
            and mac["event"] == "push", "Unverified Mac packaging run.")
    subprocess.run(["git", "merge-base", "--is-ancestor", commit, "HEAD"], check=True)
    request = json.loads(command("git", "show", f"{commit}:{MAC_REQUEST}"))
    require(request["source"] == revision and request["run"] == run,
            "The Mac installer used different inputs.")
    jobs = jobs_for(recovery)
    expected = {ASSEMBLE: "macos-15-intel", INSTALL + "macos-15-intel Mac": "macos-15-intel",
                INSTALL + "xcode-27 Mac": "xcode-27"}
    require(len(jobs) == 3 and {j["name"] for j in jobs} == expected.keys()
            and all(j["conclusion"] == "success" and expected[j["name"]] in j["labels"] for j in jobs),
            "The Mac disk must pass assembly and both clean installation tests.")
    return recovery, commit


def candidate():
    plan = json.loads(CANDIDATE.read_text())
    version, revision, run = plan["version"], plan["source"], plan["run"]
    require(re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", version) and re.fullmatch(r"[0-9a-f]{40}", revision)
            and type(run) is int and run > 0, "Invalid release version, source commit or build number.")
    require(os.environ["GITHUB_REPOSITORY"] == REPOSITORY and os.environ["GITHUB_REF"] == "refs/heads/development",
            "Only the project’s working branch can publish packages.")
    require(tomllib.loads(Path("bridge/Cargo.toml").read_text())["package"]["version"] == version,
            "The application and release versions differ.")
    subprocess.run(["git", "merge-base", "--is-ancestor", revision, "HEAD"], check=True)
    permitted = {"README.md", "BETTER_AGENTS.md", str(CANDIDATE), ".github/workflows/release.yml",
                 ".github/publication/release.py", ".github/publication/test_release.py"}
    if "mac_run" in plan:
        permitted.update({MAC_REQUEST, MAC_WORKFLOW, ".github/workflows/build.yml", ".github/workflows/macos.yml"})
    changed = set(command("git", "diff", "--name-only", revision, "HEAD").splitlines())
    require(changed <= permitted, f"Application or packaging changed after testing: {changed - permitted}")
    build = api(f"actions/runs/{run}")
    require(build["head_sha"] == revision and build["head_branch"] == "development"
            and build["head_repository"]["full_name"] == REPOSITORY
            and build["path"] == ".github/workflows/build.yml",
            "The specified build does not match the requested revision.")
    jobs = jobs_for(run)
    if "mac_run" in plan:
        require(build["conclusion"] == "failure", "Check the interrupted run before recovering it.")
        return version, revision, run, verify_mac_recovery(revision, run, jobs, plan["mac_run"])
    require(build["conclusion"] == "success" and len(jobs) >= 16
            and all(job["conclusion"] == "success" for job in jobs),
            "A release needs a complete run including the installation tests. Check for skipped jobs.")
    return version, revision, run


def downloads(version):
    return {
        "FreeBSD 14.4 and 14.5, amd64": f"prettyfinder-{version}-FreeBSD-14-amd64.pkg",
        "FreeBSD 15.1, amd64": f"prettyfinder-{version}-FreeBSD-15-amd64.pkg",
        "Linux, x86_64": f"PrettyFinder-{version}-Linux-x86_64.flatpak",
        "Windows x64 and Windows 11 on Arm": f"PrettyFinder-{version}-Windows-x64-Setup.exe",
        "macOS 15, Intel and Apple silicon": f"PrettyFinder-{version}-macOS-Universal.dmg",
    }


def source_name(version, revision):
    return f"prettyfinder-{version}-source-{revision}.tar.gz"


def fetch(item, folder, run, revision):
    """Check the Actions archive before reading any of its contents."""
    row = item["workflow_run"]
    require(not item["expired"] and row["id"] == run and row["head_sha"] == revision,
            f"Missing or mismatched build for {item['name']}")
    target = folder / "download.zip"
    for delay in (0, 5, 15):
        time.sleep(delay)
        with target.open("wb") as stream:
            result = subprocess.run(["gh", "api", f"{API}/actions/artifacts/{item['id']}/zip"], stdout=stream)
        if result.returncode == 0 and item["digest"] == "sha256:" + sha256(target):
            break
    else:
        raise ValueError(f"Could not verify the download of {item['name']}.")
    with zipfile.ZipFile(target) as archive:
        for entry in archive.infolist():
            require(re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_.+-]*", entry.filename)
                    and 0 < entry.file_size < 2**31, f"Unexpected download: {entry.filename}")
            with archive.open(entry) as src, (folder / entry.filename).open("xb") as dst:
                shutil.copyfileobj(src, dst, 1024 * 1024)
    target.unlink()


def verify_files(folder, names, sums=False):
    expected = set(names)
    if sums:
        entries = read_checksums(folder / "SHA256SUMS")
        require(set(entries) == expected, f"Wrong names in {folder}/SHA256SUMS")
        for name, value in entries.items():
            require(sha256(folder / name) == value, f"Checksum mismatch: {name}")
        expected.add("SHA256SUMS")
    actual = {f.name for f in folder.iterdir()}
    require(actual == expected, f"Missing or unexpected downloads: {actual ^ expected}")


def verify_freebsd(package, inventory, version, revision, system):
    """Read each member in memory without installing the package or running scripts."""
    rows = {}
    for line in inventory.read_text().splitlines():
        value, name = line.split("  ", 1)
        require(name.startswith("usr/local/") and name not in rows and ".." not in name.split("/"),
                f"Unexpected installed path {name}")
        rows[name] = value
    executables = {"usr/local/bin/prettyfinder", "usr/local/bin/prettyfinder-worker"}
    docs = "usr/local/share/doc/prettyfinder"
    required = executables | {f"{docs}/LICENSE", f"{docs}/NOTICE.md", f"{docs}/LICENSES/AcWrd2Tx.txt",
                              f"{docs}/BUILD-ENVIRONMENT.json"}
    require(required <= rows.keys() and {n for n in rows if n.startswith("usr/local/bin/")} == executables,
            "The package is missing files or supplies an extra command.")
    require(rows[f"{docs}/LICENSES/AcWrd2Tx.txt"] == sha256(Path("bridge/acwrd2tx/LICENSE")),
            "The installed AcWrd2Tx license differs from the original.")
    manifests = {}
    seen = set()
    with tempfile.TemporaryFile() as output:
        subprocess.run(["zstd", "-dc", package], stdout=output, check=True)
        output.seek(0)
        with tarfile.open(fileobj=output, mode="r:") as archive:
            for member in archive:
                if member.isdir():
                    continue
                name = member.name.removeprefix("./").removeprefix("/")
                require(member.isfile() and name not in seen, f"Invalid package entry: {member.name}")
                seen.add(name)
                with archive.extractfile(member) as f:
                    if name in {"+MANIFEST", "+COMPACT_MANIFEST"}:
                        manifests[name] = json.load(f)
                        continue
                    data = f.read()
                require(rows.get(name) == hashlib.sha256(data).hexdigest(), f"Installed bytes differ for {name}")
                if name in executables:
                    require(data[:8] == b"\x7fELF\x02\x01\x01\x09" and data[18:20] == b"\x3e\x00",
                            f"Expected FreeBSD amd64 executable: {name}")
                if name == f"{docs}/BUILD-ENVIRONMENT.json":
                    receipt = json.loads(data)
    require(seen == rows.keys() | {"+MANIFEST", "+COMPACT_MANIFEST"}, "Incomplete package inventory.")
    require((receipt["commit"], receipt["version"], receipt["corresponding_source"], receipt["machine"]) ==
            (revision, version, source_name(version, revision), "amd64"), "FreeBSD build record disagrees.")
    require(system + "-RELEASE" in receipt["operating_system"], "Wrong FreeBSD build system.")
    installed = dict(line.split(" ", 1) for line in receipt["managed_packages"])
    require(set(installed) == {"qt6-base", "qt6-svg", "qt6-translations", "sqlite3", "poppler-utils"},
            "Unexpected FreeBSD dependencies.")
    for info in manifests.values():
        require(info["name"] == "prettyfinder" and info["version"] == version
                and info["abi"] == f"FreeBSD:{FAMILIES[system]}:amd64" and info["prefix"] == "/usr/local"
                and info["origin"] == "deskutils/prettyfinder", "Unexpected FreeBSD package identity.")
        require({name: row["version"] for name, row in info["deps"].items()} == installed,
                "The FreeBSD package and installed dependency versions differ.")
    require(set(manifests["+MANIFEST"]["files"]) == {"/" + name for name in rows},
            "FreeBSD manifest and installed paths disagree.")


def mac_parts(folder, base):
    names = sorted(f.name for f in folder.iterdir())
    require(names and (names == [base] or names == [f"{base}.part{n:03}" for n in range(1, len(names)+1)]),
            f"Missing or unexpected parts for {base}")
    return names


def verify_runtime_sources(paths, cpu=None):
    """Compare every library source and build recipe with the builder's inventory."""
    expected, actual = {}, {}
    seen = set()

    def check(name, stream):
        require(name and name not in seen, f"Duplicate source entry: {name}")
        seen.add(name)
        if name == "SHA256SUMS":
            for line in stream.read().decode("utf-8").splitlines():
                digest, path = line.split("  ", 1)
                require(path not in expected, f"Repeated checksum for {path}")
                expected[path] = digest
        else:
            actual[name] = hashlib.file_digest(stream, "sha256").hexdigest()

    if cpu:
        prefix = paths[0].name.split(".tar")[0] + "/"
        with tempfile.TemporaryFile() as joined:
            if len(paths) > 1:
                for part in paths:
                    with part.open("rb") as source:
                        shutil.copyfileobj(source, joined, 1024 * 1024)
                joined.seek(0)
            with tarfile.open(paths[0], fileobj=joined if len(paths) > 1 else None) as archive:
                for item in archive:
                    if item.isdir():
                        continue
                    require(item.isfile() and item.name.startswith(prefix), f"Unexpected Mac source: {item.name}")
                    with archive.extractfile(item) as source:
                        check(item.name[len(prefix):], source)
        require(f"runtime-manifest-{cpu}.json" in actual, f"Missing {cpu} library list.")
    else:
        with zipfile.ZipFile(paths[0]) as archive:
            for item in archive.infolist():
                with archive.open(item) as source:
                    check(item.filename, source)
    require({"BUILDING.txt", "RUNTIME-SOURCES.json"} <= actual.keys() and actual == expected,
            f"The library sources differ from the inventory in {paths[0].name}.")
    print(f"Verified {len(actual)} files inside {paths[0].name}.")


def verify_source(archive, revision, linux=False):
    prefix = "sources/manifest/source/" if linux else f"prettyfinder-{revision[:12]}/"
    with tarfile.open(archive, "r:*") as stream:
        require(stream.extractfile(prefix + "SOURCE-REVISION.txt").read().decode().strip() == revision,
                f"Wrong source in {archive.name}")
        names = {m.name for m in stream}
        require(any(n.startswith(prefix + "vendor/") for n in names)
                and prefix + "bridge/acwrd2tx/src/main.rs" not in names, "Wrong Rust sources.")
        for path in [".cargo/config.toml", "bridge/Cargo.lock", "bridge/acwrd2tx/LICENSE",
                     "bridge/acwrd2tx/src/lib.rs", "desktop/qt/RSC_PrettyFinder_ico.png"]:
            require(prefix + path in names, f"Missing {path}")
            if not path.startswith(".cargo/"):
                require(stream.extractfile(prefix + path).read() == Path(path).read_bytes(),
                        f"Archived source differs: {path}")


def package_inputs(artifacts, targets):
    require(artifacts["total_count"] == len(artifacts["artifacts"]), "Incomplete list of downloads.")
    # A repeated test may save another set of screenshots under the same name.
    # Each package and source archive must still have exactly one origin.
    inputs = [row for row in artifacts["artifacts"] if row["name"] in targets]
    by_name = {row["name"]: row for row in inputs}
    require(len(inputs) == len(by_name) and by_name.keys() == targets.keys(),
            "A release download is duplicated or missing.")
    return by_name


def collect(version, revision, run, mac_run=None):
    artifacts = api(f"actions/runs/{run}/artifacts?per_page=100")
    bsd14, bsd15, linux, windows, mac = downloads(version).values()
    source = source_name(version, revision)
    targets = {
        "prettyfinder-corresponding-source": [source],
        "prettyfinder-freebsd-14.4-amd64": [bsd14, "CONTENTS.sha256"],
        "prettyfinder-freebsd-15.1-amd64": [bsd15, "CONTENTS.sha256"],
        "flatpak-packages": [linux, f"PrettyFinder-{version}-Linux-Flatpak-Sources.tar.xz"],
        "windows-packages": [windows, windows.replace("Setup.exe", "Runtime-Sources.zip")],
        MAC_INSTALLER: [mac],
        "macos-packages-arm64-runtime-sources": [],
        "macos-packages-x86_64-runtime-sources": [],
    }
    origins = {name: (run, revision) for name in targets}
    if mac_run:
        origins[MAC_INSTALLER] = mac_run
        by_name = package_inputs(artifacts, {k: v for k, v in targets.items() if k != MAC_INSTALLER})
        mac_assets = api(f"actions/runs/{mac_run[0]}/artifacts?per_page=100")
        by_name.update(package_inputs(mac_assets, {MAC_INSTALLER: [mac]}))
    else:
        by_name = package_inputs(artifacts, targets)
    DIST.mkdir()
    for artifact, names in targets.items():
        print(f"Checking {artifact}", flush=True)
        with tempfile.TemporaryDirectory(dir=".") as scratch:
            folder = Path(scratch)
            fetch(by_name[artifact], folder, *origins[artifact])
            if not names:
                cpu = artifact.split("-")[2]
                names = mac_parts(folder, f"PrettyFinder-{version}-macOS-{cpu}-Runtime-Sources.tar")
                verify_runtime_sources([folder / name for name in names], cpu)
            verify_files(folder, names, artifact.startswith("prettyfinder-") or artifact == "flatpak-packages")
            if artifact.startswith("prettyfinder-freebsd-"):
                verify_freebsd(folder / names[0], folder / names[1], version, revision, artifact.split("-")[2])
                names = names[:1]
            elif artifact == "prettyfinder-corresponding-source":
                verify_source(folder / source, revision)
            elif artifact == "flatpak-packages":
                verify_source(folder / names[1], revision, linux=True)
            elif artifact == "windows-packages":
                verify_runtime_sources([folder / names[1]])
            for name in names:
                (folder / name).rename(DIST / name)
    write_checksums(DIST / "SHA256SUMS", {f.name: sha256(f) for f in DIST.iterdir()})
    print((DIST / "SHA256SUMS").read_text())


def notes(version, revision, run, mac_run=None):
    url = f"https://github.com/{REPOSITORY}"
    base = f"{url}/releases/download/v{version}/"
    rows = "\n".join(f"| {os_name} | [{name}]({base}{name}) |" for os_name, name in downloads(version).items())
    tests = f"[Build and installation tests]({url}/actions/runs/{run})"
    if mac_run:
        tests = (f"[Native builds and tests]({url}/actions/runs/{run}) · "
                 f"[Universal Mac installer and both clean installations]({url}/actions/runs/{mac_run[0]})")
    return f"""Pretty Finder™ searches the documents on your computer and shows each match in context. You can use the application in English or Spanish.

This first release succeeds Hello Needle. You can pause a search and resume it where you left off. The search engine reads Word 97–2003 documents directly and uses the embedded AcWrd2Tx library for earlier formats. It reports uncertain recoveries in Details. There is no separate Word utility to install.

## Downloads

| Computer | Download |
| --- | --- |
{rows}

[Installation and search guide]({url}/blob/{revision}/README.md#install-pretty-finder) · [SHA-256 checksums]({base}SHA256SUMS) · {tests}

Windows 11 on Arm runs the x64 installer through emulation. The Mac app has a local signature and has not been notarized by Apple. The Linux download is a Flatpak for x86_64.

## Source and licenses

[Download the application source with the locked Rust dependencies]({base}{source_name(version, revision)}). The additional files labeled Flatpak Sources and Runtime Sources contain the materials used to build the components supplied with the Linux, Windows and Mac packages. GitHub’s automatic source downloads omit the Rust dependency archives.

Pretty Finder as a whole uses the GNU GPL version 3 only. [Credits, earlier contributions, and third-party licenses]({url}/blob/{revision}/NOTICE.md).

Created and directed by **Alfredo Llaquet-Alsina**. Implemented by **ChatGPT**.
"""


def verify_uploaded(files, assets, complete=True):
    remote = {asset["name"]: asset for asset in assets}
    require(len(remote) == len(assets), "Duplicate release files.")
    require(remote.keys() <= files.keys(), "Unexpected files in the release.")
    if complete:
        require(remote.keys() == files.keys(), f"Missing uploads: {files.keys() - remote.keys()}")
    for name, asset in remote.items():
        size, digest = files[name]
        require(asset["state"] == "uploaded" and asset["size"] == size and asset["digest"] == "sha256:" + digest,
                f"GitHub reports different contents for {name}.")


def release_record(tag, title, revision, draft_id=None, after_create=False):
    """Wait for a new draft to appear. Stop if GitHub reports a different release."""
    require(draft_id is None or (type(draft_id) is int and draft_id > 0), "Invalid release number.")
    for delay in ((0, 2, 4, 8, 16) if after_create else (0,)):
        if delay:
            time.sleep(delay)
        if draft_id is not None:
            record = api(f"releases/{draft_id}")
            require(record["id"] == draft_id and record["tag_name"] == tag, "Unexpected release number or tag.")
        else:
            matches = [r for r in api("releases?per_page=100") if r["tag_name"] == tag]
            require(len(matches) <= 1, "Several releases use the same tag.")
            if not matches:
                continue
            record = matches[0]
        require(record["target_commitish"] == revision and record["name"] == title
                and not record["prerelease"], "Wrong release target, title or status.")
        return record
    require(not after_create, "GitHub has not listed the new draft. Check the release before retrying.")
    return None


def verify_draft_files(files, assets):
    """Retry a missing upload, but reject an unexpected or different file immediately."""
    for delay in (0, 2, 4, 8, 16):
        if delay:
            time.sleep(delay)
        rows = assets()
        verify_uploaded(files, rows, complete=False)
        if len(rows) == len(files):
            return
    verify_uploaded(files, rows)


def publish(version, revision, run, mac_run=None):
    tag = "v" + version
    inventory = read_checksums(DIST / "SHA256SUMS")
    require(set(downloads(version).values()) <= inventory.keys() and source_name(version, revision) in inventory,
            "The verified checksum list must include every installer and the application source.")
    verify_files(DIST, inventory.keys(), sums=True)
    bundle = DIST / RECEIPT
    shutil.copyfile(os.environ["BUNDLE"], bundle)
    for name in [*downloads(version).values(), "SHA256SUMS"]:
        subprocess.run(["gh", "attestation", "verify", DIST / name, "--repo", REPOSITORY, "--bundle", bundle,
                        "--signer-workflow", f"{REPOSITORY}/.github/workflows/release.yml",
                        "--source-digest", os.environ["GITHUB_SHA"]], check=True)

    text = notes(version, revision, run, mac_run)
    title = f"Pretty Finder™ {version}"
    path = Path("release-notes.md")
    path.write_text(text, encoding="utf-8")
    draft_id = json.loads(CANDIDATE.read_text()).get("draft_id")
    record = release_record(tag, title, revision, draft_id)
    if not record:
        require(not command("git", "tag", "--list", tag), "The tag already exists without a matching release.")
        subprocess.run(["gh", "release", "create", tag, "--draft", "--target", revision,
                        "--title", title, "--notes-file", path], check=True)
        record = release_record(tag, title, revision, after_create=True)
    release_id = record["id"]
    require((record.get("body") or "").strip().splitlines() == text.strip().splitlines(),
            "The release notes differ from the verified draft.")

    def assets():
        return api(f"releases/{release_id}/assets?per_page=100")

    files = {f.name: (f.stat().st_size, sha256(f)) for f in DIST.iterdir()}
    uploaded = assets()
    if record["draft"]:
        # A retry signs the same payload again. Only the new signature can differ.
        prior = [a for a in uploaded if a["name"] != RECEIPT]
        verify_uploaded(files, prior, complete=False)
        existing = {a["name"] for a in prior}
        for name in sorted(files.keys() - existing - {RECEIPT}):
            print(f"Uploading {name}", flush=True)
            subprocess.run(["gh", "release", "upload", tag, DIST / name], check=True)
        flags = ["--clobber"] if len(prior) != len(uploaded) else []
        subprocess.run(["gh", "release", "upload", tag, bundle, *flags], check=True)
        verify_draft_files(files, assets)
        record = release_record(tag, title, revision, release_id)
        require(record["draft"] and record["body"].strip().splitlines() == text.strip().splitlines(),
                "The draft target or description has changed.")
        subprocess.run(["gh", "release", "edit", tag, "--draft=false", "--latest"], check=True)
    else:
        # Never change an existing release. Verify the previously published signature.
        subprocess.run(["gh", "release", "download", tag, "--pattern", RECEIPT,
                        "--dir", DIST, "--clobber"], check=True)
        files[RECEIPT] = (bundle.stat().st_size, sha256(bundle))
        subprocess.run(["gh", "attestation", "verify", DIST / "SHA256SUMS", "--repo", REPOSITORY,
                        "--bundle", bundle], check=True)

    for delay in (2, 4, 8, 16, 30, 30):
        time.sleep(delay)
        if subprocess.run(["gh", "release", "verify", tag]).returncode == 0:
            break
    else:
        raise ValueError("Check GitHub’s immutable release record before promoting the default branch.")
    current = api(f"releases/{release_id}")
    verify_uploaded(files, assets())
    require(current["immutable"] and not current["draft"] and api(f"commits/{tag}")["sha"] == revision,
            "The published release is not locked at the expected source revision.")
    with tempfile.TemporaryDirectory() as target:
        for name, (size, digest) in files.items():
            subprocess.run(["gh", "release", "verify-asset", tag, DIST / name], check=True)
            subprocess.run(["gh", "release", "download", tag, "--pattern", name, "--dir", target], check=True)
            copy = Path(target) / name
            require(copy.stat().st_size == size and sha256(copy) == digest, f"Published file differs: {name}")
            copy.unlink()
    print(f"Verified the tag, immutable release and all {len(files)} downloads at {current['html_url']}.")


if __name__ == "__main__":
    {"collect": collect, "publish": publish}[sys.argv[1]](*candidate())
