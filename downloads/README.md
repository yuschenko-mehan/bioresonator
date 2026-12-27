# Завантажити / Downloads

**Дослідний прототип, а не медичний виріб. Прошивку ще не запускали на справжній платі: перші проби лише на резисторах 500 Ом і 1 кОм.**

- [bioresonator-0.7.0.apk](https://github.com/yuschenko-mehan/bioresonator/raw/main/downloads/bioresonator-0.7.0.apk): Android-застосунок, Android 8 і новіші. На телефоні ще не перевірено.
- [bioresonator-firmware-0.7.0-board03.bin](https://github.com/yuschenko-mehan/bioresonator/raw/main/downloads/bioresonator-firmware-0.7.0-board03.bin) і [bioresonator-firmware-0.7.0-board04.bin](https://github.com/yuschenko-mehan/bioresonator/raw/main/downloads/bioresonator-firmware-0.7.0-board04.bin): прошивка для WeAct STM32G431CBU6, окремо для плат 0.3 і 0.4. Не міняйте їх місцями: з чужою платою прошивка відмовиться працювати. Діапазон 100 мА замкнено.
- [bioresonator-web-0.7.0.zip](https://github.com/yuschenko-mehan/bioresonator/raw/main/downloads/bioresonator-web-0.7.0.zip): вебверсія з демо.

Вебверсію відкривайте через локальний сервер: розпакуйте й запустіть у теці `python3 -m http.server`. Контрольні суми у `SHA256SUMS.txt`.

---

**Research prototype, not a medical device. The firmware has not yet run on a real board: first tests on 500 Ω and 1 kΩ resistors only.**

- [bioresonator-0.7.0.apk](https://github.com/yuschenko-mehan/bioresonator/raw/main/downloads/bioresonator-0.7.0.apk): Android app, Android 8 or newer. Not yet tried on a phone.
- [bioresonator-firmware-0.7.0-board03.bin](https://github.com/yuschenko-mehan/bioresonator/raw/main/downloads/bioresonator-firmware-0.7.0-board03.bin) and [bioresonator-firmware-0.7.0-board04.bin](https://github.com/yuschenko-mehan/bioresonator/raw/main/downloads/bioresonator-firmware-0.7.0-board04.bin): firmware for the WeAct STM32G431CBU6, one for each board. Do not swap them: on the wrong board the firmware refuses to run. The 100 mA range is locked.
- [bioresonator-web-0.7.0.zip](https://github.com/yuschenko-mehan/bioresonator/raw/main/downloads/bioresonator-web-0.7.0.zip): web version with the demo.

Serve the web version locally: unzip it and run `python3 -m http.server` in the folder. Checksums are in `SHA256SUMS.txt`.
