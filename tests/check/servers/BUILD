load("@rules_rust//rust:defs.bzl", "rust_test")

# Against a running server: make check-servers, and the end of make servers-up.
rust_test(
    name = "servers_check",
    srcs = ["servers.rs"],
    deps = [
        "//src/shared/protocol",
        "//tests/support",
    ],
)
