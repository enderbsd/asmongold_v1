load("@rules_rust//rust:defs.bzl", "rust_library")

rust_library(
    name = "menu",
    srcs = glob(["**/*.rs"]),
    compile_data = ["Cargo.toml"] + glob([
        "audio/**/*.ogg",
        "ui/fonts/*.ttf",
    ]),
    crate_root = "lib.rs",
    visibility = [
        "//src/client:__pkg__",
        "//tests/check:__pkg__",
        "//tests/unit:__pkg__",
    ],
    deps = [
        "@crates//:bevy",
        "@crates//:bevy_egui",
        "@crates//:dirs",
        "@crates//:egui",
    ],
)
