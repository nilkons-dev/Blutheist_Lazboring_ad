//! Android implementation: NDK sensors for steps, a tiny Java bridge for GPS and
//! JNI calls for vibration, notifications, clipboard, share and permissions.
//!
//! NOTE: this file only compiles for `target_os = "android"` (built in CI).

use super::{AccelSink, GpsSink, Platform};
use jni::{
    objects::{GlobalRef, JClass, JObject, JString, JValue},
    sys::{jdouble, jlong},
    JNIEnv, JavaVM, NativeMethod,
};
use slint::android::android_activity::AndroidApp;
use std::{
    ffi::{c_void, CString},
    path::PathBuf,
    ptr,
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex, OnceLock,
    },
    thread::JoinHandle,
};

static APP: OnceLock<AndroidApp> = OnceLock::new();
static ACCEL_STOP: AtomicBool = AtomicBool::new(true);
static ACCEL_THREAD: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);
static GPS_SINK: Mutex<Option<GpsSink>> = Mutex::new(None);
static GPS_OBJ: Mutex<Option<GlobalRef>> = Mutex::new(None);
static GPS_READY: AtomicBool = AtomicBool::new(false);
static DEX: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/classes.dex"));

const PACKAGE: &str = "dev.nilkons.lazboring";

pub fn init(app: AndroidApp) {
    let _ = APP.set(app);
}

/// Run `f` with a JNI environment attached to this thread and the activity object.
fn with_env<R>(f: impl FnOnce(&mut JNIEnv, &JObject) -> jni::errors::Result<R>) -> Option<R> {
    let app = APP.get()?;
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM) }.ok()?;
    let mut env = vm.attach_current_thread().ok()?;
    let activity = unsafe { JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject) };
    let result = f(&mut env, &activity);
    if env.exception_check().unwrap_or(false) {
        let _ = env.exception_clear();
    }
    result.ok()
}

fn system_service<'a>(env: &mut JNIEnv<'a>, activity: &JObject, name: &str) -> jni::errors::Result<JObject<'a>> {
    let n = env.new_string(name)?;
    env.call_method(activity, "getSystemService", "(Ljava/lang/String;)Ljava/lang/Object;", &[JValue::Object(&n)])?
        .l()
}

fn sdk_int(env: &mut JNIEnv) -> i32 {
    env.get_static_field("android/os/Build$VERSION", "SDK_INT", "I").and_then(|v| v.i()).unwrap_or(0)
}

fn request_permission(permission: &str) {
    with_env(|env, activity| {
        let arr = env.new_object_array(1, "java/lang/String", JObject::null())?;
        let p = env.new_string(permission)?;
        env.set_object_array_element(&arr, 0, p)?;
        env.call_method(activity, "requestPermissions", "([Ljava/lang/String;I)V", &[JValue::Object(&arr), JValue::Int(77)])?;
        Ok(())
    });
}

fn has_permission(permission: &str) -> bool {
    with_env(|env, activity| {
        let p = env.new_string(permission)?;
        env.call_method(activity, "checkSelfPermission", "(Ljava/lang/String;)I", &[JValue::Object(&p)])?.i()
    })
    .map(|r| r == 0)
    .unwrap_or(false)
}

/// `Context.getFilesDir()` — the app-private files folder.
fn files_dir_via_jni() -> Option<PathBuf> {
    with_env(|env, activity| {
        let file = env.call_method(activity, "getFilesDir", "()Ljava/io/File;", &[])?.l()?;
        let path = env.call_method(&file, "getAbsolutePath", "()Ljava/lang/String;", &[])?.l()?;
        let path: String = env.get_string(&JString::from(path))?.into();
        Ok(PathBuf::from(path))
    })
}

fn is_writable(dir: &std::path::Path) -> bool {
    if std::fs::create_dir_all(dir).is_err() {
        return false;
    }
    let probe = dir.join(".write-test");
    let ok = std::fs::write(&probe, b"1").is_ok();
    let _ = std::fs::remove_file(probe);
    ok
}

pub struct AndroidPlatform;

impl Platform for AndroidPlatform {
    fn data_dir(&self) -> PathBuf {
        // The save file must live in a folder this app can really write to, otherwise nothing
        // is remembered between launches. Try the usual sources and keep the first writable one.
        let mut candidates: Vec<PathBuf> = Vec::new();
        candidates.extend(APP.get().and_then(|a| a.internal_data_path()));
        candidates.extend(files_dir_via_jni());
        candidates.push(PathBuf::from(format!("/data/data/{PACKAGE}/files")));
        for dir in &candidates {
            // `no_backup` sits beside `files`; Android never uploads it to cloud backup.
            let private = dir.with_file_name("no_backup");
            if std::fs::create_dir_all(&private).is_ok() && is_writable(&private) {
                return private;
            }
            if is_writable(dir) {
                return dir.clone();
            }
        }
        candidates.into_iter().next().unwrap_or_else(|| PathBuf::from("/data/local/tmp"))
    }

    fn vibrate(&self, ms: u32) {
        with_env(|env, activity| {
            let svc = system_service(env, activity, "vibrator")?;
            if !svc.is_null() {
                env.call_method(&svc, "vibrate", "(J)V", &[JValue::Long(ms as jlong)])?;
            }
            Ok(())
        });
    }

    fn start_accel(&self, sink: AccelSink) -> Result<(), String> {
        self.stop_accel();
        ACCEL_STOP.store(false, Ordering::SeqCst);
        let handle = std::thread::spawn(move || accel_loop(sink));
        *ACCEL_THREAD.lock().unwrap() = Some(handle);
        Ok(())
    }

    fn stop_accel(&self) {
        ACCEL_STOP.store(true, Ordering::SeqCst);
        if let Some(h) = ACCEL_THREAD.lock().unwrap().take() {
            let _ = h.join();
        }
    }

    fn start_gps(&self, sink: GpsSink) -> Result<(), String> {
        const FINE: &str = "android.permission.ACCESS_FINE_LOCATION";
        if !has_permission(FINE) {
            request_permission(FINE);
            return Err("Allow location, then tap Start bike ride again".into());
        }
        if DEX.is_empty() {
            return Err("GPS bridge was not built into this APK".into());
        }
        *GPS_SINK.lock().unwrap() = Some(sink);
        let ok = with_env(|env, activity| {
            if !GPS_READY.load(Ordering::SeqCst) {
                load_gps_class(env, activity)?;
            }
            let obj = GPS_OBJ.lock().unwrap().clone();
            if let Some(obj) = obj {
                env.call_method(obj.as_obj(), "start", "(Landroid/content/Context;)V", &[JValue::Object(activity)])?;
            }
            Ok(())
        });
        if ok.is_some() && GPS_READY.load(Ordering::SeqCst) { Ok(()) } else { Err("Could not start GPS".into()) }
    }

    fn stop_gps(&self) {
        let obj = GPS_OBJ.lock().unwrap().clone();
        if let Some(obj) = obj {
            with_env(|env, _| {
                env.call_method(obj.as_obj(), "stop", "()V", &[])?;
                Ok(())
            });
        }
        *GPS_SINK.lock().unwrap() = None;
    }

    fn request_notification_permission(&self) {
        let needs = with_env(|env, _| Ok(sdk_int(env) >= 33)).unwrap_or(false);
        if needs && !has_permission("android.permission.POST_NOTIFICATIONS") {
            request_permission("android.permission.POST_NOTIFICATIONS");
        }
    }

    fn notify(&self, title: &str, body: &str) {
        with_env(|env, activity| {
            let nm = system_service(env, activity, "notification")?;
            if nm.is_null() {
                return Ok(());
            }
            let id = env.new_string("reminders")?;
            let name = env.new_string("Reminders")?;
            let channel = env.new_object(
                "android/app/NotificationChannel",
                "(Ljava/lang/String;Ljava/lang/CharSequence;I)V",
                &[JValue::Object(&id), JValue::Object(&name), JValue::Int(3)],
            )?;
            env.call_method(&nm, "createNotificationChannel", "(Landroid/app/NotificationChannel;)V", &[JValue::Object(&channel)])?;
            let builder = env.new_object(
                "android/app/Notification$Builder",
                "(Landroid/content/Context;Ljava/lang/String;)V",
                &[JValue::Object(activity), JValue::Object(&id)],
            )?;
            let icon = env.get_static_field("android/R$drawable", "ic_dialog_info", "I")?.i()?;
            let t = env.new_string(title)?;
            let b = env.new_string(body)?;
            env.call_method(&builder, "setContentTitle", "(Ljava/lang/CharSequence;)Landroid/app/Notification$Builder;", &[JValue::Object(&t)])?;
            env.call_method(&builder, "setContentText", "(Ljava/lang/CharSequence;)Landroid/app/Notification$Builder;", &[JValue::Object(&b)])?;
            env.call_method(&builder, "setSmallIcon", "(I)Landroid/app/Notification$Builder;", &[JValue::Int(icon)])?;
            env.call_method(&builder, "setAutoCancel", "(Z)Landroid/app/Notification$Builder;", &[JValue::Bool(1)])?;
            let n = env.call_method(&builder, "build", "()Landroid/app/Notification;", &[])?.l()?;
            env.call_method(&nm, "notify", "(ILandroid/app/Notification;)V", &[JValue::Int(1001), JValue::Object(&n)])?;
            Ok(())
        });
    }

    fn copy_text(&self, text: &str) -> bool {
        with_env(|env, activity| {
            let cm = system_service(env, activity, "clipboard")?;
            let label = env.new_string("Lazboring")?;
            let t = env.new_string(text)?;
            let clip = env
                .call_static_method(
                    "android/content/ClipData",
                    "newPlainText",
                    "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Landroid/content/ClipData;",
                    &[JValue::Object(&label), JValue::Object(&t)],
                )?
                .l()?;
            env.call_method(&cm, "setPrimaryClip", "(Landroid/content/ClipData;)V", &[JValue::Object(&clip)])?;
            Ok(())
        })
        .is_some()
    }

    fn share_text(&self, text: &str) -> bool {
        with_env(|env, activity| {
            let action = env.new_string("android.intent.action.SEND")?;
            let intent = env.new_object("android/content/Intent", "(Ljava/lang/String;)V", &[JValue::Object(&action)])?;
            let mime = env.new_string("text/plain")?;
            env.call_method(&intent, "setType", "(Ljava/lang/String;)Landroid/content/Intent;", &[JValue::Object(&mime)])?;
            let key = env.new_string("android.intent.extra.TEXT")?;
            let val = env.new_string(text)?;
            env.call_method(&intent, "putExtra", "(Ljava/lang/String;Ljava/lang/String;)Landroid/content/Intent;", &[JValue::Object(&key), JValue::Object(&val)])?;
            let title = env.new_string("Share progress")?;
            let chooser = env
                .call_static_method(
                    "android/content/Intent",
                    "createChooser",
                    "(Landroid/content/Intent;Ljava/lang/CharSequence;)Landroid/content/Intent;",
                    &[JValue::Object(&intent), JValue::Object(&title)],
                )?
                .l()?;
            env.call_method(activity, "startActivity", "(Landroid/content/Intent;)V", &[JValue::Object(&chooser)])?;
            Ok(())
        })
        .is_some()
    }
}

// ---------------------------------------------------------------- GPS bridge

fn load_gps_class(env: &mut JNIEnv, activity: &JObject) -> jni::errors::Result<()> {
    // Load the embedded dex with InMemoryDexClassLoader (API 26+).
    let buf = unsafe { env.new_direct_byte_buffer(DEX.as_ptr() as *mut u8, DEX.len())? };
    let parent = env.call_method(activity, "getClassLoader", "()Ljava/lang/ClassLoader;", &[])?.l()?;
    let loader = env.new_object(
        "dalvik/system/InMemoryDexClassLoader",
        "(Ljava/nio/ByteBuffer;Ljava/lang/ClassLoader;)V",
        &[JValue::Object(&buf), JValue::Object(&parent)],
    )?;
    let name = env.new_string("dev.nilkons.lazboring.GpsBridge")?;
    let class_obj = env
        .call_method(&loader, "loadClass", "(Ljava/lang/String;)Ljava/lang/Class;", &[JValue::Object(&name)])?
        .l()?;
    let class = JClass::from(class_obj);
    env.register_native_methods(
        &class,
        &[NativeMethod {
            name: "onFix".into(),
            sig: "(DDDJ)V".into(),
            fn_ptr: on_fix as *mut c_void,
        }],
    )?;
    let obj = env.new_object(&class, "()V", &[])?;
    *GPS_OBJ.lock().unwrap() = Some(env.new_global_ref(obj)?);
    GPS_READY.store(true, Ordering::SeqCst);
    Ok(())
}

extern "system" fn on_fix(_env: JNIEnv, _class: JClass, lat: jdouble, lon: jdouble, acc: jdouble, t: jlong) {
    if let Some(sink) = GPS_SINK.lock().unwrap().as_ref() {
        sink(lat, lon, acc, t);
    }
}

// ------------------------------------------------------------ accelerometer

fn accel_loop(sink: AccelSink) {
    use ndk_sys::*;
    unsafe {
        let looper = ALooper_prepare(ALOOPER_PREPARE_ALLOW_NON_CALLBACKS as i32);
        let pkg = CString::new(PACKAGE).unwrap();
        let mgr = ASensorManager_getInstanceForPackage(pkg.as_ptr());
        if mgr.is_null() {
            return;
        }
        let sensor = ASensorManager_getDefaultSensor(mgr, ASENSOR_TYPE_ACCELEROMETER as i32);
        if sensor.is_null() {
            return;
        }
        const IDENT: i32 = 7;
        let queue = ASensorManager_createEventQueue(mgr, looper, IDENT, None, ptr::null_mut());
        if queue.is_null() {
            return;
        }
        ASensorEventQueue_enableSensor(queue, sensor);
        ASensorEventQueue_setEventRate(queue, sensor, 20_000); // 50 Hz
        let mut events: [ASensorEvent; 16] = std::mem::zeroed();
        while !ACCEL_STOP.load(Ordering::SeqCst) {
            let id = ALooper_pollOnce(100, ptr::null_mut(), ptr::null_mut(), ptr::null_mut());
            if id != IDENT {
                continue;
            }
            loop {
                let n = ASensorEventQueue_getEvents(queue, events.as_mut_ptr(), events.len());
                if n <= 0 {
                    break;
                }
                for ev in &events[..n as usize] {
                    let d = ev.__bindgen_anon_1.__bindgen_anon_1.data;
                    sink(ev.timestamp / 1_000_000, d[0] as f64, d[1] as f64, d[2] as f64);
                }
            }
        }
        ASensorEventQueue_disableSensor(queue, sensor);
        ASensorManager_destroyEventQueue(mgr, queue);
    }
}
