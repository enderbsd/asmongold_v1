load("@rules_rust//rust:defs.bzl", "rust_binary")
load("//bazel:platform.bzl", "platform_binary")

# Native, for make run.
rust_binary(
    name = "tictactoe",
    srcs = ["main.rs"],
    deps = [
        "//src/rules",
        "@crates//:macroquad",
    ],
)

platform_binary(
    name = "wasm",
    binary = ":tictactoe",
    platform = "//bazel:wasm32",
)

platform_binary(
    name = "windows",
    binary = ":tictactoe",
    platform = "//bazel:windows_x86_64",
)

# The single upload: the browser build at the root, where itch.io plays it, and the Windows exe beside it.
# tools/jamzip packs it reproducibly and fails the build if it breaks the jam's or itch.io's rules.
genrule(
    name = "release",
    srcs = [
        "index.html",
        ":wasm",
        ":windows",
        "@crates//:mq_js_bundle",
    ],
    outs = ["tictactoe.zip"],
    cmd = " ".join([
        "$(execpath //tools/jamzip) pack $@",
        "index.html=$(execpath index.html)",
        "mq_js_bundle.js=$(execpath @crates//:mq_js_bundle)",
        "tictactoe.exe=$(execpath :windows)",
        "tictactoe.wasm=$(execpath :wasm)",
    ]),
    tools = ["//tools/jamzip"],
)
