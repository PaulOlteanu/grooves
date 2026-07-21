{ pkgs, ... }:
{
  dotenv.enable = true;

  packages = [ pkgs.flyctl ];

  languages.rust = {
    enable = true;
    channel = "stable";
    components = [ "rustc" "cargo" "clippy" "rustfmt" "rust-analyzer" "rust-src" ];
  };

  services.postgres = {
    enable = true;
    listen_addresses = "127.0.0.1";
    initialDatabases = [ { name = "grooves-dev"; } ];
    initialScript = ''
      CREATE USER grooves SUPERUSER;
      ALTER USER grooves WITH PASSWORD 'groovesdevpassword';
    '';
  };
}
