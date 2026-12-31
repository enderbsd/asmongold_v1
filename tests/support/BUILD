load("@rules_rust//rust:defs.bzl", "rust_library")

# What the tests share: playing whole games against a server.
rust_library(
    name = "support",
    testonly = True,
    srcs = ["lib.rs"],
    visibility = ["//tests:__subpackages__"],
    deps = [
        "//src/engine/rules",
        "//src/shared/net",
        "//src/shared/protocol",
    ],
)
