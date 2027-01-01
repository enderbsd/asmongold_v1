load("@rules_rust//rust:defs.bzl", "rust_binary")

rust_binary(
    name = "render",
    crate_root = "render.rs",
    srcs = ["render.rs", "capture.rs", "flight.rs"],
    deps = [
        "//src/client:combat",
        "//src/client:gameplay",
        "//src/client/menu",
        "@crates//:bevy",
    ],
)

rust_binary(
    name = "gallery",
    crate_root = "gallery.rs",
    srcs = ["gallery.rs", "capture.rs"],
    deps = [
        "//src/client:gameplay",
        "@crates//:bevy",
    ],
)
