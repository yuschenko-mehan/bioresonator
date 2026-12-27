# Схема і плата

[English below](#schematic-and-board)

> Дослідний прототип, не медичний виріб. Схему перевірено програмою KiCad і симуляцією, але на справжніх деталях її ще ніхто не вмикав. Перші вмикання лише на резисторах 500 Ом і 1 кОм, не на тілі. **На платі є 70 В:** після вимкнення чекайте 10 с, перш ніж торкатися деталей. До першого контакту з тілом схему має перевірити інженер з медичної електроніки.

## Що де лежить

| Файл | Для чого |
| --- | --- |
| [`schematic.pdf`](schematic.pdf) | Уся схема, 7 аркушів |
| [`images/`](images) | Ті самі аркуші та малюнки розміщення, зручні для телефона |
| [`bom.csv`](bom.csv) | Перелік усіх деталей з номіналами й корпусами |
| [`kicad/`](kicad) | Вихідний проєкт для KiCad 9 або новішого |
| [`simulation/`](simulation) | Симуляція, яка бере з'єднання просто зі схеми, і її результати |
| [`bench/`](bench/README.md) | План перевірки на макетній платі: що купити, кроки, які осцилограми зняти |

Спершу дивіться [карту пінів](images/1-karta-piniv.png), [що куди підключити](images/2-pidkliuchennia.png), [розміщення](images/3-rozmishchennia.png) і [дрібні деталі](images/4-dribni-detali.png).

## Плата 0.4: що змінилося

- Вихід тепер до **100 мА на 500 Ом** замість 19 мА. Це рівень серійних міостимуляторів: [Compex](https://www.accessdata.fda.gov/cdrh_docs/pdf17/K170903.pdf) заявляє 116 мА на 500 Ом. Йдеться лише про струм: медичним виробом прилад від цього не стає.
- Перемикач SW4 обирає 30 або 100 мА. У положенні 30 мА захист теж спрацьовує раніше, на 38 мА.
- Захист побудовано заново: окремий вимір кожної фази, межа 80 В, миттєве закриття транзисторів.
- Додано вхід для сигналів м'язів з окремим гніздом.
- Плата стала більшою: 100 × 130 мм. Деталі для плати 0.3 до неї не підходять.
- **Прошивка для плат 0.3 і 0.4 різна:** змінилися піни A10, B1, B4 і масштаб струму. Не запускайте на платі 0.4 прошивку, зібрану для 0.3. Файли плати 0.3 лишилися в [попередній версії](https://github.com/yuschenko-mehan/bioresonator/tree/e716141/hardware).

**Межі, на які орієнтувалися.** [YY 0607-2007](https://qx-files.yaozh.com/ssqxfj/YY06072007.pdf), китайський стандарт на основі старої редакції IEC 60601-2-10, на навантаженні 500 Ом дозволяє до 50 мА середньоквадратичного струму за частоти до 400 Гц, до 300 мДж на імпульс і до 500 В без навантаження. У нас найбільше близько 25 мА (100 мА, дві фази по 300 мкс, 100 Гц) і 1,5 мДж на фазу. [Відкритий уривок IEC 60601-2-10:2012](https://cdn.standards.iteh.ai/samples/18017/8732891356e34d23b88767cebfc101be/IEC-60601-2-10-2012.pdf) вимагає оцінити ризик, якщо струм понад 10 мА або понад 2 мА/см². Повного тексту чинної редакції ми не читали, відповідність стандарту не перевіряли.

## Аркуш 1. Живлення

![Живлення](images/5-skhema-zhyvlennia.png)

| Деталі | Для чого |
| --- | --- |
| BT1 | Одна змінна батарея 18650 із вбудованим захистом. Друга заряджається окремо від приладу, тому людина ніколи не з'єднана з розеткою |
| F1 | Самовідновний запобіжник: обмежує струм, якщо десь коротке замикання |
| SW1 | Вимикач. Лише він скидає спрацьований захист |
| U2 | MT3608, виставлений на 5,0 В: плата WeAct, дисплей, п'єзо |
| U3 | MT3608, виставлений на 12,0 В: живить підвищувач 70 В на аркуші 6 |
| R3, C5, C6 | Згладжують пульсації 12 В |
| C1, C3, C4, C8, C9 | Запас енергії та фільтр завад у живленні |
| R1, R2, C2 | Ділять напругу батареї навпіл для виміру на A2 |
| TP1, R4, R5, C7 | Контроль USB. Дріт від анода діода D4 на платі WeAct дає 1,6 В на B2, коли підключено кабель. Перемичку SB1 на WeAct не замикати |

## Аркуш 2. Процесор і модулі

![Процесор](images/6-skhema-protsesor.png)

| Деталі | Для чого |
| --- | --- |
| A1 | Плата WeAct STM32G431CBU6 Long V1.0: керує всім і вимірює |
| DS1 | Дисплей 2,4" і слот SD для журналу |
| A2 | Bluetooth JDY-23, зв'язок із телефоном |
| A3 | Енкодер: рівень і «Ввід» |
| SW2, SW3 | «Меню» замикає C13 на 3,3 В, «Назад» замикає B7 на мінус |
| BZ1, Q13, R6, R7 | «Тріск»: п'єзо клацає на імпульси. R7 розряджає п'єзо між клацаннями |
| R68, C28 | Скидають дисплей під час увімкнення без участі процесора |
| R8, R9, R10 | Тримають вихід вимкненим, поки процесор стартує |

## Аркуш 3. Вихідний каскад

![Вихідний каскад](images/7-skhema-vykhid.png)

| Деталі | Для чого |
| --- | --- |
| R22, R23, C11 | Зменшують напругу з A4 до 0,66 В, тому навіть найбільший код ЦАП не дає понад 117 мА |
| U1A, Q5, R21, R24, C12 | Регулятор струму: порівнює завдання з напругою на R25 і тримає струм однаковим |
| R25, R63, SW4 | Вимірювальні резистори. SW4 замикає R63: 5,6 Ом для 100 мА. Розімкнений або зламаний перемикач дає 17,6 Ом, тобто малий діапазон 30 мА |
| Q1, Q3 | Фаза «+»: струм іде від електрода A до B |
| Q2, Q4 | Фаза «−»: той самий струм у зворотному напрямку, щоб заряди фаз зрівнялися |
| Q6, Q7, R11–R18, D13, D14 | Відкривають верхні транзистори Q1 і Q2 на лінії 70 В. Стабілітрони бережуть їхні затвори |
| C10, R19 | Конденсатор не пропускає постійний струм до тіла. R19 повільно його розряджає |
| R20 | 82 Ом обмежують сплеск, якщо регулятор пробито |
| Q11, Q12, R31–R33, R66, D10 | Тримають регулятор у роботі між фазами, щоб фаза не починалася зі сплеску |
| U1B, R64, R65, R26, D1 | Підсилюють вимір струму в 5 разів і захищають вхід процесора |
| R27–R30, D2, D3 | Вимір напруги на електродах |
| J1 | Гніздо електродів 2,5 мм |

**Скільки струму реально.** Симуляція, задано 100 мА, фаза 300 мкс:

| Навантаження | Утримується |
| --- | --- |
| Замкнено, 500 Ом | 99 мА |
| 1 кОм | 62 мА |
| 2 кОм | 33 мА |

На початку фази є сплеск до 200–300 мА тривалістю близько 0,5 мкс (заряд ≈0,07 мкКл із 30). Його дає ємність транзисторів і шкіри. На справжній платі його треба виміряти.

## Аркуш 4. Захист

![Захист](images/8-skhema-zakhyst.png)

Цей вузол працює без прошивки.

| Деталі | Для чого |
| --- | --- |
| R34, R61, R35, C14, C29 | Опорні напруги 2,0 і 0,67 В |
| U4A, R36, C15 | Помічає струм понад 120 мА, а в малому діапазоні понад 38 мА |
| U4B, U4C, R37, R38, C16, C26, D4, D5 | Стежать за кожною фазою окремо: довше ≈0,5 мс означає аварію |
| U5, R39, R41 | Защіпка: запам'ятовує аварію і повідомляє процесор через B12 |
| R40, C17, D6 | Скидають защіпку під час увімкнення живлення |
| R42, C18, D7, C19, R43, R44 | Чекають, що прошивка постійно перемикає B5 |
| Q8, Q9, Q10, R45–R47, D12, R62, C20 | Вимикач 70 В. Потрібні дві умови: прошивка жива і немає аварії |
| R48, R49, D8 | Контроль 70 В на C4 |

Защіпка діє чотирма шляхами одразу: закриває Q1–Q4 через U7, вимикає Q8, зупиняє підвищувач і від'єднує електроди реле.

Поодинокі несправності в симуляції, діапазон 100 мА, 500 Ом:

| Несправність | Що стається |
| --- | --- |
| Пробито Q5 між імпульсами | Защіпка за 0,02 мс, у навантаження струм не йде |
| Пробито Q5 посеред фази | Защіпка за кілька мікросекунд, сплеск до 175 мА на 3 мкс |
| Пробито Q5 і водночас замкнено R20 | Те саме, сплеск до 306 мА на 1 мкс |
| Фаза або вихід U7 «завис» увімкненим | Защіпка за 0,53 мс, заряд до 58 мкКл |
| Обірвано дільник підвищувача | Аварія на 79 В |
| Прошивка зупинилася | 70 В зникає за 20–35 мс |
| Завдання струму зависло на максимумі | **Не вимикається**: до 117 мА (у малому діапазоні до 37 мА). Це мусить помітити прошивка |
| Пробито один із Q1–Q4 | **Не вимикається**: помічає лише самоперевірка, аркуш 5 |

## Аркуш 5. Самоперевірка та імітація тіла

![Самоперевірка](images/9-skhema-samoperevirka.png)

| Деталі | Для чого |
| --- | --- |
| K1 | Реле. Без живлення та до кінця перевірки електроди від'єднано з обох боків, а вихід працює на R50 |
| R50 | 470 Ом, 1 %, 3 Вт: відоме навантаження замість тіла. Витримує й 100 мА |
| Q14, R51, R52 | Вмикають реле, коли B6 = 1. Під час старту процесора R52 тримає його вимкненим |
| Q15, R53 | Не дають увімкнути реле, якщо спрацювала защіпка |
| D9 | Гасить викид напруги на котушці |

Перед сеансом прилад подає на R50 пробні імпульси і звіряє струм та напругу в обох фазах. Лише тоді B6 вмикає реле. Під час сеансу перевірка повторюється. Для плати 0.4 перевіряти треба в обох діапазонах: так видно й несправний SW4.

Симуляція самоперевірки, 5 мА на R50:

| Стан | Регулятор, фази «+» / «−» | Напруга на R50, «+» / «−» |
| --- | --- | --- |
| Справний | 5,0 / 5,0 мА | +2,4 / −2,4 В |
| Пробито Q1 | 5,0 / 5,0 мА | +2,4 / −0,3 В |
| Пробито Q2 | 5,0 / 5,0 мА | −0,1 / −2,4 В |
| Пробито Q3 | 5,0 / 5,0 мА | +2,4 / −0,1 В |
| Пробито Q4 | 5,0 / 5,0 мА | +0,1 / −2,4 В |

Пробитого вимикача Q8 так не видно. Його перевіряють окремо: прошивка зупиняє B5 і дивиться на C4, чи впала напруга.

**Імітація тіла.** Якщо реле не вмикати, прилад виконує будь-який режим на R50: струм справжній, але людини в колі немає. R50 є простим резистором і не повторює ємності шкіри. Модель шкіри з конденсатором описано в [плані стенда](bench/README.md).

Самоперевірка не бачить обриву кабелю, поганого електрода чи залиплих контактів реле. Обрив і поганий контакт прошивка шукає окремо, після ввімкнення реле.

## Аркуш 6. Підвищувач 70 В і дозвіл імпульсів

![Підвищувач](images/10-skhema-pidvyshchuvach.png)

| Деталі | Для чого |
| --- | --- |
| U6, L1, Q16, D11, R55, C23 | Піднімають 12 В до ≈70 В |
| R54 | Обмежує струм котушки. Потужність за розрахунком ≈0,8–1 Вт, тому навіть у разі аварії підвищувач не може довго живити великий струм |
| C24, C25 | Запас енергії на імпульс: 22 мкФ, ≈0,055 Дж |
| R56 | Розряджає C24 після вимкнення |
| R57, R58, D17 | Задають 71 В. D17 зупиняє підвищувач під час аварії |
| U4D, R59, R60, C27 | Аварія, якщо напруга понад 80 В |
| U7 | Пропускає імпульси від A8 і A9 лише тоді, коли захист дозволяє |
| SW4, R67 | Повідомляють прошивці через A10, який діапазон обрано. Обірваний дріт читається як 100 мА: тоді прошивка задає меншу напругу, і струм виходить меншим за заданий, а не більшим |

Симуляція замінює підвищувач простим джерелом на 0,8 Вт. Самі U6 і L1 ще треба перевірити на стенді.

## Аркуш 7. Вхід для сигналів м'язів

![Сигнали м'язів](images/11-skhema-myazy.png)

| Деталі | Для чого |
| --- | --- |
| J2 | Окреме гніздо 3,5 мм: два електроди на м'яз, третій на кісткове місце поруч |
| R70–R72 | 220 кОм у кожному дроті. Захищають людину від несправного входу, а вхід від імпульсів |
| D15, D16, C30, C31 | Зрізають викиди та радіозавади |
| R73, R74 | Якщо електрод на м'язі відпав, вихід іде до 3,25 В, і прошивка це бачить |
| U8, R75 | Інструментальний підсилювач, у 5 разів |
| U9A, R76, R77, C32, C33 | Ще у 101 раз, але лише для змінного сигналу |
| U9B, R78, R79, C38 | Середня точка 1,65 В |
| R81, C36, C37, R80, C34 | Чисте живлення і фільтр перед входом B1 |

У симуляції підсилення 475 разів на 100 Гц, смуга ≈15–470 Гц. Після 50 імпульсів ±35 В вихід повертається до спокою за ≈50 мс, прошивці раджено чекати 0,5 с.

**Обмеження.** Читати можна лише коли вихід зупинено й реле відпущене. Відпалий третій електрод видно тільки за сильною завадою 50 Гц. Це не медична електроміографія: вхід показує, наскільки м'яз напружений порівняно з власним спокоєм і максимумом.

## Розміщення

![Розміщення](images/3-rozmishchennia.png)
![Дрібні деталі](images/4-dribni-detali.png)

- Плата 100 × 130 мм. Деталі виміру стоять біля пінів A0–A4, щоб дроти були короткими.
- Підвищувач 70 В стоїть унизу, далеко від виміру та входу м'язів. Обидва MT3608 ставити на штирі, бо під ними є контакти деталей з переднього боку.
- Розміри WeAct узято з креслення виробника. Розміри дисплея, MT3608, JDY-23, енкодера, гнізда, порядок контактів JDY-23 і ніжки реле приблизні: зміряйте куплені модулі.
- Захищені батареї довші за звичайні. Перевірте, чи ваша входить у тримач.

## Доріжки

![Доріжки](images/12-dorizhky.png)

Доріжки проведено під діапазон 100 мА. Перевірка KiCad: 0 непроведених з'єднань, 0 порушень відступів і замикань. Лишилися тільки зауваження до написів. **Плату ще не виготовляли.**

| Що | Як зроблено |
| --- | --- |
| Шари | 4. Два внутрішні шари є суцільним мінусом: він екранує вимір і вхід м'язів від підвищувача |
| 70 В і вихід | Доріжка 0,5 мм, відступ від усього іншого щонайменше 0,6 мм |
| Батарея | 1,5 мм |
| 5 і 12 В, вимір струму | 0,6 мм |
| Q6, Q7, Q9 | Ширші отвори (TO-92 Wide), бо на середній ніжці поруч із базою до 70 В. Ніжки транзистора трохи розігнути |
| Гвинти | Навколо отворів 3,2 мм без міді |
| JDY-23 | Під антеною немає міді |

Дроти до перемикача SW4 додають до R25 приблизно 0,05 Ом, тобто близько 1 % похибки струму.

**Не замовляйте плату до стенда.** Після вимірів можуть змінитися номінали R25, R63, C10, R20 і підвищувача, а це легше виправити у файлі. Перед замовленням:

1. Пройти [план стенда](bench/README.md) на макетній платі.
2. Надрукувати [`print-1to1.pdf`](print-1to1.pdf) у масштабі 100 % і прикласти куплені модулі: дисплей, WeAct, обидва MT3608, JDY-23, енкодер, реле, гнізда, SW4, тримач батареї. Отвори й порядок контактів мають збігтися.
3. Якщо щось змінилося, поправити й повторити перевірку KiCad.

## Порядок складання

1. Виставити 5,0 В і 12,0 В на модулях MT3608 мультиметром, нічого до них не під'єднуючи.
2. Зібрати аркуші 3–6 на макетній платі з навантаженням 500 Ом і 1 кОм. Докладно: [план стенда](bench/README.md).
3. Осцилографом перевірити струм і однаковість площ фаз на самому навантаженні, а не лише на R25.
4. Викликати кожну аварію: замкнути Q5 (стік із витоком), подати 3,3 В на вхід фази, зупинити прошивку. Щоразу 70 В має зникнути.
5. Прикласти модулі до [`print-1to1.pdf`](print-1to1.pdf) і лише після цього замовляти плату. Готову плату перевірити за планом стенда ще раз.

**Правила:** USB підключати тільки без батареї та без електродів. Батарею заряджати лише в окремому зарядному пристрої.

## Що можна вдосконалити

- Перевірити доріжки в [`kicad/`](kicad) очима. Їх провів автотрасувальник, тож деякі довші, ніж могли б бути.
- Зібрати аркуші 3–7 за [планом стенда](bench/README.md) та поділитися осцилограмами. Поки є лише симуляція.
- Зробити контроль пробою Q1–Q4, що працює постійно й без прошивки. Зараз його шукає самоперевірка.
- Уточнити розміри дисплея, MT3608, JDY-23, енкодера і гнізда за справжніми модулями.

Після зміни схеми перевірте її в KiCad (ERC без помилок) і запустіть [`simulate.py`](simulation/simulate.py) та [`simulate_emg.py`](simulation/simulate_emg.py). Зміни, які підвищують струм або послаблюють захист, потребують вимірів, а не лише симуляції.

---

# Schematic and board

> Research prototype, not a medical device. The schematic passed the KiCad checks and a simulation, but nobody has powered it with real parts yet. First power-up only on 500 Ω and 1 kΩ resistors, never on a body. **The board carries 70 V:** wait 10 s after switching off before touching parts. A medical electronics engineer must review it before any contact with a person.

The drawings are labelled in Ukrainian. Units: `к` = kΩ, `М` = MΩ, `Ом` = Ω, `мкФ` = µF, `нФ` = nF, `пФ` = pF, `В` = V, `А` = A, `Вт` = W.

## What is where

| File | What it is for |
| --- | --- |
| [`schematic.pdf`](schematic.pdf) | The whole schematic, 7 sheets |
| [`images/`](images) | The same sheets and the placement drawings, easy to read on a phone |
| [`bom.csv`](bom.csv) | Every part with its value and footprint |
| [`kicad/`](kicad) | Source project for KiCad 9 or later |
| [`simulation/`](simulation) | A simulation that takes its connections straight from the schematic, and its results |
| [`bench/`](bench/README.md#bench-test-of-the-output-and-protection) | Breadboard test plan: what to buy, the steps, which waveforms to capture |

Start with the [pin map](images/1-karta-piniv.png), [what connects where](images/2-pidkliuchennia.png), the [placement](images/3-rozmishchennia.png) and the [small parts](images/4-dribni-detali.png).

## Board 0.4: what changed

- The output now reaches **100 mA into 500 Ω** instead of 19 mA. That is the level of commercial muscle stimulators: [Compex](https://www.accessdata.fda.gov/cdrh_docs/pdf17/K170903.pdf) states 116 mA into 500 Ω. This is about the current only; it does not make the device a medical one.
- Switch SW4 selects 30 or 100 mA. In the 30 mA position the protection also trips earlier, at 38 mA.
- The protection was rebuilt: each phase is timed separately, there is an 80 V limit, and the transistors are closed at once.
- An input for muscle signals with its own jack was added.
- The board grew to 100 × 130 mm. Parts bought for board 0.3 do not fit it.
- **Boards 0.3 and 0.4 need different firmware:** pins A10, B1, B4 and the current scale changed. Do not run firmware built for 0.3 on board 0.4. The files of board 0.3 remain in the [previous version](https://github.com/yuschenko-mehan/bioresonator/tree/e716141/hardware).

**Limits used as a guide.** [YY 0607-2007](https://qx-files.yaozh.com/ssqxfj/YY06072007.pdf), a Chinese standard based on an older edition of IEC 60601-2-10, allows into 500 Ω up to 50 mA r.m.s. at up to 400 Hz, up to 300 mJ per pulse and up to 500 V without a load. Our maximum is about 25 mA r.m.s. (100 mA, two 300 µs phases, 100 Hz) and 1.5 mJ per phase. The [open sample of IEC 60601-2-10:2012](https://cdn.standards.iteh.ai/samples/18017/8732891356e34d23b88767cebfc101be/IEC-60601-2-10-2012.pdf) requires a risk assessment above 10 mA or 2 mA/cm². We have not read the full current edition and have not tested compliance.

## Sheet 1. Power

| Parts | What they are for |
| --- | --- |
| BT1 | One swappable protected 18650 cell. The second one charges outside the device, so a person is never connected to the mains |
| F1 | Resettable fuse: limits the current in a short circuit |
| SW1 | Power switch. Only this clears a tripped protection |
| U2 | MT3608 set to 5.0 V: WeAct board, display, piezo |
| U3 | MT3608 set to 12.0 V: feeds the 70 V converter on sheet 6 |
| R3, C5, C6 | Smooth the 12 V ripple |
| C1, C3, C4, C8, C9 | Energy reserve and supply noise filtering |
| R1, R2, C2 | Halve the battery voltage for measurement on A2 |
| TP1, R4, R5, C7 | USB detection. A wire from the anode of diode D4 on the WeAct board gives 1.6 V on B2 when a cable is plugged in. Leave WeAct jumper SB1 open |

## Sheet 2. Processor and modules

| Parts | What they are for |
| --- | --- |
| A1 | WeAct STM32G431CBU6 Long V1.0 board: controls and measures everything |
| DS1 | 2.4" display and the SD slot for the journal |
| A2 | JDY-23 Bluetooth, the link to the phone |
| A3 | Rotary encoder: level and Enter |
| SW2, SW3 | Menu connects C13 to 3.3 V, Back connects B7 to ground |
| BZ1, Q13, R6, R7 | The crackle: the piezo clicks with the pulses. R7 discharges it between clicks |
| R68, C28 | Reset the display at power-up without the processor |
| R8, R9, R10 | Keep the output off while the processor starts |

## Sheet 3. Output stage

| Parts | What they are for |
| --- | --- |
| R22, R23, C11 | Scale the voltage from A4 down to 0.66 V, so even the largest DAC code gives no more than 117 mA |
| U1A, Q5, R21, R24, C12 | Current regulator: compares the request with the voltage on R25 and holds the current |
| R25, R63, SW4 | Sense resistors. SW4 bridges R63: 5.6 Ω for 100 mA. An open or broken switch leaves 17.6 Ω, the low 30 mA range |
| Q1, Q3 | "+" phase: current flows from electrode A to B |
| Q2, Q4 | "−" phase: the same current the other way, so that the charges cancel |
| Q6, Q7, R11–R18, D13, D14 | Switch the upper transistors Q1 and Q2 on the 70 V line. The Zener diodes protect their gates |
| C10, R19 | The capacitor blocks direct current to the body. R19 slowly discharges it |
| R20 | 82 Ω limits the spike if the regulator is shorted |
| Q11, Q12, R31–R33, R66, D10 | Keep the regulator working between phases so that a phase does not begin with a surge |
| U1B, R64, R65, R26, D1 | Amplify the current reading 5 times and protect the processor input |
| R27–R30, D2, D3 | Electrode voltage measurement |
| J1 | 2.5 mm electrode jack |

**How much current is real.** Simulation, 100 mA requested, 300 µs phase:

| Load | Holds |
| --- | --- |
| Shorted, 500 Ω | 99 mA |
| 1 kΩ | 62 mA |
| 2 kΩ | 33 mA |

Each phase starts with a spike of up to 200–300 mA lasting about 0.5 µs (about 0.07 µC out of 30). It comes from transistor and skin capacitance and must be measured on a real board.

## Sheet 4. Protection

This block works without the firmware.

| Parts | What they are for |
| --- | --- |
| R34, R61, R35, C14, C29 | 2.0 and 0.67 V references |
| U4A, R36, C15 | Detects current above 120 mA, or above 38 mA in the low range |
| U4B, U4C, R37, R38, C16, C26, D4, D5 | Time each phase separately: longer than about 0.5 ms is a fault |
| U5, R39, R41 | Latch: remembers the fault and tells the processor through B12 |
| R40, C17, D6 | Reset the latch at power-up |
| R42, C18, D7, C19, R43, R44 | Expect the firmware to keep toggling B5 |
| Q8, Q9, Q10, R45–R47, D12, R62, C20 | The 70 V switch. It needs both: firmware alive and no fault |
| R48, R49, D8 | 70 V monitoring on C4 |

The latch acts in four ways at once: it closes Q1–Q4 through U7, opens Q8, stops the converter and disconnects the electrodes with the relay.

Single faults in simulation, 100 mA range, 500 Ω:

| Fault | What happens |
| --- | --- |
| Q5 shorted between pulses | Latch in 0.02 ms, no current reaches the load |
| Q5 shorted in the middle of a phase | Latch within microseconds, a spike of up to 175 mA for 3 µs |
| Q5 shorted and R20 bridged at the same time | The same, a spike of up to 306 mA for 1 µs |
| A phase or a U7 output stuck on | Latch in 0.53 ms, up to 58 µC of charge |
| Converter divider broken | Trips at 79 V |
| Firmware stopped | 70 V is gone in 20–35 ms |
| Current request stuck at maximum | **Not stopped**: up to 117 mA (37 mA in the low range). The firmware has to notice |
| One of Q1–Q4 shorted | **Not stopped**: only the self-check on sheet 5 finds it |

## Sheet 5. Self-check and body imitation

| Parts | What they are for |
| --- | --- |
| K1 | Relay. Without power, and until the check has passed, the electrodes are disconnected on both sides and the output works into R50 |
| R50 | 470 Ω, 1%, 3 W: a known load instead of a body, good for 100 mA too |
| Q14, R51, R52 | Switch the relay on when B6 = 1. R52 keeps it off while the processor starts |
| Q15, R53 | Keep the relay off once the latch has tripped |
| D9 | Absorbs the voltage kick of the coil |

Before a session the device sends test pulses into R50 and checks the current and the voltage in both phases. Only then does B6 switch the relay on. The check is repeated during the session. On board 0.4 it has to run in both ranges, which also reveals a faulty SW4.

Simulated self-check, 5 mA into R50:

| Condition | Regulator, "+" / "−" phase | Voltage on R50, "+" / "−" |
| --- | --- | --- |
| Healthy | 5.0 / 5.0 mA | +2.4 / −2.4 V |
| Q1 shorted | 5.0 / 5.0 mA | +2.4 / −0.3 V |
| Q2 shorted | 5.0 / 5.0 mA | −0.1 / −2.4 V |
| Q3 shorted | 5.0 / 5.0 mA | +2.4 / −0.1 V |
| Q4 shorted | 5.0 / 5.0 mA | +0.1 / −2.4 V |

A shorted switch Q8 does not show up this way. It is checked separately: the firmware stops B5 and watches C4 for the voltage to fall.

**Body imitation.** With the relay left off, the device runs any mode into R50: the current is real, but no person is in the circuit. R50 is a plain resistor and does not reproduce skin capacitance. A skin model with a capacitor is described in the [bench plan](bench/README.md#2-loads).

The self-check cannot see a broken cable, a bad electrode or welded relay contacts. The firmware looks for an open circuit and poor contact separately, after the relay switches on.

## Sheet 6. 70 V converter and pulse gating

| Parts | What they are for |
| --- | --- |
| U6, L1, Q16, D11, R55, C23 | Raise 12 V to about 70 V |
| R54 | Limits the coil current. The calculated power is about 0.8–1 W, so even in a fault the converter cannot feed a large current for long |
| C24, C25 | Energy for a pulse: 22 µF, about 0.055 J |
| R56 | Discharges C24 after switching off |
| R57, R58, D17 | Set 71 V. D17 stops the converter in a fault |
| U4D, R59, R60, C27 | Trip above 80 V |
| U7 | Passes the pulses from A8 and A9 only while the protection allows it |
| SW4, R67 | Tell the firmware through A10 which range is selected. A broken wire reads as 100 mA: the firmware then sets a lower voltage, so the current comes out below the set value, not above it |

The simulation replaces the converter with a simple 0.8 W source. U6 and L1 themselves still have to be tested on the bench.

## Sheet 7. Muscle signal input

| Parts | What they are for |
| --- | --- |
| J2 | Its own 3.5 mm jack: two electrodes on the muscle, the third on a bony spot nearby |
| R70–R72 | 220 kΩ in every wire. Protect the person from a faulty input and the input from the pulses |
| D15, D16, C30, C31 | Clip surges and radio noise |
| R73, R74 | If a muscle electrode comes off, the output goes to 3.25 V and the firmware sees it |
| U8, R75 | Instrumentation amplifier, 5 times |
| U9A, R76, R77, C32, C33 | Another 101 times, for the alternating signal only |
| U9B, R78, R79, C38 | 1.65 V midpoint |
| R81, C36, C37, R80, C34 | Clean supply and the filter before input B1 |

In simulation the gain is 475 at 100 Hz and the band about 15–470 Hz. After 50 pulses of ±35 V the output settles in about 50 ms; the firmware is advised to wait 0.5 s.

**Limits.** Read only while the output is stopped and the relay is released. A loose third electrode shows only as strong 50 Hz noise. This is not medical electromyography: it shows how tense a muscle is compared with its own rest and maximum.

## Placement

- 100 × 130 mm board. The measuring parts sit next to pins A0–A4 to keep the connections short.
- The 70 V converter is at the bottom, away from the measurement and the muscle input. Mount both MT3608 on header pins, because contacts of front-side parts lie under them.
- The WeAct dimensions come from the vendor drawing. The display, MT3608, JDY-23, encoder and jack dimensions, the JDY-23 pin order and the relay pins are approximate: measure the modules you bought.
- Protected cells are longer than bare ones. Check that yours fits the holder.

## Tracks

The board is routed for the 100 mA range ([picture](images/12-dorizhky.png)). KiCad check: 0 unrouted connections, 0 clearance violations or shorts. Only silkscreen remarks are left. **No board has been made yet.**

| What | How |
| --- | --- |
| Layers | 4. The two inner layers are solid ground, which shields the measurement and the muscle input from the converter |
| 70 V and the output | 0.5 mm track, at least 0.6 mm from everything else |
| Battery | 1.5 mm |
| 5 and 12 V, current sensing | 0.6 mm |
| Q6, Q7, Q9 | Wider holes (TO-92 Wide), because up to 70 V sits on the pin next to the base. Spread the transistor legs slightly |
| Screws | 3.2 mm around the hole centres is free of copper |
| JDY-23 | No copper under the antenna |

The tracks to switch SW4 add about 0.05 Ω to R25, roughly 1% of current error.

**Do not order the board before the bench test.** The measurements may change R25, R63, C10, R20 and the converter values, and that is easier to fix in a file. Before ordering:

1. Complete the [bench plan](bench/README.md#bench-test-of-the-output-and-protection) on a breadboard.
2. Print [`print-1to1.pdf`](print-1to1.pdf) at 100% and lay the modules you bought on it: display, WeAct, both MT3608, JDY-23, encoder, relay, jacks, SW4, battery holder. Holes and pin order must match.
3. If anything changed, correct it and repeat the KiCad check.

## Assembly order

1. Set 5.0 V and 12.0 V on the MT3608 modules with a multimeter, with nothing connected to them.
2. Build sheets 3–6 on a breadboard with 500 Ω and 1 kΩ loads. Details: [bench plan](bench/README.md#bench-test-of-the-output-and-protection).
3. With an oscilloscope check the current and that the phase areas are equal on the load itself, not only on R25.
4. Cause every fault: short Q5 (drain to source), feed 3.3 V into a phase input, stop the firmware. The 70 V must disappear each time.
5. Lay the modules on [`print-1to1.pdf`](print-1to1.pdf) and only then order the board. Test the finished board with the bench plan again.

**Rules:** connect USB only with the battery out and the electrodes unplugged. Charge the battery only in a separate charger.

## What can be improved

- Review the tracks in [`kicad/`](kicad) by eye. An autorouter laid them, so some are longer than they need to be.
- Build sheets 3–7 following the [bench plan](bench/README.md#bench-test-of-the-output-and-protection) and share oscilloscope captures. So far there is only a simulation.
- Detect a short in Q1–Q4 continuously and without firmware. For now the self-check looks for it.
- Correct the display, MT3608, JDY-23, encoder and jack dimensions from real modules.

After changing the schematic, check it in KiCad (ERC with no errors) and run [`simulate.py`](simulation/simulate.py) and [`simulate_emg.py`](simulation/simulate_emg.py). Changes that raise the current or weaken the protection need measurements, not just a simulation.

## Ліцензія / Licence

Усе в цій папці поширюється за ліцензією [CERN-OHL-P-2.0](LICENSE). / Everything in this folder is licensed under [CERN-OHL-P-2.0](LICENSE).
