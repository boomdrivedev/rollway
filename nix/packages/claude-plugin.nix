# Rollway's Claude Code plugin: plugins/claude-code of the flake's own
# tree, copied whole, carrying the rollway package's revision and no
# version, so a host takes rollway and its plugin from one revision
# (plugins-come-from-the-tools-flake;
# a-build-names-its-revision-and-takes-nothing-from-outside-its-tree;
# no-file-of-a-tree-carries-a-version). boom's
# nix/packages/claude-plugin.nix as boom's change
# booms-flake-gives-boom-and-its-plugin-at-one-revision leaves it
# (boomdrivedev/boom 48c111ca), for Rollway, whose plugin has no hook.
{
  lib,
  stdenvNoCC,
  rollway,
  src,
}:
stdenvNoCC.mkDerivation {
  name = "rollway-claude-plugin";
  inherit src;
  dontUnpack = true;
  dontConfigure = true;
  dontBuild = true;
  installPhase = ''
    runHook preInstall
    cp -R "$src" "$out"
    chmod -R u+w "$out"
    runHook postInstall
  '';
  passthru = { inherit (rollway) revision; };
  meta = {
    description = "Rollway's Claude Code plugin: one skill that teaches an agent to read, propose and answer with Rollway";
    homepage = "https://github.com/boomdrivedev/rollway";
    license = [
      lib.licenses.mit
      lib.licenses.asl20
    ];
  };
}
