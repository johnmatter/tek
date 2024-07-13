default:
  just -l
status:
  cargo c
  cloc --by-file src/
  git status
