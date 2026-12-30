# Біорезонатор / Bioresonator

[Українською](#українською) · [English](#english)

> [!WARNING]
> **Дослідний прототип, а не медичний виріб.** Його ще не вмикали на справжній платі. Він не лікує й не ставить діагнозів. Перші проби лише на резисторах 500 Ом і 1 кОм, **не на тілі**. До першого дотику до шкіри схему має перевірити інженер з медичної електроніки.
>
> **Не можна:** з кардіостимулятором чи іншим імплантом; під час вагітності; при епілепсії; на грудях, шиї й голові; на ранах, при інфекції, тромбозі чи пухлині в зоні дії; на свіжих травмах м'язів, сухожиль і кісток; поки під'єднано USB.
>
> **Research prototype, not a medical device.** It has not yet been powered up on a real board. It does not treat or diagnose anything. First tests on 500 Ω and 1 kΩ resistors only, **not on a body**. A medical electronics engineer must review the circuit before any skin contact.
>
> **Do not use:** with a pacemaker or other implant; during pregnancy; with epilepsy; on the chest, neck or head; on wounds, or with infection, thrombosis or a tumour in the area; on fresh muscle, tendon or bone injuries; while USB is connected.

## Українською

Електростимулятор, який слухає тіло. За задумом автора він діє на точки, як голка в акупунктурі, але струмом і без проколу, а на кожному імпульсі вимірює відповідь тіла.

**[Відкрити демо в браузері](https://yuschenko-mehan.github.io/bioresonator/):** модель приладу на уявній шкірі, карта точок. Нічого встановлювати не треба.

**[Завантажити готові файли](downloads/README.md):** Android-застосунок, прошивка, вебверсія.

**М'язи.** Прилад має діяти й на м'язи: це міостимуляція. Струм збуджує [рухові нервові волокна](https://link.springer.com/content/pdf/10.1186/1743-0003-11-17.pdf) під електродом, а нерв змушує м'яз скоротитися. Для цього є сім режимів: поштовхи, витривалість, сила й навчання руху за звуковим сигналом. На тілі це ще не перевірено. Докладніше в [поясненнях](docs/poiasnennia.uk.md#міостимуляція).

**Що саме він вимірює.** Повний опір між електродами: шкіру разом із тканинами під нею. За таких імпульсів найбільше на число впливає шкіра, тому прилад не бачить окремих органів. Чи дорівнює дія струму дії голки, не доведено; що показали дослідження для кожної точки, написано в застосунку.

**Безпека.** Рівень струму вибирає лише людина. Сама прошивка може зменшити струм, вимкнути його або повільно повернути до рівня, який людина вже вибрала й відчула. Вище цього рівня вона не піднімає ніколи.

**Звуки.** Прилад подає сигнали про контакт, початок і кінець скорочення, останню хвилину, батарею й аварію.

**Докладно, що для чого:** [пояснення українською](docs/poiasnennia.uk.md). Джерела режимів, зокрема китайські, японські й російські: [дослідження](docs/doslidzhennia.uk.md). Схема й деталі: [hardware/](hardware/README.md).

### Що тут є

| Папка | Що це |
| :--- | :--- |
| `core/` | Спільна логіка на Rust: межі, протокол, зворотний зв'язок, екран приладу, модель шкіри для тестів |
| `firmware/` | Прошивка на Rust для WeAct STM32G431CBU6 |
| `app/` | Застосунок на Rust (WebAssembly): демо, керування, карта точок, база імпульсів, лабораторія |
| `android/` | Тонка обгортка на Java: вікно з застосунком і Bluetooth. Логіки приладу в ній немає |
| `hardware/` | Схема KiCad, карта пінів, розміщення, перелік деталей, симуляція |
| `tools/body/` | Скрипти, якими зроблено моделі тіла й місця точок |
| `docs/` | Докладні пояснення двома мовами |

### Межі

- Струм до 30 мА (за розрахунком схеми реально близько 19 мА на 500 Ом і 14 мА на 1 кОм), заряд до 3 мкКл на фазу, фаза 50–300 мкс, частота 10–150 Гц (у режимах E1 і P1 від 1–2 Гц), сеанс 1–20 хв.
- Плата 0.4 (поки лише розрахована) додає діапазон до 100 мА і 30 мкКл, тільки для режимів м'язів. У прошивці його замкнено до перевірки на стенді: `STRONG_RANGE_TESTED` у `firmware/src/board.rs`.
- Імпульс двофазний і симетричний. Кожен сеанс починається з нуля.
- Поки м'яз відпочиває між скороченнями, додати струм не можна, зменшити можна завжди.
- Струм росте кроками по 0,5 мА. З телефона не частіше ніж раз на 0,25 с.
- Телефон керує приладом лише після введення коду з його екрана. Запуск із телефона треба ще підтвердити ручкою.
- Межа струму залежить від розміру електрода: до 2 мА середньоквадратичного струму на см².
- Перед кожним сеансом прилад перевіряє себе на внутрішньому резисторі, поки електроди від'єднано.
- Якщо телефон мовчить 3 с, сеанс зупиняється.
- Поки підключено USB, вихід заблоковано.

### Чим відрізняється від попередників

- Показує струм у мА, фазу в мкс, опір у кОм і заряд у мкКл, а не умовні поділки.
- Оцінює якість контакту до того, як людина підніме струм.
- Порівнює точки шкіри й показує різницю лише тоді, коли вона більша за розкид замірів.
- Щоденник має контрольні сеанси без струму, щоб відрізнити дію від очікування.
- Імпульси в базі мають посилання на відкриті публікації.
- Режим P1 «голка без проколу» діє на точки струмом 2 і 100 Гц через шкіру. Чи дорівнює він голці, не доведено.
- Карта всіх 361 точки стандарту ВООЗ на об'ємних моделях чоловіка й жінки. Струм дозволено для 137 точок на руках, ногах, попереку, крижах і сідницях. Ще 113 відкриває режим лікаря з межею 5 або 10 мА, яку тримає прошивка. 111 закрито завжди, з причиною та іншими варіантами. Кожна точка має пояснення й пораду, чи можна натиснути пальцем. Дослідження струму, голок чи натискання зібрано для 18 точок.
- Таймер повільного дихання, 6 вдихів за хвилину. Без струму.
- Підказка «Де стимулювати?»: 10 скарг, зокрема поліневропатія ніг. Показує місця по порядку, пояснює, як ставити електроди й чому саме там, чи допоміг струм, і не передає налаштувань, доки не перевірено чутливість та заборони.
- Замітки людини на будь-якому місці тіла, і імітація іншого приладу за його записом (без форми й струму).
- Показує роботу м'яза у відсотках власного зусилля (плата 0.4, вихід вимкнено).
- Сліпе порівняння двох режимів: назви сховано до десятого оціненого сеансу.
- Енергетичні центри (даньтянь, чакри) показано лише як традицію: такої енергії не виміряли, струм туди не подають.

Режими S1, M1, M2 і M3 власні; E1–E5 і P1 узяли ритм із відкритих робіт. Параметри режимів PS 705 не опубліковані.

### Перевірити на стенді до першого дотику до шкіри

Працювати лише на резисторах 500 Ом і 1 кОм.

1. Осцилограф: обидві фази однакові за струмом і тривалістю, постійної складової немає.
2. PB12: високий рівень означає спрацювання захисту. Обірваний дріт теж має зупиняти вихід.
3. PB2: на платі WeAct немає дільника. Потрібен дріт від VBUS (анод D4) через 10 кОм / 4,7 кОм до PB2, перемичка SB1 розімкнена. З USB на піні близько 1,6 В, без USB близько 0 В. Обірваний дріт виглядає як «USB немає», тож це лише додатковий захист.
4. PB5 перемикається щомілісекунди. Якщо зупинити процесор або викликати несправність, 24 В зникають за 15–30 мс.
5. Апаратне обмеження струму спрацьовує без участі прошивки, так само як захист від фази, довшої приблизно за 1 мс.
6. Замкніть по черзі кожен із транзисторів полярності Q1–Q4 (на резисторі). Апаратний захист цього не бачить, а струми фаз лишаються рівними. Самоперевірка має помітити це за напругою другої фази й не пустити струм до електродів.
7. Пороги опору в `core/src/limits.rs` попередні. Їх треба відкалібрувати.
8. Орієнтація екрана й напрямок енкодера.

Перед використанням на людині схему має перевірити інженер з медичної електроніки. Не можна використовувати з кардіостимулятором чи іншим імплантом, при епілепсії, під час вагітності, на грудях, шиї та голові.

## English

An electrical stimulator that listens to the body. The author's idea is to act on points like an acupuncture needle, but with current and without piercing, and to measure the body's response on every pulse.

**[Open the demo in a browser](https://yuschenko-mehan.github.io/bioresonator/):** the device on simulated skin and the point map. Nothing to install.

**[Download the built files](downloads/README.md):** Android app, firmware, web version.

**Muscles.** The device is also meant to act on muscles: this is myostimulation. The current excites the [motor nerve fibres](https://link.springer.com/content/pdf/10.1186/1743-0003-11-17.pdf) under the electrode, and the nerve makes the muscle contract. Seven modes are for this: twitches, endurance, strength, and relearning a movement on a sound cue. It has not been tested on a body yet. More in the [guide](docs/guide.en.md#myostimulation).

**What it actually measures.** The total resistance between the electrodes: skin together with the tissue beneath. With pulses like these, skin affects the number most, so the device cannot see individual organs. Whether current equals the effect of a needle is unproven; the app says what studies found for each point.

**Safety.** Only a person chooses the level of the current. On its own, the firmware may lower it, switch it off, or slowly bring it back to a level the person has already chosen and felt. It never goes above that level.

**Sounds.** The device signals contact, the start and end of a contraction, the last minute, a low battery and faults.

**What everything is for, in detail:** [guide in English](docs/guide.en.md). Sources of the modes, including Chinese, Japanese and Russian ones: [research](docs/research.en.md). Schematic and parts: [hardware/](hardware/README.md).

### What is here

| Folder | Contents |
| :--- | :--- |
| `core/` | Shared Rust logic: limits, protocol, feedback, device screen, simulated skin for tests |
| `firmware/` | Rust firmware for the WeAct STM32G431CBU6 |
| `app/` | Rust app (WebAssembly): demo, control, point map, pulse library, lab |
| `android/` | Thin Java wrapper: a window for the app, and Bluetooth. It holds no device logic |
| `hardware/` | KiCad schematic, pin map, placement, parts list, simulation |
| `tools/body/` | Scripts that made the body models and point places |
| `docs/` | Detailed explanations in both languages |

### Limits

- Up to 30 mA (by calculation the circuit can really hold about 19 mA into 500 Ω and 14 mA into 1 kΩ) and 3 µC per phase, phase 50–300 µs, 10–150 Hz (from 1–2 Hz in modes E1 and P1), sessions of 1–20 min.
- Board 0.4 (only calculated so far) adds a range of up to 100 mA and 30 µC, for muscle modes only. The firmware keeps it locked until a bench test: `STRONG_RANGE_TESTED` in `firmware/src/board.rs`.
- Pulses are biphasic and symmetric. Every session starts at zero.
- While a muscle rests between contractions the current cannot be raised; it can always be lowered.
- Current rises in 0.5 mA steps; from the phone, at most once per 0.25 s.
- A phone controls the device only after the code on its screen is typed in. A start from the phone must also be confirmed with the knob.
- The current limit depends on the electrode size: up to 2 mA r.m.s. per cm².
- Before every session the device tests itself on an internal resistor with the electrodes disconnected.
- If the phone is silent for 3 s, the session stops.
- The output is blocked while USB is connected.

### What differs from earlier devices

- Shows current in mA, phase in µs, resistance in kΩ and charge in µC instead of arbitrary marks.
- Rates contact quality before the person raises the current.
- Compares skin spots and names a difference only when it exceeds the scatter of the readings.
- The lab includes sessions without current, to separate effect from expectation.
- Pulses in the library link to open publications.
- Mode P1, "needle-free", acts on points with 2 and 100 Hz current through the skin. Whether it equals a needle is unproven.
- A map of all 361 points of the WHO standard on 3D models of a man and a woman. Current is allowed at 137 points on the arms, legs, lower back, sacrum and buttocks. Clinician mode opens another 113 with a limit of 5 or 10 mA, held by the firmware. 111 are always closed, with the reason and other options. Every point is explained and says whether a finger may press it. Trials of current, needles or pressure are collected for 18 points.
- "Where to stimulate?": 10 complaints, including neuropathy in the legs. It shows the places in order, how to put the electrodes and why there, whether current helped, and sends no settings until feeling and contraindications are checked.
- A person's own notes on any place of the body, and imitation of another device from its recording (not the shape or the current).
- Energy centres (dantian, chakras) are shown as tradition only: no such energy has been measured, and no current goes there.

Modes S1, M1, M2 and M3 are our own; E1–E5 and P1 take their rhythm from open papers. The PS 705 mode parameters are unpublished.

### Bench checks before any skin contact

Use 500 Ω and 1 kΩ resistors only.

1. Oscilloscope: both phases match in current and duration, with no DC component.
2. PB12: high means the protection has tripped. A broken wire must also stop the output.
3. PB2: the WeAct board has no divider. It needs a wire from VBUS (anode of D4) through 10 kΩ / 4.7 kΩ to PB2, with solder bridge SB1 open. The pin reads about 1.6 V with USB and about 0 V without. A broken wire looks like "no USB", so this is a secondary protection only.
4. PB5 toggles every millisecond. Halting the processor or causing a fault removes the 24 V within 15–30 ms.
5. The hardware current limit trips without the firmware, and so does the guard against a phase longer than about 1 ms.
6. Short each polarity transistor Q1–Q4 in turn (on a resistor). The hardware does not catch this, and the phase currents stay equal. The self-check must notice it by the voltage of the second phase and keep the current from the electrodes.
7. The resistance thresholds in `core/src/limits.rs` are preliminary and need calibration.
8. Screen orientation and encoder direction.

A medical electronics engineer must review the circuit before use on a person. Do not use with a pacemaker or other implant, with epilepsy, during pregnancy, or on the chest, neck or head.

## Build

```sh
cargo test --workspace                       # core and app
./build-app.sh                               # web app into dist/
node app/tests/buttons.mjs dist              # presses every button; needs Playwright
node app/tests/phone.mjs dist                # walks the app on a phone-sized touch screen
# the guided demo to the end and every button, without a browser: see docs/DEMO.md
cd firmware && cargo build --release         # board 0.3; needs target thumbv7em-none-eabihf
cargo build --release --features board04     # board 0.4 instead
llvm-objcopy -O binary target/thumbv7em-none-eabihf/release/bioreso-firmware bioresonator.bin
dfu-util -a 0 -s 0x08000000:leave -D bioresonator.bin   # board in BOOT0 mode, over USB
```

`build-apk.sh` packs `dist/` into an Android package; its header lists what it needs. Keep the signing key out of the repository.

## Bluetooth

JDY-23, 9600 baud, service `FFE0`, characteristic `FFE1`. One text command per line:

```
PING  GET_STATUS  START  STOP
SET_AMP:5.5  SET_MODE:S1  SET_WIDTH:100  SET_FREQ:80  SET_TIME:10
SET_SOUND:1  SET_LANG:UK  SET_SIZE:4  SET_CARE:0  SET_INNER:0  SET_HIDDEN:0  LISTEN  SAVE_PROFILE:1  LOAD_PROFILE:1
HELLO:1a2b3c4d   then every command as COMMAND#number#tag
```

`SET_WAVE` from the first spec answers `UNSUPPORTED`: arbitrary waves cannot guarantee equal phase charge.

## Fonts

Unbounded and Golos Text, SIL Open Font License; licence texts are in `app/assets/fonts/`.

## Ліцензія та участь / Licence and contributing

- Код, застосунок і тексти / Code, app and texts: [MIT](LICENSE).
- Схема, плата й малюнки в `hardware/` / Schematic, board and drawings in `hardware/`: [CERN-OHL-P-2.0](hardware/LICENSE).
- Шрифти / Fonts: SIL Open Font License.
- Моделі тіла й місця точок / Body models and point places: CC BY-SA 4.0, [джерела / sources](app/assets/BODY-LICENSE.md).

Можна вільно використовувати, змінювати й поширювати, зберігши текст ліцензії. Як допомогти: [CONTRIBUTING.md](CONTRIBUTING.md). / You may freely use, change and share it, keeping the licence text. How to help: [CONTRIBUTING.md](CONTRIBUTING.md).

## На каву / Buy the author a coffee

Якщо проєкт вам корисний, можна пригостити автора кавою. / If this project is useful to you, you can buy the author a coffee.

**ПриватБанк, IBAN / PrivatBank (Ukraine), IBAN:** `UA183052990000026209884907769` (гривня / UAH)

<img src="docs/img/donate-qr.png" width="200" alt="QR-код для донату / Donate QR code">
