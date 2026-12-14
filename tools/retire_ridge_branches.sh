#!/usr/bin/env bash
# User-authorized cleanup of this campaign only; never delete an unmerged tip.
set -euo pipefail
test "$(git rev-parse HEAD)" = "$ONEIRIC_SOURCE"
test "$(git ls-remote --heads origin refs/heads/main | cut -f1)" = "$ONEIRIC_SOURCE"
leases=()
deletions=()
while read -r expected branch; do
  ref="refs/heads/$branch"
  actual="$(git ls-remote --heads origin "$ref" | cut -f1)"
  if [[ -z "$actual" ]]; then continue; fi
  if [[ "$actual" != "$expected" ]] || ! git merge-base --is-ancestor "$expected" "$ONEIRIC_SOURCE"; then
    printf 'Retaining moved or unmerged branch: %s\n' "$branch"
    continue
  fi
  leases+=("--force-with-lease=$ref:$expected")
  deletions+=(":$ref")
done <<'BRANCH_TIPS'
431d411f0c29944c07127c6f49b7510651eacb97 work/chorus-observatory
2e42143ecb0b104cba10b2f6fc6df45a91361969 work/chorus-positive-control
9a8f6841531124571a6905f494080bb8f454cf61 work/chorus-ridge
bdd940bae9a4ad06cdfd08841acf17faabf0c5f6 work/chorus-three-shores
a9e4e959ee2327c98a9cede35ef0cd68392f0fac work/evidence-ledger
3c347ac75e13dc0bbdd13a684fc061e7701f1244 work/ridge-evidence-desk
c1fcd2d7c357d76ed81d86b1efda9504dcdd8328 work/ridge-ledger
db4c5bdd4da13d041e43ee29b53d2be359d265d5 work/ridge-observatory
39e48b03d3cb2d16d9e29f05c97f6717104bdaf8 work/ridge-window
0db63f77a5a05d94c32e0a7cb27e501adb3703d2 work/yoked-chorus
BRANCH_TIPS
if (( ${#deletions[@]} )); then
  git push --atomic "${leases[@]}" origin "${deletions[@]}"
fi
git ls-remote --heads origin
