load("@rules_rust//rust:defs.bzl", "rust_binary", "rust_library")
load("//bazel:platform.bzl", "platform_binaries")
load("//bazel:slang.bzl", "slang_wgsl")

slang_wgsl(
    name = "city_shader",
    src = "shaders/city.slang",
    srcs = ["shaders/sampling.slang", "shaders/optics.slang", "shaders/terrain_noise.slang"],
)

slang_wgsl(
    name = "condensation_shader",
    src = "shaders/condensation.slang",
    srcs = ["shaders/terrain_noise.slang"],
)

slang_wgsl(
    name = "cloud_shader",
    src = "shaders/clouds.slang",
    srcs = ["shaders/terrain_noise.slang"],
)

rust_binary(
    name = "swarm",
    compile_data = ["Cargo.toml"],
    # Cargo.toml's version: what the title screen and About show (CARGO_PKG_VERSION).
    version = "0.1.0",
    srcs = ["main.rs"],
    crate_root = "main.rs",
    deps = [":gameplay", "//src/client/menu", "@crates//:bevy"],
)

rust_library(
    name = "gameplay",
    rustc_env = {
        "CITY_SHADER": "$(execpath :city_shader)",
        "CLOUD_SHADER": "$(execpath :cloud_shader)",
        "CONDENSATION_SHADER": "$(execpath :condensation_shader)",
        "CITY_MAP": "$(execpath //assets:nyc.city)",
    },
    compile_data = [
        "Cargo.toml",
        "//assets:nyc.city",
        ":city_shader",
        ":cloud_shader",
        ":condensation_shader",
        "shaders/condensation.wesl",
        "shaders/clouds.wesl",
        "shaders/city.wesl",
    ],
    visibility = ["//tests/check:__pkg__", "//tests/unit:__pkg__"],
    srcs = glob(
        ["**/*.rs"],
        exclude = [
            "city_data/**",
            "combat/**",
            "main.rs",
            "menu/**",
        ],
    ),
    crate_root = "lib.rs",
    deps = [
        ":combat",
        "//src/client/city_data",
        "//src/client/menu",
        "@crates//:bevy",
        "@crates//:bevy_rapier3d",
    ],
)

platform_binaries(
    name = "windows",
    binaries = [":swarm"],
    platform = "//bazel:windows_x86_64",
)

genrule(
    name = "release",
    srcs = [":windows", "//assets:NYC-SOURCES.txt"],
    outs = ["swarm.zip"],
    tools = ["//tools/jamzip"],
    cmd = "$(execpath //tools/jamzip) pack $@ swarm.exe=$(location :windows) NYC-SOURCES.txt=$(location //assets:NYC-SOURCES.txt)",
)

rust_library(
    name = "combat",
    srcs = glob(["combat/**/*.rs"]),
    crate_root = "combat/lib.rs",
    deps = ["@crates//:bevy_math", "@crates//:fastrand"],
    visibility = ["//tests/unit:__pkg__", "//tests/check:__pkg__"],
)
