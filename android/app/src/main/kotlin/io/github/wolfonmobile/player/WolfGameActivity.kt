package io.github.wolfonmobile.player

import com.google.androidgamesdk.GameActivity

/**
 * Hosts the Rust engine (`libwolf_android.so`). All engine logic lives in Rust; this class only
 * loads the native library. `android_main` in `crates/wolf-android` runs on its own thread.
 */
class WolfGameActivity : GameActivity() {
    companion object {
        init {
            System.loadLibrary("wolf_android")
        }
    }
}
