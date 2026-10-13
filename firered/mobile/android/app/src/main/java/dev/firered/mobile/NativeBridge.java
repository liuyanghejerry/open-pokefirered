package dev.firered.mobile;

/** JNI adapter for the upstream dotzuki controller. UI thread only. */
public final class NativeBridge {
    static { System.loadLibrary("firered_jni"); }
    private NativeBridge() {}
    public static native void touchConfigure(float x, float y, float w, float h,
        float scale, float inset, float lift, boolean mirrored, boolean floating, float viewportHeight);
    public static native float[] touchLayout();
    public static native int touchEvent(int kind, int id, float x, float y);
}
