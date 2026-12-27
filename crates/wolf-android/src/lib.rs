//! Android native entry point (GameActivity) and JNI bridge.
//!
//! Every JNI entry point must wrap its body in `std::panic::catch_unwind`; no panic may cross
//! the FFI boundary.

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(_app: android_activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("wolf"),
    );
    if std::panic::catch_unwind(|| log::info!("wolf-android: not implemented yet (milestone M0)"))
        .is_err()
    {
        log::error!("panic in android_main");
    }
}
