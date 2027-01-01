load("@rules_rust//rust:defs.bzl", "rust_binary", "rust_library")
load("//bazel:platform.bzl", "platform_binary")

rust_binary(
    name = "swarm",
    compile_data = ["Cargo.toml"],
    srcs = glob(["*.rs"], exclude = ["horde.rs"]),
    deps = [":horde", "@crates//:bevy", "@crates//:bevy_rapier3d"],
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
    name = "horde",
    srcs = ["horde.rs"],
    crate_root = "horde.rs",
    deps = ["@crates//:bevy_math"],
    visibility = ["//tests/unit:__pkg__"],
)
