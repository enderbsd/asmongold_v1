load("@rules_rust//rust:defs.bzl", "rust_binary", "rust_library")
load("//bazel:platform.bzl", "platform_binary")

rust_binary(
    name = "range",
    compile_data = ["Cargo.toml"],
    srcs = glob(["*.rs"], exclude = ["drill.rs"]),
    deps = [":drill", "@crates//:bevy", "@crates//:bevy_rapier3d"],
)

platform_binary(
    name = "wasm",
    binary = ":range",
    platform = "//bazel:wasm32",
)

platform_binary(
    name = "windows",
    binary = ":range",
    platform = "//bazel:windows_x86_64",
)

genrule(
    name = "web",
    srcs = [":wasm"],
    outs = ["range.js", "range_bg.wasm"],
    tools = ["@bindgen//:wasm-bindgen"],
    cmd = "$(execpath @bindgen//:wasm-bindgen) --target web --no-typescript --out-name range --out-dir $(@D) $(location :wasm)",
)

genrule(
    name = "release",
    srcs = ["index.html", "range.js", "range_bg.wasm", ":windows"],
    outs = ["range.zip"],
    tools = ["//tools/jamzip"],
    cmd = " ".join([
        "$(execpath //tools/jamzip) pack $@",
        "index.html=$(location index.html)",
        "range.js=$(location range.js)",
        "range_bg.wasm=$(location range_bg.wasm)",
        "range.exe=$(location :windows)",
    ]),
)

rust_library(
    name = "drill",
    srcs = ["drill.rs"],
    crate_root = "drill.rs",
    visibility = ["//tests/unit:__pkg__"],
)
