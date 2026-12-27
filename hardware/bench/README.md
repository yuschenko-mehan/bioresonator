# Перевірка виходу й захисту на макетній платі

[English below](#bench-test-of-the-output-and-protection)

> Лише резистори й конденсатори, **ніколи не тіло**. Цей план перевіряє, чи схема поводиться так, як у симуляції. Він не робить прилад безпечним для людини: після нього схему ще має перевірити інженер з медичної електроніки.

## 1. Що купити спершу

Плата, корпус, електроди й гніздо поки не потрібні. Мікросхеми беріть у корпусі DIP, інакше вони не стануть у макетну плату.

| Деталь | Скільки | Примітка |
| --- | --- | --- |
| WeAct STM32G431CBU6 Long | 1 | Саме CBU6 |
| ST-Link V2 або USB-кабель | 1 | Для прошивки |
| MT3608 | 2 | 5,0 В і 24,0 В |
| 18650 із захистом, тримач, зарядний пристрій | 1 | Батарею заряджати окремо |
| MCP6022-I/P, LM393P, SN74HC74N | по 1 | Візьміть ще по одній про запас |
| 2N5551 / 2N5401 | 12 / 3 | Без п'єзо вистачить 11 / 3. Разом із запасом 20 / 6 |
| BAT85 | 10 | Дві штуки замінюють один BAT54S |
| 1N4148 | 4 | Замість 1N4148W |
| Реле 5 В, дві групи контактів, HK19F-DC5V-SHG або подібне | 1 | Ніжки звірте мультиметром |
| Енкодер KY-040, дві кнопки, дисплей 2,4" | по 1 | Щоб керувати прошивкою |
| Резистори 1 % і конденсатори | за [`bom.csv`](../bom.csv) | Вивідні. C10 саме неполярний, 50 В |
| Навантаження: 100 Ом, 500 Ом (або 510), 1 кОм, 3 кОм, 1 %, 0,5 Вт; 22 нФ | по 2 | Замість тіла |
| Макетні плати | 2 | Аркуші 3 і 4 окремо |

Потрібні також мультиметр і двоканальний осцилограф, якому вистачить 20 МГц, зі щупами 10×. Якщо є лабораторний блок живлення з обмеженням струму, спершу живіть вузол 24 В від нього з межею 50 мА замість MT3608.

## 2. Навантаження

**А. Резистор:** 500 Ом, 1 кОм, 3 кОм.

**Б. Модель шкіри:** 100 Ом послідовно, далі 1 кОм паралельно з 22 нФ.

```
A ──[100 Ом]──┬──[1 кОм]──┬── B
              └──[22 нФ]──┘
```

Струм навантаження рахуйте за напругою на послідовному резисторі: для Б це 100 Ом, для А сам резистор. Напруга на R25 показує лише струм регулятора і **не бачить** пробою Q1–Q4.

**Щупи.** Землі обох щупів під'єднуйте тільки до мінуса схеми. До жодного кінця навантаження землю щупа не чіпляйте: це замкне вихід. Напругу на навантаженні вимірюйте двома каналами й функцією CH1 − CH2. Осцилограф заземлено через розетку, тому USB-кабель від комп'ютера під час вимірів від'єднайте.

## 3. Кроки

Після кожного кроку зупиніться, якщо число не збігається.

1. **Живлення.** Виставте 5,0 і 24,0 В на MT3608 без навантаження. Далі зберіть аркуш 1.
2. **Захист (аркуш 4) без виходу.** Напруга на R35 має бути 0,76 В ± 5 %. Прошивка працює: +24 В є. Вийміть дріт із B5: +24 В зникає за 15–35 мс.
3. **Вихід (аркуш 3) на 1 кОм**, без реле. У прошивці для цього встановіть `SELF_CHECK = false` у `firmware/src/board.rs`. Почніть із 0,5 мА, потім 5 мА, 100 мкс.
4. **Різні навантаження.** 500 Ом, 1 кОм, 3 кОм, модель шкіри Б, коротке замикання.
5. **Самоперевірка (аркуш 5).** Під'єднайте реле й R50, поверніть `SELF_CHECK = true`. До початку сеансу між гніздом і схемою має бути розрив: омметр показує понад 10 МОм з обох боків, коли живлення вимкнено.
6. **Аварії** з розділу 5, по одній.

## 4. Що має вийти

Значення із симуляції, імпульс 100 мкс. Допуск ±10 %, якщо не вказано інше.

| Навантаження | Задано | Має утримуватися |
| --- | --- | --- |
| 1 кОм | 5 мА | 5 мА, на навантаженні +5 і −5 В |
| Замкнено | 30 мА | 29 мА |
| 500 Ом | 30 мА | 19 мА |
| 1 кОм | 30 мА | 14 мА |
| 3 кОм | 30 мА | 6 мА |

- Прошивка сама зменшує завдання, якщо струм не досягається. Тому на 500 Ом і більше дивіться на перші імпульси.
- Площі фаз «+» і «−» на навантаженні різняться не більш як на 5 %. Порівнюйте саме площі: C10 не пропускає постійний струм, тому середнє значення буде нульовим навіть у несправної схеми.
- Сплеск на початку фази коротший за 3 мкс і не більший за 50 мА.
- Жодних імпульсів під час увімкнення й вимкнення живлення.

## 5. Викликати аварії

Навантаження 1 кОм, 5 мА. «Замкнути» означає перемичку між колектором і емітером.

| Що зробити | Що має статися |
| --- | --- |
| Замкнути Q5 | Защіпка: +24 В зникає за 0,1–3 мс, B12 = 3,3 В, повернення лише після вимкнення живлення |
| Від'єднати A8 від WeAct і подати на вхід фази 3,3 В через 1 кОм | Вимкнення приблизно за 1 мс |
| Зупинити прошивку (кнопка NRST утримується) | Імпульсів немає, +24 В зникає за 15–35 мс |
| Замкнути по черзі Q1, Q2, Q3, Q4 **до** старту | Самоперевірка не пускає до сеансу, реле не вмикається |
| Замкнути по черзі Q1, Q2, Q3, Q4 **під час** сеансу | Прошивка зупиняє сеанс. Запишіть, через скільки секунд: найпізніше під час повторної перевірки, приблизно через 60–90 с |
| Вийняти R50 | Самоперевірка не пускає до сеансу |
| Від'єднати дріт B6 | Електроди не під'єднуються |

У симуляції з пробитим Q1 регулятор показує правильні 5 мА в обох фазах, але в другій фазі навантаження отримує 0,7 мА замість 5. Саме тому потрібен вимір напруги в обох фазах.

## 6. Які осцилограми зберегти

| Файл | Що видно |
| --- | --- |
| `01-1k-5mA` | Обидві фази на 1 кОм, 5 мА |
| `02-500-30mA`, `03-1k-30mA`, `04-3k-30mA` | Межа струму |
| `05-skin-5mA`, `06-skin-30mA` | Модель шкіри Б |
| `07-edge` | Перші 5 мкс фази |
| `08-power-on`, `09-power-off` | Вихід під час увімкнення й вимкнення |
| `10-q5-short`, `11-stuck`, `12-reset` | +24 В і струм навантаження під час аварії |
| `13-selfcheck` | B6, напруга на R50, напруга на гнізді |

До кожного файлу: PNG з екрана і CSV із двома стовпцями `time_us,current_ma`. Запишіть, яке було навантаження, що задано на приладі і який щуп. Складіть усе в `hardware/bench/captures/`.

## 7. Запис імпульсу іншого приладу

Так можна дізнатися форму імпульсу, наприклад, PS 705, і передати її застосунку.

1. Прилад працює від своєї батареї, **не** під'єднаний до людини.
2. Між його електродами резистор 1 кОм, 2 Вт. Не вмикайте його на холостому ходу.
3. Щуп 10× (або 100×), найменша потужність. SCENAR-подібні прилади можуть давати сотні вольтів, тож перевірте межу щупа й осцилографа.
4. Струм = напруга / 1 кОм. Збережіть CSV `time_us,current_ma`: один файл на один імпульс, другий на 1–2 секунди, щоб видно було частоту й пачки.
5. **Ніколи не під'єднуйте інший прилад до гнізда біорезонатора.** Його вхід розраховано на 24 В.

Наш вихід робить лише прямокутні фази: 50–300 мкс, до 30 мА й до 3 мкКл. Тому повторити можна тривалість, частоту, пачки і струм у цих межах, а загасальні коливання й сотні вольтів не можна.

---

# Bench test of the output and protection

> Resistors and capacitors only, **never a body**. This plan checks whether the circuit behaves as simulated. It does not make the device safe for people: a medical electronics engineer still has to review it afterwards.

## 1. What to buy first

The circuit board, case, electrodes and jack can wait. Buy the chips in DIP packages, otherwise they will not fit a breadboard.

| Part | Quantity | Note |
| --- | --- | --- |
| WeAct STM32G431CBU6 Long | 1 | CBU6 exactly |
| ST-Link V2 or a USB cable | 1 | For flashing |
| MT3608 | 2 | 5.0 V and 24.0 V |
| Protected 18650, holder, charger | 1 | Charge the cell outside the device |
| MCP6022-I/P, LM393P, SN74HC74N | 1 each | Get one spare of each |
| 2N5551 / 2N5401 | 12 / 3 | 11 / 3 without the piezo. 20 / 6 with spares |
| BAT85 | 10 | Two replace one BAT54S |
| 1N4148 | 4 | Instead of 1N4148W |
| 5 V relay with two changeover contacts, HK19F-DC5V-SHG or similar | 1 | Check the pins with a multimeter |
| KY-040 encoder, two buttons, 2.4" display | 1 each | To operate the firmware |
| 1% resistors and capacitors | per [`bom.csv`](../bom.csv) | Leaded. C10 must be non-polar, 50 V |
| Loads: 100 Ω, 500 Ω (or 510), 1 kΩ, 3 kΩ, 1%, 0.5 W; 22 nF | 2 each | Instead of a body |
| Breadboards | 2 | Sheets 3 and 4 apart |

You also need a multimeter and a two-channel oscilloscope (20 MHz is enough) with 10× probes. If you have a bench supply with a current limit, feed the 24 V block from it first, limited to 50 mA, instead of the MT3608.

## 2. Loads

**A. Resistor:** 500 Ω, 1 kΩ, 3 kΩ.

**B. Skin model:** 100 Ω in series, then 1 kΩ in parallel with 22 nF (drawing above).

Work out the load current from the voltage across the series resistor: 100 Ω for B, the resistor itself for A. The voltage on R25 shows only the regulator current and **cannot see** a short in Q1–Q4.

**Probes.** Clip both probe grounds to circuit ground only. Never clip a probe ground to either end of the load: that shorts the output. Measure the load voltage with two channels and CH1 − CH2. The oscilloscope is earthed through the mains, so unplug the USB cable to the computer while measuring.

## 3. Steps

Stop after any step whose numbers do not match.

1. **Power.** Set 5.0 and 24.0 V on the MT3608 modules with no load. Then build sheet 1.
2. **Protection (sheet 4) without the output.** R35 should read 0.76 V ± 5%. With the firmware running, +24 V is present. Pull the wire from B5: +24 V disappears in 15–35 ms.
3. **Output (sheet 3) into 1 kΩ**, no relay. For this set `SELF_CHECK = false` in `firmware/src/board.rs`. Start at 0.5 mA, then 5 mA, 100 µs.
4. **Other loads.** 500 Ω, 1 kΩ, 3 kΩ, skin model B, a short circuit.
5. **Self-check (sheet 5).** Add the relay and R50 and restore `SELF_CHECK = true`. With the power off, an ohmmeter must show more than 10 MΩ between the jack and the circuit on both sides.
6. **Faults** from section 5, one at a time.

## 4. Expected results

From the simulation, 100 µs pulse. Tolerance ±10% unless stated.

| Load | Set | Should hold |
| --- | --- | --- |
| 1 kΩ | 5 mA | 5 mA, +5 and −5 V on the load |
| Shorted | 30 mA | 29 mA |
| 500 Ω | 30 mA | 19 mA |
| 1 kΩ | 30 mA | 14 mA |
| 3 kΩ | 30 mA | 6 mA |

- The firmware lowers the setting by itself when the current is not reached. At 500 Ω and above look at the first pulses.
- The areas of the "+" and "−" phases on the load differ by no more than 5%. Compare the areas: C10 blocks direct current, so the average is zero even in a faulty circuit.
- The spike at the start of a phase is shorter than 3 µs and no higher than 50 mA.
- No pulses while the power is switched on or off.

## 5. Causing faults

1 kΩ load, 5 mA. "Short" means a jumper from collector to emitter.

| Do this | This must happen |
| --- | --- |
| Short Q5 | Latch: +24 V is gone in 0.1–3 ms, B12 = 3.3 V, back only after a power cycle |
| Disconnect A8 from the WeAct and feed 3.3 V into the phase input through 1 kΩ | Off in about 1 ms |
| Stop the firmware (hold NRST) | No pulses, +24 V is gone in 15–35 ms |
| Short Q1, Q2, Q3, Q4 in turn **before** the start | The self-check refuses the session, the relay stays off |
| Short Q1, Q2, Q3, Q4 in turn **during** a session | The firmware stops the session. Note after how many seconds: at the latest at the repeated check, about 60–90 s |
| Remove R50 | The self-check refuses the session |
| Disconnect the B6 wire | The electrodes are never connected |

In the simulation with Q1 shorted, the regulator shows a correct 5 mA in both phases, but the load gets 0.7 mA instead of 5 in the second one. That is why voltage has to be measured in both phases.

## 6. Captures to keep

| File | What it shows |
| --- | --- |
| `01-1k-5mA` | Both phases into 1 kΩ, 5 mA |
| `02-500-30mA`, `03-1k-30mA`, `04-3k-30mA` | The current limit |
| `05-skin-5mA`, `06-skin-30mA` | Skin model B |
| `07-edge` | The first 5 µs of a phase |
| `08-power-on`, `09-power-off` | The output while switching the power |
| `10-q5-short`, `11-stuck`, `12-reset` | +24 V and load current during a fault |
| `13-selfcheck` | B6, voltage on R50, voltage at the jack |

For each file: a PNG of the screen and a CSV with two columns, `time_us,current_ma`. Note the load, the setting on the device and the probe. Put everything in `hardware/bench/captures/`.

## 7. Recording a pulse of another device

This shows the pulse shape of, for example, a PS 705, so that it can be given to the app.

1. The device runs on its own battery and is **not** connected to a person.
2. A 1 kΩ, 2 W resistor sits between its electrodes. Do not run it without a load.
3. Use a 10× (or 100×) probe and the lowest power. SCENAR-type devices can put out hundreds of volts, so check the limits of the probe and the oscilloscope.
4. Current = voltage / 1 kΩ. Save CSV `time_us,current_ma`: one file for a single pulse, another for 1–2 seconds to show the rate and the bursts.
5. **Never connect another device to the bioresonator jack.** Its input is made for 24 V.

Our output makes rectangular phases only: 50–300 µs, up to 30 mA and up to 3 µC. So duration, rate, bursts and current can be repeated within those limits, but ringing waveforms and hundreds of volts cannot.
