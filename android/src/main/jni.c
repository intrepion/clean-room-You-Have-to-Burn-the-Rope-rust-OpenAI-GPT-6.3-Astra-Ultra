#include <jni.h>
#include "bellwake.h"

#define RUN(method) Java_dev_intrepion_bellwake_Run_ ## method

JNIEXPORT jint JNICALL RUN(frameWidth)(JNIEnv *env, jobject self) {
    return BELLWAKE_WIDTH;
}

JNIEXPORT jint JNICALL RUN(frameHeight)(JNIEnv *env, jobject self) {
    return BELLWAKE_HEIGHT;
}

JNIEXPORT jlong JNICALL RUN(create)(JNIEnv *env, jobject self) {
    return (jlong)(intptr_t)bellwake_create();
}

JNIEXPORT void JNICALL RUN(destroy)(JNIEnv *env, jobject self, jlong handle) {
    bellwake_destroy((Bellwake *)(intptr_t)handle);
}

JNIEXPORT void JNICALL RUN(buttons)(JNIEnv *env, jobject self, jlong handle, jint held) {
    bellwake_buttons((Bellwake *)(intptr_t)handle, (uint8_t)held);
}

JNIEXPORT void JNICALL RUN(suspendInput)(JNIEnv *env, jobject self, jlong handle) {
    bellwake_pause((Bellwake *)(intptr_t)handle);
}

JNIEXPORT jlong JNICALL RUN(advance)(JNIEnv *env, jobject self, jlong handle, jlong now_us) {
    Bellwake *session = (Bellwake *)(intptr_t)handle;
    bellwake_step(session, now_us);
    return bellwake_ticks(session);
}

#ifdef __ANDROID__
#include <android/bitmap.h>
#include <string.h>

JNIEXPORT jboolean JNICALL RUN(copyFrame)(JNIEnv *env, jobject self, jlong handle, jobject output) {
    AndroidBitmapInfo info;
    const size_t width = BELLWAKE_WIDTH * 4;
    if (AndroidBitmap_getInfo(env, output, &info) != ANDROID_BITMAP_RESULT_SUCCESS ||
        info.format != ANDROID_BITMAP_FORMAT_RGBA_8888 ||
        info.width != BELLWAKE_WIDTH || info.height != BELLWAKE_HEIGHT ||
        info.stride < width) {
        return JNI_FALSE;
    }

    const uint8_t *frame = bellwake_pixels((Bellwake *)(intptr_t)handle);
    void *data;
    if (AndroidBitmap_lockPixels(env, output, &data) != ANDROID_BITMAP_RESULT_SUCCESS) {
        return JNI_FALSE;
    }
    for (size_t y = 0; y < info.height; ++y) {
        memcpy((uint8_t *)data + y * info.stride, frame + y * width, width);
    }
    return AndroidBitmap_unlockPixels(env, output) == ANDROID_BITMAP_RESULT_SUCCESS;
}
#endif
