//! Android native entry point (GameActivity) and JNI bridge.
//!
//! Every JNI entry point must wrap its body in `std::panic::catch_unwind`; no panic may cross
//! the FFI boundary.

#[cfg(target_os = "android")]
mod activity {
    use std::time::Duration;

    use android_activity::input::{InputEvent, KeyAction, Keycode};
    use android_activity::{AndroidApp, InputStatus, MainEvent, PollEvent};
    use ndk::native_window::NativeWindow;
    use raw_window_handle::{
        DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, WindowHandle,
    };
    use wolf_runtime::render::Renderer;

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

    /// Android's display handle carries no data; wgpu only needs to know the platform.
    #[derive(Debug, Clone, Copy)]
    struct AndroidDisplay;

    impl HasDisplayHandle for AndroidDisplay {
        fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
            Ok(DisplayHandle::android())
        }
    }

    /// The activity's native window as a wgpu surface target. Holding the `NativeWindow` keeps a
    /// reference on it, so the surface stays valid until the renderer drops it.
    #[derive(Debug)]
    struct AndroidWindow(NativeWindow);

    impl HasWindowHandle for AndroidWindow {
        fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
            self.0.window_handle()
        }
    }

    impl HasDisplayHandle for AndroidWindow {
        fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
            Ok(DisplayHandle::android())
        }
    }

    /// Main loop: runs until the activity is destroyed or Back is pressed.
    ///
    /// Returning from `android_main` makes `android-activity` finish the activity.
    fn run(app: &AndroidApp) {
        log::info!("wolf-android started");
        let mut renderer: Option<Renderer> = None;
        let mut destroyed = false;
        let mut exit_requested = false;
        while !exit_requested {
            // With a surface, render continuously (Fifo presentation paces the loop to vsync);
            // without one, sleep until the next lifecycle event.
            let timeout = match &renderer {
                Some(r) if r.has_surface() => Some(Duration::ZERO),
                _ => None,
            };
            app.poll_events(timeout, |event| match event {
                PollEvent::Main(MainEvent::InitWindow { .. }) => {
                    if !attach_window(app, &mut renderer) {
                        exit_requested = true;
                    }
                }
                PollEvent::Main(MainEvent::TerminateWindow { .. }) => {
                    // The native window is about to be destroyed: drop the surface first.
                    if let Some(r) = &mut renderer {
                        r.detach_surface();
                    }
                }
                PollEvent::Main(
                    MainEvent::WindowResized { .. } | MainEvent::ConfigChanged { .. },
                ) => {
                    if let (Some(r), Some((w, h))) = (&mut renderer, window_size(app)) {
                        r.resize(w, h);
                    }
                }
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
            if let Some(r) = &mut renderer {
                r.render();
            }
        }
        log::info!("wolf-android stopped");
    }

    /// Creates the renderer on the first window, or attaches the new window after Android
    /// recreated it. Returns `false` if the GPU cannot be used at all.
    fn attach_window(app: &AndroidApp, renderer: &mut Option<Renderer>) -> bool {
        let (Some(window), Some((w, h))) = (app.native_window(), window_size(app)) else {
            log::warn!("InitWindow without a native window");
            return true;
        };
        match renderer {
            Some(r) => {
                if let Err(err) = r.attach_surface(AndroidWindow(window), w, h) {
                    log::error!("failed to attach surface: {err}");
                }
                true
            }
            None => match Renderer::new(Box::new(AndroidDisplay), AndroidWindow(window), w, h) {
                Ok(r) => {
                    *renderer = Some(r);
                    true
                }
                Err(err) => {
                    log::error!("failed to initialize renderer: {err}");
                    false
                }
            },
        }
    }

    /// Current native window size in physical pixels.
    fn window_size(app: &AndroidApp) -> Option<(u32, u32)> {
        let window = app.native_window()?;
        let w = u32::try_from(window.width()).ok()?;
        let h = u32::try_from(window.height()).ok()?;
        Some((w, h))
    }
}
