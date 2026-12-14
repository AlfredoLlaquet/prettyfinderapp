In this file, the agents must maintain the change history, record the decisions made, keep an up-to-date map of all repository files explaining their purpose, explain the directives to be followed, and document how new decisions translate into new or updated directives and files. This documentation file can grow as much as convenience requires. At the same time, information about old decisions, functionalities, or actions that are no longer applicable and whose interest has become only historic may be erased.

# Pretty Finder™ project record

Created and directed by **Alfredo Llaquet-Alsina**. Implemented by **ChatGPT**.

[History](#history) · [Working rules](#working-rules) · [Decisions](#decisions-and-the-files-they-govern) · [Verification](#verification-and-publication) · [File map](#repository-file-map)

## History

- Leopold Luley and the Clapgrep contributors wrote the original application. Hello Needle started from [Clapgrep revision 5642bbee](https://github.com/luleyleo/clapgrep/tree/5642bbee94b6684192fa075403222f2d4e2f7559) and became a Qt desktop with its own Rust search worker in November 2026. Its 1.2.0 release added parallel search, large document readers and a temporary SQLite index for complete results. The [Hello Needle record](https://github.com/AlfredoLlaquet/helloneedle/blob/02477d14ba793bce40f4609b5f29756a998c4dc3/BETTER_AGENTS.md) preserves the earlier design decisions, tests and file map.
- On December 14, 2026, Alfredo authorized Pretty Finder 0.5.0 in a new independent public repository. [History import 49246715931](https://github.com/AlfredoLlaquet/prettyfinderapp/actions/runs/49246715931) joined the initial application tree at `3016b35` to Hello Needle at `02477d14ba793bce40f4609b5f29756a998c4dc3`. Commit `1b84116` preserved all 558 predecessor commits. Its tree was identical to `3016b35`. The import workflow was then removed. The previous GTK reference, its resources and its historical screenshots are available in that ancestry. They are outside the current application.
- The first release adopts the approved artwork and program name, changes the library for early Word files, adds live pause and resume, and replaces the Ubuntu-specific installer with a Linux Flatpak. Alfredo approved enabling release immutability. GitHub now locks each published release and its tag. Retain all original notices and the history of modifications in [NOTICE.md](NOTICE.md).
- [The first package build, 49247642903](https://github.com/AlfredoLlaquet/prettyfinderapp/actions/runs/49247642903), used `b612d1aa86ea5b79a607b0d72a01cee47a5c7e50`. It exposed a race between Openbox and the first Qt window and a 512-pixel upper limit on Flatpak icon exports. The test session now waits for Openbox’s startup command. The Flatpak omits only the 1,024-pixel launcher image. [Linux verification 49248672962](https://github.com/AlfredoLlaquet/prettyfinderapp/actions/runs/49248672962) used `caf5aaee807ec95be65041330e9291098729ed03` and confirmed the X11 correction.

## Working rules

Only Alfredo and ChatGPT work on this repository. Alfredo's current priorities take precedence over past implementation choices. Preserve authorship, source licenses and access to the original code. Read upstream sources and documentation when needed. Never send changes, issues, review requests, messages or automated requests for action upstream. Keep all work in Alfredo’s repositories.

1. Prefer the solution that makes the application fastest, most reliable and easiest to operate. Replace old designs when that better serves those goals. Keep code easy to find and change without knowing unrelated parts of the program. Avoid unnecessary layers, repetition, or splitting one responsibility across many files.
2. Follow each change through the whole program. Cover the reader, protocol, preview, copying, counters, both languages, settings, documentation, tests, installation and removal wherever they apply. Preserve existing behavior when it still meets the need.
3. Collect decisions before the operation starts. Show progress immediately. Give the reader an understandable result for each action. Make long operations pausable, resumable and cancelable. Preserve useful state and reuse work where the underlying file has not changed.
4. Continue after noncritical errors. Show warnings and failures as they occur and keep the full list at the end. Prefer useful partial results when safe. Protect original documents from changes and never report incomplete results as complete. Generated material can be regenerated.
5. Write natural American English for the reader who has not seen the project discussion. Name the file, the actor, the action and the result. Explain technical terms where needed. Read the finished guide from beginning to end, check the instructions against the actual controls and commands, and test changes to both new and established behavior.
6. Maintain `AGENTS.md` and the required opening paragraph of this record. Record decisions, the rules they create, the affected files, verification evidence and the purpose of every tracked path. Update the manual and this record together. Keep the standard title attribution, linked contents, author paragraph and final technical section in the README.
7. Use one agent unless Alfredo authorizes more. For 0.5.0 he authorized parallel work. The coordinator integrated separate assignments for the desktop, document reader, toolchain, Linux, Windows and macOS. The coordinator is responsible for preserving all changes and resolving conflicts.

## Decisions and the files they govern

| Decision | Required behavior and implementation |
| --- | --- |
| Identity | Keep `prettyfinder` as the executable, `prettyfinder-worker` as its companion, `org.thecrumbs.PrettyFinder` as the desktop ID, and Pretty Finder™ as the display name. Check [Qt initialization](desktop/qt/application.cpp), [CMake](CMakeLists.txt), platform metadata, installers and tests together. Store preferences separately from Hello Needle. |
| Artwork | Keep both approved PNG files intact. Use the icon for menus and windows and the logo with the trademark sign for the About dialog and guide. Check the [icon comparison](tests/desktop/gui_icon.cpp), [resizing tool](packaging/scale-icon.cpp), Windows resources and Mac icon container when changing the build. |
| Licensing | Use GPL-3.0-only for the combined program. Retain existing GPL-3.0-or-later notices on inherited work, the original permission for every dependency and the BSD 2-Clause license for AcWrd2Tx. Include the notices in the [Qt resources](desktop/qt/CMakeLists.txt), installation tree, source bundle and published runtime sources. |
| Legacy Word | The [reader](bridge/src/office/legacy.rs) preserves the Word 97–2003 visibility rules. It calls [AcWrd2Tx](bridge/acwrd2tx/README.md) directly for earlier files. Do not install a separate converter or modify an existing one. Update the version, sources, notices and regression cases as a unit. Check for encrypted, corrupt, unknown, oversized, empty and partly recovered files. |
| Search controls | Keep the [desktop](desktop/qt/mainwindow.cpp), [process client](desktop/qt/workerclient.cpp), [worker controls](bridge/src/search/control.rs) and [reader pool](bridge/src/search/pool.rs) in agreement. Pause only after an acknowledgement. Canceling, closing the window and disconnecting must release paused readers. Keep preview operations independent. |
| Complete results | Keep the temporary [SQLite store](desktop/qt/resultstore.cpp), [paged views](desktop/qt/resultbrowser.cpp) and [full match copy](bridge/src/protocol/match_copy.rs) consistent with the final worker counts, including rollback of provisional matches. Continue to check the file revision before reusing a result. |
| Localized interface | Keep English and Spanish placeholders, plurals, warnings, menus and shortcuts aligned in the [language catalog](desktop/qt/language.cpp). Exercise both themes, compact screens and both scale factors with [the desktop driver](tests/desktop/gui_matrix.py). |
| Distribution | Build FreeBSD 14 and 15 packages, a Linux Flatpak, a Windows x64 installer and one universal Mac disk image. Check installation in clean accounts. Keep the source, licenses and library build instructions alongside the binaries. The [manual](README.md) gives the build commands and explains how to verify downloads. |

## Verification and publication

Before any long unattended process, push current changes to the working branch and record the status, unresolved issues, pending checks and next steps here. Add links to the runs as soon as GitHub assigns their numbers. A new run is unnecessary for a documentation-only change. The [build workflow](.github/workflows/build.yml) watches files that affect the product or its tests.

For each release, verify one source commit first. Check that the Rust workspace builds offline, its packaged notices include AcWrd2Tx, and the standalone utility and Antiword are absent. Review the [user guide's test procedures](README.md#how-we-tested-the-reader-and-desktop) and the evidence from each native operating system. Compare the installed worker’s version with the desktop version. Inspect the package contents, matching source archives, checksums and test logs. Check for changes to original documents after installation, update and removal where supported.

Publish only the tested files, with tag `v` followed by the application version. Check the draft, its target commit and every uploaded digest before publication. Verify the immutable result, record the release, then change the manual’s download links. Advance the default branch by fast-forward only after those checks succeed. Never rewrite a published version. Use a new version for corrections to a distributed package.

### Current verification record

Local Linux tests passed in a clean source extraction with an empty Cargo directory. There were 102 AcWrd2Tx tests and 82 worker tests. All five dependency-source checks passed. The installed desktop passed the smoke test and 12 supplementary scenarios with 157 checks including setup and cleanup. The worker tests retained 100,001 matches and 490 independent errors. The [guide](README.md#how-we-tested-the-reader-and-desktop) explains the six-document comparison with Hello Needle. The test inputs were local copies.

The first build passed package installation on FreeBSD 14.4, 14.5 and 15.1. The Apple silicon and Windows builds passed. Windows installation, repair and removal passed on Windows Server 2025 x64 and Windows 11 on Arm. The second Linux run exported both files, but the container uploaded just one file under a nested path. The installation job could not find the bundle. The workflow now uploads one folder relative to the checkout and verifies both downloads against their original SHA-256 digests before installation.

[Full installation run 49250010614](https://github.com/AlfredoLlaquet/prettyfinderapp/actions/runs/49250010614) uses `25eb06d1a40c6fef5016b090edc96d9716015489`. It passed the Linux desktop and Flatpak tests, including the installation, update and removal of the actual bundle. The downloaded application source and Linux source archives contain the correct commit, original artwork, locked Rust sources and license. The same source passed installation on FreeBSD 14.4, 14.5 and 15.1, Windows Server 2025 x64 and Windows 11 on Arm. Independently downloaded copies of the FreeBSD packages passed inventory checks. A second offline build from the published build artifact passed the installed document tests and all 12 supplementary desktop scenarios. The long directory problem found later on the Mac rules out distributing those builds.

In ten trials on Linux with an 8,000,384-byte early Word file, the median wait for a pause acknowledgement was 12 milliseconds. Canceling a paused search took another 1.8 milliseconds at the median, measured until the process exited. A separate local comparison measured peak memory use around 12 MiB for each program on the six examples. These measurements describe the test machine and documents.

[The first Apple silicon test on that revision](https://github.com/AlfredoLlaquet/prettyfinderapp/actions/runs/49250010614/job/151517408384) timed out after the first simulated Control–Down Arrow in the default window. The Mac recorded a different process in front during that scenario. All eight subsequent scenarios using the same shortcut recorded the test application in front and passed. The foreground measurement preceded the keystroke. It suggests a focus problem but does not prove one. The installed Intel build passed all 12 scenarios. The same navigation test also passed 36 consecutive times in a supplementary Linux session. Keep the original assertion and time limit.

[The second Apple silicon job](https://github.com/AlfredoLlaquet/prettyfinderapp/actions/runs/49250010614/job/151538549263) passed the navigation test. In the 514-pixel-wide dark window a different check caught a clipped folder path after the test moved the cursor to the end. The saved picture showed the last word, but the first two characters of the path had scrolled out of view. Check the first and last characters independently when the directory wraps. The [preview pane](desktop/qt/previewpane.cpp) and [desktop tests](tests/desktop/gui_tests.cpp) must agree on this behavior. The directory now reserves one pixel on each side so the cursor fits without horizontal scrolling. The local Qt comparison found 23 shifts in 3,276 combinations before the change and none after it. The desktop tests exercise 23 wrapping widths for fixed strings in addition to the temporary folder path. When testing shortcuts on macOS, make sure the application is in front before sending a keystroke. Check the selection and its highlighted preview separately.

### Recovering Mac packaging after a queue cancellation

[Build 49258670128](https://github.com/AlfredoLlaquet/prettyfinderapp/actions/runs/49258670128) tested `282eea40ca9e61bb3eb76a763f57a80651ba7c46`. The 13 build and test jobs for all platforms passed. Both Macs passed 12 desktop scenarios, including nine combinations of language and appearance that exercised folder paths and keyboard navigation. The source and Flatpak archives matched all 213 tracked files. A separate offline installation passed 48 pairs of directory and navigation tests. Both FreeBSD packages passed independent checks of all 256 installed files.

The [first](https://github.com/AlfredoLlaquet/prettyfinderapp/actions/runs/49258670128/job/151567934888) and [second](https://github.com/AlfredoLlaquet/prettyfinderapp/actions/runs/49258670128/attempts/2) disk image jobs each waited about 15 minutes without a machine. GitHub reported a shortage of Apple silicon runners. Neither attempt started the packaging script. [Pretty Writer](https://github.com/AlfredoLlaquet/prettywriterapp/actions/runs/49216758280) had successfully used the same machine type and 20-minute limit. [Hello Needle](https://github.com/AlfredoLlaquet/helloneedle/actions/runs/49208763770) assembled its disk on Intel and used a separate Apple silicon machine for installation.

The [Mac installer workflow](.github/workflows/mac-installer.yml) now assembles the disk on Intel. The usual build passes both native applications to that workflow. After a queue cancellation, committing the original build number and source commit in `.github/mac-source.json` starts only the three remaining jobs. Verify the SHA-256 digests of both native archives, check out their exact source commit and run the original packaging script. Test the same disk image on a clean Intel Mac and a clean Apple silicon Mac. Retain the successful native builds. Never reuse a build from a different application revision.

[Mac packaging and clean installation run 49272708577](https://github.com/AlfredoLlaquet/prettyfinderapp/actions/runs/49272708577) at `7b45e7042bfedffacb945075adc06bd1ecf5ef37` completed all three jobs. The [request](.github/mac-source.json) selected build 49258670128 and source `282eea40ca9e61bb3eb76a763f57a80651ba7c46`. The Intel Mac checked both archive digests and assembled the universal application with that revision’s packaging script. Both clean Macs installed the same disk image and passed the desktop, PDF search and page rendering, Word 97 and Word for DOS tests.

### How to publish a verified version

The [release workflow](.github/workflows/release.yml) is separate from application builds. After a successful complete build, update `.github/release.json` with the requested `version`, full `source` commit and numeric `run` identifier. Committing that file on the working branch starts publication. Do this only for an authorized release. Pushes that modify only the guide and project record leave both workflows idle.

For the interruption described above, include the numeric `mac_run` in the release request. The publisher requires all 13 earlier successes, a canceled assembly job that never ran a step, a skipped installation and three successful jobs in the designated Mac workflow. It checks the original source and build number against the request in the Mac workflow’s commit. Do not select this option for a failed build or test.

[The publisher](.github/publication/release.py) checks ancestry, changes after the build, native job results and every downloaded Actions archive. It requires exactly one copy of each release input, regardless of how many sets of test screenshots exist. It compares every file in the Windows and Mac source archives with the builders’ checksum lists, verifies the application sources and the contents of both FreeBSD packages, then signs the installers and checksum list using GitHub’s attestation service. The build identifier in that signature refers to the publication workflow. The release tag identifies the source used by the package builders. The two commits may differ in documentation and release tooling. Run `python3 -m unittest discover -s .github/publication` from the repository root with Python 3.11 or newer and zstd installed before changing how assets are checked.

Keep the tested source at the tip of a release branch such as `release/v0.5.0` while the working branch records test results. If a draft is already on GitHub, verify its title, source, tag, status, release notes and every existing upload. The optional numeric `draft_id` in the release request tells the publisher to read that specific release from GitHub by number. An unknown number or a different target stops publication. The publisher waits briefly for a new draft or uploaded file to become visible and rejects conflicting contents immediately.

### Publication of Pretty Finder 0.5.0 on December 14, 2026

The [first publication attempt](https://github.com/AlfredoLlaquet/prettyfinderapp/actions/runs/49273778650/job/151598505633) verified the package inventories, library sources and signatures. GitHub returned HTTP 403 while creating the draft. No release or tag existed afterward. As in Pretty Writer, the branch `release/v0.5.0` now points to the exact source commit `282eea40ca9e61bb3eb76a763f57a80651ba7c46`. [The second attempt](https://github.com/AlfredoLlaquet/prettyfinderapp/actions/runs/49273778650/job/151600505883) created draft 481528544. The immediate check did not confirm the draft, so the publisher stopped before uploading anything. A separate read of the draft verified the title, tag, source, status, exact release notes and empty file list. All ten package and source digests matched the first attempt. Eleven local tests of the publisher passed, including delayed visibility and rejection of the wrong draft number.

[Publication run 49275088084](https://github.com/AlfredoLlaquet/prettyfinderapp/actions/runs/49275088084) used commit `a7bfe2682ea9f392219a39b429416911665fbb02` to finish that draft. It verified the libraries’ source inventories, the packages, the [build signatures](https://github.com/AlfredoLlaquet/prettyfinderapp/attestations/80943452), all uploaded file sizes and checksums, and GitHub’s immutable release record. It downloaded all 12 published files and checked each against the original. The five packages and five source archives matched the first attempt byte for byte.

[Pretty Finder 0.5.0](https://github.com/AlfredoLlaquet/prettyfinderapp/releases/tag/v0.5.0) is public and immutable. Its tag points to `282eea40ca9e61bb3eb76a763f57a80651ba7c46`, the source used by the 13 original jobs and the three remaining Mac jobs. The changes since that commit affect the Mac workflow, release verification, and documentation. The [download table](README.md#install-pretty-finder) points to the five published packages. The [build instructions](README.md#get-the-source) link to the matching application source with its Rust dependencies.

The Mac disk image has a local signature and no Apple notarization. Windows tests ran on Windows Server 2025 x64 and Windows 11 on Arm using x64 emulation. There are no direct test results for Windows 10 or Windows 11 on x64 desktop computers. Preserve those distinctions in the guide.

For the next version, start a new build on the working branch. Select the new version, source commit and run number. Omit `mac_run` and `draft_id` unless that version needs the corresponding recovery procedure. Never reuse the 0.5.0 draft or move its tag. Hello Needle’s retirement notice belongs at the beginning of both copies of its README and points to this project.

## Repository file map

This edition lists all 216 tracked files. Each link opens the file in this revision of Pretty Finder. Generated packages, individual test captures and build directories are outside the source tree.

### Project guide and build entry points

| File | What it does |
| --- | --- |
| [.gitignore](.gitignore) | Excludes build trees, generated Rust configuration, local samples, and test output from Git. |
| [AGENTS.md](AGENTS.md) | Directs every repository change to the maintenance instructions in BETTER_AGENTS.md. |
| [BETTER_AGENTS.md](BETTER_AGENTS.md) | Records project decisions, operating and development instructions, release evidence, and the purpose of each tracked file. |
| [CMakeLists.txt](CMakeLists.txt) | Sets the Pretty Finder version and builds, tests, and installs the Qt desktop, Rust worker, icons, and notices. |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Identifies the maintainers, their responsibilities and the boundaries of this project. |
| [LICENSE](LICENSE) | Contains the complete GNU GPL version 3. Pretty Finder as a whole uses version 3 only. |
| [NOTICE.md](NOTICE.md) | Identifies the authors of inherited work, permissions for fixtures and artwork, and the changes made in each project. |
| [README.md](README.md) | Gives platform downloads, installation and source-build instructions, and a guide to searching and previewing documents. |
| [bsd-first.svg](bsd-first.svg) | Supplies the BSD first emblem below the opening paragraphs in the guide. |
| [cmake/Info.plist.in](cmake/Info.plist.in) | Supplies the macOS bundle identity, version, icon, and executable metadata. |
| [cmake/NATIVE-COMPONENTS.md.in](cmake/NATIVE-COMPONENTS.md.in) | Generates the installed inventory of native dependencies and their source locations. |
| [cmake/windows.rc.in](cmake/windows.rc.in) | Embeds the Pretty Finder icon and version information in Windows executables. |
| [docs/letters-from-madrid.png](docs/letters-from-madrid.png) | Shows a live search for “night train” in nine sample documents, including a letter saved in Word for DOS format. |

### Build and publication on GitHub

| File | What it does |
| --- | --- |
| [.github/mac-source.json](.github/mac-source.json) | Identifies the earlier run and source commit when only the Mac packaging and installation jobs need to be resumed. |
| [.github/publication/release.py](.github/publication/release.py) | Checks package names, source revisions, checksums and draft contents before publishing the release. |
| [.github/publication/test_release.py](.github/publication/test_release.py) | Exercises the release checks against small temporary archives and deliberately mismatched inputs. |
| [.github/release.json](.github/release.json) | Records the version, exact source revision and build numbers whose packages the publisher must verify. |
| [.github/scripts/installer_artifacts.py](.github/scripts/installer_artifacts.py) | Splits large library source archives and computes and checks SHA-256 inventories. |
| [.github/workflows/build.yml](.github/workflows/build.yml) | Builds and tests all four platforms, retests the FreeBSD 14 package on 14.5 and rebuilds the Rust code offline. |
| [.github/workflows/flatpak.yml](.github/workflows/flatpak.yml) | Builds the Linux desktop on Ubuntu and the Flatpak with KDE, then tests the downloaded bundle in a clean account. |
| [.github/workflows/freebsd-package.yml](.github/workflows/freebsd-package.yml) | Creates a package in a fresh FreeBSD virtual machine and checks the installed programs under X11. |
| [.github/workflows/mac-installer.yml](.github/workflows/mac-installer.yml) | Checks the native applications, combines them on Intel and installs the universal disk on two clean Macs. |
| [.github/workflows/macos.yml](.github/workflows/macos.yml) | Builds and tests both native applications on macOS 15 and saves their signed disks and library sources. |
| [.github/workflows/release.yml](.github/workflows/release.yml) | Verifies the selected build, checks GitHub’s signed record and publishes the tested files and matching source archives. |
| [.github/workflows/windows.yml](.github/workflows/windows.yml) | Builds the installer and runs the installation tests on Windows Server x64 and Windows 11 on Arm. |

### License texts and credits

| File | What it does |
| --- | --- |
| [LICENSES/FSFAP.txt](LICENSES/FSFAP.txt) | Contains the copying permission used by the Clapgrep AppStream metadata. |
| [LICENSES/adwaita-icon-theme/AUTHORS](LICENSES/adwaita-icon-theme/AUTHORS) | Preserves the contributor credits for the bundled Adwaita artwork. |
| [LICENSES/adwaita-icon-theme/COPYING](LICENSES/adwaita-icon-theme/COPYING) | Records Adwaita’s offered license choices and requested GNOME attribution. |
| [LICENSES/adwaita-icon-theme/COPYING_CCBYSA3](LICENSES/adwaita-icon-theme/COPYING_CCBYSA3) | Preserves Adwaita’s Creative Commons Attribution-ShareAlike 3.0 United States notice and attribution instructions. |
| [LICENSES/adwaita-icon-theme/COPYING_LGPL](LICENSES/adwaita-icon-theme/COPYING_LGPL) | Contains the LGPL text supplied with the Adwaita icons. |
| [LICENSES/dotext/LICENSE](LICENSES/dotext/LICENSE) | Preserves the MIT notice for the dotext Office reader adaptations. |
| [LICENSES/gnome-icon-development-kit/COPYING.md](LICENSES/gnome-icon-development-kit/COPYING.md) | Supplies the CC0 dedication for the three GNOME Icon Development Kit action icons. |
| [LICENSES/lucide/LICENSE](LICENSES/lucide/LICENSE) | Preserves the Lucide ISC notice and the MIT notice for Feather-derived artwork. |
| [LICENSES/ripgrep/COPYING](LICENSES/ripgrep/COPYING) | Documents ripgrep’s available MIT and Unlicense options for the adapted matching helpers. |
| [LICENSES/ripgrep/LICENSE-MIT](LICENSES/ripgrep/LICENSE-MIT) | Preserves the MIT license and copyright notice for the ripgrep-derived code. |
| [LICENSES/ripgrep/UNLICENSE](LICENSES/ripgrep/UNLICENSE) | Contains the alternative Unlicense text supplied by ripgrep. |
| [LICENSES/rust-dependencies/Apache-2.0.txt](LICENSES/rust-dependencies/Apache-2.0.txt) | Supplies the full Apache License 2.0 text used by the Rust dependency notice generator. |
| [LICENSES/rust-dependencies/MPL-2.0.txt](LICENSES/rust-dependencies/MPL-2.0.txt) | Supplies the full Mozilla Public License 2.0 text for the locked selectors dependency. |

### AcWrd2Tx library

| File | What it does |
| --- | --- |
| [bridge/acwrd2tx/Cargo.toml](bridge/acwrd2tx/Cargo.toml) | Builds the Rust library alone. There is no standalone program target. |
| [bridge/acwrd2tx/LICENSE](bridge/acwrd2tx/LICENSE) | Preserves the BSD 2-Clause terms for AcWrd2Tx. The application and packages also include this text. |
| [bridge/acwrd2tx/README.md](bridge/acwrd2tx/README.md) | Pins the original release, describes the one omitted entry point and explains how to update the library. |
| [bridge/acwrd2tx/src/bytes.rs](bridge/acwrd2tx/src/bytes.rs) | Checks byte ranges and reads numbers from the binary Word file. |
| [bridge/acwrd2tx/src/cfb.rs](bridge/acwrd2tx/src/cfb.rs) | Follows directories, sector chains and small streams inside a compound document. |
| [bridge/acwrd2tx/src/cfb/tests.rs](bridge/acwrd2tx/src/cfb/tests.rs) | Exercises compound documents with short, broken or improperly linked streams. |
| [bridge/acwrd2tx/src/early.rs](bridge/acwrd2tx/src/early.rs) | Identifies the earliest Word formats and finds the active text. |
| [bridge/acwrd2tx/src/early/dos.rs](bridge/acwrd2tx/src/early/dos.rs) | Reads page directories and character and paragraph runs in DOS and Xenix files. |
| [bridge/acwrd2tx/src/early/dos_tests.rs](bridge/acwrd2tx/src/early/dos_tests.rs) | Checks representative DOS layouts and rejects inconsistent formatting records. |
| [bridge/acwrd2tx/src/early/mac_font_tests.rs](bridge/acwrd2tx/src/early/mac_font_tests.rs) | Tests historical Macintosh symbols, edited font runs and cancellation. |
| [bridge/acwrd2tx/src/early/mac_fonts.rs](bridge/acwrd2tx/src/early/mac_fonts.rs) | Maps older Macintosh font selections to the characters a reader would see. |
| [bridge/acwrd2tx/src/early/tests.rs](bridge/acwrd2tx/src/early/tests.rs) | Checks early Word document layouts and malformed inputs. |
| [bridge/acwrd2tx/src/early/windows.rs](bridge/acwrd2tx/src/early/windows.rs) | Restores text fragments in their active order in early Windows and OS/2 files. |
| [bridge/acwrd2tx/src/early/windows_tables.rs](bridge/acwrd2tx/src/early/windows_tables.rs) | Uses paragraph properties to distinguish rows and cells in Windows and OS/2 tables. |
| [bridge/acwrd2tx/src/early/windows_tests.rs](bridge/acwrd2tx/src/early/windows_tests.rs) | Tests fast saves, revisions, corruption and limits in early Windows files. |
| [bridge/acwrd2tx/src/ffi.rs](bridge/acwrd2tx/src/ffi.rs) | Implements the library’s C interface. Pretty Finder calls the Rust functions directly. |
| [bridge/acwrd2tx/src/lib.rs](bridge/acwrd2tx/src/lib.rs) | Defines extraction functions, format names, limits, cancellation checks, recovered text and warnings. |
| [bridge/acwrd2tx/src/text.rs](bridge/acwrd2tx/src/text.rs) | Converts historical encodings to Unicode and normalizes paragraph boundaries. |
| [bridge/acwrd2tx/src/text/japanese.rs](bridge/acwrd2tx/src/text/japanese.rs) | Handles Japanese text stored as single or paired bytes. |
| [bridge/acwrd2tx/src/text/tables.rs](bridge/acwrd2tx/src/text/tables.rs) | Supplies character tables for historical text encodings. |
| [bridge/acwrd2tx/src/text/tests.rs](bridge/acwrd2tx/src/text/tests.rs) | Checks the decoded characters and text boundaries against expected Unicode strings. |
| [bridge/acwrd2tx/src/word6.rs](bridge/acwrd2tx/src/word6.rs) | Locates the active pieces and decodes Word 6 and Word 95 text. |
| [bridge/acwrd2tx/src/word6/big5.rs](bridge/acwrd2tx/src/word6/big5.rs) | Supplies mappings for Traditional Chinese text in older Word files. |
| [bridge/acwrd2tx/src/word6/tables.rs](bridge/acwrd2tx/src/word6/tables.rs) | Distinguishes empty cells and row endings in Word 6 and Word 95 tables. |
| [bridge/acwrd2tx/src/word6/tests.rs](bridge/acwrd2tx/src/word6/tests.rs) | Checks Word 6 and Word 95 sample layouts, encodings and invalid offsets. |
| [bridge/acwrd2tx/src/word97.rs](bridge/acwrd2tx/src/word97.rs) | Provides AcWrd2Tx’s own Word 97 reader. The worker gives its existing reader priority. |
| [bridge/acwrd2tx/src/word97/fields.rs](bridge/acwrd2tx/src/word97/fields.rs) | Distinguishes field instructions from the text displayed in the document. |
| [bridge/acwrd2tx/src/word97/revisions.rs](bridge/acwrd2tx/src/word97/revisions.rs) | Checks the stored revision properties that can indicate deleted writing. |
| [bridge/acwrd2tx/src/word97/tables.rs](bridge/acwrd2tx/src/word97/tables.rs) | Preserves boundaries between Word table cells and rows. |
| [bridge/acwrd2tx/src/word97/tests.rs](bridge/acwrd2tx/src/word97/tests.rs) | Exercises reconstruction of Word 97 text, secondary stories and invalid documents. |

### Text and PDF readers

| File | What it does |
| --- | --- |
| [bridge/src/documents/ansi.rs](bridge/src/documents/ansi.rs) | Recognizes terminal escape sequences so readable text can omit them while source views retain them. |
| [bridge/src/documents/encoding.rs](bridge/src/documents/encoding.rs) | Recognizes encoding markers and distinguishes readable legacy text from binary control bytes. |
| [bridge/src/documents/html.rs](bridge/src/documents/html.rs) | Tokenizes HTML incrementally, skips embedded resource data, and budgets memory for visible content. |
| [bridge/src/documents/markdown.rs](bridge/src/documents/markdown.rs) | Parses Markdown in batches or with document-wide context and retrieves the same blocks for previews. |
| [bridge/src/documents/markup.rs](bridge/src/documents/markup.rs) | Projects HTML and Markdown into searchable blocks and sanitizes the formatting used in previews. |
| [bridge/src/documents/mod.rs](bridge/src/documents/mod.rs) | Connects the text, markup, and PDF modules to the worker and tests HTML charset detection. |
| [bridge/src/documents/pdf.rs](bridge/src/documents/pdf.rs) | Coordinates page-by-page search, selected-line preview geometry, and recovery after a layout failure. |
| [bridge/src/documents/pdf/layout.rs](bridge/src/documents/pdf/layout.rs) | Reads Poppler layout XML to recover pages, lines, words, and their bounding boxes. |
| [bridge/src/documents/pdf/plain.rs](bridge/src/documents/pdf/plain.rs) | Reconstructs pages and lines from Poppler plain-text output during recovery. |
| [bridge/src/documents/pdf/process.rs](bridge/src/documents/pdf/process.rs) | Converts Poppler exit statuses and diagnostics into PDF reader failures used by the recovery logic. |
| [bridge/src/documents/text_stream.rs](bridge/src/documents/text_stream.rs) | Searches physical lines with bounded buffers and retrieves source previews and complete matches. |
| [bridge/src/documents/text_stream/source.rs](bridge/src/documents/text_stream/source.rs) | Decodes buffered input and maps native byte bookmarks to UTF-16 positions for seekable previews. |
| [bridge/src/documents/text_stream/tests.rs](bridge/src/documents/text_stream/tests.rs) | Exercises long lines, buffer boundaries, encodings, regular expressions, clipping, and exact selections. |
| [bridge/src/documents/text_stream/word_hyphens.rs](bridge/src/documents/text_stream/word_hyphens.rs) | Recognizes the legacy Word in-word hyphen at U+001E, including across read boundaries. |

### Office document readers

| File | What it does |
| --- | --- |
| [bridge/src/office.rs](bridge/src/office.rs) | Dispatches Office and RTF formats and supplies their common text, formatting, location, and preview model. |
| [bridge/src/office/docx.rs](bridge/src/office/docx.rs) | Streams the Word main story and reconstructs paragraphs, table positions, and local preview context. |
| [bridge/src/office/legacy.rs](bridge/src/office/legacy.rs) | Tries the native Word 97 reader first, calls the embedded AcWrd2Tx reader for earlier files and reports recovery warnings. |
| [bridge/src/office/legacy/word97.rs](bridge/src/office/legacy/word97.rs) | Follows the active Word 97–2003 piece table to reconstruct the visible main story. |
| [bridge/src/office/legacy/word97/compound.rs](bridge/src/office/legacy/word97/compound.rs) | Checks the compound file’s allocation chains before the Word reader opens its streams. |
| [bridge/src/office/legacy/word97/properties.rs](bridge/src/office/legacy/word97/properties.rs) | Reads paragraph, character, and piece formatting used to decide which Word text is visible. |
| [bridge/src/office/legacy/word97/styles.rs](bridge/src/office/legacy/word97/styles.rs) | Resolves inherited Word styles and identifies logical paragraph boundaries. |
| [bridge/src/office/legacy/word97/tests.rs](bridge/src/office/legacy/word97/tests.rs) | Tests mixed encodings, reordered pieces, invalid offsets, and style-relative visibility in binary Word files. |
| [bridge/src/office/odf.rs](bridge/src/office/odf.rs) | Resolves OpenDocument styles and interprets paragraphs, tables, cells, and slide text. |
| [bridge/src/office/odf/stream.rs](bridge/src/office/odf/stream.rs) | Reads ODF incrementally and expands repeated rows or cells when their logical positions are needed. |
| [bridge/src/office/ooxml.rs](bridge/src/office/ooxml.rs) | Resolves OOXML parts and styles and reads workbook cells and presentation text in document order. |
| [bridge/src/office/ooxml/shared_strings.rs](bridge/src/office/ooxml/shared_strings.rs) | Indexes spreadsheet shared strings in memory and spills large indexes and strings to temporary files. |
| [bridge/src/office/package.rs](bridge/src/office/package.rs) | Opens ZIP members, enforces package bounds, and resolves document relationships to internal parts. |
| [bridge/src/office/rtf.rs](bridge/src/office/rtf.rs) | Decodes RTF paragraphs, character controls, code pages, and Unicode escapes. |
| [bridge/src/office/stream_xml.rs](bridge/src/office/stream_xml.rs) | Supplies bounded XML events and tracks namespace and ancestor context for streaming Office readers. |
| [bridge/src/office/tests.rs](bridge/src/office/tests.rs) | Tests extracted text, structure, formatting, encodings, large inputs, and diagnostics across Office formats. |
| [bridge/src/office/xml_encoding.rs](bridge/src/office/xml_encoding.rs) | Selects and validates the encoding of flat documents and XML parts inside Office packages. |

### Search and communication with the desktop

| File | What it does |
| --- | --- |
| [bridge/Cargo.lock](bridge/Cargo.lock) | Pins the worker dependency graph used by Cargo, offline source archives, and notice generation. |
| [bridge/Cargo.toml](bridge/Cargo.toml) | Declares the worker, the local AcWrd2Tx library, the other dependencies and release arithmetic checks. |
| [bridge/src/converters.rs](bridge/src/converters.rs) | Locates the Poppler PDF tools and their data on each system. |
| [bridge/src/converters/process.rs](bridge/src/converters/process.rs) | Drains diagnostics and tracks converter inactivity without counting time spent paused. |
| [bridge/src/lib.rs](bridge/src/lib.rs) | Defines document blocks and failures, selects readers, and identifies the file revision used for a result. |
| [bridge/src/main.rs](bridge/src/main.rs) | Handles search, interactive search, preview, version and processor queries. Lowers the priority of background searches. |
| [bridge/src/paths.rs](bridge/src/paths.rs) | Preserves native path identity across JSON, including filenames with non-UTF-8 bytes on Unix. |
| [bridge/src/protocol.rs](bridge/src/protocol.rs) | Reads requests and emits matches, file warnings, errors and completion records as separate JSON lines. |
| [bridge/src/protocol/match_copy.rs](bridge/src/protocol/match_copy.rs) | Sends a complete selected match in bounded frames and checks the source revision before completion. |
| [bridge/src/search.rs](bridge/src/search.rs) | Sets up traversal, filters, matching, and cancellation for a search request. |
| [bridge/src/search/control.rs](bridge/src/search/control.rs) | Receives interactive pause, resume and cancel commands and wakes readers on cancellation or disconnection. |
| [bridge/src/search/file.rs](bridge/src/search/file.rs) | Scans one file, emits filename and content hits with UTF-16 offsets, and checks the final file revision. |
| [bridge/src/search/memory.rs](bridge/src/search/memory.rs) | Obtains the available-memory estimate from the operating system for search scheduling. |
| [bridge/src/search/pool.rs](bridge/src/search/pool.rs) | Coordinates the bounded path queue, concurrent readers, counters, and event delivery. |
| [bridge/src/search/resources.rs](bridge/src/search/resources.rs) | Estimates per-format memory and PDF slot requirements before admitting concurrent readers. |
| [bridge/src/search/tests.rs](bridge/src/search/tests.rs) | Checks rollback of a changed file’s content hits while preserving its filename hit and other files’ matches. |

### Window, previews and graphics

| File | What it does |
| --- | --- |
| [desktop/qt/CMakeLists.txt](desktop/qt/CMakeLists.txt) | Builds the Qt desktop library and executable and embeds the artwork and offline license resources. |
| [desktop/qt/RSC_PrettyFinder_ico.png](desktop/qt/RSC_PrettyFinder_ico.png) | Approved transparent portrait used to create the launcher and window icons. |
| [desktop/qt/RSC_PrettyFinder_logo.png](desktop/qt/RSC_PrettyFinder_logo.png) | Approved detective portrait with the trademark sign for the guide and About dialog. |
| [desktop/qt/application.cpp](desktop/qt/application.cpp) | Sets the app identity, version, icon, and initial language from saved or system settings. |
| [desktop/qt/application.h](desktop/qt/application.h) | Declares the shared Qt application initialization entry point. |
| [desktop/qt/buttonicons.cpp](desktop/qt/buttonicons.cpp) | Renders bundled SVGs with the colors of the current button palette. |
| [desktop/qt/buttonicons.h](desktop/qt/buttonicons.h) | Names the button artwork and declares the function that assigns it to a Qt button. |
| [desktop/qt/credits.cpp](desktop/qt/credits.cpp) | Shows the logo, credits and original license texts without needing a network connection. |
| [desktop/qt/credits.h](desktop/qt/credits.h) | Declares the entry point for the About and Licenses dialogs. |
| [desktop/qt/icons/chevron-down.svg](desktop/qt/icons/chevron-down.svg) | Lucide artwork for moving to the next occurrence. |
| [desktop/qt/icons/chevron-up.svg](desktop/qt/icons/chevron-up.svg) | Lucide artwork for moving to the previous occurrence. |
| [desktop/qt/icons/chevrons-down.svg](desktop/qt/icons/chevrons-down.svg) | Lucide artwork for moving to the next document. |
| [desktop/qt/icons/chevrons-up.svg](desktop/qt/icons/chevrons-up.svg) | Lucide artwork for moving to the previous document. |
| [desktop/qt/icons/circle-stop.svg](desktop/qt/icons/circle-stop.svg) | Lucide artwork for canceling a search. |
| [desktop/qt/icons/external-link.svg](desktop/qt/icons/external-link.svg) | Lucide artwork for opening the original file. |
| [desktop/qt/icons/folder-open.svg](desktop/qt/icons/folder-open.svg) | Lucide artwork for browsing to a search folder. |
| [desktop/qt/icons/list.svg](desktop/qt/icons/list.svg) | Lucide artwork for opening file error details. |
| [desktop/qt/icons/pause.svg](desktop/qt/icons/pause.svg) | Draws the two bars on the Pause button. |
| [desktop/qt/icons/resume.svg](desktop/qt/icons/resume.svg) | Draws the arrow on the Resume button. |
| [desktop/qt/icons/search.svg](desktop/qt/icons/search.svg) | Lucide artwork for starting a search. |
| [desktop/qt/icons/sliders-horizontal.svg](desktop/qt/icons/sliders-horizontal.svg) | Lucide artwork for showing search options. |
| [desktop/qt/language.cpp](desktop/qt/language.cpp) | Selects the interface language and translates labels, reader warnings and errors into Spanish. |
| [desktop/qt/language.h](desktop/qt/language.h) | Declares interface translation, locale selection, and result-location and error formatting. |
| [desktop/qt/main.cpp](desktop/qt/main.cpp) | Starts the application, accepts an optional search folder, and implements the installed GUI smoke test. |
| [desktop/qt/mainwindow.cpp](desktop/qt/mainwindow.cpp) | Connects the search form, live controls, progress indicators, settings and result browser. |
| [desktop/qt/mainwindow.h](desktop/qt/mainwindow.h) | Declares the main window’s search controls, actions, settings, and layout state. |
| [desktop/qt/pdfpane.cpp](desktop/qt/pdfpane.cpp) | Fits or zooms the page, renders the visible region, and positions the selected word highlight. |
| [desktop/qt/pdfpane.h](desktop/qt/pdfpane.h) | Declares the PDF page view, rendering state, and zoom controls. |
| [desktop/qt/performancesettings.cpp](desktop/qt/performancesettings.cpp) | Displays the worker’s automatic concurrency and saves search-worker and PDF conversion preferences. |
| [desktop/qt/performancesettings.h](desktop/qt/performancesettings.h) | Declares the settings dialog and the function that applies saved limits to a search request. |
| [desktop/qt/previewpane.cpp](desktop/qt/previewpane.cpp) | Presents the filename and directory, text and PDF previews, selection, and copy or save actions. |
| [desktop/qt/previewpane.h](desktop/qt/previewpane.h) | Declares the preview widget and its selection, layout, copy, and open-file actions. |
| [desktop/qt/resultbrowser.cpp](desktop/qt/resultbrowser.cpp) | Populates visible result rows and restores the selection while switching among file and folder views. |
| [desktop/qt/resultbrowser.h](desktop/qt/resultbrowser.h) | Declares the paged results widget, view choices, and navigation interface. |
| [desktop/qt/resultnavigation.cpp](desktop/qt/resultnavigation.cpp) | Binds the four navigation buttons and shortcuts to result selection and updates their translated hints. |
| [desktop/qt/resultnavigation.h](desktop/qt/resultnavigation.h) | Declares the controls for moving between documents and occurrences. |
| [desktop/qt/resultstore.cpp](desktop/qt/resultstore.cpp) | Stores file identities, matches, and diagnostics in temporary SQLite tables and queries them by page. |
| [desktop/qt/resultstore.h](desktop/qt/resultstore.h) | Defines file and occurrence identifiers, result ordering, and the result database interface. |
| [desktop/qt/runtime.cpp](desktop/qt/runtime.cpp) | Locates system or bundled helpers and configures the environment for PDF rendering. |
| [desktop/qt/runtime.h](desktop/qt/runtime.h) | Declares native tool lookup and PDF renderer process configuration. |
| [desktop/qt/searchpump.cpp](desktop/qt/searchpump.cpp) | Reads search output on a separate thread and bounds delivery to the Qt event loop. |
| [desktop/qt/searchpump.h](desktop/qt/searchpump.h) | Declares the search pipe reader thread and its cancellation and flow-control interface. |
| [desktop/qt/searchstatus.cpp](desktop/qt/searchstatus.cpp) | Displays progress and separate warning and error counts. Opens the details list. |
| [desktop/qt/searchstatus.h](desktop/qt/searchstatus.h) | Declares the status widget, scan and error display, and layout updates. |
| [desktop/qt/workerclient.cpp](desktop/qt/workerclient.cpp) | Starts the search or preview process and delivers commands and replies without blocking the window. |
| [desktop/qt/workerclient.h](desktop/qt/workerclient.h) | Declares the desktop worker client and its event and completion callbacks. |

### Operating system packages

| File | What it does |
| --- | --- |
| [packaging/MACOS.txt](packaging/MACOS.txt) | Documents the Universal Mac disk image, bundled components, installation, and verification. |
| [packaging/WINDOWS.txt](packaging/WINDOWS.txt) | Documents the Windows Setup package, bundled runtime, installation, and verification. |
| [packaging/flatpak/build.sh](packaging/flatpak/build.sh) | Builds the Linux bundle and verifies its source archive against the project's exact Git revision. |
| [packaging/flatpak/org.thecrumbs.PrettyFinder.json](packaging/flatpak/org.thecrumbs.PrettyFinder.json) | Describes the KDE environment, allowed file access, ten exported icon sizes, Poppler inputs and offline build. |
| [packaging/flatpak/org.thecrumbs.PrettyFinder.metainfo.xml.in](packaging/flatpak/org.thecrumbs.PrettyFinder.metainfo.xml.in) | Supplies the application information, licenses and release date for Linux software centers. |
| [packaging/flatpak/test-install.sh](packaging/flatpak/test-install.sh) | Installs the Flatpak, checks the reader and PDF tools, updates a marked test copy, removes the app and compares documents. |
| [packaging/icons.py](packaging/icons.py) | Assembles Windows ICO and macOS ICNS containers from the scaled portrait images. |
| [packaging/macos/japanese-cmap.pdf](packaging/macos/japanese-cmap.pdf) | Exercises the installed Poppler reader with a Japanese character map in the Mac package test. |
| [packaging/macos/macho.py](packaging/macos/macho.py) | Copies required Mach-O libraries and rewrites their load paths inside the app bundle. |
| [packaging/macos/package.py](packaging/macos/package.py) | Stages application bundles, combines architectures, creates disk images, and tests installation. |
| [packaging/macos/poppler-bundle-data.patch](packaging/macos/poppler-bundle-data.patch) | Adapts the bundled Poppler build to locate its data after the Mac app is moved. |
| [packaging/macos/poppler.py](packaging/macos/poppler.py) | Builds relocatable PDF helpers and preserves their source and build inputs for distribution. |
| [packaging/native_ci.py](packaging/native_ci.py) | Builds and stages native packages, tests installed copies, and records the build environment and artifacts. |
| [packaging/org.thecrumbs.PrettyFinder.desktop](packaging/org.thecrumbs.PrettyFinder.desktop) | Registers Pretty Finder, its icon and its executable in FreeBSD and Linux desktop menus. |
| [packaging/scale-icon.cpp](packaging/scale-icon.cpp) | Checks the transparent PNG master and scales it to the sizes used by the platform packages. |
| [packaging/windows-launcher.c](packaging/windows-launcher.c) | Starts the private Windows GUI executable from the installation root. |
| [packaging/windows/installer.py](packaging/windows/installer.py) | Collects the Windows runtime and uses Inno Setup to build the per-user installer. |
| [packaging/windows/setup.iss](packaging/windows/setup.iss) | Defines Setup’s install layout, languages, shortcuts, and uninstall behavior. |
| [packaging/x11-tests.sh](packaging/x11-tests.sh) | Starts Xvfb, a session bus and Openbox. Waits for the window manager before starting native tests. |

### Source archives and dependency records

| File | What it does |
| --- | --- |
| [tools/runtime_provenance/common.py](tools/runtime_provenance/common.py) | Provides shared hashing, downloading, archive-reading, and notice-collection functions. |
| [tools/runtime_provenance/macports.py](tools/runtime_provenance/macports.py) | Resolves MacPorts receipts to source recipes, selected variants, and verified distfiles. |
| [tools/runtime_provenance/msys2.py](tools/runtime_provenance/msys2.py) | Resolves bundled UCRT64 files to owning MSYS2 packages and verifies their signed source archives. |
| [tools/runtime_sources.py](tools/runtime_sources.py) | Assembles corresponding runtime sources, file ownership records, and offline notices for the standalone installers. |
| [tools/source_bundle.py](tools/source_bundle.py) | Gathers locked Rust sources and notices and builds the offline project source archive. |
| [tools/tests/test_runtime_sources.py](tools/tests/test_runtime_sources.py) | Checks installer file ownership, source package verification, and checksums. |

### Desktop, document and installation tests

| File | What it does |
| --- | --- |
| [tests/desktop/CMakeLists.txt](tests/desktop/CMakeLists.txt) | Builds the Qt GUI test executable with native picker and capture support and registers the GUI matrix with CTest. |
| [tests/desktop/acwrd2tx_checks.py](tests/desktop/acwrd2tx_checks.py) | Generates old Word test documents and checks search, copying, recovery, cancellation and pauses. |
| [tests/desktop/document_fixtures.py](tests/desktop/document_fixtures.py) | Writes deterministic original PDF, Office, markup, and text examples for search and preview tests. |
| [tests/desktop/fixtures/Ficha.pdf](tests/desktop/fixtures/Ficha.pdf) | Public form supplied by Alfredo for reproducing real Poppler behavior. The fixture notice is in NOTICE.md. |
| [tests/desktop/fixtures/revisions-word97.doc](tests/desktop/fixtures/revisions-word97.doc) | Binary Word fixture for excluding deleted and manually hidden text. |
| [tests/desktop/fixtures/revisions-word97.fodt](tests/desktop/fixtures/revisions-word97.fodt) | Editable flat OpenDocument source for the binary Word revision and visibility fixture. |
| [tests/desktop/fixtures/sample.doc](tests/desktop/fixtures/sample.doc) | Binary Word 97 export used to exercise legacy Word search and preview. |
| [tests/desktop/fixtures/sample.txt](tests/desktop/fixtures/sample.txt) | Original text used to generate the sample.doc fixture. |
| [tests/desktop/fixtures/short-word97.doc](tests/desktop/fixtures/short-word97.doc) | Short multilingual binary Word sample for the native reader and small compound streams. |
| [tests/desktop/fixtures/short-word97.txt](tests/desktop/fixtures/short-word97.txt) | Source text for the short Word fixture, including accented characters and an emoji. |
| [tests/desktop/gui_appearance.cpp](tests/desktop/gui_appearance.cpp) | Measures rendered control layout, palette and glyph contrast, menu lettering, and button artwork. |
| [tests/desktop/gui_appearance.h](tests/desktop/gui_appearance.h) | Declares the appearance, geometry, contrast, and button-icon inspection functions used by the GUI tests. |
| [tests/desktop/gui_capture.cpp](tests/desktop/gui_capture.cpp) | Captures and validates first-launch window images and records how each image was obtained. |
| [tests/desktop/gui_capture.h](tests/desktop/gui_capture.h) | Declares screenshot capture and checks that the image corresponds to the tested window. |
| [tests/desktop/gui_capture_win.cpp](tests/desktop/gui_capture_win.cpp) | Captures the native Windows window and validates its frame for first-launch evidence. |
| [tests/desktop/gui_icon.cpp](tests/desktop/gui_icon.cpp) | Compares the window and About artwork with the two approved masters. |
| [tests/desktop/gui_icon.h](tests/desktop/gui_icon.h) | Declares the test that compares the running application icon with the project artwork. |
| [tests/desktop/gui_matrix.py](tests/desktop/gui_matrix.py) | Runs native GUI scenarios under specified languages, themes, and scales and gathers screenshots and reports. |
| [tests/desktop/gui_search_stream.cpp](tests/desktop/gui_search_stream.cpp) | Pauses and resumes a test search stream so navigation can be checked while hits are still arriving. |
| [tests/desktop/gui_search_stream.h](tests/desktop/gui_search_stream.h) | Declares controls for delivering a search in two batches during GUI tests. |
| [tests/desktop/gui_tests.cpp](tests/desktop/gui_tests.cpp) | Exercises the actual Qt controls, keyboard navigation, result views, previews, and first-launch behavior. |
| [tests/desktop/parallel_checks.py](tests/desktop/parallel_checks.py) | Compares serial and parallel results and tests PDF slots, cancellation, rollback, and complete match and error counts. |
| [tests/desktop/pdf_checks.py](tests/desktop/pdf_checks.py) | Tests PDF streaming, page numbering, selected-line previews, and recovery from decoder failures. |
| [tests/desktop/picker_mac.mm](tests/desktop/picker_mac.mm) | Finds and dismisses the native macOS directory panel for the picker test. |
| [tests/desktop/picker_native.h](tests/desktop/picker_native.h) | Defines the shared probe for observing and dismissing the native directory picker in GUI tests. |
| [tests/desktop/picker_win.cpp](tests/desktop/picker_win.cpp) | Finds and dismisses the native Windows folder dialog for the picker test. |
| [tests/desktop/search_benchmark.py](tests/desktop/search_benchmark.py) | Measures time to first hit, completion time, and peak resident memory for a generated mixed-format search. |
| [tests/desktop/worker_suite.py](tests/desktop/worker_suite.py) | Runs document and source searches, preview, error recovery, filter, parallelism and old Word checks. |
| [tests/installer/runtime-check.py](tests/installer/runtime-check.py) | Exercises installed Word and PDF readers, checks previews and compares each original document with its initial checksum. |
| [tests/installer/verify-windows.ps1](tests/installer/verify-windows.ps1) | Tests the Windows installer, shortcuts, clean launch, Spanish repair, and uninstall in a disposable profile. |
