load("@rules_rust//rust:defs.bzl", "rust_library")

rust_library(
    name = "rules",
    srcs = ["lib.rs"],
    visibility = ["//visibility:public"],
    deps = ["@crates//:serde"],
)
