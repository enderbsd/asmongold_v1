load("@rules_rust//rust:defs.bzl", "rust_binary")
load("//bazel:platform.bzl", "platform_binary")

# The client: natively for make client-run, and as :wasm and :windows for the release ZIP.
rust_binary(
    name = "tictactoe",
    srcs = ["main.rs"],
    compile_data = ["wasm_imports.txt"],
    # quad-net's and sapp-jsutils' functions that mq_js_bundle.js defines, which they import without naming a
    # module, unlike miniquad: the wasm linker lets these, and only these, stay undefined.
    rustc_flags = select({
        "@platforms//cpu:wasm32": ["-Clink-arg=--allow-undefined-file=$(execpath wasm_imports.txt)"],
        "//conditions:default": [],
    }),
    deps = [
        "//src/engine/rules",
        "//src/shared/net",
        "//src/shared/protocol",
        "@crates//:macroquad",
    ],
)

platform_binary(
    name = "wasm",
    binary = ":tictactoe",
    platform = "//bazel:wasm32",
)

platform_binary(
    name = "windows",
    binary = ":tictactoe",
    platform = "//bazel:windows_x86_64",
)

# The single upload: the browser build at the root, where itch.io plays it, and the Windows exe beside it.
# tools/jamzip packs it reproducibly and fails the build if it breaks the jam's or itch.io's rules.
genrule(
    name = "release",
    srcs = [
        "index.html",
        ":wasm",
        ":windows",
        "@crates//:mq_js_bundle",
        "@crates//:quad_net_js",
        "@crates//:sapp_jsutils_js",
    ],
    outs = ["tictactoe.zip"],
    cmd = " ".join([
        "$(execpath //tools/jamzip) pack $@",
        "index.html=$(execpath index.html)",
        "mq_js_bundle.js=$(execpath @crates//:mq_js_bundle)",
        "quad-net.js=$(execpath @crates//:quad_net_js)",
        "sapp_jsutils.js=$(execpath @crates//:sapp_jsutils_js)",
        "tictactoe.exe=$(execpath :windows)",
        "tictactoe.wasm=$(execpath :wasm)",
    ]),
    tools = ["//tools/jamzip"],
)
