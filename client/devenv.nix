{ pkgs, ... }:
{
  languages.javascript = {
    enable = true;
    package = pkgs.nodejs;
    yarn.enable = true;
  };
  languages.typescript.enable = true;

  packages = [ pkgs.typescript-language-server ];
}
