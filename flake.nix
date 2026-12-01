{
  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";
    nixpkgs-codium.url = "github:nixos/nixpkgs?ref=91c9a64ce2a84e648d0cf9671274bb9c2fb9ba60";
    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { self, nixpkgs, nixpkgs-codium, fenix }: let
    inherit (nixpkgs) lib;
    pkgs = nixpkgs.legacyPackages."x86_64-linux";
    pkgs-codium = nixpkgs-codium.legacyPackages."x86_64-linux";
    fenixLib = fenix.packages."x86_64-linux";

    toolchain_sha = "sha256-W3A3rtdDaQW5yOvFr5JVTfngRUCKKUqPCPIW/3aH0nM=";

    rustToolchain = fenixLib.fromToolchainFile {
      file = ./rust-toolchain.toml;
      sha256 = toolchain_sha;
    };


    neededPackages = with pkgs; [
    ];
  in {

  
    devShells."x86_64-linux".codium = pkgs.mkShell {
      buildInputs = with pkgs; [
        bashInteractive
        rustToolchain

        perf
        samply
        bacon

        cargo-aoc

        (vscode-with-extensions.override {
          vscode = pkgs-codium.vscodium;
          vscodeExtensions = with pkgs.vscode-extensions; [
            rust-lang.rust-analyzer
            vadimcn.vscode-lldb
            gruntfuggly.todo-tree
            a5huynh.vscode-ron
          ];
        })
      ] ++ neededPackages;
      LD_LIBRARY_PATH="$LD_LIBRARY_PATH:${builtins.toString (pkgs.lib.makeLibraryPath neededPackages)}";

      shellHook = ''
        export SHELL="${pkgs.bashInteractive}/bin/bash"
      '';
      

      # env.RUST_SRC_PATH = "${rustToolchain.rust-src}";
    };
  };
}
