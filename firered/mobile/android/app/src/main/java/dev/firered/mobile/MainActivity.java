package dev.firered.mobile;

import android.app.Activity;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.view.*;
import android.widget.*;
import android.graphics.*;
import java.nio.ByteBuffer;

/** Native UI shell: the Rust worker owns gameplay, rendering and save I/O. */
public final class MainActivity extends Activity {
    static { System.loadLibrary("firered_jni"); }
    private static native long create(String saveDir, int mode);
    private static native int frame(long handle, int mask, byte[] rgba);
    private static native void destroy(long handle);
    private final Handler handler = new Handler(Looper.getMainLooper());
    private final byte[] rgba = new byte[240 * 160 * 4];
    private final ByteBuffer buffer = ByteBuffer.wrap(rgba);
    private long engine, nextFrame, fpsSince;
    private int mask, count;
    private boolean active, editing, focused;
    private GamepadView controls;
    private GameView screen;
    private TextView status;
    private final Runnable tick = new Runnable() {
        public void run() {
            if (!active || !focused || editing || engine == 0) return;
            if (frame(engine, mask, rgba) != 0) {
                destroy(engine); engine = 0; updatePlayback();
                status.setText("Game engine stopped"); return;
            }
            buffer.rewind(); screen.bitmap.copyPixelsFromBuffer(buffer); screen.invalidate();
            long now = android.os.SystemClock.uptimeMillis();
            count++;
            if (now - fpsSince >= 1000) {
                status.setText("FireRed Native · " + (count * 1000 / (now - fpsSince)) + " FPS");
                count = 0; fpsSince = now;
            }
            nextFrame += 16742706L;
            long ns = System.nanoTime();
            if (nextFrame < ns) nextFrame = ns;
            handler.postDelayed(this, Math.max(1, (nextFrame - ns) / 1000000));
        }
    };
    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        getWindow().getDecorView().setSystemUiVisibility(View.SYSTEM_UI_FLAG_LAYOUT_STABLE |
            View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION |
            View.SYSTEM_UI_FLAG_FULLSCREEN | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY);
        FrameLayout root = new FrameLayout(this);
        screen = new GameView(); screen.setContentDescription("Game framebuffer");
        root.addView(screen, new FrameLayout.LayoutParams(-1, -1));
        controls = new GamepadView(this);
        controls.setOnInputChanged(bits -> { mask = bits; return kotlin.Unit.INSTANCE; });
        controls.setOnSettingsChanged(visible -> {
            editing = visible; updatePlayback(); return kotlin.Unit.INSTANCE;
        });
        root.addView(controls, new FrameLayout.LayoutParams(-1, -1));
        controls.setOnGameSelected(mode -> { startGame(mode); return kotlin.Unit.INSTANCE; });
        status = new TextView(this); status.setTextColor(Color.WHITE); status.setText("FireRed Native");
        FrameLayout.LayoutParams statusLayout = new FrameLayout.LayoutParams(-2, -2, Gravity.BOTTOM | Gravity.CENTER_HORIZONTAL);
        statusLayout.bottomMargin = (int)(24 * getResources().getDisplayMetrics().density);
        root.addView(status, statusLayout);
        setContentView(root); startGame(getIntent().getIntExtra("mode",0));
    }
    private void updatePlayback() {
        handler.removeCallbacks(tick);
        if (controls != null) controls.releaseAll();
        mask = 0; nextFrame = System.nanoTime();
        fpsSince = android.os.SystemClock.uptimeMillis(); count = 0;
        if (active && focused && !editing && engine != 0) handler.post(tick);
    }
    private void startGame(int mode) {
        handler.removeCallbacks(tick); controls.releaseAll(); mask=0;
        if(engine!=0) { destroy(engine); engine=0; }
        engine=create(getFilesDir().getAbsolutePath(),mode);
        if(engine==0) { status.setText("Unable to initialize game"); return; }
        fpsSince=android.os.SystemClock.uptimeMillis(); count=0; nextFrame=System.nanoTime();
        updatePlayback();
    }
    @Override protected void onResume() { super.onResume(); active=true; updatePlayback(); }
    @Override protected void onPause() { active=false; updatePlayback(); super.onPause(); }
    @Override public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus); focused=hasFocus; updatePlayback();
    }
    @Override protected void onDestroy() {
        active=false; updatePlayback(); if(engine!=0) {destroy(engine);engine=0;} super.onDestroy();
    }
    private final class GameView extends View {
        final Bitmap bitmap=Bitmap.createBitmap(240,160,Bitmap.Config.ARGB_8888);
        final Paint paint=new Paint();
        GameView(){super(MainActivity.this);paint.setFilterBitmap(false);}
        @Override protected void onDraw(Canvas canvas) {
            canvas.drawColor(Color.BLACK);
            float scale=Math.min(getWidth()/240f,getHeight()/160f);
            float w=240*scale,h=160*scale;
            canvas.drawBitmap(bitmap,null,new RectF((getWidth()-w)/2,(getHeight()-h)/2,(getWidth()+w)/2,(getHeight()+h)/2),paint);
        }
    }
}
