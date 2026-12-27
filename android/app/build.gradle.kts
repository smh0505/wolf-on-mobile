import javax.inject.Inject

plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.compose)
}

// ---------------------------------------------------------------------------
// Version: single source of truth is [workspace.package] in the root Cargo.toml.
// versionCode formula: docs/COMMITS_AND_VERSIONING.md §3.3.
// ---------------------------------------------------------------------------
val workspaceDir: File = rootDir.parentFile
val cargoVersion: String = run {
    val toml = workspaceDir.resolve("Cargo.toml").readText()
    val section = toml.substringAfter("[workspace.package]").substringBefore("\n[")
    Regex("""(?m)^version\s*=\s*"([^"]+)"""").find(section)?.groupValues?.get(1)
        ?: error("version not found in [workspace.package] of Cargo.toml")
}

fun versionCodeOf(version: String): Int {
    val m = Regex("""^(\d+)\.(\d+)\.(\d+)(?:-(alpha|beta|rc)\.(\d+))?$""").matchEntire(version)
        ?: error("unsupported version format: $version")
    val (major, minor, patch, stage, n) = m.destructured
    val stageCode = when (stage) {
        "alpha" -> 1
        "beta" -> 3
        "rc" -> 5
        else -> 9
    }
    return major.toInt() * 10_000_000 + minor.toInt() * 100_000 + patch.toInt() * 1_000 +
        stageCode * 100 + (n.toIntOrNull() ?: 0)
}

val appMinSdk = 26 // P-1; also the API level the Rust library links against (AAudio needs 26)
// ABIs to build. Override for the emulator with -Pwolf.abis=arm64-v8a,x86_64 (x86_64 is optional, P-1).
val rustAbis: List<String> =
    (findProperty("wolf.abis") as String? ?: "arm64-v8a").split(",").map { it.trim() }

android {
    namespace = "io.github.wolfonmobile"
    compileSdk {
        version = release(37) { minorApiLevel = 2 }
    }
    ndkVersion = "30.0.16248370"

    defaultConfig {
        applicationId = "io.github.wolfonmobile"
        minSdk = appMinSdk
        targetSdk = 36
        versionName = cargoVersion
        versionCode = versionCodeOf(cargoVersion)
        ndk { abiFilters += rustAbis }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            // Signing for internal builds is configured locally; never committed.
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    buildFeatures {
        compose = true
    }
}

kotlin {
    compilerOptions {
        jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17)
    }
}

// ---------------------------------------------------------------------------
// Rust: build crates/wolf-android with cargo-ndk for every variant and feed the
// output into the variant's jniLibs. Requires `cargo` and `cargo-ndk` on PATH.
// ---------------------------------------------------------------------------
abstract class CargoNdkBuild @Inject constructor(
    private val execOps: ExecOperations,
) : DefaultTask() {
    @get:Input abstract val release: Property<Boolean>
    @get:Input abstract val abis: ListProperty<String>
    @get:Input abstract val apiLevel: Property<Int>
    @get:Internal abstract val workspace: DirectoryProperty
    @get:Internal abstract val sdkDir: DirectoryProperty
    @get:Internal abstract val ndkDir: DirectoryProperty
    @get:OutputDirectory abstract val outputDir: DirectoryProperty

    init {
        // cargo does its own incremental tracking; always let it decide.
        outputs.upToDateWhen { false }
    }

    @TaskAction
    fun build() {
        val args = mutableListOf("cargo", "ndk")
        abis.get().forEach { args += listOf("-t", it) }
        args += listOf("-P", apiLevel.get().toString())
        args += listOf("-o", outputDir.get().asFile.absolutePath)
        args += listOf("build", "-p", "wolf-android")
        if (release.get()) args += "--release"
        execOps.exec {
            workingDir = workspace.get().asFile
            environment("ANDROID_HOME", sdkDir.get().asFile.absolutePath)
            environment("ANDROID_NDK_HOME", ndkDir.get().asFile.absolutePath)
            commandLine(args)
        }
    }
}

androidComponents {
    onVariants { variant ->
        val name = variant.name.replaceFirstChar { it.uppercase() }
        val cargoTask = tasks.register<CargoNdkBuild>("cargoNdkBuild$name") {
            group = "rust"
            description = "Builds wolf-android for the $name variant with cargo-ndk."
            release.set(variant.buildType == "release")
            abis.set(rustAbis)
            apiLevel.set(appMinSdk)
            workspace.set(workspaceDir)
            sdkDir.set(sdkComponents.sdkDirectory)
            ndkDir.set(sdkComponents.ndkDirectory)
        }
        variant.sources.jniLibs?.addGeneratedSourceDirectory(cargoTask, CargoNdkBuild::outputDir)
    }
}

dependencies {
    implementation(libs.androidx.core.ktx)
    implementation(libs.androidx.appcompat)
    implementation(libs.androidx.activity.compose)
    implementation(platform(libs.androidx.compose.bom))
    implementation(libs.androidx.compose.ui)
    implementation(libs.androidx.compose.ui.tooling.preview)
    implementation(libs.androidx.compose.material3)
    implementation(libs.androidx.games.activity)
    debugImplementation(libs.androidx.compose.ui.tooling)
}
