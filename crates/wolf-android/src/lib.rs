//! Android native entry point (GameActivity) and JNI bridge.
//!
//! Every JNI entry point must wrap its body in `std::panic::catch_unwind`; no panic may cross
//! the FFI boundary.

#[cfg(target_os = "android")]
mod activity {
    use android_activity::input::{InputEvent, KeyAction, Keycode};
    use android_activity::{AndroidApp, InputStatus, MainEvent, PollEvent};

    /// Entry point called by `android-activity` on its own thread when `WolfGameActivity` starts.
    #[no_mangle]
    fn android_main(app: AndroidApp) {
        android_logger::init_once(
            android_logger::Config::default()
                .with_max_level(log::LevelFilter::Info)
                .with_tag("wolf"),
        );
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(&app))).is_err() {
            log::error!("panic in android_main");
        }
    }

    /// Main loop: runs until the activity is destroyed or Back is pressed. Rendering is added in
    /// milestone M0.
    ///
    /// Returning from `android_main` makes `android-activity` finish the activity.
    fn run(app: &AndroidApp) {
        log::info!("wolf-android started");
        let mut destroyed = false;
        let mut exit_requested = false;
        while !exit_requested {
            app.poll_events(None, |event| match event {
                PollEvent::Main(MainEvent::Destroy) => destroyed = true,
                PollEvent::Main(event) => log::debug!("main event: {event:?}"),
                _ => {}
            });
            if destroyed {
                break;
            }
            // Drain input so GameActivity's input buffer never backs up. GameActivity reports
            // every key as handled to Java, so Back never reaches the default "finish activity"
            // path: the engine must handle it. For now Back exits; later it may become the game's
            // cancel button or open a pause menu.
            if let Ok(mut events) = app.input_events_iter() {
                while events.next(|event| {
                    if let InputEvent::KeyEvent(key) = event {
                        if key.key_code() == Keycode::Back && key.action() == KeyAction::Up {
                            exit_requested = true;
                        }
                    }
                    InputStatus::Unhandled
                }) {}
            }
        }
        log::info!("wolf-android stopped");
    }
}
