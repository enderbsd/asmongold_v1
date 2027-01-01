load("@rules_rust//rust:defs.bzl", "rust_library")

rust_library(
    name = "city_data",
    srcs = glob(["**/*.rs"]),
    crate_root = "lib.rs",
    visibility = ["//visibility:public"],
    deps = ["@crates//:bevy_math"],
)
