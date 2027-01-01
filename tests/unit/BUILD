load("@rules_rust//rust:defs.bzl", "rust_test")
load("//bazel:platform.bzl", "platform_binaries")

rust_test(
    name = "city_test",
    compile_data = ["//assets:nyc.city"],
    srcs = ["city_test.rs"],
    deps = ["//src/client/city_data", "@crates//:bevy_math"],
)

rust_test(
    name = "combat_test",
    srcs = ["combat_test.rs"],
    deps = ["//src/client:combat"],
)

MENU_TESTS = [
    "display_test",
    "mixer_test",
    "scale_test",
    "settings_test",
]

[
    rust_test(
        name = name,
        srcs = [name + ".rs"],
        deps = ["//src/client/menu"],
    )
    for name in MENU_TESTS
]

# These read Bevy's own types: keys, vectors.
BEVY_TESTS = [
    "pad_test",
    "placement_test",
]

[
    rust_test(
        name = name,
        srcs = [name + ".rs"],
        deps = [
            "//src/client/menu",
            "@crates//:bevy",
        ],
    )
    for name in BEVY_TESTS
]

rust_test(
    name = "save_test",
    srcs = ["save_test.rs"],
    deps = [
        "//src/client:gameplay",
        "//src/client/menu",
        "@crates//:bevy",
    ],
)

rust_test(
    name = "rip_test",
    srcs = ["rip_test.rs"],
    deps = [
        "//src/client:combat",
        "//src/client:gameplay",
        "//src/client/menu",
        "@crates//:bevy",
        "@crates//:bevy_rapier3d",
    ],
)

# Every test, cross-built for the Windows runner (.github/workflows/ci.yml); manual: //tests/... means Linux.
platform_binaries(
    name = "windows",
    binaries = [":" + name for name in ["city_test", "combat_test", "rip_test", "save_test"] + MENU_TESTS + BEVY_TESTS],
    platform = "//bazel:windows_x86_64",
    tags = ["manual"],
    testonly = True,
)
