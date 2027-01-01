load("@rules_rust//rust:defs.bzl", "rust_binary")

rust_binary(
    name = "citybake",
    srcs = glob(["*.rs"]),
    visibility = ["//visibility:public"],
    deps = [
        "//src/client/city_data",
        "@crates//:serde",
        "@crates//:serde_json",
    ],
)
