# <a href="desktop/qt/RSC_PrettyFinder_logo.png" aria-label="Open the full-size logo"><img align="right" src="desktop/qt/RSC_PrettyFinder_logo.png" width="150" height="150" alt="" /></a> Pretty Finder™

Created and directed by **Alfredo Llaquet-Alsina**. Implemented by **ChatGPT**.

You remember writing about a night train. Was it in a letter, a chapter you cut from a novel, or a note you saved from the web? Give Pretty Finder™ a folder and the words `night train`. You can read each passage in its original context, even if you no longer remember what you called the document.

Pretty Finder searches files on your computer. You can use it in English or Spanish on FreeBSD, Linux, Windows, and macOS. Version 0.5.0 is the first release under the new name. It succeeds [Hello Needle](https://github.com/AlfredoLlaquet/helloneedle).

<table><tr><td><a href="https://github.com/AlfredoLlaquet/bsd-first"><img src="bsd-first.svg" width="88" alt="BSD first"></a></td><td>This application was built and tested on BSD first to make it run well on as many operating systems as possible.</td></tr></table>

## Contents

- [Install Pretty Finder](#install-pretty-finder)
  - [FreeBSD](#freebsd)
  - [Linux](#linux)
  - [Windows](#windows)
  - [macOS](#macos)
  - [Check a download](#check-a-download)
  - [Update or remove the application](#update-or-remove-the-application)
- [Find a passage](#find-a-passage)
  - [Pause, resume, or cancel](#pause-resume-or-cancel)
  - [Choose which files and words to search](#choose-which-files-and-words-to-search)
  - [Read and copy a result](#read-and-copy-a-result)
  - [Documents and previews](#documents-and-previews)
  - [Older Word files and warnings](#older-word-files-and-warnings)
  - [Adjust search speed](#adjust-search-speed)
  - [English and Spanish](#english-and-spanish)
- [Build from source](#build-from-source)
  - [Prepare FreeBSD](#prepare-freebsd)
  - [Prepare Linux](#prepare-linux)
  - [Prepare Windows](#prepare-windows)
  - [Prepare macOS](#prepare-macos)
  - [Get the source](#get-the-source)
  - [Compile and start the application](#compile-and-start-the-application)
  - [Build a Linux Flatpak](#build-a-linux-flatpak)
- [License and credits](#license-and-credits)
- [About the Author](#about-the-author)
- [Nerd Section](#nerd-section)
  - [How a search reaches the screen](#how-a-search-reaches-the-screen)
  - [Why old Word documents need two readers](#why-old-word-documents-need-two-readers)
  - [What the other readers keep in memory](#what-the-other-readers-keep-in-memory)
  - [How searches share the computer](#how-searches-share-the-computer)
  - [Packaging and source code](#packaging-and-source-code)
  - [How we tested the reader and desktop](#how-we-tested-the-reader-and-desktop)

## Install Pretty Finder

Choose the download for your system. You can [check your download](#check-a-download) before running the installer. The names `amd64`, `x86_64`, and `x64` all refer to the same family of 64-bit processors made by Intel, AMD, and others. On FreeBSD or Linux, open Terminal from the applications menu and run `uname -m` to see your processor type.

| System | Download 0.5.0 |
| --- | --- |
| FreeBSD 14.4 and 14.5, amd64 | [FreeBSD 14 package](https://github.com/AlfredoLlaquet/prettyfinderapp/releases/download/v0.5.0/prettyfinder-0.5.0-FreeBSD-14-amd64.pkg) |
| FreeBSD 15.1, amd64 | [FreeBSD 15 package](https://github.com/AlfredoLlaquet/prettyfinderapp/releases/download/v0.5.0/prettyfinder-0.5.0-FreeBSD-15-amd64.pkg) |
| Linux, x86_64 | [Flatpak](https://github.com/AlfredoLlaquet/prettyfinderapp/releases/download/v0.5.0/PrettyFinder-0.5.0-Linux-x86_64.flatpak) |
| Windows 10 and 11, x64, or Windows 11 on Arm | [Windows installer](https://github.com/AlfredoLlaquet/prettyfinderapp/releases/download/v0.5.0/PrettyFinder-0.5.0-Windows-x64-Setup.exe) |
| macOS 15 or later, Intel or Apple silicon | [Universal disk image](https://github.com/AlfredoLlaquet/prettyfinderapp/releases/download/v0.5.0/PrettyFinder-0.5.0-macOS-Universal.dmg) |

You can keep Hello Needle installed. Pretty Finder has its own program name, icon, and preferences. You can search the same documents immediately. You don't need to move or convert them.

**The reader for older Word documents comes with the application.** Installing Pretty Finder gives you its copy of the AcWrd2Tx library. A new release of Pretty Finder can update that copy. The installer leaves any separate copy of AcWrd2Tx alone. You don't need to install Antiword, Microsoft Word, or a command-line utility to search Word files.

### FreeBSD

In Terminal, run `freebsd-version -u`. Choose the FreeBSD 14 package for 14.4 or 14.5. Choose the FreeBSD 15 package for 15.1. As root, change to the directory containing the download. For example, if you saved the package in the Downloads folder of the account `maria`, run `cd /home/maria/Downloads`. Substitute your account name for `maria`.

For FreeBSD 14, run the following command.

```sh
pkg install ./prettyfinder-0.5.0-FreeBSD-14-amd64.pkg
```

For FreeBSD 15, run the following command.

```sh
pkg install ./prettyfinder-0.5.0-FreeBSD-15-amd64.pkg
```

The prefix `./` tells `pkg` to look for the package in the current directory. The package manager gets any missing libraries and PDF tools from your configured package repositories. Back in your regular desktop account, choose **Pretty Finder** from the applications menu or type `prettyfinder` in Terminal. To start in your Documents folder, type `prettyfinder "$HOME/Documents"`.

### Linux

Download the `.flatpak` file. If your system lacks Flatpak, follow the [Flatpak setup instructions for your distribution](https://flatpak.org/setup/). For example, on Ubuntu, open Terminal and run `sudo apt install flatpak`. Sign out and back in if your desktop needs to refresh its applications menu.

Open Terminal in the folder containing the download. If you saved the file in Downloads, enter `cd "$HOME/Downloads"`. Run these commands as your regular account. The first adds Flathub as a source of shared libraries. The second installs the copy of Pretty Finder you downloaded. If Flatpak asks to install the KDE runtime, accept. Pretty Finder needs the libraries that come with that runtime.

```sh
flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
flatpak install --user --bundle ./PrettyFinder-0.5.0-Linux-x86_64.flatpak
flatpak run org.thecrumbs.PrettyFinder
```

The last command opens the window. You can also choose **Pretty Finder** from your applications menu. The Flatpak requests read access to files on the computer so you can search entire folders. Flatpak still reserves some system and application directories. If you cannot see a folder, check that your account and the Flatpak can both read it.

### Windows

Use 64-bit Windows 10 version 1903 or later, or Windows 11. In **Settings → System → About**, check **System type**. Windows 11 on Arm runs the x64 program through emulation.

Double-click `PrettyFinder-0.5.0-Windows-x64-Setup.exe`. Choose English or Spanish and follow the instructions. The installer creates a Start menu entry for your account. You can also request a desktop shortcut. Open **Start**, type `Pretty Finder`, and select the program.

To see the default installation folder, press **Windows+R**, type `%LOCALAPPDATA%\Programs\Pretty Finder`, and press **Enter**. If you chose a different folder, open that folder instead. Double-click `prettyfinder.exe` there to start the application. Keep the subfolders with the program.

### macOS

Use the same disk image on a Mac with an Intel processor or Apple silicon running macOS 15 or later. Open `PrettyFinder-0.5.0-macOS-Universal.dmg`. Drag **Pretty Finder** onto the **Applications** shortcut. Eject the disk image, open **Applications**, and double-click **Pretty Finder**.

Pretty Finder carries a local signature. It has no Developer ID signature or Apple notarization. If macOS prevents you from opening the application, check where you obtained the download and read [Apple’s explanation of the warning](https://support.apple.com/en-us/102445).

### Check a download

Download [SHA256SUMS](https://github.com/AlfredoLlaquet/prettyfinderapp/releases/download/v0.5.0/SHA256SUMS) from the [release page](https://github.com/AlfredoLlaquet/prettyfinderapp/releases/tag/v0.5.0). Open the checksum list in a text editor. Each line contains a number followed by a filename. Find the line for your download. To calculate the SHA-256 checksum of the file you received, open a terminal in the folder where you saved it. On Windows, open the folder in File Explorer, type `powershell` in the address bar, and press **Enter**.

| System | Command to run in the download folder |
| --- | --- |
| FreeBSD 14 | `sha256 -q prettyfinder-0.5.0-FreeBSD-14-amd64.pkg` |
| FreeBSD 15 | `sha256 -q prettyfinder-0.5.0-FreeBSD-15-amd64.pkg` |
| Linux | `sha256sum PrettyFinder-0.5.0-Linux-x86_64.flatpak` |
| Windows | `(Get-FileHash .\PrettyFinder-0.5.0-Windows-x64-Setup.exe -Algorithm SHA256).Hash` |
| macOS | `shasum -a 256 PrettyFinder-0.5.0-macOS-Universal.dmg` |

Compare the result with the number beside your filename in `SHA256SUMS`. Ignore the difference between uppercase and lowercase letters. If any other character differs, discard the download and get a fresh copy from the release page.

### Update or remove the application

Quit Pretty Finder first. To update, get the new package for your system and repeat the installation using the new filename. On macOS, choose **Replace** when Finder asks about the existing copy. On Linux, install the new bundle from the release page. Flathub supplies the runtime. Pretty Finder comes from this repository.

| System | How to remove Pretty Finder |
| --- | --- |
| FreeBSD | As root, run `pkg delete prettyfinder`. |
| Linux | In Terminal, run `flatpak uninstall --user org.thecrumbs.PrettyFinder`. |
| Windows | In **Settings → Apps**, choose **Installed apps** on Windows 11 or **Apps & features** on Windows 10. Select **Pretty Finder** and choose **Uninstall**. |
| macOS | Move **Pretty Finder** from Applications to the Trash. |

Removing Pretty Finder leaves your documents alone. An installation of Hello Needle has its own entry.

## Find a passage

1. Click **Browse…** beside **Folder** and select a folder containing several documents.
2. In **Find**, type a word or phrase you remember. Press **Enter** or click **Search**. Pretty Finder searches the folder and its subfolders.
3. Under **Results**, expand a filename and select an occurrence. Read the highlighted passage on the right. **Open original** opens the document in its usual application.

![Pretty Finder highlights “night train” in the second paragraph of a Word for DOS letter while listing matches in eight files.](docs/letters-from-madrid.png)

In this example, the same search found a letter in a Word for DOS file, an entry in an HTML diary, and a train timetable. Notice the warning at the bottom. Pretty Finder recovered the text of the letter, but the old Word format left some of the wording in doubt. **Details…** tells you which file needs a closer look.

### Pause, resume, or cancel

Click **Pause** during a search. Once the status reads **Paused**, you can examine the results already listed. Click **Resume** to continue where you left off. **Ctrl+P** does both. Use **Command+P** on a Mac. The pause lasts only while that search remains open.

Click **Cancel** or press **Escape** to stop, even during a pause. The results already displayed remain available. Starting another search replaces them. **Ctrl+F** returns to the search field and **Ctrl+O** opens the folder chooser. On a Mac use **Command+F** and **Command+O**.

### Choose which files and words to search

Click **Options** to show these controls. Check the settings again when a search returns fewer results than you expect. Pretty Finder remembers your choices.

| Control | What to use it for |
| --- | --- |
| **Exclude subdirectories** | Search just the files directly inside the selected folder. |
| **Path filter** | Enter `*.pdf` to search PDF files. Clear the field to remove the restriction. |
| **Case sensitive** | Distinguish `May` from `may`. |
| **Regular expression** | Search with a pattern. For example, `train [0-9]+` finds `train 23` and `train 107`. Turn the option off to search for punctuation literally. |
| **Search file names** | Look for the words in filenames as well as file contents. A filename can match even when the file is a photograph or a video. |
| **Include hidden files** | Include files and folders normally hidden from view. |
| **Include ignored files** | Include files excluded by rules such as those in a project's `.gitignore` file. |

For web pages and Markdown, **Search in → Document** looks for the words as you read them. A search for `night train` finds `night **train**` in Markdown and `night <strong>train</strong>` in HTML. Choose **Source** to find the markup itself, such as `<strong>`. Both modes search plain text line by line.

### Read and copy a result

**File names** lists documents by name. When two names are identical, the paths distinguish them. Choose **File paths** beside **Results** to see where each file sits within the folder you searched. Choose **Folder tree** to expand one directory at a time. Changing views keeps your place. The directory beneath the preview heading is selectable, so you can copy it.

The four arrow buttons below **Results** work as soon as the first match appears. At either end they wrap around the results found so far.

| Button from left to right | Shortcut | Where you go |
| --- | --- | --- |
| Next document | Ctrl+Down | First match in the next file |
| Next match | F3 or Alt+Down | Following occurrence, even in another file |
| Previous match | Shift+F3 or Alt+Up | Preceding occurrence, even in another file |
| Previous document | Ctrl+Up | First match in the preceding file |

On a Mac, use **Control** for the document shortcuts in the table and **Option** for Alt. If macOS uses the same shortcut, click the corresponding arrow button.

**Copy match** copies the entire occurrence, even if the list shows only a few words. When a match is too long to display at once, Pretty Finder shows it in parts and offers **Save match…**. Choose a filename and folder you can write to. The original document stays untouched.

### Documents and previews

| File type | What you can see |
| --- | --- |
| Plain text, program source, and logs | Line number, matching line, and surrounding lines. Terminal color codes do not split words. |
| HTML and Markdown | The passage or the source line, depending on **Search in**. Image descriptions and captions can match. Pretty Finder skips the image data. |
| PDF | The matching page. Zoom, fit the page, or move to the adjoining pages. **Show text** gives you selectable text. **Show page** returns to the printed page. |
| Word (`.doc`, `.docx`), Rich Text (`.rtf`), OpenDocument Text (`.odt`, `.fodt`) | A paragraph and nearby text. Word `.docx` and OpenDocument Text can also identify the row and column of a table. |
| Excel (`.xlsx`) and OpenDocument spreadsheets (`.ods`) | A sheet and cell address, such as `Quarterly!C7`, with text or a stored value. |
| PowerPoint (`.pptx`) and OpenDocument presentations (`.odp`) | Slide number and matching passage. |

A scan or photograph of a page needs a text layer before Pretty Finder can search its words. When some pages in a PDF contain only pictures, the other pages keep their original numbers. If Pretty Finder recovers the words without their positions, it selects them in **Show text**. The printed page may then have no highlight.

### Older Word files and warnings

Pretty Finder reads Word 97–2003 files directly. The embedded AcWrd2Tx 0.0.2 library handles earlier formats, including Word 6 and 95 and some versions for DOS, Windows, Macintosh, OS/2, and SCO Xenix. Support for these earlier formats is experimental. See the [list of tested formats and limitations](https://github.com/AlfredoLlaquet/AcWrd2Tx/blob/v0.0.2/docs/compatibility.md).

**Check recovered passages against the original before quoting them.** Older versions of Word could keep deleted or hidden writing in the document. Accents, symbols, and the order of the paragraphs can also be uncertain.

**Files scanned** counts the files examined after your filters apply. The count includes files with no searchable text, such as videos and image-only PDFs. A **warning** means the reader recovered text but some of it may be missing or inaccurate. You can get a warning even if the reader found no matches. An **error** means a file could not be opened or processed. Click **Details…** to read or copy the filenames and reasons. The search continues with the remaining files.

### Adjust search speed

Choose **File → Settings…**. A worker is the part of the program that searches one file at a time. More workers let Pretty Finder search more files at once. **Automatic** normally uses half the available logical processors. With eight, that means four workers. Searching one large manuscript still uses one worker. On a mechanical disk, fewer workers may save time by reducing the movement of the drive heads.

Under **Advanced**, **Simultaneous PDF conversions** limits how many workers can run the PDF tools at once. The default is two, or one if you have a single worker. Pretty Finder also checks available memory. New settings apply to the next search.

### English and Spanish

Choose **Language → Español** or **Language → English**. Pretty Finder remembers your choice. Either interface can search documents in other languages.

**En español.** Pulsa **Examinar…** y elige una carpeta. Escribe una palabra o frase en **Buscar** y pulsa **Intro**. Despliega el nombre del archivo y selecciona una coincidencia. Para consultar los avisos o errores, pulsa **Detalles…**.

## Build from source

The packages above are ready to use. To compile the program yourself, prepare your system, get the source, then run the build commands for your system. Run one command at a time in the same terminal. Stop if a command reports an error.

### Prepare FreeBSD

As root, install the following packages. FreeBSD supplies the C++ compiler. Return to your ordinary desktop account before downloading and compiling the source.

```sh
pkg install git cmake ninja rust python3 sqlite3 qt6-base qt6-svg qt6-translations poppler-utils
```

### Prepare Linux

Here are the package names on Ubuntu 24.04. Other Linux distributions supply the same tools under different names. Open Terminal and run the following commands.

```sh
sudo apt update
sudo apt install git build-essential cmake ninja-build python3 libsqlite3-dev qt6-base-dev qt6-svg-dev qt6-qpa-plugins qt6-translations-l10n poppler-utils
```

Run `rustc --version` and `cargo --version`. You need Rust 1.85 or later and its package manager, Cargo. If either is missing or too old, follow the [Rust installation instructions](https://rust-lang.org/tools/install/) and reopen Terminal.

### Prepare Windows

Install [MSYS2](https://www.msys2.org/) for x64. Open **MSYS2 UCRT64** from Start and run `pacman -Syu`. If the update closes the terminal, reopen **MSYS2 UCRT64** and run the command again. Use that terminal for the remaining commands.

```sh
pacman -S --needed git mingw-w64-ucrt-x86_64-{gcc,cmake,ninja,rust,python,sqlite3,qt6-base,qt6-svg,qt6-translations,poppler,poppler-data}
```

### Prepare macOS

In Terminal, run `xcode-select --install` if you need Apple's command line tools. Install [MacPorts](https://www.macports.org/install.php) for your version of macOS. If MacPorts needs the full Xcode application to build Qt, install the version it requests. The following commands assume the standard location for MacPorts.

```sh
export PATH="/opt/local/bin:/opt/local/sbin:$PATH"
export CMAKE_PREFIX_PATH=/opt/local/libexec/qt6:/opt/local
sudo /opt/local/bin/port install git cmake ninja rust cargo python313 sqlite3 qt6-qtbase qt6-qtsvg qt6-qttranslations poppler
```

### Get the source

[Download the complete source archive](https://github.com/AlfredoLlaquet/prettyfinderapp/releases/download/v0.5.0/prettyfinder-0.5.0-source-282eea40ca9e61bb3eb76a763f57a80651ba7c46.tar.gz) and extract it. Open a terminal in the extracted folder containing `CMakeLists.txt` and `SOURCE-REVISION.txt`. The archive includes the Rust dependencies for offline builds. Continue with [Compile and start the application](#compile-and-start-the-application).

To get a Git checkout instead, open a terminal in the folder where you want to keep the project. Git creates a new folder called `prettyfinderapp`. The following commands select the source for this release.

```sh
git clone --branch v0.5.0 --single-branch https://github.com/AlfredoLlaquet/prettyfinderapp.git
cd prettyfinderapp
```

### Compile and start the application

The first time you run CMake, it looks for the compiler and libraries and writes build instructions in a new directory called `build-qt`. The second command follows those instructions. Run both from the folder that contains `CMakeLists.txt`.

**FreeBSD, Linux, and Windows**

```sh
cmake -S . -B build-qt -G Ninja -DCMAKE_BUILD_TYPE=Release
cmake --build build-qt --parallel 2
```

On **FreeBSD or Linux**, run `./build-qt/bin/prettyfinder` from this same directory. To install it for everyone, run `cmake --install build-qt --prefix /usr/local` as root on FreeBSD, or `sudo cmake --install build-qt --prefix /usr/local` on Linux.

On **Windows**, run the following commands in **MSYS2 UCRT64** to install a copy in a new folder named `stage` and launch it.

```sh
cmake --install build-qt --prefix "$PWD/stage"
./stage/prettyfinder.exe
```

The copy you compiled uses MSYS2's libraries. Keep them installed. [The Windows guide](packaging/WINDOWS.txt) explains how to start that copy in File Explorer when MSYS2 is outside `C:\msys64`.

**macOS**

From the source folder, compile for your Mac’s processor. Install the application in your account’s Applications folder, sign the two programs locally, and open the application.

```sh
cmake -S . -B build-qt -G Ninja -DCMAKE_BUILD_TYPE=Release -DPython3_EXECUTABLE=/opt/local/bin/python3.13
cmake --build build-qt --parallel 2
cmake --install build-qt --prefix "$HOME/Applications"
app="$HOME/Applications/Pretty Finder.app"
codesign --force --sign - "$app/Contents/MacOS/prettyfinder-worker"
codesign --force --sign - "$app"
open "$app"
```

Leave the MacPorts libraries and PDF tools installed. The disk image on the release page includes its own copies for both kinds of Mac.

**Check the result.** A window with **Folder** and **Find** should appear. Choose a directory with a document you know. Search for a phrase in that document and select the match. If Qt cannot find a required component, check that you installed the development packages and used the same terminal for the preparation and build commands.

### Build a Linux Flatpak

On an x86_64 Linux computer, use a clean Git checkout. The build script records the commit and collects the source code that belongs to it. In addition to Git, Rust, Cargo, and Python 3, install Flatpak, Flatpak Builder, OSTree, and the XZ compression tools. On Ubuntu, run the following commands from the checkout.

```sh
sudo apt install flatpak flatpak-builder ostree xz-utils
flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
bash packaging/flatpak/build.sh "$PWD/../prettyfinder-packages"
```

Flatpak Builder downloads the KDE tools, the Rust extension, and the Poppler sources. Leave several gigabytes free for the build. Look in `prettyfinder-packages` next to the checkout for the application bundle and its matching source archive.

## License and credits

Pretty Finder™ 0.5.0 as a whole uses the [GNU General Public License, version 3 only](LICENSE). The license covers the program. You keep your rights to your own documents.

Pretty Finder continues Hello Needle, which grew out of [Clapgrep](https://github.com/luleyleo/clapgrep) by Leopold Luley and contributors. The original contributions retain their existing permissions, including the option to use a later GPL version where the author granted it. AcWrd2Tx retains its BSD 2-Clause license. [Licenses and credits](NOTICE.md) records the changes and identifies the authors, translators, libraries, and artwork. Choose **Help → Licenses** to read the notices offline.

## About the Author

Alfredo Llaquet-Alsina is a BSD enthusiast and a writer. His literary work is freely available at [www.TheCrumbs.org](https://www.thecrumbs.org/).

## Nerd Section

### How a search reaches the screen

A C++ program built with Qt 6 Widgets draws the window. A separate Rust program called `prettyfinder-worker` reads documents. The desktop sends a request containing the folder, words, filters, and performance settings. The worker sends back one JSON object per line. Each object describes an event such as a match, a warning, or a change in the file count. You can start reading the first results while the worker is still discovering files.

[The desktop client](desktop/qt/workerclient.cpp) starts the worker beside the application. [The worker entry point](bridge/src/main.rs) distinguishes ordinary searches from interactive ones. An interactive `search-live` request leaves the input channel open for `pause`, `resume`, and `cancel`. The coordinator acknowledges each pause and stops forwarding results. Readers check for cancellation and wait at safe points. Resuming releases the readers. Canceling a paused search wakes them so they can finish. Closing the input channel also ends an interactive search.

The desktop matches each reply to the current job. [The result store](desktop/qt/resultstore.cpp) uses a temporary SQLite database to keep the occurrences and file diagnostics. [The browser](desktop/qt/resultbrowser.cpp) asks for 64 files or 64 occurrences at a time. This keeps the number of visible controls small. A search with 100,001 hits still has a last hit you can reach. If the database cannot grow, check the free space in your temporary directory.

### Why old Word documents need two readers

Saving a change in older versions of Word could append the new wording to the end of the document. An internal table told Word where the new words belonged and which old words to skip. Reading printable bytes in disk order can lose the phrase you want and turn up a sentence the writer had already removed.

[The binary Word reader](bridge/src/office/legacy.rs) first checks for a Word 97–2003 document. Its existing reader understands the visibility rules for that format, including text hidden by an inherited style. If that reader recognizes the format and encounters a failure, the worker preserves the diagnosis. For earlier formats, the worker calls `acwrd2tx::extract_with` directly. It passes a cancellation check and limits the input to 64 MiB. The limit applies to the older reader. The `.docx` reader follows another route entirely.

The [embedded library](bridge/acwrd2tx/README.md) contains the original Rust sources from AcWrd2Tx 0.0.2 except for the command-line entry point. Cargo links the library into the worker. Search, preview, and copying therefore use the same decoder even on a computer that has never had a Word converter installed. The application preserves qualifications from the library and groups them by file. The English and Spanish messages distinguish a partial recovery, a file that could not be read, and a successful search with no match.

### What the other readers keep in memory

[The line reader](bridge/src/documents/text_stream.rs) decodes chunks of a plain text or source file. Literal searches carry enough text forward to recognize a phrase that crosses the boundary between two chunks. A regular expression may need to see a whole line. That case has a 256 MiB budget per line. Windows-1252 fallback lets the reader find words containing accents, inverted question marks, and curly quotes in older text exports.

[The HTML reader](bridge/src/documents/html.rs) skips embedded pictures while preserving visible words and descriptions. It accounts for the text and structure it keeps, with a 1 GiB budget. A saved page can be larger than that on disk. A small page can also grow in memory as the reader constructs its searchable representation.

For `.docx`, the worker opens the compressed document, reads the XML, and joins the fragments of each paragraph before matching. A change of typeface between two letters therefore needn't break a search. The other [Office readers](bridge/src/office.rs) preserve locations such as sheet, cell, slide, and paragraph so the preview can return to the same passage.

Poppler supplies `pdftotext` to extract words and their positions and `pdftoppm` to draw a page. If the layout extractor crashes after delivering part of a document, the worker retracts the incomplete results and tries again using plain text. The desktop removes those provisional rows before showing the replacements. Otherwise a single occurrence on an early page could appear twice.

### How searches share the computer

[The coordinator](bridge/src/search/pool.rs) limits the number of paths waiting for a worker. Before assigning a file, it checks the worker count, the separate limit for PDF tools, and [an estimate of memory use](bridge/src/search/resources.rs). It refreshes its memory estimate about once a second and normally allocates half the available memory to concurrent searches. If the system cannot supply an estimate, the initial budget is 512 MiB. The first file can always start. Individual readers still enforce their own limits.

The main window processes incoming results in batches and gives Qt time to handle the keyboard, mouse, and previews between batches. [The navigation code](desktop/qt/resultnavigation.cpp) and the SQLite database keep track of the selected occurrence when another document enters the list ahead of it. Qt saves your preferences separately from the temporary results.

### Packaging and source code

The [main build instructions](CMakeLists.txt) require CMake 3.21, C++17, Qt 6.4 or newer with Widgets, SVG, and Test, SQLite 3, Python 3.9 or newer, and Cargo with Rust 1.85 or newer. [Cargo.lock](bridge/Cargo.lock) identifies the Rust libraries. [The source bundler](tools/source_bundle.py) copies the exact versions into `vendor`, includes their notices, and configures Cargo to use those local sources. The archive records its Git commit in `SOURCE-REVISION.txt`.

| Platform | How the package is assembled |
| --- | --- |
| FreeBSD | [The package builder](packaging/native_ci.py) stages files under `/usr/local` and asks `pkg` to record the versions of Qt, SQLite, and Poppler supplied by FreeBSD. |
| Linux | [The Flatpak manifest](packaging/flatpak/org.thecrumbs.PrettyFinder.json) uses the KDE 6.11 runtime and compiles the PDF tools from checked source archives. It grants read access to host files and requests no network access. |
| Windows | [The installer builder](packaging/windows/installer.py) collects the libraries, Qt plug-ins, and PDF tools. A [small launcher](packaging/windows-launcher.c) locates the installed libraries and starts `bin\prettyfinder.exe`. |
| macOS | [The Mac packager](packaging/macos/package.py) combines native builds for Apple silicon and Intel, checks their libraries, signs the resulting app locally, and creates the disk image. |

The file `RSC_PrettyFinder_logo.png` carries the trademark sign. The [desktop icon](desktop/qt/RSC_PrettyFinder_ico.png) leaves that sign off so it remains readable at small sizes. Qt scales the original for each size. Windows and macOS get their own icon containers. Flatpak exports sizes from 16 through 512 pixels.

The [0.5.0 release page](https://github.com/AlfredoLlaquet/prettyfinderapp/releases/tag/v0.5.0) includes the source code for the libraries shipped with the Linux, Windows, and macOS packages. Choose the archive labeled `Flatpak-Sources` for Linux or `Windows-x64-Runtime-Sources` for Windows. The Mac app includes libraries for both processors. The two Mac source archives have `arm64` for Apple silicon or `x86_64` for Intel in their names. Download both to study the entire universal application.

### How we tested the reader and desktop

We ran Hello Needle 1.2.0 with Antiword 0.37 and Pretty Finder 0.5.0 on the same six Word examples. Both found the requested passages in three Word 97 files and a DOS document. The other two cases placed the words in separate parts of each document. Pretty Finder found `Hello Done.` in the early Windows example and `Keep now` in the Word 95 example. It reported a warning for each recovery. Hello Needle reported both formats as unsupported. These six examples test particular layouts. They cannot establish how often an arbitrary old document will be recoverable.

The tests exercise accented letters, non-Latin characters, old revisions, empty results, inaccessible files, parallel searches, long lines, page numbers, and matches split across formatting changes. We checked 100,001 occurrences and 490 distinct file errors. We also checked that a pause stops the flow of results, resuming preserves each occurrence exactly once, and canceling a paused search lets the worker exit.

To repeat the tests, build the application as described above. Run the tests from the source folder in a graphical desktop session. On Linux and FreeBSD use an X11 session. The last command opens windows and tests the folder chooser. On Windows and macOS the tests can temporarily change the system appearance, so use a separate test account.

Use `python3.13` on macOS if that is the Python command MacPorts installed, and add `.exe` to the worker filename on Windows.

```sh
cargo test --locked --workspace --manifest-path bridge/Cargo.toml
python3 tests/desktop/worker_suite.py --worker build-qt/bin/prettyfinder-worker --require-doc
python3 -m unittest discover -s tools/tests
ctest --test-dir build-qt --output-on-failure
```

The results and screenshots go in `build-qt/gui-evidence`. The [test driver](tests/desktop/gui_matrix.py) distinguishes supplementary tests that draw windows in memory from tests on a real desktop.

[The original build](https://github.com/AlfredoLlaquet/prettyfinderapp/actions/runs/49258670128) passed 13 jobs. We tested on FreeBSD 14.4, 14.5, and 15.1, a Linux desktop, a clean Flatpak installation, Windows Server 2025 x64, Windows 11 on Arm, and macOS 15 on both Intel and Apple silicon. Windows 11 on Arm ran the x64 installer and application through emulation. We did not test on a Windows 10 desktop or an x64 Windows 11 desktop.

GitHub marked the original run as failed after it could not assign a Mac to assemble the disk image. Both Mac builds had already passed their tests. In a [separate run](https://github.com/AlfredoLlaquet/prettyfinderapp/actions/runs/49272708577), an Intel Mac verified the checksums of those two builds and assembled the universal application. Two clean Macs installed the same disk image, one running macOS 15.8.3 on Intel and the other running macOS 27.0.1 on Apple silicon. Both passed the desktop, PDF, and Word tests. The installer tests compare the sample documents before and after the search.

[Project history and file map](BETTER_AGENTS.md) · [Reader regression cases](tests/desktop/acwrd2tx_checks.py) · [Installer checks](tests/installer/runtime-check.py) · [License inventory](NOTICE.md)
