import java.util.Properties

plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.compose)
    alias(libs.plugins.kotlin.serialization)
    alias(libs.plugins.ksp)
    alias(libs.plugins.roborazzi)
    alias(libs.plugins.baselineprofile)
}

val versionProps = Properties().apply {
    rootProject.file("version.properties").inputStream().use { load(it) }
}

val keyProps = Properties().apply {
    val file = rootProject.file("key.properties")
    if (file.exists()) file.inputStream().use { load(it) }
}
val releaseKeyReady = listOf("storeFile", "storePassword", "keyAlias", "keyPassword")
    .all { !keyProps.getProperty(it).isNullOrBlank() }

val keepFlutterId = providers.gradleProperty("orrery.sameId").map { it == "true" }.getOrElse(false)
val skipRust = providers.gradleProperty("orrery.skipRust").map { it == "true" }.getOrElse(false)
val rustAbis = providers.gradleProperty("orrery.abis").getOrElse("arm64-v8a,x86_64")
val rustOut = layout.buildDirectory.dir("rust")
val uniffiOut = layout.buildDirectory.dir("generated/uniffi/kotlin")
val ffiVectors = layout.buildDirectory.dir("generated/ffiVectors")
val repoRoot = rootProject.projectDir.resolve("../..").canonicalFile

android {
    namespace = "dev.ccm.orrery.remote"
    compileSdk {
        version = release(37) {
            minorApiLevel = 0
        }
    }
    ndkVersion = "28.2.13676358"

    defaultConfig {
        applicationId = "dev.ccm.orrery.remote"
        minSdk = 26
        targetSdk = 37
        versionCode = versionProps.getProperty("versionCode").toInt()
        versionName = versionProps.getProperty("versionName")
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
        buildConfigField("boolean", "JANK_LOG", "false")
        ndk {
            abiFilters += rustAbis.split(",")
        }
    }

    signingConfigs {
        create("release") {
            if (releaseKeyReady) {
                storeFile = rootProject.file(keyProps.getProperty("storeFile"))
                storePassword = keyProps.getProperty("storePassword")
                keyAlias = keyProps.getProperty("keyAlias")
                keyPassword = keyProps.getProperty("keyPassword")
            }
        }
    }

    buildTypes {
        debug {
            if (!keepFlutterId) applicationIdSuffix = ".dev"
            versionNameSuffix = "-dev"
            buildConfigField("boolean", "JANK_LOG", "true")
        }
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
            signingConfig = signingConfigs.getByName("release")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    buildFeatures {
        compose = true
        buildConfig = true
    }

    sourceSets {
        getByName("main") {
            kotlin.directories.add(uniffiOut.get().asFile.path)
            jniLibs.directories.add(rustOut.get().dir("jniLibs").asFile.path)
        }
        getByName("test") {
            kotlin.directories.add("src/sharedTest/kotlin")
        }
        getByName("androidTest") {
            kotlin.directories.add("src/sharedTest/kotlin")
            assets.directories.add(ffiVectors.get().asFile.path)
        }
    }

    testOptions {
        unitTests.isReturnDefaultValues = true
        unitTests.isIncludeAndroidResources = true
    }

    packaging {
        resources.excludes += "/META-INF/{AL2.0,LGPL2.1}"
    }
}

androidComponents {
    finalizeDsl { ext ->
        ext.buildTypes
            .matching { it.name == "benchmarkRelease" || it.name == "nonMinifiedRelease" }
            .configureEach {
                applicationIdSuffix = ".benchmark"
                versionNameSuffix = "-bench"
                signingConfig = ext.signingConfigs.getByName("debug")
                buildConfigField("boolean", "JANK_LOG", "true")
            }
    }
}

val buildRust by tasks.registering(Exec::class) {
    group = "rust"
    description = "Builds ffi-remote for Android ABIs and the host, and generates Kotlin bindings"
    workingDir = repoRoot
    commandLine("node", "apps/android/tool/build-rust.mjs", "--abis", rustAbis, "--host", "--out", rustOut.get().asFile.path, "--bindings", uniffiOut.get().asFile.path)
    inputs.dir(repoRoot.resolve("apps/core/crates/ffi-remote/src"))
    inputs.dir(repoRoot.resolve("apps/core/crates/core-remote-proto/src"))
    inputs.file(repoRoot.resolve("apps/core/crates/ffi-remote/Cargo.toml"))
    inputs.property("abis", rustAbis)
    outputs.dir(rustOut)
    outputs.dir(uniffiOut)
}

val copyFfiVectors by tasks.registering(Copy::class) {
    from(repoRoot.resolve("apps/core/crates/core-remote-proto/tests/vectors.json"))
    from(repoRoot.resolve("apps/core/crates/ffi-remote/tests/push_seal_v2.json"))
    into(ffiVectors)
}

tasks.named("preBuild") {
    dependsOn(copyFfiVectors)
    if (!skipRust) dependsOn(buildRust)
}

ksp {
    arg("room.schemaLocation", "$projectDir/schemas")
}

baselineProfile {
    mergeIntoMain = true
    saveInSrc = true
}

tasks.withType<Test>().configureEach {
    systemProperty("jna.library.path", rustOut.get().dir("host").asFile.path)
    systemProperty("orrery.repo", repoRoot.path)
    systemProperty("user.timezone", "Asia/Ho_Chi_Minh")
    maxHeapSize = "1g"
}

tasks.configureEach {
    if (name == "validateSigningRelease") {
        doFirst {
            if (!releaseKeyReady) {
                throw GradleException("Release build needs apps/android/key.properties with storeFile, storePassword, keyAlias and keyPassword.")
            }
        }
    }
}

dependencies {
    implementation(libs.androidx.core.ktx)
    implementation(libs.androidx.activity.compose)
    implementation(libs.androidx.lifecycle.runtime.compose)
    implementation(libs.androidx.lifecycle.viewmodel.compose)
    implementation(libs.androidx.lifecycle.viewmodel.navigation3)
    implementation(libs.androidx.navigation3.runtime)
    implementation(libs.androidx.navigation3.ui)
    implementation(platform(libs.compose.bom))
    implementation(libs.compose.ui)
    implementation(libs.compose.ui.graphics)
    implementation(libs.compose.ui.text)
    implementation(libs.compose.foundation)
    implementation(libs.compose.material3)
    implementation(libs.compose.material3.navigation.suite)
    implementation(libs.compose.ui.tooling.preview)
    debugImplementation(libs.compose.ui.tooling)
    implementation(libs.kotlinx.coroutines.android)
    implementation(libs.kotlinx.serialization.json)
    implementation("${libs.jna.get()}@aar")
    implementation(libs.androidx.lifecycle.process)
    implementation(libs.room.runtime)
    implementation(libs.room.ktx)
    ksp(libs.room.compiler)
    implementation(libs.datastore.preferences)
    implementation(libs.okhttp)
    implementation(libs.camerax.camera2)
    implementation(libs.camerax.lifecycle)
    implementation(libs.camerax.view)
    implementation(libs.mlkit.barcode)
    implementation(libs.compose.material.icons)
    implementation(libs.androidx.biometric)
    implementation(libs.androidx.fragment)
    implementation(libs.firebase.messaging)
    implementation(libs.glance.appwidget)
    implementation(libs.androidx.profileinstaller)
    implementation(libs.androidx.metrics.performance)
    baselineProfile(project(":baselineprofile"))

    testImplementation(libs.junit)
    testImplementation(libs.kotlinx.coroutines.test)
    testImplementation(libs.konsist)
    testImplementation(libs.jna)
    testImplementation(libs.turbine)
    testImplementation(libs.okhttp.mockwebserver)
    testImplementation(libs.robolectric)
    testImplementation(libs.roborazzi)
    testImplementation(libs.roborazzi.compose)
    testImplementation(libs.roborazzi.rule)
    testImplementation(libs.compose.ui.test.junit4)
    testImplementation(libs.room.testing)
    debugImplementation(libs.compose.ui.test.manifest)

    androidTestImplementation(libs.androidx.test.junit)
    androidTestImplementation(libs.androidx.test.runner)
    androidTestImplementation(libs.junit)
    androidTestImplementation(platform(libs.compose.bom))
    androidTestImplementation(libs.compose.ui.test.junit4)
}
