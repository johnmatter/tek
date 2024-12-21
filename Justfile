default:
  just -l

status:
  cargo c
  cloc --by-file src/
  git status

amend:
  git commit --amend
push:
  git push -u codeberg main
  git push -u origin main
tpush:
  git push --tags -u codeberg
  git push --tags -u origin
fpush:
  git push -fu codeberg main
  git push -fu origin main
ftpush:
  git push --tags -fu codeberg
  git push --tags -fu origin

transport:
  reset
  cargo run --bin tek_transport
transport-release:
  reset
  cargo run --release --bin tek_transport

arranger:
  reset
  cargo run --bin tek_arranger
arranger-release:
  reset
  cargo run --release --bin tek_arranger

groovebox:
  reset
  cargo run --bin tek_groovebox
groovebox-release:
  reset
  cargo run --release --bin tek_groovebox

sequencer:
  reset
  cargo run --bin tek_sequencer
sequencer-release:
  reset
  cargo run --release --bin tek_sequencer

mixer:
  reset
  cargo run --bin tek_mixer
track:
  reset
  cargo run --bin tek_track
sampler:
  reset
  cargo run --bin tek_sampler
plugin:
  reset
  cargo run --bin tek_plugin
