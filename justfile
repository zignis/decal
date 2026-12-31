fmt:
    #!/usr/bin/env bash
    set -euo pipefail

    cargo +nightly fmt --all

    for dir in "{{justfile_directory()}}"/docs/{examples,playground,scenes}; do
        cargo +nightly fmt --all --manifest-path "$dir/Cargo.toml"
    done

clippy:
    #!/usr/bin/env bash
    set -euo pipefail

    cargo clippy --workspace --all-targets

    for dir in "{{justfile_directory()}}"/docs/{examples,playground,scenes}; do
        cargo clippy --workspace --all-targets --manifest-path "$dir/Cargo.toml"
    done

schema:
    cargo run --package decal-schema

run-example example="":
    #!/usr/bin/env bash
    set -euo pipefail

    examples_dir="{{justfile_directory()}}/docs/examples"

    if [[ -n "{{example}}" ]]; then
        cd "$examples_dir/{{example}}"
        cargo run
    else
        for manifest in "$examples_dir"/*/Cargo.toml; do
            (cd "$(dirname "$manifest")" && cargo run)
        done
    fi

publish:
    cargo publish --workspace
