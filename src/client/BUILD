load("@rules_rust//rust:defs.bzl", "rust_binary", "rust_library")
load("//bazel:platform.bzl", "platform_binaries")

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
    compile_data = [
        "Cargo.toml",
        "//assets:nyc.city",
    ],
    visibility = ["//tests/unit:__pkg__"],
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
    srcs = [":windows"],
    outs = ["swarm.zip"],
    tools = ["//tools/jamzip"],
    cmd = "$(execpath //tools/jamzip) pack $@ swarm.exe=$(location :windows)",
)

rust_library(
    name = "combat",
    srcs = glob(["combat/**/*.rs"]),
    crate_root = "combat/lib.rs",
    deps = ["@crates//:bevy_math", "@crates//:fastrand"],
    visibility = ["//tests/unit:__pkg__"],
)
