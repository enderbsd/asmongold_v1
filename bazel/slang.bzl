"""Compile a Slang library to WGSL on the build host. Adapted from Hexsaga's slang_spirv."""

def _slang_wgsl_impl(ctx):
    out = ctx.actions.declare_file(ctx.label.name + ".wgsl")
    args = ctx.actions.args()
    args.add(ctx.file.src)
    args.add_all(["-target", "wgsl", "-warnings-as-errors", "all"])
    args.add_all(depset([f.dirname for f in ctx.files.srcs]), before_each = "-I")
    args.add("-o", out)
    ctx.actions.run(
        executable = ctx.executable._slangc,
        arguments = [args],
        inputs = depset([ctx.file.src] + ctx.files.srcs + ctx.files._libs),
        outputs = [out],
        mnemonic = "Slang",
        progress_message = "Compiling %{label} to WGSL",
    )
    return [DefaultInfo(files = depset([out]))]

slang_wgsl = rule(
    implementation = _slang_wgsl_impl,
    attrs = {
        "src": attr.label(allow_single_file = [".slang"], mandatory = True),
        "srcs": attr.label_list(allow_files = [".slang"]),
        "_slangc": attr.label(default = "@slang//:bin/slangc", allow_single_file = True, executable = True, cfg = "exec"),
        "_libs": attr.label(default = "@slang//:libs", cfg = "exec"),
    },
)
