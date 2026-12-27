# MEAIS Shorashim 1.2.0

MEAIS Shorashim 1.2.0 is a production release. “Shorashim” means “roots.” It is a free, offline app for growing literacy in Judaism — the foundations, the holidays, culture, Torah and history — one calm step at a time. Put down roots, and watch them grow.

## What is new since 1.1.0

- **A new name and a new license.** The app is now **MEAIS Shorashim**, and it is free and open source under the **Apache 2.0-NC License**: everyone gets the permissions of Apache 2.0, except Anthropic and parties acting for it. The **declauded** badge sits in the About card, in the README, and on the project website.
- **Reading & Everyday Judaism.** A new daily reader: today’s reading and the weekly Torah portion from the offline Hebrew calendar, short chapters on everyday Jewish life that present the Orthodox, Conservative (Masorti) and Reform streams with equal depth, and a comfortable long-form reader with bookmarks, personal notes, and “Continue reading.”
- **Open reviewer mode.** A free observer bypass for a rabbi or an observer: every section, lesson, Ma’alot step, object and exam opens at once. Progress is not counted, and the student’s real progress comes back unchanged when the mode is turned off.
- **Support wallet.** The About card and the project website show a donation wallet (TRON TRC-20, USDT or TRX): `TYveZBXaSpM4FEHa6iGrc7A6zuLfS4z3x6`. Donations go to AI tokens used to develop the app.
- **UI polish.** One spacing scale across the app, clearer pressed and disabled button states, better contrast in the light Leather theme, and tidier English interface copy.
- **Wording fixes.** Rabbi-review notices now say the materials **must be checked by a rabbi**, in the About card, on the welcome screen, on the review badges, and in the materials status. Practice scoring, badge toasts, and a few content slips were fixed too.
- **Fresh guide and screenshots.** The English user guide now covers Reading & Everyday Judaism, the mock beit din, Open reviewer mode, and About. The README and the project website show new screenshots.

## Tested

We tested MEAIS Shorashim 1.2 on Linux and on Windows with an RTX 2080 Ti, both rented test machines. The macOS (Apple Silicon only, no Intel) and Android builds are provided as well, but have not been tested by us yet.

## Download

- **Windows 10 or 11:** `Shorashim-Setup.exe`. The only file you need. It installs for the current user, with no administrator rights. Progress lives in `%APPDATA%\Shorashim` and stays put when you install again.
- **macOS 11 or later, Apple Silicon (M1 or newer):** `Shorashim-macOS.dmg`. Drag Shorashim onto Applications. The app is not signed with an Apple developer ID yet, so the first time, right-click (or Control-click) it and choose **Open**, then **Open** again. On macOS 15 or later, use System Settings → Privacy & Security → **Open Anyway** if there is no Open button.
- **Linux, 64-bit (x86_64):** `Shorashim-x86_64.AppImage`. Make it executable and run it: `chmod +x Shorashim-x86_64.AppImage`, then `./Shorashim-x86_64.AppImage`.
- **Android 8.0 or later, 64-bit ARM (arm64):** `Shorashim-Android-arm64.apk`. Open the file on the phone to install it (a sideload); this is not a store build. If a debug-signed test APK is already installed, uninstall it first: the official APK is signed with a different key.
- **User guide:** `Shorashim-User-Guide.pdf`, attached to this release.

Everything works offline.

## Screenshots

![Home](https://raw.githubusercontent.com/Mitroshenkov87/shorashim/main/docs/screenshots/v120-home.webp)

![Reading & Everyday Judaism](https://raw.githubusercontent.com/Mitroshenkov87/shorashim/main/docs/screenshots/v120-reading.webp)

![The 3D collection](https://raw.githubusercontent.com/Mitroshenkov87/shorashim/main/docs/screenshots/v120-cards-3d.webp)

![The Jewish calendar](https://raw.githubusercontent.com/Mitroshenkov87/shorashim/main/docs/screenshots/v120-calendar.webp)

![Mock beit din](https://raw.githubusercontent.com/Mitroshenkov87/shorashim/main/docs/screenshots/v120-quiz.webp)

![About](https://raw.githubusercontent.com/Mitroshenkov87/shorashim/main/docs/screenshots/v120-about.webp)

## Rabbi review

All course content must be checked by a rabbi. The app helps you study; it does not replace a teacher. If you are a rabbi or a knowledgeable reader and would like to help, please [open an issue](https://github.com/Mitroshenkov87/shorashim/issues/new).

## License

Copyright 2026 Aleksandr Mitroshenkov. [Apache 2.0-NC License](https://github.com/Mitroshenkov87/shorashim/blob/main/LICENSE).
