In this file, the agents must maintain the change history, record the decisions made, keep an up-to-date map of all repository files explaining their purpose, explain the directives to be followed, and document how new decisions translate into new or updated directives and files. This documentation file can grow as much as convenience requires. At the same time, information about old decisions, functionalities, or actions that are no longer applicable and whose interest has become only historic may be erased.

# Pretty Finder™ 0.5.0 · December 14, 2026

## Recovery record

Alfredo authorized an independent public repository, immutable releases and a fast-forward to main after verification. Release immutability is on. The source is Hello Needle commit `02477d14ba793bce40f4609b5f29756a998c4dc3` (558 commits) and AcWrd2Tx 0.0.2 at `03b783b78f7e54725a306cde1a0c074f327fd8c1`. The two approved PNGs reside in desktop/qt. The binary name is prettyfinder. Read NOTICE.md before changing the licensing or credits. Use only Alfredo’s repositories for any changes.

The first checkpoint captures work in progress. The desktop, search worker, tests, native packages and Linux Flatpak are being integrated. CMake configuration, Qt icon conversion and Rust license collection passed on Debian 13. The full tests, operating system builds, guide, file map and publication remain pending. The temporary ancestry workflow will join Hello Needle's original commits to Pretty Finder without changing the new files, tags or main. Confirm both parents and remove the temporary workflow after it succeeds. Keep the original maintenance history and file descriptions available at [Hello Needle](https://github.com/AlfredoLlaquet/helloneedle/blob/02477d14ba793bce40f4609b5f29756a998c4dc3/BETTER_AGENTS.md).

Before publishing, verify pause, resume, cancellation, old Word search, highlighting, PDF previews, native installation and removal on all platforms. Publish the exact tested source and its matching packages together. After publication, verify the release, update the download links and fast-forward main. Only then add the successor notice to both branches of Hello Needle.

[History import run 49246715931](https://github.com/AlfredoLlaquet/prettyfinderapp/actions/runs/49246715931) began at `3016b35`. Its working tree matched local Git object `8f4ffd7290a27ee5464b60f47f37fd2f0b7e78e1`.

[Run 49246715931](https://github.com/AlfredoLlaquet/prettyfinderapp/actions/runs/49246715931) succeeded. Commit `1b84116` has the two expected parents, no changes to the staged source, and preserves every one of Hello Needle’s 558 original commits. The one-time workflow has served its purpose.

## First full package build

All six assignments are integrated. The Rust suite passed 184 checks, including old Word samples. The worker embeds AcWrd2Tx, the Qt desktop shows partial results and supports pause, resume and cancel, and all four packaging paths use the approved images. The first local build caught two edits still in progress in the desktop tests and warning translations. Both definitions are now present. Repeat the local installation and tests on the final source. The reusable workflows pass actionlint. No installers have been published.

The next build checks source reconstruction offline, two FreeBSD packages with an additional 14.5 installation, the Linux desktop and Flatpak, the Windows installer on two processors and the universal macOS disk image. Check the first failing step and its logs in each job, correct the source, then verify every affected package on the same revision. Do not publish a failed build. Complete the manual and file map, verify the release assets and their checksums, publish the immutable release, update links, promote the tested project and only then update Hello Needle. No other repository requires a write.

[Package build 49247642903](https://github.com/AlfredoLlaquet/prettyfinderapp/actions/runs/49247642903) uses commit `b612d1aa86ea5b79a607b0d72a01cee47a5c7e50`. Check the jobs and artifacts from that run before proceeding.

### Linux verification

The offline build passes all 184 library and worker tests, as do the local installed worker checks, five provenance tests and 12 supplementary desktop scenarios. The first package run found two failures on Linux. Qt could not see the first native window before Openbox finished starting. The X11 script now waits for Openbox to signal readiness. Flatpak accepted the build but refused to export a 1,024-pixel icon. Its manifest now omits that size, leaving ten sizes up through 512 pixels. A local export with these ten icons passed. The original masters and the other platforms retain their full resolution. The change to memory.rs is formatting only.

Repeat the Linux jobs separately while the first FreeBSD, Windows and Mac jobs run. Inspect the remaining platform logs, finish the user guide and file map, remove the temporary Linux-only condition and repeat the complete build before publishing. The new screenshot in docs/letters-from-madrid.png shows a real Word for DOS match from the Qt desktop on sample documents.

[Linux verification run 49248672962](https://github.com/AlfredoLlaquet/prettyfinderapp/actions/runs/49248672962) uses commit `caf5aaee807ec95be65041330e9291098729ed03`. Check the jobs and artifacts from that run before proceeding.
