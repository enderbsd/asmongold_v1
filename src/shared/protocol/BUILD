load("@rules_rust//rust:defs.bzl", "rust_library")

rust_library(
    name = "protocol",
    srcs = ["lib.rs"],
    visibility = ["//visibility:public"],
    deps = [
        "//src/engine/rules",
        "@crates//:serde",
        "@crates//:serde_json",
    ],
)
