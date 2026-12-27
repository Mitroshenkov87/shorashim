# MEAIS Shorashim

[![declauded](assets/badge/declauded.svg)](https://github.com/delip/declauded)

**[🌐 Project website: mitroshenkov87.github.io/shorashim](https://mitroshenkov87.github.io/shorashim/)** — screenshots, the 3D collection and downloads for Windows, macOS, Linux and Android.

MEAIS Shorashim (“Shorashim” means “roots”) is a free, offline, native app (Rust and iced, Apache 2.0-NC) for growing your literacy in Judaism — the foundations, the holidays, culture, Torah and history — one calm step at a time.

One overall path carries you through named stages: **Beginning**, **Foundations**, **Practice**, **Depth**, **Ready for giyur**, **Going further** and **Talmid**. Preparing for **giyur** and the **beit din** interview is a high stage on that path, not the end of it. Study can go further.

The course is written in the language of Torah and Tanakh — the Written and Oral Torah. It is consistently pro-Israel: Eretz Israel is the heritage the Torah gives the Jewish people, Jerusalem is the eternal undivided capital, and the State of Israel is the Jewish people’s return home.

The current production release is **[v1.2.0](https://github.com/Mitroshenkov87/shorashim/releases/tag/v1.2.0)**. It includes Reading & Everyday Judaism, Open reviewer mode, the Support wallet, and the Apache 2.0-NC license with the declauded badge.

**[Download Shorashim-Setup.exe](https://github.com/Mitroshenkov87/shorashim/releases/latest/download/Shorashim-Setup.exe)** — Windows 10 or 11, for the current user, no administrator rights needed.

**[Download Shorashim-macOS.dmg](https://github.com/Mitroshenkov87/shorashim/releases/latest/download/Shorashim-macOS.dmg)** — Apple Silicon Mac (M1 or newer), macOS 11 or later.

**[Download Shorashim-x86_64.AppImage](https://github.com/Mitroshenkov87/shorashim/releases/latest/download/Shorashim-x86_64.AppImage)** — Linux, 64-bit (x86_64); make it executable and run it, no installation needed.

**[Download Shorashim-Android-arm64.apk](https://github.com/Mitroshenkov87/shorashim/releases/latest/download/Shorashim-Android-arm64.apk)** — Android 8.0 or later, 64-bit (arm64). Open the file on the phone to install (a sideload); this is not a store build. If a debug-signed test APK is already installed, uninstall it first: the official APK is signed with a different key and cannot update that test build in place.

We have tested MEAIS Shorashim on Linux and on Windows with an RTX 2080 Ti, both rented test machines. The macOS (Apple Silicon only, no Intel) and Android builds are provided as well, but have not been tested by us yet.

**[User guide](docs/Shorashim-User-Guide.pdf)** — a short PDF on installing the app and using each part of it.

Learning Judaism is a path, not a cram session. MEAIS Shorashim walks with you: short lessons, honest practice, and the questions a beit din actually asks — so you can answer in your own words, not from a memorized script.

![The home screen, with the literacy path](docs/screenshots/v120-home.webp)

*Home: the literacy path, the daily goal, and today’s study.*

## One path of growing literacy

The scale on the home screen and on **Progress** grows with everything you complete: lessons, holidays, culture, Torah, history, tests and the beit din trainer. **Ready for giyur** opens at 80%, once the beit din section has been read. After it come **Going further** (92%) and **Talmid** (the whole course, and 3000 XP of steady study). The decision of a giyur always rests with the beit din.

## Clothing, Torah scenes, and a Temple you can turn

The **Clothing** page shows how Jews dressed in different ages and communities, from the Exodus to today: 34 figures in eight eras, as 3D models you can turn. Every caption says it must be checked by a rabbi.

**Torah, places and objects** gathers 24 models — the days of Creation, the parting of the sea, Sinai, the Mishkan, the mikveh, and objects of Shabbat and the festivals. Each caption says this is a study aid and an artistic image, not a ruling, and that it must be checked by a rabbi.

Open a 3D **Second Temple** in your collection and turn it with the mouse — look at it from every side. Other ritual objects join the shelf as you study.

![The 3D collection, with a Torah scroll you can turn](docs/screenshots/v120-cards-3d.webp)

*The 3D collection: drag to turn a model, scroll to zoom, double-click to reset the view.*

The figures, the Torah scenes and the ritual objects can be downloaded from the **[models](models/README.md)** folder in this repository — each one has a card with a picture and a link to the file. They are under the same Apache 2.0-NC License as the rest of the project. Every caption must be checked by a rabbi.

## One stage on the path: the beit din

For those heading to giyur, the judges want to know who you are, why you have come, and how you already live. The **beit din interview trainer** gathers the questions rabbis ask, and explains what lies behind them. These are not ready-made answers to memorize. You can read the topics at your own pace, practice with multiple-choice questions, and rehearse — including out loud.

## Learn a little every day

**Lessons** take about 5–10 minutes each, in eight sections — from the foundations of faith to the beit din. Every lesson can be read at the Orthodox, Conservative (Masorti) or Reform level. Each movement is presented on its own terms, with equal care.

**Flashcards** with spaced repetition (1 → 3 → 7 → 14 → 30 days) help the ideas stay with you, including how a point is taught in the other movements.

**Ma'alot** is a 15-step ladder of knowledge, from easier questions to harder ones, with hints when you need them. Section **tests** and a general exam let you review your mistakes in peace.

![The mock beit din in Tests](docs/screenshots/v120-quiz.webp)

*A mock beit din in Tests: a rabbi’s question, your own answer, and a model answer to compare.*

## Reading & Everyday Judaism

**Reading** is the daily reader: today’s reading and the weekly Torah portion from the offline Hebrew calendar, short chapters on everyday Jewish life across the three streams, and a comfortable reader with bookmarks and notes. Three tabs keep it tidy: **Today & Parasha**, **Everyday**, and **Library & Bookmarks**.

![Reading & Everyday Judaism](docs/screenshots/v120-reading.webp)

*Reading & Everyday Judaism: the weekly portion Shemot and today’s reading.*

## Prayer, the calendar, and quiet study

**Prayers** come with Hebrew, a translation and a transliteration — the Shema, and more — so you can learn the words with your eyes and your mouth.

The **Jewish calendar** shows the date, the meaning of the day, the weekly Torah portion, and candle-lighting and fast times for a place you choose.

![Jewish calendar](docs/screenshots/v120-calendar.webp)

*The Jewish calendar: today’s date, the meaning of the day, and the weekly Torah portion.*

If you like, you can play quiet instrumental music (off by default, in Settings).

**Open reviewer mode** is a free observer bypass for a rabbi or an observer: every section, lesson, Ma’alot step, object and exam opens at once. Progress is not counted, and the student’s real progress comes back unchanged when the mode is turned off.

## Download and install

1. Open the **[latest release](https://github.com/Mitroshenkov87/shorashim/releases/latest)** (v1.2.0).
2. Download **`Shorashim-Setup.exe`** — that is the only file you need on Windows.
3. Run the installer. It unpacks the program, the `content` folder (lessons, cards, questions, prayers and the calendar), the 3D models and the music, creates shortcuts, and starts MEAIS Shorashim.

Progress is stored separately, in `%APPDATA%\Shorashim`, and is left as it is if you install the app again. Everything works offline.

### macOS

1. Download **`Shorashim-macOS.dmg`** from the **[same release](https://github.com/Mitroshenkov87/shorashim/releases/latest)**.
2. Open it and drag **Shorashim** onto **Applications**.
3. The app is not signed with an Apple developer ID yet, so the first time macOS will not open it with a double click. Right-click (or Control-click) **Shorashim** in Applications and choose **Open**, then **Open** again. On macOS 15 or later, if there is no Open button, go to **System Settings → Privacy & Security** and click **Open Anyway**. After that it opens normally.

Progress is stored in `~/Library/Application Support/Shorashim`. The macOS build is for Apple Silicon only (M1 or newer), not Intel.

### Linux

1. Download **`Shorashim-x86_64.AppImage`** from the **[same release](https://github.com/Mitroshenkov87/shorashim/releases/latest)**.
2. Make it executable and run it:

   ```sh
   chmod +x Shorashim-x86_64.AppImage
   ./Shorashim-x86_64.AppImage
   ```

   Or right-click the file → Properties → allow it to run as a program, then double-click it. If your system has no FUSE, run it as `./Shorashim-x86_64.AppImage --appimage-extract-and-run`.

Progress is stored in `~/.local/share/Shorashim` (or `$XDG_DATA_HOME/Shorashim`).

### Android

1. Download **`Shorashim-Android-arm64.apk`** from the **[same release](https://github.com/Mitroshenkov87/shorashim/releases/latest)**.
2. Open the file on the phone to install it (a sideload). Android may ask you to allow installs from this source. This is not a store build.
3. If a debug-signed test APK of Shorashim is already on the phone, uninstall it first. The official APK is signed with a different key and cannot update that test build in place.

The app runs on Android 8.0 or later, on 64-bit ARM phones (arm64). Progress is stored in the app's private storage.

## Course content

Lessons, cards, quiz questions, the interview trainer, prayers and calendar texts are ordinary JSON files in a `content` folder next to the program — nothing of this is built into the `.exe`. A wording fix is an edit to a file and a short repack of the installer; Rust does not need to be compiled again.

A short guide to editing and checking the files is in [`docs/CONTENT-UPDATES.md`](docs/CONTENT-UPDATES.md). If a file is missing or invalid, the app shows a calm message with the file, the line and what is wrong; it does not crash.

## Rabbi review

All course content must be checked by a rabbi. The checklists are:

- [`docs/RABBI-REVIEW.md`](docs/RABBI-REVIEW.md)
- [`docs/RABBI-REVIEW.en.md`](docs/RABBI-REVIEW.en.md)

They share the same item ids (lessons, cards, questions, interview items, prayers, calendar days, figures and scenes).

If you are a rabbi or a knowledgeable reader and would like to help, please [open an issue](https://github.com/Mitroshenkov87/shorashim/issues/new) and cite the item id. The app helps you study; it does not replace a teacher.

## About

The **About** card in Settings shows the app and content versions, the **Apache 2.0-NC** license, the declauded badge, the list of sources, and the donation wallet.

![The About card in Settings](docs/screenshots/v120-about.webp)

*About: Apache 2.0-NC, the declauded badge, and the Support wallet.*

All screenshots on this page were captured on Windows with an RTX 2080 Ti (a rented test machine).

## Support

Donations go to AI tokens used to develop the app.

Donations (TRON TRC-20, USDT or TRX): `TYveZBXaSpM4FEHa6iGrc7A6zuLfS4z3x6`  
Send only via the TRON (TRC-20) network; other networks lose funds permanently.

## Build from source

Rust stable ([rustup](https://rustup.rs)):

```sh
cargo run --release
cargo test
# Windows .exe from Linux (needs mingw-w64):
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

Command control for tests and agents (off by default, localhost only): `shorashim --control`, `shorashim ctl …`, `shorashim --headless` — see [`docs/AUTOMATION.md`](docs/AUTOMATION.md).

Fonts: Noto (SIL OFL 1.1), DejaVu Sans (DejaVu Fonts license).

## License

Copyright 2026 Aleksandr Mitroshenkov. [Apache 2.0-NC License](LICENSE) (`LicenseRef-Apache-2.0-NC`) — see also [`NOTICE`](NOTICE). It is free and open source: it gives everyone the permissions of Apache 2.0 except Anthropic and parties acting for it. The 3D models in this repository, listed in [`models/README.md`](models/README.md), are under the same licence.
