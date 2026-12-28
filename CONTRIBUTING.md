# Як допомогти / How to help

[Українською](#українською) · [English](#english)

## Українською

Дякуємо, що хочете покращити проєкт. Пишіть українською або англійською.

**Де допомога найпотрібніша**

- Перевірка схеми інженером з медичної електроніки.
- Вимірювання на стенді з резисторами 500 Ом і 1 кОм: форма імпульсу, рівність фаз, спрацювання захисту. Перелік перевірок є в [README](README.md).
- Доріжки на платі. Що ще покращити у схемі, описано в [hardware/README.md](hardware/README.md).
- Перевірка застосунку на різних телефонах зі справжнім JDY-23.
- Нові дослідження для бази імпульсів і карти точок.
- Перевірка місць точок на обох моделях акупунктуристом, насамперед на жіночій.

**Правила безпеки, які не можна послаблювати**

1. Прошивка може сама лише зменшити або вимкнути струм. Збільшує його тільки людина.
2. Кожен сеанс починається з нуля. Старт із телефона підтверджують на приладі.
3. Обидві фази мають однаковий заряд.
4. Поки під'єднано USB, вихід заблоковано.
5. Голова, очі, основа черепа, шия спереду й збоку, груди спереду, верх живота й промежина лишаються закритими для струму. Спина, живіт, хребет, верх плечей, пахва, пах і пальці відкриваються лише в режимі лікаря, з межею 5 або 10 мА.

Зміна в `core/src/limits.rs`, `core/src/engine.rs` чи `firmware/src/output.rs` потребує тесту в `core/tests/session.rs` і пояснення, чому вона безпечна.

**Твердження про здоров'я.** Кожне число чи твердження повинно мати посилання на відкрите дослідження. Якщо доказів немає, так і пишемо. Традиція й докази стоять окремо.

**Як надіслати зміну**

1. Зробіть fork і гілку.
2. Запустіть `cargo test --workspace`, а для прошивки `cargo build --release` у папці `firmware`.
3. Якщо змінюєте застосунок, запустіть `./build-app.sh` і `node app/tests/buttons.mjs dist`.
4. Тексти для людини додавайте обома мовами.
5. Якщо змінюється пін, змініть і `firmware/src/board.rs`, і малюнки в `hardware/`.
6. Відкрийте pull request і напишіть, що перевірено на залізі, а що ні.

**Знайшли небезпеку?** Створіть issue зі словом «БЕЗПЕКА» на початку заголовка. Не публікуйте чужі медичні дані.

Надсилаючи зміну, ви погоджуєтесь поширювати її за ліцензією відповідної частини: MIT для коду, CERN-OHL-P-2.0 для `hardware/`, CC BY-SA 4.0 для `app/assets/body.bin`.

## English

Thank you for wanting to improve the project. Write in Ukrainian or English.

**Where help matters most**

- A review of the circuit by a medical electronics engineer.
- Bench measurements on 500 Ω and 1 kΩ resistors: pulse shape, phase equality, protection. The list of checks is in the [README](README.md).
- Routing the board. Other circuit improvements are listed in [hardware/README.md](hardware/README.md).
- Trying the app on different phones with a real JDY-23.
- New studies for the pulse library and the point map.
- Checking the point places on both models by an acupuncturist, the woman first.

**Safety rules that must not be weakened**

1. On its own the firmware may only lower the current or switch it off. Only a person raises it.
2. Every session starts at zero. A start from the phone is confirmed on the device.
3. Both phases carry equal charge.
4. The output is blocked while USB is connected.
5. The head, eyes, base of the skull, front and side of the neck, front of the chest, top of the belly and perineum stay closed to current. The back, belly, spine, top of the shoulders, armpit, groin, fingers and toes open only in clinician mode, with a limit of 5 or 10 mA.

A change to `core/src/limits.rs`, `core/src/engine.rs` or `firmware/src/output.rs` needs a test in `core/tests/session.rs` and an explanation of why it is safe.

**Health claims.** Every number or claim needs a link to an open study. Where there is no evidence, we say so. Tradition and evidence are kept apart.

**How to send a change**

1. Make a fork and a branch.
2. Run `cargo test --workspace`, and for the firmware `cargo build --release` in `firmware`.
3. If you change the app, run `./build-app.sh` and `node app/tests/buttons.mjs dist`.
4. Add text that people read in both languages.
5. If a pin changes, change both `firmware/src/board.rs` and the drawings in `hardware/`.
6. Open a pull request and say what was checked on hardware and what was not.

**Found a hazard?** Open an issue whose title starts with "SAFETY". Do not post anyone else's medical data.

By sending a change you agree to share it under the licence of that part: MIT for code, CERN-OHL-P-2.0 for `hardware/`, CC BY-SA 4.0 for `app/assets/body.bin`.
