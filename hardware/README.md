# Схема і плата

[English below](#schematic-and-board)

> Дослідний прототип, не медичний виріб. Схему перевірено програмою KiCad і симуляцією, але на справжніх деталях її ще ніхто не вмикав. Перші вмикання лише на резисторах 500 Ом і 1 кОм, не на тілі. До першого контакту з тілом схему має перевірити інженер з медичної електроніки.

## Що де лежить

| Файл | Для чого |
| --- | --- |
| [`schematic.pdf`](schematic.pdf) | Уся схема, 4 аркуші |
| [`images/`](images) | Ті самі аркуші та малюнки розміщення, зручні для телефона |
| [`bom.csv`](bom.csv) | Перелік усіх деталей з номіналами й корпусами |
| [`kicad/`](kicad) | Вихідний проєкт для KiCad 9 або новішого |
| [`simulation/`](simulation) | Симуляція, яка бере з'єднання просто зі схеми, і її результати |

Спершу дивіться [карту пінів](images/1-karta-piniv.png), [що куди підключити](images/2-pidkliuchennia.png), [розміщення](images/3-rozmishchennia.png) і [дрібні деталі](images/4-dribni-detali.png).

## Аркуш 1. Живлення

![Живлення](images/5-skhema-zhyvlennia.png)

| Деталі | Для чого |
| --- | --- |
| BT1 | Одна змінна батарея 18650 із вбудованим захистом. Друга заряджається окремо від приладу, тому людина ніколи не з'єднана з розеткою |
| F1 | Самовідновний запобіжник: обмежує струм, якщо десь коротке замикання |
| SW1 | Вимикач. Лише він скидає спрацьований захист |
| U2 | MT3608, виставлений на 5,0 В: плата WeAct, дисплей, п'єзо |
| U3 | MT3608, виставлений на 24,0 В: тільки вихід на електроди |
| R3, C5, C6 | Згладжують пульсації 24 В |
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
| R8, R9, R10 | Тримають вихід вимкненим, поки процесор стартує |

## Аркуш 3. Вихідний каскад

![Вихідний каскад](images/7-skhema-vykhid.png)

| Деталі | Для чого |
| --- | --- |
| R22, R23, C11 | Зменшують напругу з A4 так, що найбільший код ЦАП дорівнює 30 мА |
| U1A, Q5, R21, R24, C12, R25 | Регулятор струму. Порівнює завдання з напругою на R25 (22 Ом) і тримає струм однаковим |
| Q1, Q3 | Фаза «+»: струм іде від електрода A до B |
| Q2, Q4 | Фаза «−»: той самий струм у зворотному напрямку, щоб заряди фаз зрівнялися |
| Q6, Q7, R11–R18 | Узгоджують 3,3 В процесора з транзисторами на 24 В |
| C10, R19 | Конденсатор не пропускає постійний струм до тіла. R19 повільно його розряджає |
| R20 | 680 Ом обмежують струм, навіть якщо регулятор пробито |
| Q11, Q12, R31–R33 | Тримають регулятор у роботі між фазами. Без них струм на початку фази давав сплеск |
| R27–R30, D2, D3 | Вимір напруги на електродах. Діоди захищають входи процесора |
| R26, D1 | Вимір струму з таким самим захистом |
| J1 | Гніздо електродів 2,5 мм |

**Реальна межа струму.** Живлення 24 В і резистор 680 Ом не дають 30 мА на будь-якій шкірі. У симуляції утримується близько 29 мА в разі короткого замикання, 19 мА на 500 Ом, 14 мА на 1 кОм і 6 мА на 3 кОм. На самому початку фази буває коротший за 3 мкс сплеск до 32–44 мА, бо шкіра поводиться і як конденсатор.

## Аркуш 4. Захист

![Захист](images/8-skhema-zakhyst.png)

Цей вузол працює без прошивки.

| Деталі | Для чого |
| --- | --- |
| R34, R35, C14 | Опорна напруга 0,76 В для обох порівнянь |
| U4A, R36, C15 | Помічає струм понад 35 мА |
| D4, D5, R37, R38, C16, U4B | Помічає фазу, довшу приблизно за 1 мс, тобто завислий таймер. Дві найдовші дозволені фази разом тривають 0,61 мс |
| U5, R39, R41 | Защіпка: запам'ятовує аварію, вимикає 24 В і повідомляє процесор через B12 |
| R40, C17, D6 | Скидають защіпку під час увімкнення живлення |
| R42, C18, D7, C19, R43, R44 | Чекають, що прошивка постійно перемикає B5. Завмерла прошивка втрачає 24 В |
| Q8, Q9, Q10, R45–R47 | Вимикач 24 В. Потрібні дві умови: прошивка жива і немає аварії |
| R48, R49, D8, C20 | Контроль 24 В на C4 |

Що показала симуляція несправностей, навантаження 500 Ом (для зупинки прошивки 1 кОм):

| Несправність | Що стається |
| --- | --- |
| Пробито транзистор регулятора Q5 | Защіпка спрацьовує за 0,02 мс |
| Пробито Q5 і водночас замкнено R20 | Сплеск до 151 мА, понад 31 мА разом близько 5 мкс, потім вихід вимкнено |
| Фаза «зависла» увімкненою | Вимкнення за 1,1 мс, заряд близько 21 мкКл |
| Прошивка зупинилася | 24 В зникає за 15–30 мс |

Захист **не замінює** перевірки: пробій одного з транзисторів Q1–Q4 помічає лише прошивка за нерівністю фаз.

## Розміщення

![Розміщення](images/3-rozmishchennia.png)
![Дрібні деталі](images/4-dribni-detali.png)

- Плата 100 × 100 мм. Деталі виміру стоять біля пінів A0–A4, щоб дроти були короткими.
- Модуль 24 В стоїть у нижньому куті, найдалі від виміру. Обидва MT3608 ставити на штирі, бо під ними є контакти деталей з переднього боку.
- **Доріжок ще немає.** Файл плати показує лише місця деталей і потрібні з'єднання, замовляти його рано.
- Розміри WeAct узято з креслення виробника. Розміри дисплея, MT3608, JDY-23, енкодера, гнізда і порядок контактів JDY-23 приблизні: зміряйте куплені модулі.
- Захищені батареї довші за звичайні. Перевірте, чи ваша входить у тримач.

## Порядок складання

1. Виставити 5,0 В і 24,0 В на модулях MT3608 мультиметром, нічого до них не під'єднуючи.
2. Зібрати аркуші 3 і 4 на макетній платі з навантаженням 500 Ом і 1 кОм.
3. Осцилографом перевірити струм на R25, однаковість фаз і відсутність постійної складової.
4. Викликати кожну аварію: замкнути Q5 (колектор з емітером), подати 3,3 В на вхід фази, зупинити прошивку. Щоразу 24 В має зникнути.
5. Лише після цього проводити доріжки й замовляти плату.

**Правила:** USB підключати тільки без батареї та без електродів. Батарею заряджати лише в окремому зарядному пристрої.

## Що можна вдосконалити

- Провести доріжки в [`kicad/`](kicad): суцільний шар мінуса, короткі лінії виміру, 24 В подалі від них.
- Зібрати аркуші 3 і 4 на стенді та поділитися осцилограмами. Поки є лише симуляція.
- Зробити апаратний контроль пробою Q1–Q4. Зараз його помічає тільки прошивка.
- Уточнити розміри дисплея, MT3608, JDY-23, енкодера і гнізда за справжніми модулями.

Після зміни схеми перевірте її в KiCad (ERC без помилок) і запустіть [`simulation/simulate.py`](simulation/simulate.py). Зміни, які підвищують струм або послаблюють захист, потребують вимірів, а не лише симуляції.

---

# Schematic and board

> Research prototype, not a medical device. The schematic passed the KiCad checks and a simulation, but nobody has powered it with real parts yet. First power-up only on 500 Ω and 1 kΩ resistors, never on a body. A medical electronics engineer must review it before any contact with a person.

The drawings are labelled in Ukrainian. Units: `к` = kΩ, `М` = MΩ, `Ом` = Ω, `мкФ` = µF, `нФ` = nF, `пФ` = pF, `В` = V, `А` = A, `Вт` = W.

## What is where

| File | What it is for |
| --- | --- |
| [`schematic.pdf`](schematic.pdf) | The whole schematic, 4 sheets |
| [`images/`](images) | The same sheets and the placement drawings, easy to read on a phone |
| [`bom.csv`](bom.csv) | Every part with its value and footprint |
| [`kicad/`](kicad) | Source project for KiCad 9 or later |
| [`simulation/`](simulation) | A simulation that takes its connections straight from the schematic, and its results |

Start with the [pin map](images/1-karta-piniv.png), [what connects where](images/2-pidkliuchennia.png), the [placement](images/3-rozmishchennia.png) and the [small parts](images/4-dribni-detali.png).

## Sheet 1. Power

| Parts | What they are for |
| --- | --- |
| BT1 | One swappable protected 18650 cell. The second one charges outside the device, so a person is never connected to the mains |
| F1 | Resettable fuse: limits the current in a short circuit |
| SW1 | Power switch. Only this clears a tripped protection |
| U2 | MT3608 set to 5.0 V: WeAct board, display, piezo |
| U3 | MT3608 set to 24.0 V: electrode output only |
| R3, C5, C6 | Smooth the 24 V ripple |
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
| R8, R9, R10 | Keep the output off while the processor starts |

## Sheet 3. Output stage

| Parts | What they are for |
| --- | --- |
| R22, R23, C11 | Scale the voltage from A4 so that the largest DAC code equals 30 mA |
| U1A, Q5, R21, R24, C12, R25 | Current regulator. Compares the request with the voltage on R25 (22 Ω) and holds the current |
| Q1, Q3 | "+" phase: current flows from electrode A to B |
| Q2, Q4 | "−" phase: the same current the other way, so that the charges cancel |
| Q6, Q7, R11–R18 | Let the 3.3 V processor drive the 24 V transistors |
| C10, R19 | The capacitor blocks direct current to the body. R19 slowly discharges it |
| R20 | 680 Ω limits the current even with a shorted regulator |
| Q11, Q12, R31–R33 | Keep the regulator working between phases. Without them each phase began with a current spike |
| R27–R30, D2, D3 | Electrode voltage measurement. The diodes protect the processor inputs |
| R26, D1 | Current measurement with the same protection |
| J1 | 2.5 mm electrode jack |

**The real current limit.** 24 V and 680 Ω cannot deliver 30 mA into any skin. In simulation the stage holds about 29 mA into a short circuit, 19 mA into 500 Ω, 14 mA into 1 kΩ and 6 mA into 3 kΩ. At the very start of a phase there is a spike of 32–44 mA lasting less than 3 µs, because skin also behaves like a capacitor.

## Sheet 4. Protection

This block works without the firmware.

| Parts | What they are for |
| --- | --- |
| R34, R35, C14 | 0.76 V reference for both comparisons |
| U4A, R36, C15 | Detects current above 35 mA |
| D4, D5, R37, R38, C16, U4B | Detects a phase longer than about 1 ms, which means a stuck timer. The two longest allowed phases together take 0.61 ms |
| U5, R39, R41 | Latch: remembers the fault, cuts 24 V and tells the processor through B12 |
| R40, C17, D6 | Reset the latch at power-up |
| R42, C18, D7, C19, R43, R44 | Expect the firmware to keep toggling B5. Frozen firmware loses the 24 V |
| Q8, Q9, Q10, R45–R47 | The 24 V switch. It needs both: firmware alive and no fault |
| R48, R49, D8, C20 | 24 V monitoring on C4 |

Simulated faults, 500 Ω load (1 kΩ for the stopped firmware):

| Fault | What happens |
| --- | --- |
| Regulator transistor Q5 shorted | The latch trips in 0.02 ms |
| Q5 shorted and R20 bridged at the same time | Spike of up to 151 mA, about 5 µs in total above 31 mA, then the output is off |
| A phase stuck on | Off in 1.1 ms, about 21 µC of charge |
| Firmware stopped | 24 V is gone in 15–30 ms |

The protection does **not** replace testing: a short in one of Q1–Q4 is noticed only by the firmware, from unequal phases.

## Placement

- 100 × 100 mm board. The measuring parts sit next to pins A0–A4 to keep the connections short.
- The 24 V module is in the lower corner, farthest from the measurement. Mount both MT3608 on header pins, because contacts of front-side parts lie under them.
- **There are no tracks yet.** The board file shows only where parts go and what must be connected. Do not order it.
- The WeAct dimensions come from the vendor drawing. The display, MT3608, JDY-23, encoder and jack dimensions, and the JDY-23 pin order, are approximate: measure the modules you bought.
- Protected cells are longer than bare ones. Check that yours fits the holder.

## Assembly order

1. Set 5.0 V and 24.0 V on the MT3608 modules with a multimeter, with nothing connected to them.
2. Build sheets 3 and 4 on a breadboard with 500 Ω and 1 kΩ loads.
3. With an oscilloscope check the current on R25, that the phases are equal and that there is no direct component.
4. Cause every fault: short Q5 (collector to emitter), feed 3.3 V into a phase input, stop the firmware. The 24 V must disappear each time.
5. Only then route the tracks and order the board.

**Rules:** connect USB only with the battery out and the electrodes unplugged. Charge the battery only in a separate charger.

## What can be improved

- Route the tracks in [`kicad/`](kicad): a solid ground plane, short measuring lines, 24 V kept away from them.
- Build sheets 3 and 4 on a bench and share oscilloscope captures. So far there is only a simulation.
- Add hardware detection of a short in Q1–Q4. Only the firmware notices it now.
- Correct the display, MT3608, JDY-23, encoder and jack dimensions from real modules.

After changing the schematic, check it in KiCad (ERC with no errors) and run [`simulation/simulate.py`](simulation/simulate.py). Changes that raise the current or weaken the protection need measurements, not just a simulation.

## Ліцензія / Licence

Усе в цій папці поширюється за ліцензією [CERN-OHL-P-2.0](LICENSE). / Everything in this folder is licensed under [CERN-OHL-P-2.0](LICENSE).
