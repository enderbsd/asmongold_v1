{
  description = "asmongold_v1: standalone FPS, exploring the itch.io build pipeline";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  # Bazel brings every toolchain (MODULE.bazel); the shell brings Bazel, butler, and what the native game loads.
  outputs = { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs { inherit system; };
      # What Bevy dlopens when it runs natively on Linux.
      runtimeLibs = with pkgs; [ vulkan-loader libGL libx11 libxi libxcursor libxkbcommon alsa-lib ];
    in
    {
      devShells.${system}.default = pkgs.mkShell {
        packages = [ pkgs.bazel_9 pkgs.butler ];
        shellHook = ''
          export LD_LIBRARY_PATH="${pkgs.lib.makeLibraryPath runtimeLibs}:/run/opengl-driver/lib''${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
        '';
      };
    };
}
