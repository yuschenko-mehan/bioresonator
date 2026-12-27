package ua.bioresonator;

import android.annotation.SuppressLint;
import android.bluetooth.BluetoothAdapter;
import android.bluetooth.BluetoothDevice;
import android.bluetooth.BluetoothGatt;
import android.bluetooth.BluetoothGattCallback;
import android.bluetooth.BluetoothGattCharacteristic;
import android.bluetooth.BluetoothGattDescriptor;
import android.bluetooth.BluetoothGattService;
import android.bluetooth.BluetoothManager;
import android.bluetooth.BluetoothProfile;
import android.bluetooth.le.BluetoothLeScanner;
import android.bluetooth.le.ScanCallback;
import android.bluetooth.le.ScanResult;
import android.content.Context;
import android.os.Handler;
import android.os.Looper;
import android.webkit.JavascriptInterface;
import java.nio.charset.StandardCharsets;
import java.util.ArrayDeque;
import java.util.Arrays;
import java.util.UUID;

/** Serial link to the JDY-23: service FFE0, characteristic FFE1. */
@SuppressLint("MissingPermission") // checked in connect()
class Ble {
    private static final UUID SERVICE = uuid("ffe0");
    private static final UUID PORT = uuid("ffe1");
    private static final UUID NOTIFY = uuid("2902");
    private static final long SCAN_MS = 12000;

    private final MainActivity app;
    private final Handler main = new Handler(Looper.getMainLooper());
    // Everything below is touched on the main thread only.
    private final ArrayDeque<byte[]> queue = new ArrayDeque<byte[]>();
    private BluetoothLeScanner scanner;
    private BluetoothGatt gatt;
    private BluetoothGattCharacteristic port;
    private boolean writing;

    Ble(MainActivity app) {
        this.app = app;
    }

    private static UUID uuid(String id) {
        return UUID.fromString("0000" + id + "-0000-1000-8000-00805f9b34fb");
    }

    @JavascriptInterface
    public void connect() {
        main.post(new Runnable() {
            @Override
            public void run() {
                if (app.allowed()) scan();
                else app.requestPermissions(MainActivity.permissions(), 1);
            }
        });
    }

    @JavascriptInterface
    public void write(final String text) {
        main.post(new Runnable() {
            @Override
            public void run() {
                if (port == null) return;
                // One packet carries 20 bytes; a signed command needs two.
                byte[] all = text.getBytes(StandardCharsets.UTF_8);
                for (int i = 0; i < all.length; i += 20) {
                    queue.add(Arrays.copyOfRange(all, i, Math.min(i + 20, all.length)));
                }
                next();
            }
        });
    }

    @JavascriptInterface
    public void disconnect() {
        // Behind any queued STOP, which must leave the phone first.
        main.postDelayed(new Runnable() {
            @Override
            public void run() {
                close(null);
            }
        }, 200);
    }

    void scan() {
        close(null);
        BluetoothManager manager = (BluetoothManager) app.getSystemService(Context.BLUETOOTH_SERVICE);
        BluetoothAdapter adapter = manager == null ? null : manager.getAdapter();
        scanner = adapter == null || !adapter.isEnabled() ? null : adapter.getBluetoothLeScanner();
        if (scanner == null) {
            app.tell("bleState", "error: Bluetooth is off");
            return;
        }
        scanner.startScan(found);
        main.postDelayed(giveUp, SCAN_MS);
    }

    private final Runnable giveUp = new Runnable() {
        @Override
        public void run() {
            close("error: not found");
        }
    };

    private final ScanCallback found = new ScanCallback() {
        @Override
        public void onScanResult(int type, ScanResult r) {
            String name = r.getScanRecord() == null ? null : r.getScanRecord().getDeviceName();
            if (scanner == null || name == null || !name.startsWith("JDY")) return;
            stopScan();
            // The first device in range. The person sees which one: it must be
            // confirmed on its own screen before any current flows.
            gatt = r.getDevice().connectGatt(app, false, events, BluetoothDevice.TRANSPORT_LE);
            main.postDelayed(giveUp, SCAN_MS);
        }

        @Override
        public void onScanFailed(int error) {
            close("error: scan " + error);
        }
    };

    private final BluetoothGattCallback events = new BluetoothGattCallback() {
        @Override
        public void onConnectionStateChange(BluetoothGatt g, int status, int state) {
            if (state == BluetoothProfile.STATE_CONNECTED) {
                g.discoverServices();
            } else if (state == BluetoothProfile.STATE_DISCONNECTED) {
                later(g, "closed");
            }
        }

        @Override
        public void onServicesDiscovered(BluetoothGatt g, int status) {
            BluetoothGattService s = g.getService(SERVICE);
            BluetoothGattCharacteristic c = s == null ? null : s.getCharacteristic(PORT);
            BluetoothGattDescriptor d = c == null ? null : c.getDescriptor(NOTIFY);
            if (d == null || !g.setCharacteristicNotification(c, true)) {
                later(g, "error: not a serial module");
                return;
            }
            d.setValue(BluetoothGattDescriptor.ENABLE_NOTIFICATION_VALUE);
            g.writeDescriptor(d);
        }

        @Override
        public void onDescriptorWrite(final BluetoothGatt g, final BluetoothGattDescriptor d, final int status) {
            main.post(new Runnable() {
                @Override
                public void run() {
                    if (g != gatt) return;
                    if (status != BluetoothGatt.GATT_SUCCESS) {
                        close("error: notify " + status);
                        return;
                    }
                    main.removeCallbacks(giveUp);
                    port = d.getCharacteristic();
                    port.setWriteType(BluetoothGattCharacteristic.WRITE_TYPE_NO_RESPONSE);
                    app.tell("bleState", "connected");
                }
            });
        }

        @Override
        public void onCharacteristicChanged(BluetoothGatt g, BluetoothGattCharacteristic c) {
            // The protocol is plain ASCII, so a packet never splits a letter.
            app.tell("bleText", new String(c.getValue(), StandardCharsets.US_ASCII));
        }

        @Override
        public void onCharacteristicWrite(final BluetoothGatt g, BluetoothGattCharacteristic c, int status) {
            main.post(new Runnable() {
                @Override
                public void run() {
                    if (g != gatt) return;
                    writing = false;
                    next();
                }
            });
        }
    };

    private void later(final BluetoothGatt g, final String state) {
        main.post(new Runnable() {
            @Override
            public void run() {
                if (g == gatt) close(state);
            }
        });
    }

    private void next() {
        if (writing || port == null || queue.isEmpty()) return;
        port.setValue(queue.peek());
        writing = gatt.writeCharacteristic(port);
        if (writing) {
            queue.poll();
        } else {
            main.postDelayed(new Runnable() {
                @Override
                public void run() {
                    next();
                }
            }, 20);
        }
    }

    private void stopScan() {
        main.removeCallbacks(giveUp);
        if (scanner != null) scanner.stopScan(found);
        scanner = null;
    }

    private void close(String state) {
        stopScan();
        queue.clear();
        writing = false;
        port = null;
        if (gatt != null) {
            gatt.disconnect();
            gatt.close();
            gatt = null;
        }
        if (state != null) app.tell("bleState", state);
    }
}
