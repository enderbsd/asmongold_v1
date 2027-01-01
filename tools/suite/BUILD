load("@rules_rust//rust:defs.bzl", "rust_binary")
load("//bazel:platform.bzl", "platform_binaries")

rust_binary(
    name = "suite",
    srcs = ["main.rs"],
)

# The runner for the Windows runner (.github/workflows/ci.yml); manual: //tools/... means Linux.
platform_binaries(
    name = "windows",
    binaries = [":suite"],
    platform = "//bazel:windows_x86_64",
    tags = ["manual"],
)
