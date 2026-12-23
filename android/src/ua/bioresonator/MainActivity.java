package ua.bioresonator;

import android.Manifest;
import android.annotation.SuppressLint;
import android.app.Activity;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.view.WindowManager;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import java.io.IOException;
import org.json.JSONObject;

/**
 * A window for the Rust app plus a Bluetooth bridge. There is no logic here:
 * limits, protocol and screens are all in Rust, compiled to WebAssembly.
 */
public class MainActivity extends Activity {
    private static final String HOST = "app.bioresonator.invalid";
    private WebView web;
    private Ble ble;

    @Override
    @SuppressLint("SetJavaScriptEnabled")
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        web = new WebView(this);
        web.getSettings().setJavaScriptEnabled(true);
        web.getSettings().setDomStorageEnabled(true);
        web.getSettings().setAllowFileAccess(false);
        web.getSettings().setAllowContentAccess(false);
        web.setWebViewClient(new WebViewClient() {
            @Override
            public WebResourceResponse shouldInterceptRequest(WebView v, WebResourceRequest r) {
                return serve(r.getUrl());
            }

            @Override
            public boolean shouldOverrideUrlLoading(WebView v, WebResourceRequest r) {
                if (HOST.equals(r.getUrl().getHost())) return false;
                startActivity(new Intent(Intent.ACTION_VIEW, r.getUrl()));
                return true;
            }
        });
        ble = new Ble(this);
        web.addJavascriptInterface(ble, "AndroidBle");
        setContentView(web);
        web.loadUrl("https://" + HOST + "/index.html");
    }

    /** The app is inside the package; nothing is ever loaded from the network. */
    private WebResourceResponse serve(Uri url) {
        String path = url.getPath();
        if (HOST.equals(url.getHost()) && path != null) {
            try {
                return new WebResourceResponse(type(path), "utf-8", getAssets().open("www" + path));
            } catch (IOException e) {
                // falls through to 404
            }
        }
        return new WebResourceResponse("text/plain", "utf-8", 404, "Not found", null, null);
    }

    private static String type(String path) {
        if (path.endsWith(".html")) return "text/html";
        if (path.endsWith(".js")) return "text/javascript";
        if (path.endsWith(".css")) return "text/css";
        if (path.endsWith(".wasm")) return "application/wasm";
        if (path.endsWith(".woff2")) return "font/woff2";
        return "application/octet-stream";
    }

    /** Calls window.bleText or window.bleState. */
    void tell(final String function, final String text) {
        runOnUiThread(new Runnable() {
            @Override
            public void run() {
                if (web != null) {
                    web.evaluateJavascript("window." + function + "?.(" + JSONObject.quote(text) + ")", null);
                }
            }
        });
    }

    static String[] permissions() {
        return Build.VERSION.SDK_INT >= 31
            ? new String[] {Manifest.permission.BLUETOOTH_SCAN, Manifest.permission.BLUETOOTH_CONNECT}
            : new String[] {Manifest.permission.ACCESS_FINE_LOCATION};
    }

    boolean allowed() {
        for (String p : permissions()) {
            if (checkSelfPermission(p) != PackageManager.PERMISSION_GRANTED) return false;
        }
        return true;
    }

    @Override
    public void onRequestPermissionsResult(int code, String[] names, int[] results) {
        if (allowed()) ble.scan();
        else tell("bleState", "error: permission");
    }

    @Override
    protected void onDestroy() {
        ble.disconnect();
        web.destroy();
        web = null;
        super.onDestroy();
    }
}
