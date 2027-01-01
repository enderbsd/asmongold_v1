"""platform_binaries: binaries built for another platform, within one build of everything."""

def _platform_transition_impl(_settings, attr):
    return {"//command_line_option:platforms": str(attr.platform)}

_platform_transition = transition(
    implementation = _platform_transition_impl,
    inputs = [],
    outputs = ["//command_line_option:platforms"],
)

def _platform_binaries_impl(ctx):
    executables = [binary[DefaultInfo].files_to_run.executable for binary in ctx.attr.binaries]
    return [DefaultInfo(files = depset(executables))]

platform_binaries = rule(
    implementation = _platform_binaries_impl,
    doc = "The executables of `binaries`, built for `platform`.",
    attrs = {
        "binaries": attr.label_list(cfg = _platform_transition, mandatory = True),
        "platform": attr.label(mandatory = True),
    },
)
