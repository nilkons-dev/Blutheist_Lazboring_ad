//! Android implementation: NDK sensors for steps, a tiny Java bridge for GPS and
//! JNI calls for vibration, notifications, clipboard, share and permissions.
//!
//! NOTE: this file only compiles for `target_os = "android"` (built in CI).

use super::{ControlSink, SensorSink, GpsSink, Platform};
use jni::{
    objects::{GlobalRef, JClass, JObject, JString, JValue},
    sys::{jdouble, jfloat, jint, jlong},
    JNIEnv, JavaVM, NativeMethod,
};
use slint::android::android_activity::AndroidApp;
use std::{
    ffi::c_void,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex, OnceLock,
    },
};

static APP: OnceLock<AndroidApp> = OnceLock::new();
static STEP_SINK: Mutex<Option<SensorSink>> = Mutex::new(None);
static STEP_OBJ: Mutex<Option<GlobalRef>> = Mutex::new(None);
static CONTROL: Mutex<Option<ControlSink>> = Mutex::new(None);
static ASKED_ACTIVITY: AtomicBool = AtomicBool::new(false);
static GPS_SINK: Mutex<Option<GpsSink>> = Mutex::new(None);
static GPS_OBJ: Mutex<Option<GlobalRef>> = Mutex::new(None);
static GPS_READY: AtomicBool = AtomicBool::new(false);
static DEX: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/classes.dex"));

const PACKAGE: &str = "dev.nilkons.lazboring";

pub fn init(app: AndroidApp) {
    let _ = APP.set(app);
}

/// Run `f` with a JNI environment attached to this thread and the activity object.
/// Asks RestartActivity, in another process, to end this one and open the app again. Uses the
/// new activity directly: the one stored at the first launch no longer exists.
pub fn restart(app: &AndroidApp) -> bool {
    let Ok(vm) = (unsafe { JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM) }) else { return false };
    let Ok(mut env) = vm.attach_current_thread() else { return false };
    let activity = unsafe { JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject) };
    let done = (|| -> jni::errors::Result<()> {
        let intent = env.new_object("android/content/Intent", "()V", &[])?;
        let class = env.new_string("dev.nilkons.lazboring.RestartActivity")?;
        env.call_method(&intent, "setClassName", "(Landroid/content/Context;Ljava/lang/String;)Landroid/content/Intent;",
            &[JValue::Object(&activity), JValue::Object(&class)])?;
        let key = env.new_string("pid")?;
        env.call_method(&intent, "putExtra", "(Ljava/lang/String;I)Landroid/content/Intent;",
            &[JValue::Object(&key), JValue::Int(std::process::id() as i32)])?;
        env.call_method(&activity, "startActivity", "(Landroid/content/Intent;)V", &[JValue::Object(&intent)])?;
        Ok(())
    })()
    .is_ok();
    done
}

fn with_env<R>(f: impl FnOnce(&mut JNIEnv, &JObject) -> jni::errors::Result<R>) -> Option<R> {
    let app = APP.get()?;
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM) }.ok()?;
    let mut env = vm.attach_current_thread().ok()?;
    let activity = unsafe { JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject) };
    let result = env.with_local_frame(64, |env| f(env, &activity));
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

fn request_permissions(permissions: &[&str]) {
    with_env(|env, activity| {
        let arr = env.new_object_array(permissions.len() as jint, "java/lang/String", JObject::null())?;
        for (i, permission) in permissions.iter().enumerate() {
            let p = env.new_string(permission)?;
            env.set_object_array_element(&arr, i as jint, p)?;
        }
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

    fn start_steps(&self, sink: SensorSink) -> Result<u32, String> {
        const ACTIVITY: &str = "android.permission.ACTIVITY_RECOGNITION";
        let hardware = self.activity_allowed();
        // Ask once; if refused, the next tap counts with the accelerometer.
        // One prompt for everything counting needs: activity, location, notifications.
        if (!hardware || !self.has_location()) && !ASKED_ACTIVITY.swap(true, Ordering::SeqCst) {
            let mut wanted = vec![ACTIVITY, "android.permission.ACCESS_FINE_LOCATION", "android.permission.ACCESS_COARSE_LOCATION"];
            if with_env(|env, _| Ok(sdk_int(env) >= 33)).unwrap_or(false) {
                wanted.push("android.permission.POST_NOTIFICATIONS");
            }
            request_permissions(&wanted);
            if !hardware {
                return Err("Allow the permissions; counting starts by itself".into());
            }
        }
        *STEP_SINK.lock().unwrap() = Some(sink);
        let mask = with_env(|env, activity| {
            let o = step_bridge(env, activity)?;
            env.call_method(o.as_obj(), "start", "(Landroid/content/Context;Z)I", &[JValue::Object(activity), JValue::Bool(hardware as u8)])?.i()
        })
        .unwrap_or(0);
        if mask == 0 { Err("No step sensor is available".into()) } else { Ok(mask as u32) }
    }

    fn stop_steps(&self) {
        let obj = STEP_OBJ.lock().unwrap().clone();
        if let Some(obj) = obj {
            with_env(|env, _| env.call_method(obj.as_obj(), "stop", "()V", &[]).map(|_| ()));
        }
        *STEP_SINK.lock().unwrap() = None;
    }

    fn activity_allowed(&self) -> bool {
        let needed = with_env(|env, _| Ok(sdk_int(env) >= 29)).unwrap_or(false);
        let has_hardware = with_env(|env, activity| {
            let o = step_bridge(env, activity)?;
            env.call_method(o.as_obj(), "hasStepHardware", "(Landroid/content/Context;)Z", &[JValue::Object(activity)])?.z()
        })
        .unwrap_or(true);
        // Without hardware step sensors the permission would unlock nothing.
        !needed || !has_hardware || has_permission("android.permission.ACTIVITY_RECOGNITION")
    }

    fn device_report(&self) -> String {
        with_env(|env, activity| {
            let o = step_bridge(env, activity)?;
            let s = env.call_method(o.as_obj(), "report", "(Landroid/content/Context;)Ljava/lang/String;", &[JValue::Object(activity)])?.l()?;
            let s: String = env.get_string(&JString::from(s))?.into();
            Ok(s)
        })
        .unwrap_or_else(|| "Sensor bridge failed to load\n".into())
    }

    fn save_report(&self, text: &str) -> bool {
        with_env(|env, activity| {
            let o = step_bridge(env, activity)?;
            let t = env.new_string(text)?;
            env.call_method(o.as_obj(), "save", "(Landroid/content/Context;Ljava/lang/String;)Z", &[JValue::Object(activity), JValue::Object(&t)])?.z()
        })
        .unwrap_or(false)
    }

    fn has_location(&self) -> bool {
        has_permission("android.permission.ACCESS_FINE_LOCATION")
    }

    fn keep_alive(&self, on: bool) {
        with_env(|env, activity| {
            // Android 14 rejects a "health" service without this permission.
            if on && sdk_int(env) >= 29 && !has_permission("android.permission.ACTIVITY_RECOGNITION") {
                return Ok(());
            }
            let intent = env.new_object("android/content/Intent", "()V", &[])?;
            let class = env.new_string(format!("{PACKAGE}.TrackingService"))?;
            env.call_method(&intent, "setClassName", "(Landroid/content/Context;Ljava/lang/String;)Landroid/content/Intent;", &[JValue::Object(activity), JValue::Object(&class)])?;
            // Not startForegroundService: that one crashes the app if the service is
            // refused or stopped before startForeground(). We only start while visible.
            let (method, sig) = if on {
                ("startService", "(Landroid/content/Intent;)Landroid/content/ComponentName;")
            } else {
                ("stopService", "(Landroid/content/Intent;)Z")
            };
            env.call_method(activity, method, sig, &[JValue::Object(&intent)])?;
            Ok(())
        });
    }

    fn set_control(&self, sink: ControlSink) {
        *CONTROL.lock().unwrap() = Some(sink);
        // The service is part of the APK, so the activity's own loader finds it.
        with_env(|env, activity| {
            let loader = env.call_method(activity, "getClassLoader", "()Ljava/lang/ClassLoader;", &[])?.l()?;
            let name = env.new_string(format!("{PACKAGE}.TrackingService"))?;
            let class = env.call_method(&loader, "loadClass", "(Ljava/lang/String;)Ljava/lang/Class;", &[JValue::Object(&name)])?.l()?;
            let native = NativeMethod { name: "control".into(), sig: "(I)Z".into(), fn_ptr: on_control as *mut c_void };
            env.register_native_methods(&JClass::from(class), &[native])
        });
    }

    fn refresh_notification(&self) {
        with_env(|env, activity| {
            let intent = env.new_object("android/content/Intent", "()V", &[])?;
            let class = env.new_string(format!("{PACKAGE}.TrackingService"))?;
            env.call_method(&intent, "setClassName", "(Landroid/content/Context;Ljava/lang/String;)Landroid/content/Intent;", &[JValue::Object(activity), JValue::Object(&class)])?;
            let action = env.new_string("refresh")?;
            env.call_method(&intent, "setAction", "(Ljava/lang/String;)Landroid/content/Intent;", &[JValue::Object(&action)])?;
            env.call_method(activity, "startService", "(Landroid/content/Intent;)Landroid/content/ComponentName;", &[JValue::Object(&intent)])?;
            Ok(())
        });
    }

    fn start_gps(&self, sink: GpsSink) -> Result<(), String> {
        const FINE: &str = "android.permission.ACCESS_FINE_LOCATION";
        if !has_permission(FINE) {
            // Android 12+ ignores a request for precise location without the approximate one.
            request_permissions(&[FINE, "android.permission.ACCESS_COARSE_LOCATION"]);
            return Err("Allow precise location, then tap Start vehicle ride again".into());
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

    fn gps_enabled(&self) -> bool {
        with_env(|env, activity| {
            let manager = system_service(env, activity, "location")?;
            let name = env.new_string("gps")?;
            env.call_method(&manager, "isProviderEnabled", "(Ljava/lang/String;)Z", &[JValue::Object(&name)])?.z()
        })
        // Unknown is not reported as off.
        .unwrap_or(true)
    }

    fn open_location_settings(&self) {
        with_env(|env, activity| {
            let action = env.new_string("android.settings.LOCATION_SOURCE_SETTINGS")?;
            let intent = env.new_object("android/content/Intent", "(Ljava/lang/String;)V", &[JValue::Object(&action)])?;
            env.call_method(activity, "startActivity", "(Landroid/content/Intent;)V", &[JValue::Object(&intent)])?;
            Ok(())
        });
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
            request_permissions(&["android.permission.POST_NOTIFICATIONS"]);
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

fn load_bridge(env: &mut JNIEnv, activity: &JObject, name: &str, native: NativeMethod) -> jni::errors::Result<GlobalRef> {
    // Load the embedded dex with InMemoryDexClassLoader (API 26+).
    let buf = unsafe { env.new_direct_byte_buffer(DEX.as_ptr() as *mut u8, DEX.len())? };
    let parent = env.call_method(activity, "getClassLoader", "()Ljava/lang/ClassLoader;", &[])?.l()?;
    let loader = env.new_object(
        "dalvik/system/InMemoryDexClassLoader",
        "(Ljava/nio/ByteBuffer;Ljava/lang/ClassLoader;)V",
        &[JValue::Object(&buf), JValue::Object(&parent)],
    )?;
    let name = env.new_string(name)?;
    let class_obj = env
        .call_method(&loader, "loadClass", "(Ljava/lang/String;)Ljava/lang/Class;", &[JValue::Object(&name)])?
        .l()?;
    let class = JClass::from(class_obj);
    env.register_native_methods(&class, &[native])?;
    let obj = env.new_object(&class, "()V", &[])?;
    env.new_global_ref(obj)
}

/// The sensor bridge object, loaded on first use.
fn step_bridge(env: &mut JNIEnv, activity: &JObject) -> jni::errors::Result<GlobalRef> {
    if let Some(o) = STEP_OBJ.lock().unwrap().clone() {
        return Ok(o);
    }
    let native = NativeMethod { name: "onSensor".into(), sig: "(IJFFFI)V".into(), fn_ptr: on_sensor as *mut c_void };
    let obj = load_bridge(env, activity, "dev.nilkons.lazboring.SensorBridge", native)?;
    *STEP_OBJ.lock().unwrap() = Some(obj.clone());
    Ok(obj)
}

fn load_gps_class(env: &mut JNIEnv, activity: &JObject) -> jni::errors::Result<()> {
    let native = NativeMethod { name: "onFix".into(), sig: "(DDDJ)V".into(), fn_ptr: on_fix as *mut c_void };
    let obj = load_bridge(env, activity, "dev.nilkons.lazboring.GpsBridge", native)?;
    *GPS_OBJ.lock().unwrap() = Some(obj);
    GPS_READY.store(true, Ordering::SeqCst);
    Ok(())
}

extern "system" fn on_fix(_env: JNIEnv, _class: JClass, lat: jdouble, lon: jdouble, acc: jdouble, t: jlong) {
    if let Some(sink) = GPS_SINK.lock().unwrap().as_ref() {
        sink(lat, lon, acc, t);
    }
}

extern "system" fn on_control(_env: JNIEnv, _class: JClass, command: jint) -> jni::sys::jboolean {
    let sink = CONTROL.lock().unwrap().clone();
    sink.is_some_and(|s| s(command)) as jni::sys::jboolean
}

// ---------------------------------------------------------------- step sensors

extern "system" fn on_sensor(_env: JNIEnv, _class: JClass, kind: jint, t_ns: jlong, x: jfloat, y: jfloat, z: jfloat, boot: jint) {
    let sink = STEP_SINK.lock().unwrap().clone();
    if let Some(sink) = sink {
        sink(kind as u32, t_ns / 1_000_000, [x, y, z], boot as u64);
    }
}
