load("@rules_rust//rust:defs.bzl", "rust_binary")

rust_binary(
    name = "render",
    srcs = ["render.rs"],
    deps = [
        "//src/client:gameplay",
        "//src/client/menu",
        "@crates//:bevy",
    ],
)

rust_binary(
    name = "gallery",
    srcs = ["gallery.rs"],
    deps = [
        "//src/client:gameplay",
        "@crates//:bevy",
    ],
)
