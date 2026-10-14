#include <jni.h>
#include <stdint.h>
#include "../shared/firered.h"
JNIEXPORT jlong JNICALL Java_dev_firered_mobile_MainActivity_create(JNIEnv *env,jclass cls,jstring path,jint mode) {
    (void)cls;
    if (!path) return 0;
    const char *dir=(*env)->GetStringUTFChars(env,path,0);
    if (!dir) return 0;
    void *engine=fr_create(dir,(uint32_t)mode);
    (*env)->ReleaseStringUTFChars(env,path,dir);
    return (jlong)(intptr_t)engine;
}
JNIEXPORT jint JNICALL Java_dev_firered_mobile_MainActivity_frame(JNIEnv *env,jclass cls,jlong handle,jint mask,jbyteArray out) {
    (void)cls;
    if (!out || (*env)->GetArrayLength(env,out)!=FR_FRAME_BYTES) return -1;
    uint8_t pixels[FR_FRAME_BYTES];
    int result=fr_frame((void *)(intptr_t)handle,(uint8_t)mask,pixels,sizeof(pixels));
    if(result==0) (*env)->SetByteArrayRegion(env,out,0,FR_FRAME_BYTES,(jbyte *)pixels);
    return result;
}
JNIEXPORT void JNICALL Java_dev_firered_mobile_MainActivity_destroy(JNIEnv *env,jclass cls,jlong handle) {
    (void)env;(void)cls;fr_destroy((void *)(intptr_t)handle);
}

JNIEXPORT jint JNICALL Java_dev_firered_mobile_MainActivity_pointer(JNIEnv *env,jclass cls,jlong handle,jint phase,jlong id,jfloat x,jfloat y) {
    (void)env;(void)cls;
    return fr_pointer((void *)(intptr_t)handle,(uint32_t)phase,(uint64_t)id,x,y);
}
