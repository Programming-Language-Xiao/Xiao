#!/usr/bin/env bash
set -eu
p=/root/xiao25-native-current/docs/DevDocs/assets/25-label-fhook/entry-20261216/linux-baseline
for name in scalar table; do
  cmp "$p/$name.baseline.generated" "$p/$name.current.generated"
  sha256sum "$p/$name.baseline.generated" "$p/$name.current.generated"
  readelf -Ws "$p/$name.current.generated" | grep xiao-native-input
  cp "$p/$name.exe-compare.txt" /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/25-label-fhook/entry-20261216/linux-baseline/
done
