# Перевірка виходу й захисту на макетній платі

[English below](#bench-test-of-the-output-and-protection)

> Лише резистори й конденсатори, **ніколи не тіло**. Цей план перевіряє, чи схема поводиться так, як у симуляції. Він не робить прилад безпечним для людини: після нього схему ще має перевірити інженер з медичної електроніки.
>
> **На стенді буде 70 В.** Перед кожною зміною вимикайте живлення й чекайте 10 с. Перевіряйте мультиметром, що на C24 менше ніж 5 В.
>
> План для плати 0.4. Старий список деталей для плати 0.3 не підходить.

## 1. Що купити спершу

Плата, корпус, електроди й гніздо поки не потрібні. Мікросхеми беріть у корпусі DIP, інакше вони не стануть у макетну плату.

| Деталь | Скільки | Примітка |
| --- | --- | --- |
| WeAct STM32G431CBU6 Long | 1 | Саме CBU6 |
| ST-Link V2 або USB-кабель | 1 | Для прошивки |
| MT3608 | 2 | 5,0 В і 12,0 В |
| 18650 із захистом, тримач, зарядний пристрій | 1 | Батарею заряджати окремо |
| MCP6022-I/P | 2 | Одна для виходу, одна для входу м'язів |
| LM339N, SN74HC74N, SN74HCT08N, MC34063A | по 1 | Візьміть ще по одній про запас. Саме HCT08, не HC08 |
| IRL520N | 5 | Саме IRL (відкривається від 5 В), 100 В. Із запасом 8. Підійде IRL540N, але форму імпульсу тоді перевірте уважніше |
| IRF9520N | 3 | 100 В, P-канальний. Із запасом 5 |
| 2N5551 | 8 | Із запасом 12 |
| BAT85 | 12 | Дві штуки замінюють один BAT54S, одна замінює BAT46W |
| 1N4148, UF4004, 1N5819, стабілітрон 15 В 0,5 Вт | 7 / 1 / 1 / 3 | Чотири 1N4148 замінюють два BAV99 |
| Котушка 220 мкГн ≥0,6 А, конденсатор 22 мкФ 100 В | по 1 | Для підвищувача 70 В |
| Перемикач на дві групи | 1 | SW4, діапазон 30 / 100 мА. Такий, що спершу розмикає, а потім замикає (non-shorting) |
| INA333 і перехідник VSSOP-8 на DIP | 1 | Лише для кроку 8. Можна купити пізніше |
| Реле 5 В, дві групи контактів, HK19F-DC5V-SHG або подібне | 1 | Ніжки звірте мультиметром |
| Енкодер KY-040, дві кнопки, дисплей 2,4" | по 1 | Щоб керувати прошивкою |
| Резистори 1 % і конденсатори | за [`bom.csv`](../bom.csv) | Вивідні. C10 саме неполярний, 100 В. R20 2 Вт, R50 3 Вт, R31 1 Вт |
| Навантаження: 100 Ом, 500 Ом (або 510), 1 кОм, 2 кОм, 1 %, 2 Вт; 100 нФ 100 В | по 2 | Замість тіла |
| Макетні плати | 2 | Аркуші 3 і 4 окремо. Лінію 70 В тримайте подалі від решти |

Потрібні також мультиметр і двоканальний осцилограф, якому вистачить 20 МГц, зі щупами 10×. Підійде USB-осцилограф до ноутбука, наприклад Hantek 6022BE, з дільниками з розділу 2. Для них купіть 4 резистори 100 кОм 1 %, а для вимірів на 5 мА резистор 5,1 кОм 1 %. Якщо є лабораторний блок живлення з обмеженням струму, спершу живіть аркуш 6 від нього: 12 В з межею 0,3 А замість MT3608.

## 2. Навантаження

**А. Резистор:** 500 Ом, 1 кОм, 2 кОм.

**Б. Модель шкіри:** 100 Ом послідовно, далі 1 кОм паралельно з 100 нФ.

```
A ──[100 Ом]──┬──[1 кОм]──┬── B
              └──[100 нФ]─┘
```

Струм навантаження рахуйте за напругою на послідовному резисторі: для Б це 100 Ом, для А сам резистор. Напруга на R25 показує лише струм регулятора і **не бачить** пробою Q1–Q4.

**Щупи.** Землі обох щупів під'єднуйте тільки до мінуса схеми. До жодного кінця навантаження землю щупа не чіпляйте: це замкне вихід. Напругу на навантаженні вимірюйте двома каналами й функцією CH1 − CH2. Настільний осцилограф заземлено через розетку, тому USB-кабель між комп'ютером і WeAct під час вимірів від'єднайте.

### Осцилограф на ноутбуці

**Програма зі звуковою картою не підходить.** Вона бачить приблизно до 20 кГц, тобто один відлік на 10–20 мкс, і не пропускає постійну напругу. Сплеск на 0,5 мкс і затримки захисту не видно, форма фази спотворена, а 70 В спалить вхід. Нею не можна вирішувати, чи безпечний вихід.

**USB-осцилограф підходить, але не напряму.** У [Hantek 6022BE](https://sigrok.org/wiki/Hantek_6022BE) найбільша межа 5 В, зі щупом 10× це 50 В, а на схемі 70 В. Вхід без щупа 10× [витримує лише 35 В](https://radio-shop.com.ua/uk/cyfrovyj-usb-oscylograf-hantek-6022be). Тому кожен щуп ставте через дільник:

```
A (або B, або C24) ──[100 кОм]──┬──[100 кОм]── мінус схеми
                                └── щуп 10×, земля щупа на мінус схеми
```

- Напруга на щупі вдвічі менша: у програмі множник щупа 20×, якщо такого немає, то 10× і результат × 2. 70 В стають 35 В.
- Дільник забирає до 0,35 мА і згладжує все, що коротше ніж ≈2 мкс. Справжній сплеск більший, ніж на екрані.
- Крок шкали приблизно 0,8 В. Для 5 мА беріть навантаження 5,1 кОм замість 1 кОм: буде ≈25 В замість 5 В. Струм дивіться також на R25: щуп прямо, без дільника, 88 мВ на 5 мА у діапазоні 30 мА.
- Тригер у цього осцилографа програмний і може пропустити рідкісну подію. Аварії записуйте довгим записом, щонайменше 100 мс, і шукайте подію в ньому.

**Правила для ноутбука:**

1. Під час вимірів ноутбук працює від своєї батареї: зарядку, монітор і мережевий кабель від'єднано. USB-осцилограф з'єднує мінус схеми з корпусом ноутбука.
2. Кабель до WeAct вийнято. Прошивайте окремо, коли батарею приладу вийнято.
3. **Осцилограф і людина ніколи не під'єднані одночасно**, навіть коли ноутбук від батареї.
4. Перед першим виміром торкніться щупом калібрувального виходу осцилографа й перевірте, що множник правильний. Потім виміряйте C24 мультиметром і осцилографом: числа мають збігтися в межах 5 %.

### Коли міряти

Не наприкінці, а після кожного кроку розділу 3. Помилку легше знайти, поки доданий лише один вузол.

| Етап | Чим | Без осцилографа |
| --- | --- | --- |
| Кроки 1 і 2 | Мультиметр | Можна |
| Крок 3, постійні напруги | Мультиметр | Можна |
| Крок 3, час вимкнення; кроки 4–8 | Осцилограф | **Не можна** |
| Готова спаяна плата: кроки 1–7 ще раз | Осцилограф | **Не можна** |
| Електроди | Лише після всього вище й перевірки інженером | **Не можна** |

## 3. Кроки

Після кожного кроку зупиніться, якщо число не збігається.

1. **Живлення.** Виставте 5,0 і 12,0 В на MT3608 без навантаження. Далі зберіть аркуш 1.
2. **Підвищувач (аркуш 6) окремо.** На C24 має бути 68–74 В. З навантаженням 10 кОм 1 Вт напруга не падає нижче 60 В. Якщо котушка чи Q16 гарячі, зупиніться.
3. **Захист (аркуш 4) без виходу.** На R35 має бути 0,67 В ± 3 %, на R34–R61 2,0 В ± 3 %. Прошивка працює: +70 В після Q8 є. Вийміть дріт із B5: +70 В зникає за 20–40 мс.
4. **Вихід (аркуш 3) на 1 кОм**, без реле, SW4 у положенні 30 мА. Прошивку збирайте для плати 0.4, із `SELF_CHECK = false` у `firmware/src/board.rs`. Почніть із 0,5 мА, потім 5 і 30 мА.
5. **Діапазон 100 мА.** Лише коли крок 4 збігся. Навантаження 2 Вт, 500 Ом, починайте з 10 мА і додавайте по 10. У цьому положенні прошивка тримає вихід вимкненим, доки в `firmware/src/board.rs` стоїть `STRONG_RANGE_TESTED = false`. Для цих тестів, лише на резисторах, поставте `true`. Після стенда лишіть `true` тільки тоді, коли спрацював кожен захист із розділу 5. Інакше поверніть `false`.
6. **Самоперевірка (аркуш 5).** Під'єднайте реле й R50, поверніть `SELF_CHECK = true`. Коли живлення вимкнено, омметр між гніздом і схемою показує понад 10 МОм з обох боків.
7. **Аварії** з розділу 5, по одній. Спершу всі в діапазоні 30 мА, потім у 100 мА.
8. **Вхід м'язів (аркуш 7).** Не від людини: подайте з генератора синус 1 мВ, 100 Гц через дільник 1000:1. На B1 має бути ≈0,48 В амплітуди навколо 1,6–1,9 В. Від'єднайте один вхід: вихід іде до ≈3,2 В.

## 4. Що має вийти

Значення із симуляції, імпульс 300 мкс. Допуск ±10 %, якщо не вказано інше.

| Навантаження | Діапазон, задано | Має утримуватися |
| --- | --- | --- |
| 1 кОм | 30 мА, 5 мА | 5 мА, на навантаженні +5 і −5 В |
| 1 кОм | 30 мА, 30 мА | 30 мА |
| Замкнено | 100 мА, 100 мА | 99 мА |
| 500 Ом | 100 мА, 100 мА | 99 мА |
| 1 кОм | 100 мА, 100 мА | 62 мА |
| 2 кОм | 100 мА, 100 мА | 33 мА |

- Прошивка сама зменшує завдання, якщо струм не досягається. Тому на 1 кОм і більше дивіться на перші імпульси.
- Площі фаз «+» і «−» на навантаженні різняться не більш як на 5 %. Порівнюйте саме площі: C10 не пропускає постійний струм, тому середнє значення буде нульовим навіть у несправної схеми.
- Сплеск на початку фази коротший за 1 мкс. У симуляції він сягає 200–300 мА, виміряйте справжній.
- Жодних імпульсів під час увімкнення й вимкнення живлення.

## 5. Викликати аварії

Навантаження 1 кОм, 5 мА. «Замкнути» означає перемичку між стоком і витоком. Вставляйте її при вимкненому живленні.

| Що зробити | Що має статися |
| --- | --- |
| Замкнути Q5 | Защіпка: імпульсів немає одразу, +70 В зникає приблизно за 10–15 мс, B12 = 3,3 В, повернення лише після вимкнення живлення |
| Від'єднати A8 від WeAct і подати на вхід фази 3,3 В через 1 кОм | Вимкнення приблизно за 0,5 мс |
| Зупинити прошивку (кнопка NRST утримується) | Імпульсів немає, +70 В зникає за 20–40 мс |
| Замкнути по черзі Q1, Q2, Q3, Q4 **до** старту | Самоперевірка не пускає до сеансу, реле не вмикається |
| Замкнути по черзі Q1, Q2, Q3, Q4 **під час** сеансу | Прошивка зупиняє сеанс. Запишіть, через скільки секунд: найпізніше під час повторної перевірки, приблизно через 60–90 с |
| Від'єднати R57 від C24 | Аварія на 76–84 В |
| Перевести SW4 з 30 на 100 мА під час сеансу на 30 мА | A10 стає 1 раніше, ніж замкнеться R63, щонайменше на 1 мс. Сеанс зупиняється, імпульсів понад 30 мА немає. Запишіть також затримку від фронту A10 до спаду A8 або A9: очікуємо кілька мікросекунд, ще не виміряно. Якщо запас менший, імпульс може зрости до ≈94 мА, і захист цього не зупинить: візьміть інший перемикач |
| Витягти дріт A10 у діапазоні 30 мА | Прошивка бачить 100 мА і зупиняє сеанс |
| Витягти дріт SW4 у діапазоні 100 мА | Струм падає приблизно втричі або спрацьовує защіпка |
| Вийняти R50 | Самоперевірка не пускає до сеансу |
| Від'єднати дріт B6 | Електроди не під'єднуються |

У симуляції з пробитим Q1 регулятор показує правильні 5 мА в обох фазах, але в другій фазі навантаження отримує 0,3 мА замість 5. Саме тому потрібен вимір напруги в обох фазах.

## 6. Які осцилограми зберегти

| Файл | Що видно |
| --- | --- |
| `01-1k-5mA` | Обидві фази на 1 кОм, 5 мА |
| `02-500-100mA`, `03-1k-100mA`, `04-2k-100mA` | Межа струму |
| `05-skin-5mA`, `06-skin-100mA` | Модель шкіри Б |
| `07-edge` | Перші 5 мкс фази |
| `08-power-on`, `09-power-off` | Вихід під час увімкнення й вимкнення |
| `10-q5-short`, `11-stuck`, `12-reset` | +70 В і струм навантаження під час аварії |
| `13-selfcheck` | B6, напруга на R50, напруга на гнізді |
| `14-hv` | +70 В на C24 під час імпульсів 100 мА |
| `15-emg` | Вхід 1 мВ і вихід на B1 |

До кожного файлу: PNG з екрана і CSV із двома стовпцями `time_us,current_ma`. Запишіть, яке було навантаження, що задано на приладі і який щуп. Складіть усе в `hardware/bench/captures/`.

## 7. Запис імпульсу іншого приладу

Так можна дізнатися форму імпульсу, наприклад, PS 705, і передати її застосунку.

1. Прилад працює від своєї батареї, **не** під'єднаний до людини.
2. Між його електродами резистор 1 кОм, 2 Вт. Не вмикайте його на холостому ходу.
3. Щуп 10× (або 100×), найменша потужність. SCENAR-подібні прилади можуть давати сотні вольтів, тож перевірте межу щупа й осцилографа.
4. Струм = напруга / 1 кОм. Збережіть CSV `time_us,current_ma`: один файл на один імпульс, другий на 1–2 секунди, щоб видно було частоту й пачки.
5. **Ніколи не під'єднуйте інший прилад до гнізда біорезонатора.** Його вхід розраховано на 70 В.

Наш вихід робить лише прямокутні фази: 50–300 мкс, до 100 мА й до 30 мкКл. Тому повторити можна тривалість, частоту, пачки і струм у цих межах, а загасальні коливання й сотні вольтів не можна.

---

# Bench test of the output and protection

> Resistors and capacitors only, **never a body**. This plan checks whether the circuit behaves as simulated. It does not make the device safe for people: a medical electronics engineer still has to review it afterwards.
>
> **The bench will carry 70 V.** Before every change switch the power off and wait 10 s. Check with a multimeter that C24 is below 5 V.
>
> This plan is for board 0.4. The old parts list for board 0.3 does not fit.

## 1. What to buy first

The circuit board, case, electrodes and jack can wait. Buy the chips in DIP packages, otherwise they will not fit a breadboard.

| Part | Quantity | Note |
| --- | --- | --- |
| WeAct STM32G431CBU6 Long | 1 | CBU6 exactly |
| ST-Link V2 or a USB cable | 1 | For flashing |
| MT3608 | 2 | 5.0 V and 12.0 V |
| Protected 18650, holder, charger | 1 | Charge the cell outside the device |
| MCP6022-I/P | 2 | One for the output, one for the muscle input |
| LM339N, SN74HC74N, SN74HCT08N, MC34063A | 1 each | Get one spare of each. HCT08 exactly, not HC08 |
| IRL520N | 5 | IRL exactly (opens from 5 V), 100 V. 8 with spares. IRL540N works too, but then check the pulse shape more carefully |
| IRF9520N | 3 | 100 V, P-channel. 5 with spares |
| 2N5551 | 8 | 12 with spares |
| BAT85 | 12 | Two replace one BAT54S, one replaces a BAT46W |
| 1N4148, UF4004, 1N5819, 15 V 0.5 W Zener | 7 / 1 / 1 / 3 | Four 1N4148 replace two BAV99 |
| 220 µH inductor ≥0.6 A, 22 µF 100 V capacitor | 1 each | For the 70 V converter |
| Two-pole changeover switch | 1 | SW4, 30 / 100 mA range. Non-shorting (break before make) |
| INA333 and a VSSOP-8 to DIP adapter | 1 | Only for step 8. Can be bought later |
| 5 V relay with two changeover contacts, HK19F-DC5V-SHG or similar | 1 | Check the pins with a multimeter |
| KY-040 encoder, two buttons, 2.4" display | 1 each | To operate the firmware |
| 1% resistors and capacitors | per [`bom.csv`](../bom.csv) | Leaded. C10 must be non-polar, 100 V. R20 2 W, R50 3 W, R31 1 W |
| Loads: 100 Ω, 500 Ω (or 510), 1 kΩ, 2 kΩ, 1%, 2 W; 100 nF 100 V | 2 each | Instead of a body |
| Breadboards | 2 | Sheets 3 and 4 apart. Keep the 70 V line away from the rest |

You also need a multimeter and a two-channel oscilloscope (20 MHz is enough) with 10× probes. A USB oscilloscope for a laptop, such as the Hantek 6022BE, will do with the dividers from section 2. Buy four 100 kΩ 1% resistors for them, and a 5.1 kΩ 1% resistor for the 5 mA measurements. If you have a bench supply with a current limit, feed sheet 6 from it first: 12 V limited to 0.3 A, instead of the MT3608.

## 2. Loads

**A. Resistor:** 500 Ω, 1 kΩ, 2 kΩ.

**B. Skin model:** 100 Ω in series, then 1 kΩ in parallel with 100 nF (drawing above).

Work out the load current from the voltage across the series resistor: 100 Ω for B, the resistor itself for A. The voltage on R25 shows only the regulator current and **cannot see** a short in Q1–Q4.

**Probes.** Clip both probe grounds to circuit ground only. Never clip a probe ground to either end of the load: that shorts the output. Measure the load voltage with two channels and CH1 − CH2. A bench oscilloscope is earthed through the mains, so unplug the USB cable between the computer and the WeAct while measuring.

### An oscilloscope on a laptop

**A sound card program will not do.** It sees up to about 20 kHz, one sample every 10–20 µs, and blocks DC. The 0.5 µs spike and the protection delays are invisible, the shape of the phase is distorted, and 70 V would destroy the input. It cannot be used to decide whether the output is safe.

**A USB oscilloscope will do, but not connected directly.** The largest range of the [Hantek 6022BE](https://sigrok.org/wiki/Hantek_6022BE) is 5 V, or 50 V with a 10× probe, and the circuit carries 70 V. Without a 10× probe the input [stands only 35 V](https://radio-shop.com.ua/uk/cyfrovyj-usb-oscylograf-hantek-6022be). So put a divider in front of each probe:

```
A (or B, or C24) ──[100 kΩ]──┬──[100 kΩ]── circuit ground
                             └── 10× probe, probe ground to circuit ground
```

- The probe sees half the voltage: set the probe factor to 20×, or if there is none, 10× and double the result. 70 V becomes 35 V.
- The divider takes up to 0.35 mA and smooths anything shorter than about 2 µs. The real spike is larger than the one on the screen.
- One step of the scale is about 0.8 V. For 5 mA use a 5.1 kΩ load instead of 1 kΩ: about 25 V instead of 5 V. Also watch the current on R25: probe directly, no divider, 88 mV at 5 mA in the 30 mA range.
- This oscilloscope triggers in software and can miss a rare event. Record faults as one long capture, at least 100 ms, and look for the event in it.

**Rules for the laptop:**

1. While measuring, the laptop runs on its own battery: charger, monitor and network cable unplugged. The USB oscilloscope ties circuit ground to the laptop.
2. The cable to the WeAct is out. Flash separately, with the device battery removed.
3. **The oscilloscope and a person are never connected at the same time**, even with the laptop on battery.
4. Before the first measurement touch the probe to the calibration output of the oscilloscope and check the factor. Then measure C24 with the multimeter and the oscilloscope: they should agree within 5%.

### When to measure

Not at the end, but after every step of section 3. A mistake is easier to find while only one block has been added.

| Stage | With | Without an oscilloscope |
| --- | --- | --- |
| Steps 1 and 2 | Multimeter | Allowed |
| Step 3, steady voltages | Multimeter | Allowed |
| Step 3, cut-off time; steps 4–8 | Oscilloscope | **Not allowed** |
| The finished soldered board: steps 1–7 again | Oscilloscope | **Not allowed** |
| Electrodes | Only after all of the above and a review by an engineer | **Not allowed** |

## 3. Steps

Stop after any step whose numbers do not match.

1. **Power.** Set 5.0 and 12.0 V on the MT3608 modules with no load. Then build sheet 1.
2. **Converter (sheet 6) on its own.** C24 should read 68–74 V. With a 10 kΩ 1 W load it must not fall below 60 V. Stop if the inductor or Q16 gets hot.
3. **Protection (sheet 4) without the output.** R35 should read 0.67 V ± 3%, the R34–R61 point 2.0 V ± 3%. With the firmware running, +70 V is present after Q8. Pull the wire from B5: +70 V disappears in 20–40 ms.
4. **Output (sheet 3) into 1 kΩ**, no relay, SW4 at 30 mA. Build the firmware for board 0.4 with `SELF_CHECK = false` in `firmware/src/board.rs`. Start at 0.5 mA, then 5 and 30 mA.
5. **100 mA range.** Only after step 4 matches. A 2 W load, 500 Ω, start at 10 mA and add 10 at a time. In this position the firmware keeps the output off while `STRONG_RANGE_TESTED = false` in `firmware/src/board.rs`. Set it to `true` for these tests, on resistors only. After the bench leave it `true` only if every protection in section 5 has worked. Otherwise set it back to `false`.
6. **Self-check (sheet 5).** Add the relay and R50 and restore `SELF_CHECK = true`. With the power off, an ohmmeter must show more than 10 MΩ between the jack and the circuit on both sides.
7. **Faults** from section 5, one at a time. All of them in the 30 mA range first, then at 100 mA.
8. **Muscle input (sheet 7).** Not from a person: feed a 1 mV, 100 Hz sine from a generator through a 1000:1 divider. B1 should show about 0.48 V amplitude around 1.6–1.9 V. Disconnect one input: the output goes to about 3.2 V.

## 4. Expected results

From the simulation, 300 µs pulse. Tolerance ±10% unless stated.

| Load | Range, set | Should hold |
| --- | --- | --- |
| 1 kΩ | 30 mA, 5 mA | 5 mA, +5 and −5 V on the load |
| 1 kΩ | 30 mA, 30 mA | 30 mA |
| Shorted | 100 mA, 100 mA | 99 mA |
| 500 Ω | 100 mA, 100 mA | 99 mA |
| 1 kΩ | 100 mA, 100 mA | 62 mA |
| 2 kΩ | 100 mA, 100 mA | 33 mA |

- The firmware lowers the setting by itself when the current is not reached. At 1 kΩ and above look at the first pulses.
- The areas of the "+" and "−" phases on the load differ by no more than 5%. Compare the areas: C10 blocks direct current, so the average is zero even in a faulty circuit.
- The spike at the start of a phase is shorter than 1 µs. In the simulation it reaches 200–300 mA; measure the real one.
- No pulses while the power is switched on or off.

## 5. Causing faults

1 kΩ load, 5 mA. "Short" means a jumper from drain to source. Fit it with the power off.

| Do this | This must happen |
| --- | --- |
| Short Q5 | Latch: pulses stop at once, +70 V is gone in about 10–15 ms, B12 = 3.3 V, back only after a power cycle |
| Disconnect A8 from the WeAct and feed 3.3 V into the phase input through 1 kΩ | Off in about 0.5 ms |
| Stop the firmware (hold NRST) | No pulses, +70 V is gone in 20–40 ms |
| Short Q1, Q2, Q3, Q4 in turn **before** the start | The self-check refuses the session, the relay stays off |
| Short Q1, Q2, Q3, Q4 in turn **during** a session | The firmware stops the session. Note after how many seconds: at the latest at the repeated check, about 60–90 s |
| Disconnect R57 from C24 | Trips at 76–84 V |
| Move SW4 from 30 to 100 mA during a 30 mA session | A10 goes to 1 at least 1 ms before R63 is bridged. The session stops and no pulse exceeds 30 mA. Also record the delay from the A10 edge to A8 or A9 going low: a few microseconds expected, not measured yet. With less margin a pulse can rise to ≈94 mA, and the protection does not stop that: use another switch |
| Pull the A10 wire in the 30 mA range | The firmware sees 100 mA and stops the session |
| Pull the SW4 wire in the 100 mA range | The current drops to about a third or the latch trips |
| Remove R50 | The self-check refuses the session |
| Disconnect the B6 wire | The electrodes are never connected |

In the simulation with Q1 shorted, the regulator shows a correct 5 mA in both phases, but the load gets 0.3 mA instead of 5 in the second one. That is why voltage has to be measured in both phases.

## 6. Captures to keep

| File | What it shows |
| --- | --- |
| `01-1k-5mA` | Both phases into 1 kΩ, 5 mA |
| `02-500-100mA`, `03-1k-100mA`, `04-2k-100mA` | The current limit |
| `05-skin-5mA`, `06-skin-100mA` | Skin model B |
| `07-edge` | The first 5 µs of a phase |
| `08-power-on`, `09-power-off` | The output while switching the power |
| `10-q5-short`, `11-stuck`, `12-reset` | +70 V and load current during a fault |
| `13-selfcheck` | B6, voltage on R50, voltage at the jack |
| `14-hv` | +70 V on C24 during 100 mA pulses |
| `15-emg` | The 1 mV input and the output on B1 |

For each file: a PNG of the screen and a CSV with two columns, `time_us,current_ma`. Note the load, the setting on the device and the probe. Put everything in `hardware/bench/captures/`.

## 7. Recording a pulse of another device

This shows the pulse shape of, for example, a PS 705, so that it can be given to the app.

1. The device runs on its own battery and is **not** connected to a person.
2. A 1 kΩ, 2 W resistor sits between its electrodes. Do not run it without a load.
3. Use a 10× (or 100×) probe and the lowest power. SCENAR-type devices can put out hundreds of volts, so check the limits of the probe and the oscilloscope.
4. Current = voltage / 1 kΩ. Save CSV `time_us,current_ma`: one file for a single pulse, another for 1–2 seconds to show the rate and the bursts.
5. **Never connect another device to the bioresonator jack.** Its input is made for 70 V.

Our output makes rectangular phases only: 50–300 µs, up to 100 mA and up to 30 µC. So duration, rate, bursts and current can be repeated within those limits, but ringing waveforms and hundreds of volts cannot.
