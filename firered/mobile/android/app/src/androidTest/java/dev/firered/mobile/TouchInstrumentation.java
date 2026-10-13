package dev.firered.mobile;

import android.app.Activity;
import android.app.Instrumentation;
import android.content.Intent;
import android.os.Bundle;
import android.os.SystemClock;
import android.view.InputDevice;
import android.view.MotionEvent;
import android.view.ViewGroup;

/** Native-view regression harness. Run against an exported debug host with a game pack. */
public final class TouchInstrumentation extends Instrumentation {
    private MainActivity activity;
    private GamepadView pad;
    private android.view.View game;
    private float density;
    private final long downTime = SystemClock.uptimeMillis();

    @Override public void onCreate(Bundle arguments) { super.onCreate(arguments); start(); }
    @Override public void onStart() {
        Bundle result = new Bundle();
        try {
            Intent intent = new Intent(Intent.ACTION_MAIN);
            intent.setClassName(getTargetContext(), MainActivity.class.getName());
            intent.putExtra("mode", 1);
            intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_CLEAR_TASK);
            activity = (MainActivity) startActivitySync(intent);
            SystemClock.sleep(1500);
            final Throwable[] failure = new Throwable[1];
            runOnMainSync(() -> {
              try {
                ViewGroup content = activity.findViewById(android.R.id.content);
                ViewGroup root = (ViewGroup) content.getChildAt(0);
                game = root.getChildAt(0);
                pad = (GamepadView) root.getChildAt(1);
                density = activity.getResources().getDisplayMetrics().density;
                if (game.getHeight() != pad.getHeight()) throw new AssertionError("controls reserve game height");
                checkGestures();
              } catch (Throwable error) { failure[0] = error; }
            });
            if (failure[0] != null) throw failure[0];
            progress("pointer routing passed");
            checkPlayback();
            progress("playback and options passed");
            checkGamePicker();
            checkRotations();
            result.putString("stream", "PASS: full-window overlay, multi-pointer routing, focus cancellation, resize cancellation, settings pause/resume, persistent options, menu input, game switching, both landscape rotations\n");
            finish(Activity.RESULT_OK, result);
        } catch (Throwable error) {
            progress("pointer routing passed");
            checkPlayback();
            progress("playback and options passed");
            checkGamePicker();
            checkRotations();
            result.putString("stream", "FAIL: " + error + "\n");
            finish(Activity.RESULT_CANCELED, result);
        }
    }
    private void checkGestures() {
        float[] layout = NativeBridge.touchLayout();
        float px = layout[1] + layout[3] / 2, py = layout[2] + layout[4] / 2;
        float ax = layout[6] + layout[8] / 2, ay = layout[7] + layout[9] / 2;
        pad.releaseAll();
        send(MotionEvent.ACTION_DOWN, new int[]{11}, new float[]{px + 40, py});
        expect(16);
        send(MotionEvent.ACTION_POINTER_DOWN | (1 << MotionEvent.ACTION_POINTER_INDEX_SHIFT),
            new int[]{11, 29}, new float[]{px + 40, py, ax, ay}); expect(17);
        send(MotionEvent.ACTION_MOVE, new int[]{11, 29}, new float[]{px, py - 40, ax, ay}); expect(65);
        // Release first pointer; the remaining index changes, but its ID owns A.
        send(MotionEvent.ACTION_POINTER_UP, new int[]{11, 29}, new float[]{px, py - 40, ax, ay}); expect(1);
        send(MotionEvent.ACTION_MOVE, new int[]{29}, new float[]{ax, ay}); expect(1);
        send(MotionEvent.ACTION_UP, new int[]{29}, new float[]{ax, ay}); expect(0);
        send(MotionEvent.ACTION_DOWN, new int[]{7}, new float[]{px + 40, py}); expect(16);
        activity.onWindowFocusChanged(false); expect(0);
        activity.onWindowFocusChanged(true);
        send(MotionEvent.ACTION_MOVE, new int[]{7}, new float[]{px + 40, py}); expect(0);
        send(MotionEvent.ACTION_UP, new int[]{7}, new float[]{px + 40, py});
        send(MotionEvent.ACTION_DOWN, new int[]{8}, new float[]{px + 40, py}); expect(16);
        send(MotionEvent.ACTION_CANCEL, new int[]{8}, new float[]{px + 40, py}); expect(0);
        send(MotionEvent.ACTION_MOVE, new int[]{8}, new float[]{px + 40, py}); expect(0);
        int width = pad.getWidth(), height = pad.getHeight();
        send(MotionEvent.ACTION_DOWN, new int[]{9}, new float[]{px + 40, py}); expect(16);
        pad.layout(0, 0, width - 1, height); expect(0);
        send(MotionEvent.ACTION_MOVE, new int[]{9}, new float[]{px + 40, py}); expect(0);
        pad.layout(0, 0, width, height);
    }
    private void progress(String message) {
        Bundle report = new Bundle(); report.putString("stream", message + "\n"); sendStatus(0, report);
    }
    private Object field(Object object, String name) {
        try {
            java.lang.reflect.Field field = object.getClass().getDeclaredField(name);
            field.setAccessible(true);
            return field.get(object);
        } catch (Exception error) { throw new AssertionError(error); }
    }
    private int inputBits() { return (Integer) field(activity, "mask"); }
    private void main(Runnable action) {
        final Throwable[] error = new Throwable[1];
        runOnMainSync(() -> { try { action.run(); } catch (Throwable e) { error[0] = e; } });
        if (error[0] != null) throw new AssertionError(error[0]);
    }
    private void press(int id) {
        float[] layout = NativeBridge.touchLayout();
        for (int i = 0; i < layout.length; i += 5) {
            if ((int) layout[i] != id) continue;
            float x = layout[i+1] + layout[i+3]/2, y = layout[i+2] + layout[i+4]/2;
            send(MotionEvent.ACTION_DOWN, new int[]{50}, new float[]{x,y});
            send(MotionEvent.ACTION_UP, new int[]{50}, new float[]{x,y});
            return;
        }
        throw new AssertionError("control not found: " + id);
    }
    private void screenshot(String name) {
        android.graphics.Bitmap image = getUiAutomation().takeScreenshot();
        if (image == null) throw new AssertionError("screenshot unavailable");
        java.io.File directory = new java.io.File(getTargetContext().getExternalFilesDir(null), "controller-tests");
        directory.mkdirs();
        try (java.io.FileOutputStream file = new java.io.FileOutputStream(new java.io.File(directory, name + ".png"))) {
            image.compress(android.graphics.Bitmap.CompressFormat.PNG, 100, file);
        } catch (Exception error) { throw new AssertionError(error); }
        image.recycle();
    }
    private void checkPlayback() {
        SystemClock.sleep(500);
        final android.graphics.Bitmap[] frames = new android.graphics.Bitmap[2];
        main(() -> {
            if ((Long)field(activity, "engine") == 0) throw new AssertionError("engine not running");
            frames[0] = ((android.graphics.Bitmap)field(game, "bitmap")).copy(android.graphics.Bitmap.Config.ARGB_8888, false);
        });
        screenshot("johto-world");
        // Down/up in the same UI task: only native pending-press sampling can retain this tap.
        main(() -> press(3));
        SystemClock.sleep(400);
        main(() -> frames[1] = ((android.graphics.Bitmap)field(game, "bitmap")).copy(android.graphics.Bitmap.Config.ARGB_8888, false));
        if (frames[0].sameAs(frames[1])) throw new AssertionError("brief START tap did not change game frame");
        frames[0].recycle(); frames[1].recycle();
        screenshot("johto-menu");
        main(() -> press(1));
        SystemClock.sleep(300);
        main(() -> press(9));
        SystemClock.sleep(300);
        final int[] count = new int[1];
        main(() -> {
            if (!(Boolean)field(activity, "editing")) throw new AssertionError("settings not shown");
            android.widget.Switch swap = findSwitch(((android.app.AlertDialog)field(pad, "dialog")).getWindow().getDecorView());
            swap.performClick();
            if (getTargetContext().getSharedPreferences("dotzuki-touch-v1", 0).getBoolean("mirrored", false) != swap.isChecked())
                throw new AssertionError("layout option was not persisted");
            swap.performClick();
            expect(0); count[0] = (Integer)field(activity, "count");
        });
        screenshot("controller-settings");
        SystemClock.sleep(500);
        main(() -> {
            if ((Integer)field(activity, "count") != count[0]) throw new AssertionError("game advanced under settings");
            ((android.app.AlertDialog)field(pad, "dialog")).dismiss();
        });
        SystemClock.sleep(500);
        main(() -> {
            if ((Boolean)field(activity, "editing")) throw new AssertionError("settings still owns input");
            if ((Integer)field(activity, "count") == 0) throw new AssertionError("game did not resume");
            expect(0);
        });
        screenshot("controller-resumed");
    }
    private android.widget.Switch findSwitch(android.view.View view) {
        if (view instanceof android.widget.Switch) {
            String text = ((android.widget.Switch)view).getText().toString();
            if (text.equals("Swap sides") || text.equals("左右交换")) return (android.widget.Switch)view;
        }
        if (view instanceof ViewGroup) {
            ViewGroup group = (ViewGroup)view;
            for (int i = 0; i < group.getChildCount(); i++) {
                android.widget.Switch result = findSwitch(group.getChildAt(i));
                if (result != null) return result;
            }
        }
        return null;
    }
    private android.widget.Button findButton(android.view.View view, String title) {
        if (view instanceof android.widget.Button && ((android.widget.Button)view).getText().toString().equals(title))
            return (android.widget.Button)view;
        if (view instanceof ViewGroup) {
            ViewGroup group = (ViewGroup)view;
            for (int i = 0; i < group.getChildCount(); i++) {
                android.widget.Button result = findButton(group.getChildAt(i), title);
                if (result != null) return result;
            }
        }
        return null;
    }
    private void checkGamePicker() {
        for (String title : new String[]{"FireRed", "Johto"}) {
            main(() -> press(9));
            main(() -> {
                android.app.AlertDialog dialog = (android.app.AlertDialog)field(pad, "dialog");
                android.widget.Button button = findButton(dialog.getWindow().getDecorView(), title);
                if (button == null) throw new AssertionError("game picker missing " + title);
                button.performClick();
            });
            SystemClock.sleep(600);
            main(() -> {
                if ((Long)field(activity, "engine") == 0 || (Boolean)field(activity, "editing"))
                    throw new AssertionError("game picker failed to resume " + title);
                expect(0);
            });
            screenshot("picker-" + title.toLowerCase(java.util.Locale.ROOT));
        }
    }
    private void checkRotations() {
        int[] orientations = {android.content.pm.ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE,
            android.content.pm.ActivityInfo.SCREEN_ORIENTATION_REVERSE_LANDSCAPE};
        for (int orientation : orientations) {
            main(() -> activity.setRequestedOrientation(orientation));
            SystemClock.sleep(1800);
            main(() -> {
                if (pad.getWidth() <= pad.getHeight()) throw new AssertionError("landscape not applied");
                if (game.getWidth() != pad.getWidth() || game.getHeight() != pad.getHeight())
                    throw new AssertionError("overlay changed game viewport");
                expect(0); checkGestures();
            });
            screenshot("landscape-" + orientation);
        }
        main(() -> activity.setRequestedOrientation(android.content.pm.ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED));
    }
    private void expect(int expected) {
        if (inputBits() != expected) throw new AssertionError("expected " + expected + ", got " + inputBits());
    }
    private void send(int action, int[] ids, float[] positions) {
        MotionEvent.PointerProperties[] properties = new MotionEvent.PointerProperties[ids.length];
        MotionEvent.PointerCoords[] coordinates = new MotionEvent.PointerCoords[ids.length];
        for (int i = 0; i < ids.length; ++i) {
            properties[i] = new MotionEvent.PointerProperties(); properties[i].id = ids[i];
            properties[i].toolType = MotionEvent.TOOL_TYPE_FINGER;
            coordinates[i] = new MotionEvent.PointerCoords();
            coordinates[i].x = positions[i * 2] * density;
            coordinates[i].y = positions[i * 2 + 1] * density;
            coordinates[i].pressure = 1; coordinates[i].size = 1;
        }
        MotionEvent event = MotionEvent.obtain(downTime, SystemClock.uptimeMillis(), action, ids.length,
            properties, coordinates, 0, 0, 1, 1, 0, 0, InputDevice.SOURCE_TOUCHSCREEN, 0);
        pad.dispatchTouchEvent(event); event.recycle();
    }
}
