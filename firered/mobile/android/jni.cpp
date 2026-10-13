#include <jni.h>
#include <stdint.h>
#include "../controls/include/dotzuki_touch.hpp"
static dotzuki::touch::Controller touch;
#include "../shared/firered.h"
extern "C" JNIEXPORT jlong JNICALL Java_dev_firered_mobile_MainActivity_create(JNIEnv *env,jclass cls,jstring path,jint mode) {
    (void)cls;
    touch.reset();
    if (!path) return 0;
    const char *dir=env->GetStringUTFChars(path,0);
    if (!dir) return 0;
    void *engine=fr_create(dir,(uint32_t)mode);
    env->ReleaseStringUTFChars(path,dir);
    return (jlong)(intptr_t)engine;
}
extern "C" JNIEXPORT jint JNICALL Java_dev_firered_mobile_MainActivity_frame(JNIEnv *env,jclass cls,jlong handle,jint mask,jbyteArray out) {
    (void)cls;
    if (!out || env->GetArrayLength(out)!=FR_FRAME_BYTES) return -1;
    uint8_t pixels[FR_FRAME_BYTES];
    int result=fr_frame((void *)(intptr_t)handle,touch.sample(static_cast<uint8_t>(mask)),pixels,sizeof(pixels));
    if(result==0) env->SetByteArrayRegion(out,0,FR_FRAME_BYTES,(jbyte *)pixels);
    return result;
}
extern "C" JNIEXPORT void JNICALL Java_dev_firered_mobile_MainActivity_destroy(JNIEnv *env,jclass cls,jlong handle) {
    (void)env;(void)cls;touch.reset();fr_destroy((void *)(intptr_t)handle);
}

extern "C" JNIEXPORT void JNICALL
Java_dev_firered_mobile_NativeBridge_touchConfigure(
    JNIEnv *, jclass, jfloat x, jfloat y, jfloat w, jfloat h,
    jfloat scale, jfloat inset, jfloat lift, jboolean mirrored, jboolean floating, jfloat viewport_height) {
    dotzuki::touch::Options options;
    options.scale = scale; options.inset = inset; options.lift = lift;
    options.mirrored = mirrored; options.floating = floating;
    touch.layout({x, y, w, h}, options, viewport_height);
}

extern "C" JNIEXPORT jfloatArray JNICALL
Java_dev_firered_mobile_NativeBridge_touchLayout(JNIEnv *env, jclass) {
    float data[30];
    size_t i = 0;
    for (const auto &control : touch.controls) {
        data[i++] = static_cast<float>(control.id);
        data[i++] = control.bounds.x; data[i++] = control.bounds.y;
        data[i++] = control.bounds.w; data[i++] = control.bounds.h;
    }
    auto result = env->NewFloatArray(30);
    if (result) env->SetFloatArrayRegion(result, 0, 30, data);
    return result;
}

extern "C" JNIEXPORT jint JNICALL
Java_dev_firered_mobile_NativeBridge_touchEvent(
    JNIEnv *, jclass, jint kind, jint id, jfloat x, jfloat y) {
    const bool settings = touch.event(kind, id, x, y);
    return touch.bits() | (settings ? 256 : 0);
}

