# Shorashim 1.1.0

Shorashim 1.1.0 is a production release. Shorashim means “roots.” It is a free, offline app for growing literacy in Judaism — the foundations, the holidays, culture, Torah and history — one calm step at a time.

One overall path carries you through named stages: **Beginning**, **Foundations**, **Practice**, **Depth**, **Ready for giyur**, **Going further** and **Talmid**. Preparing for **giyur** and the **beit din** interview is a high stage on that path, not the end of it. Study can go further.

The course is written in the language of Torah and Tanakh — the Written and Oral Torah. It is consistently pro-Israel: Eretz Israel is the heritage the Torah gives the Jewish people, Jerusalem is the eternal undivided capital, and the State of Israel is the Jewish people’s return home.

**Download:** `Shorashim-Setup.exe` from this release (Windows 10 or 11). That is the only file you need on Windows. The installer unpacks the program, the course files, the 3D models and the music for the current user; no administrator rights are required. Progress is stored in `%APPDATA%\Shorashim` and is left as it is if you install the app again. Everything works offline.

**macOS:** `Shorashim-macOS.dmg` from this release, for an Apple Silicon Mac (M1 or newer) with macOS 11 or later. Open it and drag Shorashim onto Applications. The app is not signed with an Apple developer ID yet, so the first time right-click (or Control-click) Shorashim in Applications and choose **Open**, then **Open** again. On macOS 15 or later, if there is no Open button, go to System Settings → Privacy & Security and click **Open Anyway**. Progress is stored in `~/Library/Application Support/Shorashim`.

**Linux:** `Shorashim-x86_64.AppImage` from this release (64-bit x86_64), no installation needed. Make it executable and run it: `chmod +x Shorashim-x86_64.AppImage`, then `./Shorashim-x86_64.AppImage`. Progress is stored in `~/.local/share/Shorashim`.

So far we have tested Shorashim only on Windows. The macOS (Apple Silicon only, no Intel), Linux (AppImage) and Android builds are provided as well, but have not been tested by us yet.

**Android:** `Shorashim-Android-arm64.apk` from this release, for Android 8.0 or later on 64-bit ARM phones (arm64). Open the file on the phone to install it (a sideload); this is not a store build. If a debug-signed test APK is already installed, uninstall it first: the official APK is signed with a different key and cannot update that test build in place.

**User guide:** [Shorashim-User-Guide.pdf](https://github.com/Mitroshenkov87/shorashim/blob/main/docs/Shorashim-User-Guide.pdf) — a short illustrated guide to installing the app and using each part of it.

## What is new since 1.0.0

The app is no longer described mainly as a giyur trainer. It is a path of growing literacy in Judaism. The scale on the home screen and on **Progress** grows with everything you complete: lessons, holidays, culture, Torah, history, tests and the beit din trainer. **Ready for giyur** opens at 80%, once the beit din section has been read. After it come **Going further** (92%) and **Talmid** (the whole course, and 3000 XP of steady study). The decision of a giyur always rests with the beit din.

The **Clothing** page shows how Jews dressed in different ages and communities, from the Exodus to today: 34 figures in eight eras, as 3D models you can turn. **Torah, places and objects** gathers 24 models — the days of Creation, the parting of the sea, Sinai, the Mishkan, the mikveh, and objects of Shabbat and the festivals. You can also turn a 3D **Second Temple** and other ritual objects. The older ritual models were reduced in size so the packages stay lighter; the letters on the Torah scroll and the ketubah stayed sharp; tefillin and the siddur were left as they were. Every 3D caption says this is a study aid and an artistic image, not a ruling, and that it must be checked by a rabbi.

The figures, the Torah scenes and the ritual objects can be downloaded from the **[models](https://github.com/Mitroshenkov87/shorashim/blob/main/models/README.md)** folder in this repository — each one has a card with a picture and a link to the file. They are under the same Apache 2.0-NC License as the rest of the project.

The toolchain is current: Rust 1.100, edition 2024, and the latest releases of the crates the app uses (including iced 0.14).

## What remains from 1.0.0

The judges want to know who you are, why you have come, and how you already live. The **beit din interview trainer** gathers the questions rabbis ask, and explains what lies behind them. These are not ready-made answers to memorize. You can read the topics at your own pace, practice with multiple-choice questions, and rehearse — including out loud.

**Lessons** of 5–10 minutes, in eight sections, run from the foundations of faith to the beit din. Each lesson can be read at the Orthodox, Conservative (Masorti) or Reform level. Every movement is presented on its own terms, with equal care.

**Flashcards** with spaced repetition help the ideas stay with you, including how a point is taught in the other movements. **Ma'alot** is a 15-step ladder of knowledge, with hints. Section tests and a general exam let you review your mistakes in peace.

**Prayers** come with Hebrew, a translation and a transliteration. The **Jewish calendar** shows the date, the meaning of the day, the weekly Torah portion, and candle-lighting and fast times for a place you choose. You can play quiet instrumental music if you like (off by default, in Settings).

A **reviewer mode** lets a rabbi or a tester open any part of the app without changing a student’s progress.

## Screenshots

![Welcome](https://raw.githubusercontent.com/Mitroshenkov87/shorashim/main/docs/screenshots/welcome.webp)

![The home screen, with the literacy path](https://raw.githubusercontent.com/Mitroshenkov87/shorashim/main/docs/screenshots/home.webp)

![The Clothing page: a 3D figure you can turn](https://raw.githubusercontent.com/Mitroshenkov87/shorashim/main/docs/screenshots/clothing.webp)

![The parting of the sea, a 3D scene you can turn](https://raw.githubusercontent.com/Mitroshenkov87/shorashim/main/docs/screenshots/scenes.webp)

![The Second Temple, a 3D model you can turn](https://raw.githubusercontent.com/Mitroshenkov87/shorashim/main/docs/screenshots/temple.webp)

![Beit din interview trainer](https://raw.githubusercontent.com/Mitroshenkov87/shorashim/main/docs/screenshots/interview.webp)

## Course files and rabbi review

Lessons, cards, questions, prayers, calendar texts, figure captions and scene captions live as JSON files in a `content` folder next to the program, not inside the `.exe`. A wording fix is an edit to a file and a short repack of the installer. If a file is missing or invalid, the app shows a calm message with the file, the line and what is wrong.

All course content must be checked by a rabbi. The checklists [`docs/RABBI-REVIEW.md`](https://github.com/Mitroshenkov87/shorashim/blob/main/docs/RABBI-REVIEW.md) and [`docs/RABBI-REVIEW.en.md`](https://github.com/Mitroshenkov87/shorashim/blob/main/docs/RABBI-REVIEW.en.md) share the same item ids (lessons, cards, questions, interview items, prayers, calendar days, figures and scenes). If you are a rabbi or a knowledgeable reader and would like to help, please open a GitHub issue and cite the item id. The app helps you study; it does not replace a teacher.

## Support

Donations go to AI tokens used to develop the app.

Donations (TRON TRC-20, USDT or TRX): `TYveZBXaSpM4FEHa6iGrc7A6zuLfS4z3x6`  
Send only via the TRON (TRC-20) network; other networks lose funds permanently.

---

# Шорашим 1.1.0

Шорашим 1.1.0 — официальный выпуск. «Шорашим» значит «корни». Это бесплатная офлайн-программа для роста грамотности в иудаизме: основы, праздники, культура, Тора и история, спокойно, шаг за шагом.

Один путь ведёт по ступеням: **Начало**, **Основы**, **Практика**, **Глубина**, **Готов к гиюру**, **Дальше** и **Талмид**. Подготовка к **гиюру** и к беседе в **бейт-дине** — высокая ступень на этом пути, а не его конец. Учиться можно и дальше.

Курс написан языком Торы и Танаха — Письменной и Устной Торы. Он последовательно про-израильский: Эрец-Исраэль — наследие, которое Тора даёт еврейскому народу, Иерусалим — вечная и неделимая столица, а Государство Израиль — возвращение еврейского народа домой.

**Скачать:** `Shorashim-Setup.exe` из этого выпуска (Windows 10 или 11). На Windows нужен только этот файл. Установщик распаковывает программу, учебные материалы, трёхмерные модели и музыку для текущего пользователя; права администратора не нужны. Прогресс хранится в `%APPDATA%\Shorashim` и остаётся на месте, если установить программу снова. Всё работает без сети.

**macOS:** `Shorashim-macOS.dmg` из этого выпуска, для Mac на Apple Silicon (M1 и новее) с macOS 11 или новее. Откройте его и перетащите Shorashim в «Программы». Программа пока не подписана идентификатором разработчика Apple, поэтому при первом запуске нажмите на неё правой кнопкой (или Control) в «Программах», выберите **Открыть**, затем ещё раз **Открыть**. На macOS 15 и новее, если кнопки «Открыть» нет, зайдите в **Системные настройки → Конфиденциальность и безопасность** и нажмите **Всё равно открыть**. Прогресс хранится в `~/Library/Application Support/Shorashim`.

**Linux:** `Shorashim-x86_64.AppImage` из этого выпуска (64-бит x86_64), установка не нужна. Сделайте файл исполняемым и запустите: `chmod +x Shorashim-x86_64.AppImage`, затем `./Shorashim-x86_64.AppImage`. Прогресс хранится в `~/.local/share/Shorashim`.

Пока мы проверяли Шорашим только на Windows. Сборки для macOS (только Apple Silicon, не Intel), Linux (AppImage) и Android тоже выложены, но сами мы их ещё не проверяли.

**Android:** `Shorashim-Android-arm64.apk` из этого выпуска, для Android 8.0 и новее на 64-битных телефонах ARM (arm64). Откройте файл на телефоне, чтобы установить программу (установка с файла, не из магазина). Если уже установлена отладочная тестовая сборка, сначала удалите её: официальный APK подписан другим ключом и не может обновить ту сборку на месте.

**Руководство:** [Shorashim-User-Guide.pdf](https://github.com/Mitroshenkov87/shorashim/blob/main/docs/Shorashim-User-Guide.pdf) — короткое иллюстрированное руководство по установке и по каждой части программы.

## Что нового с версии 1.0.0

Программа больше не описывается главным образом как тренажёр для гиюра. Это путь к грамотности в иудаизме. Шкала на домашнем экране и на странице **Прогресс** растёт от всего, что вы проходите: уроки, праздники, культура, Тора, история, тесты и тренажёр бейт-дина. **Готов к гиюру** открывается на 80%, когда прочитан раздел о бейт-дине. После него идут **Дальше** (92%) и **Талмид** (весь курс и 3000 единиц опыта спокойных занятий). Решение о гиюре всегда остаётся за бейт-дином.

На странице **Одежда** показано, как одевались евреи в разные эпохи и общины, от Исхода до наших дней: 34 фигуры в восьми эпохах, трёхмерные модели, которые можно поворачивать. **Тора, места и предметы** собирает 24 модели — дни Сотворения, расступившееся море, Синай, Мишкан, микве и предметы субботы и праздников. Можно также поворачивать трёхмерный **Второй Храм** и другие ритуальные предметы. Старые ритуальные модели уменьшены, чтобы сборки были легче; буквы на свитке Торы и на кетуббе остались чёткими; тфилин и сидур оставлены как были. В каждой подписи к 3D сказано, что это учебное пособие и художественный образ, а не постановление, и что её нужно проверить у раввина.

Фигуры, сцены из Торы и ритуальные предметы можно скачать из папки **[models](https://github.com/Mitroshenkov87/shorashim/blob/main/models/README.md)** в этом репозитории: у каждой модели есть карточка с картинкой и ссылкой на файл. Они под той же лицензией Apache 2.0-NC, что и вся программа.

Инструменты сборки обновлены: Rust 1.100, редакция 2024 и свежие версии библиотек (в том числе iced 0.14).

## Что осталось с версии 1.0.0

Судьям важно, кто вы, зачем пришли и как уже живёте. **Тренажёр беседы в бейт-дине** собирает вопросы, которые задают раввины, и объясняет, что за ними стоит. Это не готовые ответы для заучивания. Темы можно читать в своём темпе, практиковаться на вопросах с вариантами и репетировать — в том числе вслух.

**Уроки** по 5–10 минут, в восьми разделах, от основ веры до бейт-дина. Каждый урок можно читать на ортодоксальном, консервативном (масорти) или реформистском уровне. Каждое течение изложено на его собственных условиях, с одинаковой заботой.

**Карточки** с интервальным повторением помогают запомнить материал, в том числе то, как ту же мысль объясняют в других течениях. **Маалот** — лестница из 15 ступеней, с подсказками. Тесты по разделам и общий экзамен позволяют спокойно разобрать ошибки.

**Молитвы** даны с ивритом, переводом и транслитерацией. **Еврейский календарь** показывает дату, смысл дня, недельную главу Торы, а также время зажигания свечей и постов для выбранного места. При желании можно включить тихую инструментальную музыку (по умолчанию она выключена, в настройках).

**Режим проверяющего** позволяет раввину или проверяющему открыть любую часть программы, не меняя прогресс учащегося.

## Скриншоты

Те же снимки, что в английской части выше.

## Учебные файлы и проверка раввином

Уроки, карточки, вопросы, молитвы, тексты календаря, подписи к фигурам и сценам лежат обычными JSON-файлами в папке `content` рядом с программой, а не внутри файла `.exe`. Исправление формулировки — это правка файла и короткая пересборка установщика. Если файл отсутствует или повреждён, программа спокойно показывает, какой это файл, какая строка и что не так.

Все учебные материалы нужно проверить у раввина. Списки проверки: [`docs/RABBI-REVIEW.md`](https://github.com/Mitroshenkov87/shorashim/blob/main/docs/RABBI-REVIEW.md) и [`docs/RABBI-REVIEW.en.md`](https://github.com/Mitroshenkov87/shorashim/blob/main/docs/RABBI-REVIEW.en.md). Номера пунктов в них совпадают (уроки, карточки, вопросы, темы бейт-дина, молитвы, дни календаря, фигуры и сцены). Если вы раввин или сведущий читатель и хотите помочь, откройте обращение на GitHub и укажите номер пункта. Программа помогает учиться; она не заменяет учителя.

## Поддержка

Пожертвования идут на токены ИИ, которые используются при разработке программы.

Пожертвования (TRON TRC-20, USDT или TRX): `TYveZBXaSpM4FEHa6iGrc7A6zuLfS4z3x6`  
Отправляйте только через сеть TRON (TRC-20); через другие сети средства будут безвозвратно потеряны.
