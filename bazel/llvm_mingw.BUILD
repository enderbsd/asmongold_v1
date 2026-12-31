"""llvm-mingw (clang, lld, mingw-w64 with the UCRT): the C toolchain for the game's Windows build.

Rust's x86_64-pc-windows-gnullvm target is made for it: build scripts compile their C with it and the game links
with it. Built on Linux x86_64; only its x86_64 Windows half is used.
"""

load("@rules_cc//cc:defs.bzl", "cc_toolchain")
load("@rules_cc//cc/private/toolchain:unix_cc_toolchain_config.bzl", "cc_toolchain_config")

filegroup(
    name = "all_files",
    srcs = glob(
        ["**"],
        exclude = [
            "aarch64-w64-mingw32/**",
            "armv7-w64-mingw32/**",
            "i686-w64-mingw32/**",
            "share/**",
        ],
    ),
)

filegroup(name = "empty")

cc_toolchain_config(
    name = "config",
    abi_libc_version = "ucrt",
    abi_version = "gnullvm",
    compiler = "clang",
    cpu = "x64_windows",
    cxx_builtin_include_directories = [
        "%package(//)%/generic-w64-mingw32/include",
        "%package(//)%/x86_64-w64-mingw32/include",
        "%package(//)%/lib/clang",
    ],
    host_system_name = "x86_64-unknown-linux-gnu",
    # No link time in the PE header: the same sources make the same exe, so the release ZIP's SHA-256 is reproducible.
    link_flags = ["-Wl,--no-insert-timestamp"],
    target_libc = "ucrt",
    target_system_name = "x86_64-w64-mingw32",
    # The target-named wrappers set the target, compiler-rt, libunwind, libc++ and lld.
    tool_paths = {
        "ar": "bin/llvm-ar",
        "cpp": "bin/x86_64-w64-mingw32-clang",
        "dwp": "bin/llvm-dwp",
        "gcc": "bin/x86_64-w64-mingw32-clang",
        "gcov": "bin/llvm-cov",
        "ld": "bin/x86_64-w64-mingw32-ld",
        "llvm-cov": "bin/llvm-cov",
        "nm": "bin/llvm-nm",
        "objcopy": "bin/llvm-objcopy",
        "objdump": "bin/llvm-objdump",
        "strip": "bin/llvm-strip",
    },
    toolchain_identifier = "llvm-mingw-x86_64",
)

cc_toolchain(
    name = "cc",
    all_files = ":all_files",
    ar_files = ":all_files",
    as_files = ":all_files",
    compiler_files = ":all_files",
    dwp_files = ":empty",
    linker_files = ":all_files",
    objcopy_files = ":all_files",
    strip_files = ":all_files",
    toolchain_config = ":config",
)

toolchain(
    name = "toolchain",
    exec_compatible_with = [
        "@platforms//cpu:x86_64",
        "@platforms//os:linux",
    ],
    target_compatible_with = [
        "@platforms//cpu:x86_64",
        "@platforms//os:windows",
    ],
    toolchain = ":cc",
    toolchain_type = "@bazel_tools//tools/cpp:toolchain_type",
)
