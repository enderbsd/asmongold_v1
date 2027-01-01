load("@rules_rust//rust:defs.bzl", "rust_binary", "rust_library")
load("//bazel:platform.bzl", "platform_binary")

rust_binary(
    name = "swarm",
    compile_data = ["Cargo.toml"],
    # Cargo.toml's version: what the title screen and About show (CARGO_PKG_VERSION).
    version = "0.1.0",
    srcs = glob(["*.rs"], exclude = ["combat.rs"]),
    deps = [":combat", "//src/apps/client/menu", "@crates//:bevy", "@crates//:bevy_rapier3d"],
)

platform_binary(
    name = "windows",
    binary = ":swarm",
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
    srcs = ["combat.rs"],
    crate_root = "combat.rs",
    deps = ["@crates//:bevy_math"],
    visibility = ["//tests/unit:__pkg__"],
)
