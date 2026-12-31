load("@rules_rust//rust:defs.bzl", "rust_library")

rust_library(
    name = "net",
    srcs = [
        "lib.rs",
        "native.rs",
        "web.rs",
    ],
    visibility = ["//visibility:public"],
    deps = ["//src/shared/protocol"] + select({
        "@platforms//cpu:wasm32": ["@crates//:quad-net"],
        "//conditions:default": ["@crates//:tungstenite"],
    }),
)
