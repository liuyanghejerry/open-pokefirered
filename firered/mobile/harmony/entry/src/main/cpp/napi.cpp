#include "napi/native_api.h"
#include "firered.h"
#include <vector>
#include "dotzuki_touch.hpp"
static dotzuki::touch::Controller touch;
static void *engine = nullptr;
static napi_value fail(napi_env env,const char *message) {
    napi_throw_error(env,nullptr,message); return nullptr;
}
static napi_value initialize(napi_env env,napi_callback_info info) {
    size_t argc=2; napi_value argv[2];
    if(napi_get_cb_info(env,info,&argc,argv,nullptr,nullptr)!=napi_ok || argc!=2) return fail(env,"initialize requires directory and mode");
    size_t length=0; uint32_t mode=0;
    if(napi_get_value_string_utf8(env,argv[0],nullptr,0,&length)!=napi_ok || length>4096 ||
       napi_get_value_uint32(env,argv[1],&mode)!=napi_ok) return fail(env,"invalid initialization arguments");
    std::vector<char> path(length+1);
    if(napi_get_value_string_utf8(env,argv[0],path.data(),path.size(),&length)!=napi_ok) return fail(env,"invalid path");
    touch.reset(); fr_destroy(engine); engine=nullptr; engine=fr_create(path.data(),mode);
    if(!engine) return fail(env,"Rust initialization failed");
    napi_value result; napi_get_undefined(env,&result); return result;
}
static napi_value frame(napi_env env,napi_callback_info info) {
    size_t argc=1; napi_value argv[1],result; uint32_t mask=0; void *pixels=nullptr;
    if(napi_get_cb_info(env,info,&argc,argv,nullptr,nullptr)!=napi_ok || argc!=1 ||
       napi_get_value_uint32(env,argv[0],&mask)!=napi_ok) return fail(env,"frame requires mask");
    if(napi_create_arraybuffer(env,FR_FRAME_BYTES,&pixels,&result)!=napi_ok) return fail(env,"frame allocation failed");
    if(fr_frame(engine,touch.sample(touch.bits()) | static_cast<uint8_t>(mask),static_cast<uint8_t *>(pixels),FR_FRAME_BYTES)!=0) return fail(env,"Rust frame failed");
    return result;
}
static napi_value pointer(napi_env env,napi_callback_info info) {
    size_t argc=4; napi_value argv[4],result; uint32_t phase=0,id=0; double x=0,y=0;
    if(napi_get_cb_info(env,info,&argc,argv,nullptr,nullptr)!=napi_ok || argc!=4 ||
        napi_get_value_uint32(env,argv[0],&phase)!=napi_ok || napi_get_value_uint32(env,argv[1],&id)!=napi_ok ||
        napi_get_value_double(env,argv[2],&x)!=napi_ok || napi_get_value_double(env,argv[3],&y)!=napi_ok)
        return fail(env,"pointer requires phase, id, x, y");
    if(fr_pointer(engine,phase,id,static_cast<float>(x),static_cast<float>(y))!=0) return fail(env,"Rust pointer failed");
    napi_get_undefined(env,&result);return result;
}
static napi_value closeEngine(napi_env env,napi_callback_info) {
    touch.reset(); fr_destroy(engine); engine=nullptr; napi_value result; napi_get_undefined(env,&result); return result;
}
static void cleanup(void *) { touch.reset(); fr_destroy(engine); engine=nullptr; }
// All controller calls run on the ArkUI thread, including frame sampling.
static napi_value touchConfigure(napi_env env, napi_callback_info info) {
    size_t argc = 1; napi_value argv[1]; uint32_t length = 0;
    if (napi_get_cb_info(env, info, &argc, argv, nullptr, nullptr) != napi_ok || argc != 1 ||
        napi_get_array_length(env, argv[0], &length) != napi_ok || length != 10)
        return fail(env, "touchConfigure requires ten layout values");
    double v[10];
    for (uint32_t i = 0; i < 10; ++i) {
        napi_value item;
        if (napi_get_element(env, argv[0], i, &item) != napi_ok ||
            napi_get_value_double(env, item, &v[i]) != napi_ok || !std::isfinite(v[i]))
            return fail(env, "invalid touch layout value");
    }
    dotzuki::touch::Options options;
    options.scale = v[4]; options.inset = v[5]; options.lift = v[6];
    options.mirrored = v[7] != 0; options.floating = v[8] != 0;
    touch.layout({float(v[0]), float(v[1]), float(v[2]), float(v[3])}, options, v[9]);
    napi_value result; napi_get_undefined(env, &result); return result;
}
static napi_value touchEvent(napi_env env, napi_callback_info info) {
    size_t argc = 4; napi_value argv[4]; int32_t kind, id; double x, y;
    if (napi_get_cb_info(env, info, &argc, argv, nullptr, nullptr) != napi_ok || argc != 4 ||
        napi_get_value_int32(env, argv[0], &kind) != napi_ok ||
        napi_get_value_int32(env, argv[1], &id) != napi_ok ||
        napi_get_value_double(env, argv[2], &x) != napi_ok ||
        napi_get_value_double(env, argv[3], &y) != napi_ok)
        return fail(env, "invalid touch event");
    bool settings = touch.event(kind, id, x, y);
    napi_value result; napi_create_int32(env, touch.bits() | (settings ? 256 : 0), &result); return result;
}
static napi_value touchLayout(napi_env env, napi_callback_info) {
    napi_value result; napi_create_array_with_length(env, 30, &result); uint32_t i = 0;
    for (const auto &control : touch.controls) {
        for (float value : {float(control.id), control.bounds.x, control.bounds.y, control.bounds.w, control.bounds.h}) {
            napi_value item; napi_create_double(env, value, &item); napi_set_element(env, result, i++, item);
        }
    }
    return result;
}
static napi_value init(napi_env env,napi_value exports) {
    napi_property_descriptor props[] = {
        {"initialize",nullptr,initialize,nullptr,nullptr,nullptr,napi_default,nullptr},
        {"frame",nullptr,frame,nullptr,nullptr,nullptr,napi_default,nullptr},
        {"pointer",nullptr,pointer,nullptr,nullptr,nullptr,napi_default,nullptr},
        {"close",nullptr,closeEngine,nullptr,nullptr,nullptr,napi_default,nullptr},
        {"touchConfigure",nullptr,touchConfigure,nullptr,nullptr,nullptr,napi_default,nullptr},
        {"touchEvent",nullptr,touchEvent,nullptr,nullptr,nullptr,napi_default,nullptr},
        {"touchLayout",nullptr,touchLayout,nullptr,nullptr,nullptr,napi_default,nullptr}
    };
    napi_define_properties(env,exports,sizeof(props)/sizeof(props[0]),props); napi_add_env_cleanup_hook(env,cleanup,nullptr); return exports;
}
static napi_module module = {1,0,nullptr,init,"firered",nullptr,{0}};
extern "C" __attribute__((constructor)) void registerModule() { napi_module_register(&module); }
