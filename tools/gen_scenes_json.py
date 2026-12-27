"""Writes content/{ru,en}/scenes.json (dev tool; edit the table, run, commit)."""
import json, os
ROOT = os.path.join(os.path.dirname(__file__), "..")
NOTE = {"ru": "Нужно проверить у раввина.", "en": "Must be checked by a rabbi."}

# id: (ru title, ru place, ru caption, en title, en place, en caption)
S = {
"creation-light": ("Первый день: свет", "Берешит 1:1–5",
 "«И сказал Бог: да будет свет». Художественный образ первого дня Творения: свет отделяется от тьмы, и появляются вечер и утро. Тора не описывает, как это выглядело, поэтому сцена — осторожное воображение, а не изображение.",
 "The first day: light", "Bereshit 1:1–5",
 "“And God said: Let there be light.” An artistic image of the first day of Creation: light is separated from darkness, and there is evening and morning. The Torah does not say what it looked like, so this scene is cautious imagination, not a depiction."),
"creation-waters": ("Второй и третий дни: воды и суша", "Берешит 1:6–13",
 "Небосвод разделяет воды над ним и под ним, затем воды собираются в одно место и появляется суша с растениями. Образ условный: Тора даёт порядок событий, а не картину.",
 "The second and third days: waters and land", "Bereshit 1:6–13",
 "A firmament divides the waters above from the waters below, then the waters gather in one place and dry land appears with plants. The image is symbolic: the Torah gives the order of events, not a picture."),
"creation-lights": ("Четвёртый день: светила", "Берешит 1:14–19",
 "Солнце, луна и звёзды поставлены на небосводе «для знамений, и для времён, и для дней, и для годов». От луны зависит еврейский календарь. Образ условный.",
 "The fourth day: the lights", "Bereshit 1:14–19",
 "The sun, the moon and the stars are set in the firmament “for signs, and for seasons, and for days and years.” The Jewish calendar follows the moon. The image is symbolic."),
"creation-life": ("Пятый и шестой дни: живые существа", "Берешит 1:20–31",
 "Рыбы и птицы, затем животные земли и, наконец, человек, созданный «по образу Божьему». Образ условный: сцена передаёт многообразие жизни, а не научную или галахическую модель.",
 "The fifth and sixth days: living creatures", "Bereshit 1:20–31",
 "Fish and birds, then the animals of the earth and, last, the human being made “in the image of God.” The image is symbolic: the scene conveys the variety of life, not a scientific or halachic model."),
"sea-parting": ("Расступившееся море", "Шемот 14, Египет — Тростниковое море",
 "Сыны Израиля проходят по суше среди воды, справа и слева стоят водяные стены. Это один из центральных образов Исхода, о котором мы вспоминаем на Песах и в «Песни моря». Сцена — художественная реконструкция; Тора не описывает вид и число людей.",
 "The parting of the sea", "Shemot 14, Egypt — the Sea of Reeds",
 "The children of Israel cross on dry ground with walls of water to the right and left. It is one of the central images of the Exodus, recalled at Pesach and in the Song of the Sea. The scene is an artistic reconstruction; the Torah does not describe the sight or the numbers."),
"burning-bush": ("Неопалимая купина", "Шемот 3, гора Хорев",
 "Моше видит куст, который горит и не сгорает, и слышит голос, посылающий его к народу в Египет. Сцена — художественный образ; Тора не описывает вид куста.",
 "The burning bush", "Shemot 3, Mount Horeb",
 "Moshe sees a bush that burns and is not consumed, and hears the voice that sends him to the people in Egypt. The scene is an artistic image; the Torah does not describe how the bush looked."),
"sinai": ("Гора Синай", "Шемот 19–20, Синай",
 "Гора в огне, дыме и облаке: здесь народ получил Тору. Мы вспоминаем это событие на Шавуот. Сцена — художественная реконструкция, место горы точно не установлено.",
 "Mount Sinai", "Shemot 19–20, Sinai",
 "The mountain in fire, smoke and cloud, where the people received the Torah. We remember it at Shavuot. The scene is an artistic reconstruction; the exact location of the mountain is not established."),
"noah-ark": ("Ковчег Ноаха", "Берешит 6–9",
 "Ноах строит ковчег по повелению Бога, чтобы сохранить свою семью и животных во время потопа. Размеры ковчега заданы в Торе, остальное — воображение художника.",
 "Noach’s ark", "Bereshit 6–9",
 "Noach builds the ark at God’s command to keep his family and the animals through the flood. The Torah gives the ark’s measurements; the rest is the artist’s imagination."),
"jacob-ladder": ("Лестница Яакова", "Берешит 28:10–22, Бейт-Эль",
 "Яаков спит по дороге в Харан и видит лестницу, по которой поднимаются и спускаются ангелы. Сцена — художественный образ сна.",
 "Yaakov’s ladder", "Bereshit 28:10–22, Beit El",
 "Yaakov sleeps on the road to Haran and sees a ladder with angels going up and down. The scene is an artistic image of the dream."),
"akedah": ("Связывание Ицхака", "Берешит 22, гора Мория",
 "Авраам готов исполнить повеление, но ангел останавливает его, и вместо Ицхака приносят барана. Этот рассказ читают в Рош а-Шана. Сцена — осторожный образ; рассказ глубокий и допускает разные толкования.",
 "The binding of Yitzchak", "Bereshit 22, Mount Moriah",
 "Avraham is ready to carry out the command, but an angel stops him and a ram is offered in Yitzchak’s place. The account is read on Rosh Hashana. The scene is a careful image; the account is profound and open to different readings."),
"mishkan": ("Мишкан — Скиния", "Шемот 25–40, пустыня",
 "Переносной шатёр, в котором народ служил Богу в пустыне: двор, жертвенник, умывальник и сам Мишкан с Ковчегом. Размеры и устройство описаны в Торе, но многое в реконструкции остаётся предположением.",
 "The Mishkan — the Tabernacle", "Shemot 25–40, the desert",
 "The portable tent where the people served God in the desert: the courtyard, the altar, the basin and the Mishkan itself with the Ark. The Torah describes its measures and structure, but much of any reconstruction remains a guess."),
"aron-kodesh-bimah": ("Арон а-кодеш и бима", "Синагога", 
 "В синагоге свитки Торы хранят в арон а-кодеш, шкафу у стены, обращённой к Иерусалиму; с бимы, возвышения, читают Тору. Устройство различается в разных общинах: в некоторых бима стоит посередине, в других — у арон а-кодеш.",
 "The aron kodesh and the bimah", "A synagogue",
 "In a synagogue the Torah scrolls are kept in the aron kodesh, a cabinet on the wall facing Jerusalem; the Torah is read from the bimah, a raised platform. The layout differs between communities: in some the bimah is in the middle, in others by the aron kodesh."),
"mikveh": ("Миква", "Ритуальный бассейн",
 "Миква — бассейн с природной водой, в который погружаются для обновления чистоты. Погружение в микву — часть гиюра. Устройство и правила различаются у течений и общин; их определяет раввин.",
 "The mikveh", "A ritual pool",
 "A mikveh is a pool of natural water used for immersion that renews ritual purity. Immersion in a mikveh is part of giyur. The structure and rules differ between movements and communities; a rabbi decides them."),
"altneuschul": ("Староновая синагога", "Прага, XIII век",
 "Одна из древнейших действующих синагог Европы, построена в готическом стиле. Согласно преданию, на её чердаке лежат остатки старых священных книг. Модель — художественная реконструкция внешнего вида.",
 "The Altneuschul", "Prague, 13th century",
 "One of the oldest working synagogues in Europe, built in the Gothic style. By tradition, the remains of old sacred books lie in its attic. The model is an artistic reconstruction of the exterior."),
"tablets": ("Скрижали Завета", "Шемот 20, 31–34",
 "Две каменные скрижали с Десятью заповедями, данные Моше на Синае. Форма скрижалей с закруглённым верхом — позднейшая традиция; Тора говорит, что они каменные и исписаны с двух сторон.",
 "The Tablets of the Covenant", "Shemot 20, 31–34",
 "Two stone tablets with the Ten Commandments, given to Moshe at Sinai. The rounded top is a later tradition; the Torah says they were stone and written on both sides."),
"ark-covenant": ("Ковчег Завета", "Шемот 25:10–22",
 "Ларец из дерева акации, обложенный золотом, с двумя керувами на крышке. В нём хранились скрижали. Размеры даны в Торе, образ керувов — предположение художника.",
 "The Ark of the Covenant", "Shemot 25:10–22",
 "A chest of acacia wood overlaid with gold, with two keruvim on its cover. It held the tablets. The Torah gives the measurements; the look of the keruvim is the artist’s guess."),
"havdalah-set": ("Набор для авдалы", "Конец Шаббата",
 "Авдала — «разделение» между святым и буднями: благословения над вином, пряностями и свечой с несколькими фитилями. Набор включает бокал, коробочку для пряностей и свечу.",
 "A havdalah set", "The end of Shabbat",
 "Havdalah — “separation” between the holy and the weekday: blessings over wine, spices and a multi-wick candle. The set includes a cup, a spice box and a candle."),
"besamim": ("Коробочка для пряностей", "Авдала",
 "Коробочку с ароматными пряностями (бесамим) передают из рук в руки на авдале, чтобы «утешить душу» после ухода Шаббата. Формы коробочек бывают очень разные.",
 "A spice box", "Havdalah",
 "The box of fragrant spices (besamim) is passed around at havdalah to “comfort the soul” as Shabbat departs. Spice boxes come in very different shapes."),
"dreidel": ("Дрейдл", "Ханука",
 "Волчок с четырьмя буквами нун, гимель, хей, шин — «великое чудо произошло там» (в Израиле: пей вместо шин). Им играют на Хануку; игра — обычай, а не заповедь.",
 "The dreidel", "Hanukkah",
 "A spinning top with four letters: nun, gimel, hey, shin — “a great miracle happened there” (in Israel: pey instead of shin). It is played at Hanukkah; the game is a custom, not a commandment."),
"tzedakah-box": ("Копилка для цдаки", "Цдака",
 "Цдака — справедливое дело: помощь нуждающимся. Во многих домах и синагогах есть копилка, куда перед Шаббатом и праздниками опускают монеты. Тора учит открывать руку бедному.",
 "A tzedakah box", "Tzedakah",
 "Tzedakah means righteous giving: helping those in need. Many homes and synagogues have a box where coins are dropped before Shabbat and holidays. The Torah teaches us to open our hand to the poor."),
"challah": ("Хала", "Шаббат и праздники",
 "Плетёный хлеб Шаббата и праздников. Две халы напоминают о двойной порции манны в пятницу. Над ними говорят благословение «ха-моци».",
 "Challah", "Shabbat and holidays",
 "The braided bread of Shabbat and festivals. Two challot recall the double portion of manna on Friday. The blessing “ha-motzi” is said over them."),
"matzah": ("Маца", "Песах",
 "Хлеб без закваски, который едят на Песах в память об Исходе: народ вышел из Египта так быстро, что тесто не успело подняться. Правила выпечки и проверки строго определяет галаха.",
 "Matzah", "Pesach",
 "Unleavened bread eaten at Pesach in memory of the Exodus: the people left Egypt so quickly that the dough had no time to rise. The rules of baking and supervision are set strictly by halacha."),
"kippah": ("Кипа", "Повседневная жизнь",
 "Головной убор, который евреи носят как знак почтения к Богу. Обычаи отличаются: одни носят кипу всегда, другие — на молитве и учёбе. Форма и цвет кипы показывают разные общины.",
 "The kippah", "Everyday life",
 "A head covering worn by Jews as a sign of reverence for God. Customs differ: some wear it always, others at prayer and study. The shape and colour of a kippah can point to different communities."),
"shabbat-table": ("Субботний стол", "Шаббат",
 "Накрытый стол встречи Шаббата: свечи, бокал для кидуша, две халы, соль и угощения. Стол — место, где семья отдыхает и учится вместе. Обычаи стола отличаются в разных общинах.",
 "The Shabbat table", "Shabbat",
 "A set table for welcoming Shabbat: candles, the kiddush cup, two challot, salt and food. The table is where the family rests and learns together. Table customs differ between communities."),
}
GROUPS = [
 ("torah-scenes", "Сцены Торы", "Scenes from the Torah",
  "Дни Творения, Исход, Синай, праотцы: небольшие диорамы. Тора рассказывает о событиях, но не о внешнем виде, поэтому каждая сцена — осторожный художественный образ.",
  "The days of Creation, the Exodus, Sinai, the patriarchs: small dioramas. The Torah tells of events, not of looks, so every scene is a careful artistic image.",
  ["creation-light","creation-waters","creation-lights","creation-life","noah-ark","jacob-ladder","akedah","burning-bush","sea-parting","sinai"]),
 ("places", "Места", "Places",
  "Мишкан в пустыне, место, где хранят свитки, место погружения и древняя синагога.",
  "The Mishkan in the desert, the place where the scrolls are kept, the place of immersion and an ancient synagogue.",
  ["mishkan","aron-kodesh-bimah","mikveh","altneuschul"]),
 ("objects", "Предметы и обычаи", "Objects and customs",
  "Предметы Шаббата, праздников и повседневной жизни, которые дополняют предметы из уроков.",
  "Objects of Shabbat, festivals and daily life that add to the objects in the lessons.",
  ["tablets","ark-covenant","havdalah-set","besamim","dreidel","tzedakah-box","challah","matzah","kippah","shabbat-table"]),
]
INTRO = {"ru": "Сцены из Торы, места и предметы в 3D: их можно вращать и приближать. Это учебное пособие и художественные образы, а не постановление и не точное изображение.",
         "en": "Scenes from the Torah, places and objects in 3D, which you can turn and zoom. This is a study aid and artistic images, not a ruling and not an exact depiction."}
NOTEPG = {"ru": "Тора рассказывает о событиях, но почти не говорит о том, как они выглядели. Все сцены и места — художественное воображение, а вопросы обычаев — предмет галахи и общинной традиции. Каждая подпись требует проверки у раввина.",
          "en": "The Torah tells of events but says little of how they looked. All scenes and places are artistic imagination, and questions of custom belong to halacha and community tradition. Every caption must be checked by a rabbi."}
for lang in ("ru", "en"):
    k = 0 if lang == "ru" else 3
    out = {"version": 1, "reviewStatus": "должны быть проверены раввином" if lang == "ru" else "must be checked by a rabbi",
           "intro": INTRO[lang], "note": NOTEPG[lang], "groups": []}
    for gid, rt, et, rl, el, ids in GROUPS:
        sc = []
        for i in ids:
            t = S[i]
            cap = t[k + 2].strip()
            if not cap.endswith(NOTE[lang]):
                cap += " " + NOTE[lang]
            sc.append({"id": i, "title": t[k], "place": t[k + 1], "caption": cap})
        out["groups"].append({"id": gid, "title": rt if lang == "ru" else et,
                              "lead": rl if lang == "ru" else el, "scenes": sc})
    d = os.path.join(ROOT, "content", lang)
    json.dump(out, open(os.path.join(d, "scenes.json"), "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    open(os.path.join(d, "scenes.json"), "a").write("\n")
