// Bluetooth for the JDY-23: Web Bluetooth in Chrome, or the Android wrapper.
// Everything above the raw bytes is in Rust.
const SERVICE = 0xffe0, PORT = 0xffe1;
let port = null, device = null, queue = Promise.resolve();

export function available() {
  return Boolean(window.AndroidBle || navigator.bluetooth);
}

// onText(string) for received text, onState(string) for "connected",
// "closed" or "error: ...".
export async function connect(onText, onState) {
  if (window.AndroidBle) {
    window.bleText = onText;
    window.bleState = onState;
    window.AndroidBle.connect();
    return;
  }
  try {
    device = await navigator.bluetooth.requestDevice({
      filters: [{ services: [SERVICE] }, { namePrefix: "JDY" }],
      optionalServices: [SERVICE],
    });
    device.addEventListener("gattserverdisconnected", () => { port = null; onState("closed"); }, { once: true });
    const server = await device.gatt.connect();
    port = await (await server.getPrimaryService(SERVICE)).getCharacteristic(PORT);
    const decoder = new TextDecoder();
    port.addEventListener("characteristicvaluechanged", e => onText(decoder.decode(e.target.value, { stream: true })));
    await port.startNotifications();
    onState("connected");
  } catch (e) {
    onState(e.name === "NotFoundError" ? "closed" : "error: " + e.message);
  }
}

// One packet carries 20 bytes; the queue keeps the pieces in order.
export function write(text) {
  if (window.AndroidBle) return window.AndroidBle.write(text);
  const bytes = new TextEncoder().encode(text);
  for (let i = 0; i < bytes.length; i += 20) {
    const part = bytes.slice(i, i + 20);
    queue = queue.then(() => port && port.writeValueWithoutResponse(part)).catch(() => {});
  }
}

export function disconnect() {
  if (window.AndroidBle) window.AndroidBle.disconnect();
  else if (device?.gatt.connected) device.gatt.disconnect();
}
