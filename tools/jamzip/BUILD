load("@rules_rust//rust:defs.bzl", "rust_binary")

rust_binary(
    name = "jamzip",
    srcs = ["main.rs"],
    visibility = ["//visibility:public"],
    deps = [
        "@crates//:sha2",
        "@crates//:zip",
    ],
)
