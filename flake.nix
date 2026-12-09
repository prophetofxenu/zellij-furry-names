{
  description = "A Zellij plugin that renames the current session after a randomly generated furry name";

  inputs = {
    nixpkgs.url = "https://channels.nixos.org/nixpkgs-unstable/nixexprs.tar.zst";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay.url = "github:oxalica/rust-overlay";
    rust-overlay.inputs = {
      nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { self, nixpkgs, flake-utils, rust-overlay }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs {
          inherit system overlays;
        };

        target = "wasm32-wasip1";
        rustVersion = "latest";

        # use rust-overlay to build a toolchain with the wasm target
        buildToolchain = pkgs.pkgsBuildHost.rust-bin.stable.${rustVersion}.minimal.override {
          targets = [ target ];
        };
        rustPlatform = pkgs.pkgsBuildHost.makeRustPlatform {
          rustc = buildToolchain;
          cargo = buildToolchain;
        };
      in
      {

        packages = rec {
          default = zellij-furry-names;

          zellij-furry-names = rustPlatform.buildRustPackage (finalAttrs: {
            pname = "zellij-furry-names";
            version = "0.1.0";

            src = pkgs.lib.cleanSource ./.;
            cargoLock.lockFile = ./Cargo.lock;

            buildPhase = ''
              runHook preBuild

              cargo build --release --offline --target ${target}

              runHook postBuild
            '';

            doCheck = false;

            installPhase = ''
              runHook preInstall

              mkdir -p $out
              cp target/${target}/release/${finalAttrs.pname}.wasm $out/

              runHook postInstall
            '';
          });
        };

        devShells.default = pkgs.mkShell {
          nativeBuildInputs = [
            (pkgs.pkgsBuildHost.rust-bin.stable.${rustVersion}.default.override {
              extensions = [
                "rust-src"
                "rust-analyzer"
              ];
              targets = [ target ];
            })
          ];
        };

      }
    );
}
