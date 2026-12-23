# What everything is for

[Українською](poiasnennia.uk.md) · [Home](../README.md)

## 1. The path of one pulse

1. A person sets the current with the knob. This is the **setting**.
2. The firmware sets the current level through the DAC (PA4), waits 30 µs for it to settle and starts timer TIM1.
3. TIM1 alone produces two equal phases of opposite sign: plus (PA8), a 10 µs gap, minus (PA9). Even if the program hangs, a phase cannot get longer.
4. During the phases the ADC measures current (PA1) and electrode voltage (PA0 and PA3), early and late.
5. The firmware computes resistance, `Z = U / I`. This is the resistance of the body between the electrodes: skin and the tissue beneath. The early value mostly reflects tissue under the skin; the rise towards the end reflects the outer skin. Skin affects the number most.
6. The firmware decides whether the next pulse is allowed.

## 2. What the firmware does on its own

| What happened | What the firmware does | Why |
| :--- | :--- | :--- |
| Resistance above 15 kΩ, or hardly any current | Current to zero, then weak 1 mA test pulses | An electrode came off; touching it again must not give a jolt |
| Resistance below 150 Ω | The same, "Electrodes are touching" | Current bypasses the skin |
| Resistance changed by more than 35% | The same, "Resistance jumped" | The contact is different, so the current must be raised afresh |
| Real current 15% below the setting | The setting drops to the real current | Otherwise the current would leap by itself once contact improved |
| Current above the setting | Fault, output off | The current regulator has failed |
| Phase charges differ by over 10% three times running | Fault | Unequal phases irritate and can burn skin |
| No measurement three times running | Fault | It must not work blind |
| Supply outside 20–27 V | Fault | The boost converter has failed |
| Hardware protection tripped (PB12) | Fault, cleared only by removing the battery | It acts without the program |
| USB connected | Start refused, session stopped | The body must not be connected to the mains |
| Battery below 3.2 V | Session stopped | Protects the battery from deep discharge |
| Phone silent for 3 s | A session controlled by the phone stops | The link is lost |
| Resistance changed, then held within 2% for 20 s | A sound and "Settled" | A sign that the body's response changed, not proof of treatment |

After a fault the PB5 signal also stops, and the external circuit removes the 24 V. The thresholds are preliminary and need calibrating on resistors.

**How much current is really possible.** By calculation, 24 V is enough for about 19 mA into 500 Ω and 14 mA into 1 kΩ. 30 mA is the upper limit of the setting, not a promise.

## 3. Buttons on the device

| Control | When | What it does |
| :--- | :--- | :--- |
| Knob, press | Splash, warnings | Next; on the warnings it means "I have read this" |
| | Ready | Start |
| | Confirm | Allows a start requested by the phone |
| | Running | Stop |
| | Menu | Begin or finish editing a row |
| Knob, turn | Running | Current ±0.5 mA |
| | Ready | Next or previous mode |
| | Menu | Choose a row or change its value |
| Menu | Ready | Opens the menu: time, phase width, frequency, sound, language |
| | Running | Stop |
| Back | Ready | Shows the warnings again |
| | Menu | Leave |
| | Running | Stop |
| | Fault | Clears the fault if its cause is gone |

During a session any button stops the current. This is deliberate.

## 4. Modes

| Mode | Phase | Frequency | How it feels |
| :--- | :--- | :--- | :--- |
| S1 | 100 µs | 80 Hz | Even tingling |
| M1 | 200 µs | 10 Hz | Separate slow twitches |
| M2 | 200 µs | 40 Hz | 4 s on, 8 s off |
| M3 | 150 µs | 30–120 Hz | The rate sweeps smoothly |

The modes are our own. The PS 705 parameters are unpublished, so no likeness is claimed.

### Myostimulation

The device is also meant to act on muscles. Current through the skin excites not the muscle itself but the [motor nerve fibres](https://link.springer.com/content/pdf/10.1186/1743-0003-11-17.pdf) under the electrode, and the nerve makes the muscle contract. This is easiest at the motor point, the place where the smallest current gives a twitch.

- **M1:** separate twitches, 10 a second. Handy for finding the motor point: move the electrode slowly at a low current, switching off before each move.
- **M2:** a 4 s contraction, then 8 s of rest.
- **S1:** mostly tingling. At a higher current a muscle may twitch too.

**What to expect.** With a 200 µs phase the device limits current to 15 mA, and by calculation the circuit gives about 14 mA into 1 kΩ. That may be enough for small muscles. We do not promise strong contractions of large ones such as the thigh. This is a conclusion from calculations: the device has not been tested on a body. A contraction does not by itself prove treatment.

**Safety.** Not on the chest, neck or head, and never so that current crosses the chest. Not with a pacemaker or other implant, nor on fresh muscle, tendon or bone injuries. If it hurts or cramps, stop the session at once. Do not use it while driving or near machinery: an arm or leg may jerk.

## 5. The app

| Page | What it is for |
| :--- | :--- |
| Start | Explains the principle: change skin moisture and pressure and watch the voltage respond |
| Controls | Start, stop, current, mode, phase, frequency, time, three profiles, two-minute charts, log, comparing spots |
| Points | 10 points: where to find them, what tradition says, what research found, how to stimulate |
| Pulses | 10 protocols from publications, and a generator that draws the pulse and sends the settings to the device |
| Lab | How you feel before and after, modes compared for each body zone, sessions without current |

**Demo.** Without a device the app runs the same logic as the firmware on simulated skin. "Lift an electrode", "Touch electrodes together", "Plug in USB" and "Break a transistor" show the protection at work.

**The lab promises no miracles.** A mode is called better only after five sessions in it, five without current, and a statistical check. Records stay on the phone.

## 6. Source files

| File | What it is for |
| :--- | :--- |
| `core/src/limits.rs` | Every limit and threshold in one place |
| `core/src/engine.rs` | Device states, safety rules, feedback |
| `core/src/modes.rs` | Modes S1, M1, M2, M3 |
| `core/src/protocol.rs` | Bluetooth commands |
| `core/src/analog.rs` | Converts DAC and ADC codes to mA and V |
| `core/src/screen.rs`, `text.rs` | The device screen and its texts in both languages |
| `core/src/settings.rs` | Saved settings with a checksum |
| `core/src/sim.rs` | The skin model for the demo and tests |
| `core/tests/session.rs` | Checks every safety rule |
| `firmware/src/board.rs` | Every pin in one place |
| `firmware/src/output.rs` | The only code that can deliver current |
| `firmware/src/panel.rs` | Buttons, knob, sound, LED |
| `firmware/src/storage.rs` | Settings in flash memory |
| `firmware/src/journal.rs` | SD card log: `S0001.CSV` onwards, one row a second |
| `firmware/src/main.rs` | Start-up and the 1 ms control loop |
| `app/src/*.rs` | One file per page of the app |
| `app/src/ble.js`, `android/` | Bluetooth in the browser and on Android |
| `app/tests/buttons.mjs` | Presses every button of the app and checks the result |

## 7. Bluetooth commands

| Command | Action |
| :--- | :--- |
| `PING` | The phone is there; sent every second |
| `GET_STATUS` | Ask for the state |
| `START` | Ask for a start; the knob must then be pressed on the device within 15 s |
| `STOP` | Stop |
| `SET_AMP:5.5` | Current in mA; upwards by at most 0.5 at a time |
| `SET_MODE:S1` | Mode |
| `SET_WIDTH:100` | Phase width, 50–300 µs |
| `SET_FREQ:80` | Frequency, 10–150 Hz |
| `SET_TIME:10` | Time, 1–20 min |
| `SET_SOUND:1`, `SET_LANG:UK` | Sound, language |
| `SAVE_PROFILE:1`, `LOAD_PROFILE:1` | Profiles 1–3 |

Refusals: `BAD`, a wrong command or value; `BUSY`, stop the session first; `NOT_READY`, the warnings have not been read; `TOO_FAST`, the current is being raised too quickly; `BLOCKED`, USB, battery or a fault; `UNSUPPORTED`, arbitrary waves, which the device deliberately does not do.

## 8. What has and has not been checked

**Checked:** the safety rules, by automated tests; every button of the app in Chrome; the exchange of commands with a stand-in for the device.

**Not checked:** a real board, the app on a phone, a link to a real JDY-23, the pulse shape on an oscilloscope.
