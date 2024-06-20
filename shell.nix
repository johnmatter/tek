{pkgs?import<nixpkgs>{}}:pkgs.mkShell{
  nativeBuildInputs = with pkgs; [
    pkg-config
  ];
  buildInputs = with pkgs; [
    jack2
    lilv
    serd
    libclang
  ];
  VST3_SDK_DIR = "/home/user/Lab/Music/tek/vst3sdk/";
  LIBCLANG_PATH = "${pkgs.libclang.lib.outPath}/lib";
}
