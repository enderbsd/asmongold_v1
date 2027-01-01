load("@rules_rust//rust:defs.bzl", "rust_test")

rust_test(
    name = "combat_test",
    srcs = ["combat_test.rs"],
    deps = ["//src/apps/client:combat"],
)

[
    rust_test(
        name = name,
        srcs = [name + ".rs"],
        deps = ["//src/apps/client/menu"],
    )
    for name in [
        "display_test",
        "mixer_test",
        "scale_test",
        "settings_test",
    ]
]

# These read Bevy's own types: keys, vectors.
[
    rust_test(
        name = name,
        srcs = [name + ".rs"],
        deps = [
            "//src/apps/client/menu",
            "@crates//:bevy",
        ],
    )
    for name in [
        "pad_test",
        "placement_test",
    ]
]
