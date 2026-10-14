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
    private static native int pointer(long handle,int phase,long id,float x,float y);
    private final Handler handler = new Handler(Looper.getMainLooper());
    private final byte[] rgba = new byte[240 * 160 * 4];
    private final ByteBuffer buffer = ByteBuffer.wrap(rgba);
    private long engine, nextFrame, fpsSince;
    private int mask, taps, count;
    private boolean active;
    private GameView screen;
    private TextView status;
    private final Runnable tick = new Runnable() {
        public void run() {
            if (!active || engine == 0) return;
            if (frame(engine, mask | taps, rgba) != 0) {
                active = false; status.setText("Game engine stopped"); return;
            }
            taps = 0; buffer.rewind(); screen.bitmap.copyPixelsFromBuffer(buffer); screen.invalidate();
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
        LinearLayout root = new LinearLayout(this); root.setOrientation(LinearLayout.VERTICAL);
        root.setBackgroundColor(Color.rgb(20,24,32));
        root.setOnApplyWindowInsetsListener((view, insets) -> {
            view.setPadding(insets.getSystemWindowInsetLeft(), insets.getSystemWindowInsetTop(),
                insets.getSystemWindowInsetRight(), insets.getSystemWindowInsetBottom()); return insets;
        });
        status = new TextView(this); status.setTextColor(Color.WHITE); status.setGravity(Gravity.CENTER);
        status.setText("FireRed Native"); root.addView(status);
        LinearLayout modes = new LinearLayout(this);
        for (int i=0; i<2; i++) {
            final int mode=i; Button button = new Button(this); button.setText(i==0?"FireRed":"Johto");
            button.setOnClickListener(v -> startGame(mode));
            modes.addView(button,new LinearLayout.LayoutParams(0,(int)(48*getResources().getDisplayMetrics().density),1));
        }
        root.addView(modes); screen=new GameView(); screen.setContentDescription("Game framebuffer");
        root.addView(screen,new LinearLayout.LayoutParams(-1,0,1));
        addRow(root,new String[]{"↑","A","B"},new int[]{64,1,2});
        addRow(root,new String[]{"←","↓","→"},new int[]{32,128,16});
        addRow(root,new String[]{"SELECT","START"},new int[]{4,8});
        setContentView(root); startGame(getIntent().getIntExtra("mode",0));
    }
    private void addRow(LinearLayout root,String[] labels,int[] bits) {
        LinearLayout row=new LinearLayout(this);
        for(int i=0;i<labels.length;i++) {
            Button button=new Button(this); button.setText(labels[i]); final int bit=bits[i];
            button.setOnTouchListener((v,e)-> {
                switch(e.getActionMasked()) {
                    case MotionEvent.ACTION_DOWN: mask|=bit; taps|=bit; break;
                    case MotionEvent.ACTION_UP: case MotionEvent.ACTION_CANCEL: mask&=~bit; break;
                }
                return true;
            });
            row.addView(button,new LinearLayout.LayoutParams(0,(int)(56*getResources().getDisplayMetrics().density),1));
        }
        root.addView(row);
    }
    private void startGame(int mode) {
        handler.removeCallbacks(tick); mask=0; taps=0;
        if(engine!=0) { destroy(engine); engine=0; }
        engine=create(getFilesDir().getAbsolutePath(),mode);
        if(engine==0) { status.setText("Unable to initialize game"); return; }
        fpsSince=android.os.SystemClock.uptimeMillis(); count=0; nextFrame=System.nanoTime();
        if(active) handler.post(tick);
    }
    @Override protected void onResume() {
        super.onResume(); active=true; mask=0; taps=0; nextFrame=System.nanoTime();
        fpsSince=android.os.SystemClock.uptimeMillis(); count=0; handler.post(tick);
    }
    @Override protected void onPause() { if(engine!=0) pointer(engine,3,0,0,0); active=false; mask=0; taps=0; handler.removeCallbacks(tick); super.onPause(); }
    @Override protected void onDestroy() { handler.removeCallbacks(tick); if(engine!=0) {destroy(engine);engine=0;} super.onDestroy(); }
    private final class GameView extends View {
        final Bitmap bitmap=Bitmap.createBitmap(240,160,Bitmap.Config.ARGB_8888);
        final Paint paint=new Paint();
        GameView(){super(MainActivity.this);paint.setFilterBitmap(false);}
        @Override protected void onSizeChanged(int w,int h,int oldw,int oldh) {
            if(engine!=0) pointer(engine,3,0,0,0);
        }
        @Override public boolean onTouchEvent(MotionEvent event) {
            if(engine==0 || !active) return false;
            float scale=Math.min(getWidth()/240f,getHeight()/160f);
            if(scale<=0) return false;
            float left=(getWidth()-240*scale)/2, top=(getHeight()-160*scale)/2;
            int action=event.getActionMasked();
            if(action==MotionEvent.ACTION_CANCEL){pointer(engine,3,0,0,0);return true;}
            int phase=(action==MotionEvent.ACTION_DOWN || action==MotionEvent.ACTION_POINTER_DOWN)?0:
                (action==MotionEvent.ACTION_UP || action==MotionEvent.ACTION_POINTER_UP)?2:1;
            if(action==MotionEvent.ACTION_MOVE) {
                for(int i=0;i<event.getPointerCount();i++) pointer(engine,phase,event.getPointerId(i),(event.getX(i)-left)/scale,(event.getY(i)-top)/scale);
            } else {
                int i=event.getActionIndex(); pointer(engine,phase,event.getPointerId(i),(event.getX(i)-left)/scale,(event.getY(i)-top)/scale);
            }
            return true;
        }
        @Override protected void onDraw(Canvas canvas) {
            canvas.drawColor(Color.BLACK);
            float scale=Math.min(getWidth()/240f,getHeight()/160f);
            float w=240*scale,h=160*scale;
            canvas.drawBitmap(bitmap,null,new RectF((getWidth()-w)/2,(getHeight()-h)/2,(getWidth()+w)/2,(getHeight()+h)/2),paint);
        }
    }
}
