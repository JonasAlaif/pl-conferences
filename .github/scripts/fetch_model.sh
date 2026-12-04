#!/usr/bin/env bash
# fetch_model.sh RELEASE DIR
#
# Downloads a model stored by the "Store a model in a release" workflow
# (model-vault.yml) from this repository's release RELEASE into DIR, joins
# any file that had to be cut into byte pieces (FILE.part-00, -01, ...:
# GitHub release assets must be under 2 GiB, and a single tensor can be
# larger), verifies every file against the manifest, and prints the path
# llama.cpp is to be started with (the first split; it finds the rest).
# Exits non-zero if anything is missing or does not match.
set -euo pipefail
release=$1
dir=$2
mkdir -p "$dir"
cd "$dir"
gh release download "$release" -R "$GITHUB_REPOSITORY" -D . --clobber >&2
for first in *.part-00; do
  [ -e "$first" ] || continue
  file=${first%.part-00}
  cat "$file".part-* > "$file"
  rm "$file".part-*
done
manifest=$(ls ./*.manifest.txt | head -1)
# The checksummed files are listed under "files:" (older manifests: "splits:").
section=files
grep -q '^files:' "$manifest" || section=splits
sed -n "/^$section:/,\$p" "$manifest" | tail -n +2 | grep '^  ' | sed 's/^  //' | sha256sum -c - >&2
load=$(sed -n 's/^load: //p' "$manifest")
[ -n "$load" ] || load=$(ls ./*-00001-of-*.gguf | head -1 | sed 's|^\./||')
echo "$dir/$load"
