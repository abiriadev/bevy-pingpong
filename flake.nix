{
  description = "bevy-pingpong";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  };

  outputs =
    { self, nixpkgs }:
    let
      # only linux systems are supported now
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];
      forAllSystems = nixpkgs.lib.genAttrs systems;
      pkgsFor = system: import nixpkgs { inherit system; };

      # bevy/wgpu/winit runtime dylibs
      runtimeLibsFor =
        pkgs: with pkgs; [
          vulkan-loader # wgpu loads
          libxkbcommon # keyboard handling
          wayland # Wayland windowing
          xorg.libX11 # X11 windowing
          xorg.libXcursor
          xorg.libXi
          xorg.libXrandr
          alsa-lib # audio
          udev # gamepad / input device hotplug
        ];
    in
    {
      # link dynamically for dev env
      devShells = forAllSystems (
        system:
        let
          pkgs = pkgsFor system;
          runtimeLibs = runtimeLibsFor pkgs;
        in
        {
          default = pkgs.mkShell {
            nativeBuildInputs = with pkgs; [
              pkg-config
              rustc
              cargo
              rust-analyzer
              clippy
              rustfmt
            ];
            buildInputs = runtimeLibs;
            LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath runtimeLibs;
          };
        }
      );

      # statically linked bevy binary
      packages = forAllSystems (
        system:
        let
          pkgs = pkgsFor system;
          runtimeLibs = runtimeLibsFor pkgs;
        in
        {
          default = pkgs.rustPlatform.buildRustPackage {
            pname = "bevy-pingpong";
            version = "0.1.0";

            src = ./.;
            cargoLock.lockFile = ./Cargo.lock;

            nativeBuildInputs = with pkgs; [
              pkg-config
              makeWrapper
            ];
            buildInputs = with pkgs; [
              alsa-lib
              udev
              vulkan-loader
              libxkbcommon
              wayland
            ];

            # wgpu/winit requires dylib, hence ship the backend to the runtime path
            postInstall = ''
              wrapProgram $out/bin/bevy-pingpong \
                --suffix LD_LIBRARY_PATH : ${pkgs.lib.makeLibraryPath runtimeLibs}
            '';
          };
        }
      );

      apps = forAllSystems (system: {
        default = {
          type = "app";
          program = "${self.packages.${system}.default}/bin/bevy-pingpong";
        };
      });

      formatter = forAllSystems (system: (pkgsFor system).nixfmt-rfc-style);
    };
}
