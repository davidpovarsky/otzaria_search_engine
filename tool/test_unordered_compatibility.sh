#!/usr/bin/env bash
# Build with two actual historical writers, then open their indexes in the
# current reader. Supply an empty scratch directory outside the repository.
set -euo pipefail
cd "$(dirname "$0")/../rust"
work="$(cd "${1:?pass a scratch directory}" && pwd)"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$work/target}"
hash_index() {
    (cd "$INDEX" && find . -type f ! -name '*.lock' -print0 | sort -z | xargs -0 sha256sum)
}
for rev in d5d59d1269bdf87fb0a6901cf31941726a0c699b 265a14ea54f959a3e266d6e8acfa3a3b98101d68; do
    echo "Writer $rev"
    mkdir "$work/$rev"
    git -C .. archive "$rev:rust" | tar -xC "$work/$rev"
    export INDEX="$work/index-$rev"
    cat > "$work/$rev/tests/schema_writer.rs" <<'RUST'
use search_engine::api::search_engine::*;
#[test]
fn write_schema_four() {
    let path = std::env::var("INDEX").unwrap();
    assert!(!std::path::Path::new(&path).exists());
    std::fs::create_dir(&path).unwrap();
    let mut engine = SearchEngine::new(&path);
    for (id,line) in ["גדול אור", "אור גדול", "גדול קטן אור", "אור"].iter().enumerate() {
        engine.add_document(id as u64, "ספר", "א", "/test", line, 0, false, "fixture", None, None, None).unwrap();
    }
    engine.commit().unwrap();
    drop(engine);
    let info = check_index_compatibility(path);
    assert!(info.compatible);
    assert_eq!(info.found_schema_version, Some(4));
}
RUST
    (cd "$work/$rev" && CARGO_TARGET_DIR="$work/target-$rev" cargo test --locked --test schema_writer)
    hash_index > "$work/$rev.before"
    UNORDERED_PINNED_INDEX="$INDEX" cargo test --locked --test unordered schema_four_reversal_and_distance
    hash_index > "$work/$rev.after"
    diff -u "$work/$rev.before" "$work/$rev.after"
done
