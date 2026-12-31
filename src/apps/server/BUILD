load("@rules_rust//rust:defs.bzl", "rust_binary", "rust_library")

rust_library(
    name = "server",
    srcs = ["lib.rs"],
    visibility = ["//visibility:public"],
    deps = [
        "//src/engine/rules",
        "//src/shared/protocol",
        "@crates//:futures-util",
        "@crates//:tokio",
        "@crates//:tokio-tungstenite",
    ],
)

rust_binary(
    name = "asmongold_server",
    srcs = ["main.rs"],
    visibility = ["//visibility:public"],
    deps = [
        ":server",
        "@crates//:tokio",
    ],
)
