{ pkgs, ... }:
{
  dotenv.enable = true;

  packages = [ pkgs.flyctl pkgs.sqlite ];

  languages.rust = {
    enable = true;
    channel = "stable";
    components = [ "rustc" "cargo" "clippy" "rustfmt" "rust-analyzer" "rust-src" ];
  };
}
