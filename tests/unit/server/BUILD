load("@rules_rust//rust:defs.bzl", "rust_test")

rust_test(
    name = "server_test",
    srcs = ["server.rs"],
    deps = [
        "//src/apps/server",
        "//src/engine/rules",
        "//src/shared/protocol",
        "//tests/support",
        "@crates//:tokio",
    ],
)
