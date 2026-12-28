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
| All the current has flowed for 5 s after that | It returns by 0.5 mA every 2 s to the level the person chose and felt, never higher | The effect stays the same while the skin dries and gets moist again. “−”, lost contact or a jump in resistance make the device forget the level |
| Current above the setting | Fault, output off | The current regulator has failed |
| Phase charges differ by over 10% three times running | Fault | Unequal phases irritate and can burn skin |
| The self-check before a session failed | Fault, "Self-check failed" or "Output switch has failed" | With the electrodes disconnected by a relay, the device checks that the output supply can be cut and sends five pulses into its own resistor. The check repeats every minute, during the rest in modes that have one |
| Current too high for the chosen electrode | A lower limit | The device keeps under 2 mA r.m.s. per cm². Until a size is chosen it assumes the smallest electrodes |
| A command from the phone without a valid signature | Refused with `LOCKED` | A stranger's phone nearby cannot control the current |
| No measurement three times running | Fault | It must not work blind |
| Supply outside 20–27 V | Fault | The boost converter has failed |
| Hardware protection tripped (PB12) | Fault, cleared only by removing the battery | It acts without the program |
| The switch of the new board is at 100 mA but the mode is not for muscles | Start refused | Points do not need such a current |
| The switch is moved during a session | Session stopped | The same signal would give another current. The firmware cuts the output at once, even during a pulse |
| USB connected | Start refused, session stopped | The body must not be connected to the mains |
| Battery below 3.2 V | Session stopped | Protects the battery from deep discharge |
| Phone silent for 3 s | A session controlled by the phone stops | The link is lost |
| Resistance changed, then held within 2% for 20 s | A sound and "Settled" | A sign that the body's response changed, not proof of treatment |

After a fault the PB5 signal also stops, and the external circuit removes the output supply. The thresholds are preliminary and need calibrating on resistors.

**How much current is really possible.** By calculation, 24 V is enough for about 19 mA into 500 Ω and 14 mA into 1 kΩ. 30 mA is the upper limit of the setting, not a promise.

**Depth.** The device does not measure it. It holds the current, while depth also depends on electrode size, the distance between electrodes, phase width and [the thickness of fat](https://pmc.ncbi.nlm.nih.gov/articles/PMC4668340/). LET Medical writes that the PS705 [sets energy and depth by itself](https://cosmodic.com/productions/scenar_ps705/), but no open description says how.

**Board 0.4.** It exists only in calculations so far. A manual switch selects up to 30 or up to 100 mA. In simulation 100 mA holds up to 500 Ω, with about 62 mA into 1 kΩ. The strong range works in muscle modes only, with up to 30 µC per phase. The constant `STRONG_RANGE_TESTED` keeps it locked in the firmware until the protection has passed the bench plan. Points and complaints keep 30 mA and 3 µC on both boards.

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
| Menu | Ready | Opens the menu: time, phase width, frequency, electrodes, sound, language, where the current goes |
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
| M3 | 150 µs | 30–120 Hz | The rate sweeps smoothly |
| P1 | 200 µs | 2 and 100 Hz | Needle-free, for points: in turn, 3 s each |
| M1 | 200 µs | 10 Hz | Separate slow twitches |
| M2 | 200 µs | 40 Hz | 4 s on, 8 s off |
| E1 | 200 µs | 1 Hz | One twitch a second |
| E2 | 200 µs | 20 Hz | 5 s on, 2 s off |
| E3 | 250 µs | 50 Hz | 10 s on, 20 s off |
| E4 | 250 µs | 50 Hz | 10 s on, 50 s off |
| E5 | 200 µs | 30 Hz | A cue, 6 s of work together with the person, 12 s off |

S1, M1, M2 and M3 are our own. The PS 705 parameters are unpublished, so no likeness is claimed. The rhythms of E1–E5 and P1 come from open papers; sources and differences are in [research](research.en.md).

### Myostimulation

The device is also meant to act on muscles. Current through the skin excites not the muscle itself but the [motor nerve fibres](https://link.springer.com/content/pdf/10.1186/1743-0003-11-17.pdf) under the electrode, and the nerve makes the muscle contract. This is easiest at the motor point, the place where the smallest current gives a twitch.

- **M1:** finding the motor point. Move the electrode slowly at a low current, switching off before each move.
- **E1:** single twitches at rest.
- **E2:** long light work.
- **M2:** medium work with rest.
- **E3, E4:** strength. Contractions of 10 s, with rest two or five times as long.
- **E5:** learning a movement. A cue sounds a second before the current, and the person tenses the muscle together with it.

**Current and rest.** While the muscle rests the current cannot be raised: the person would not feel it now, and the next contraction would hit harder. Lowering and stopping always work. The first raise from zero starts a new contraction at once.

**Slow modes.** Between the rare pulses of E1 and P1 the device keeps sending 1 mA test pulses 10 times a second, so it notices a lifted electrode just as fast.

**What to expect.** With a 200 µs phase the device limits current to 15 mA, with 250 µs to 12 mA, and by calculation the circuit gives about 14 mA into 1 kΩ. That may be enough for small muscles. The thigh needs the new board with its 100 mA range. This is a conclusion from calculations: the device has not been tested on a body. A contraction does not by itself prove treatment.

**Safety.** Not on the chest, neck or head, and never so that current crosses the chest. Not with a pacemaker or other implant, nor on fresh muscle, tendon or bone injuries. If it hurts or cramps, stop the session at once. Do not use it while driving or near machinery: an arm or leg may jerk.

## 5. Sounds

| Sound | Meaning |
| :--- | :--- |
| Click | One pulse; louder with more current |
| Two rising tones | Contact is good, the current may be raised |
| Two short and one high | A contraction starts in a second (M2, E3, E4, E5) |
| One low | The contraction is over |
| One long | Resistance changed and settled |
| Two short | One minute left |
| Three falling tones | The battery is running low |
| Two falling tones | The session is over |
| Three short high | Contact lost, current back to zero |
| Three long high | Fault or forced stop |

The device menu and the app offer three levels: "all", "no clicks", "alarms only". Contact loss and faults always sound. The Muscles page plays every sound.

## 6. The app

| Page | What it is for |
| :--- | :--- |
| Home | Three large buttons: what troubles you, muscles, the device. The principle is folded below: change skin moisture and pressure and watch the voltage respond |
| Device | Start, stop, current, mode, phase, frequency, time, three profiles, two-minute charts, log, comparing spots |
| Muscles | Seven myostimulation modes with sources and an honest limit of strength, waves of a "healthy cell", every sound to play |
| Points | Choose what troubles you and the app leads through four steps: what to do and why (places in order, how to put the electrodes, which nerve lies there), electrodes, conditions, settings. Every point says what tradition uses it for, apart from the research. "Show all points on the body" opens the map: 361 points of the WHO standard on a turning body of a man or a woman. Drag sideways to turn, + and − to zoom, search by code or name. White dot: current allowed; red cross: not allowed, with the reason; empty ring: too small for an electrode. For 18 points there are trials and a close-up drawing. Energy centres are tradition only. Choose P1 (needle-free) or S1 (steady rhythm) |
| More: Pulses from studies | 10 protocols from publications, a pulse generator, and imitating another device: reads an oscilloscope recording of it and sends the width, rate and rhythm, but not the shape or the current |
| More: Diary | "My points": notes on any place of the body or on a standard point. "Compare modes": how you feel before and after, sessions without current |

**Demo.** Without a device the app runs the same logic as the firmware on simulated skin. "Lift an electrode", "Touch electrodes together", "Plug in USB", "Break a transistor", "Short a switch", "Break the safety cut-off" and "Try to raise the current" from a stranger's phone show the protection at work.

**Mock body.** The device can disconnect the electrodes and send the current into its own resistor. The demo also offers dry, ordinary and moist skin.

**Muscle signal.** “Muscles”, “See a muscle work”. Board 0.4 has a separate socket for three electrodes. While reading, the output is off, its supply is gone and the relay is open. The device asks you to relax for 3 s and squeeze for 4 s, then shows effort as a percentage of that squeeze. The number is not force in kilograms and cannot be compared between days or people. On battery only.

**Blind comparison.** The app alternates two chosen modes in a random order and hides their names on the phone and on the device. After ten rated sessions it shows which was which and whether a difference is visible. It cannot hide how they feel. Turning the knob on the device uncovers the name, and then the session does not count.

**What the device cannot do.** It does not read the heart, and another stimulator must never be read through the body. It does not replay an arbitrary foreign shape: the output makes equal rectangular phases only.

**The diary promises no miracles.** A mode is called better only after five sessions in it, five without current, and a statistical check. Records stay on the phone.

## 7. Source files

| File | What it is for |
| :--- | :--- |
| `core/src/limits.rs` | Every limit and threshold in one place |
| `core/src/engine.rs` | Device states, safety rules, feedback |
| `core/src/board.rs` | How boards 0.3 and 0.4 differ |
| `core/src/muscle.rs` | Processing of the muscle signal |
| `core/src/electrode.rs` | Electrode sizes and the current each allows |
| `core/src/pairing.rs` | The code and the signature of Bluetooth commands |
| `core/src/modes.rs` | Every mode and rhythm |
| `core/src/sound.rs` | The melodies and what sounds at each level |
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
| `app/tests/phone.mjs` | Walks the app by touch on a phone-sized screen |

## 8. Bluetooth commands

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
| `SET_SIZE:4` | The smaller electrode: 0 round 1 cm, 1 round 2 cm, 2 round 3.2 cm, 3 4×4, 4 5×5, 5 5×9 cm |
| `SET_CARE:10` | A lower limit for a delicate place: 5 or 10 mA, 0 lifts it |
| `SET_INNER:1` | Mock body: current only inside the device |
| `SET_HIDDEN:1` | Hide the mode for a blind comparison |
| `LISTEN` | Read a muscle signal (board 0.4) |
| `SET_SOUND:1`, `SET_LANG:UK` | Sound (0 alarms only, 1 all, 2 no clicks), language |
| `SAVE_PROFILE:1`, `LOAD_PROFILE:1` | Profiles 1–3 |

**The code.** The phone sends `HELLO:<8 hex digits>`; the device shows a six-digit code on its screen and answers `CODE:<8 digits>`. From then on every command looks like `COMMAND#number#tag`, where the SipHash-2-4 tag depends on the code and both numbers. Without a tag only `STOP` works. After three wrong answers there is no code for a minute. A code lasts until the device is switched off. Somebody who records the radio traffic can try all codes at home, so this stops a stranger's phone, not a prepared attacker.

Refusals: `BAD`, a wrong command or value; `BUSY`, stop the session first; `NOT_READY`, the warnings have not been read; `TOO_FAST`, the current is being raised too quickly; `RESTING`, the muscle is resting: raise during a contraction; `BLOCKED`, USB, battery or a fault; `LOCKED`, the phone has not proved that it knows the code; `UNSUPPORTED`, arbitrary waves, which the device deliberately does not do.

## 9. What has and has not been checked

**Checked:** the safety rules, by automated tests; every button of the app in Chrome; the exchange of commands with a stand-in for the device.

**Not checked:** a real board, the app on a phone, a link to a real JDY-23, the pulse shape on an oscilloscope.
