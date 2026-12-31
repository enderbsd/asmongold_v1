"""platform_binary: a binary built for another platform, within one build of everything."""

def _platform_transition_impl(_settings, attr):
    return {"//command_line_option:platforms": str(attr.platform)}

_platform_transition = transition(
    implementation = _platform_transition_impl,
    inputs = [],
    outputs = ["//command_line_option:platforms"],
)

def _platform_binary_impl(ctx):
    binary = ctx.attr.binary[0][DefaultInfo].files_to_run.executable
    return [DefaultInfo(files = depset([binary]))]

platform_binary = rule(
    implementation = _platform_binary_impl,
    doc = "The executable of `binary`, built for `platform`.",
    attrs = {
        "binary": attr.label(cfg = _platform_transition, mandatory = True),
        "platform": attr.label(mandatory = True),
    },
)
