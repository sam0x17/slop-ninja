# SlopNinja starter A numeric baseline

This crate provides the numeric origin baseline, shared inference contract and data preparation tools for detector training. The [public A recipe](../../../docs/testnet/training-guide.md) builds deployable text artifacts. The [frozen final Test](../../../docs/a-final-test.md) reports the October comparison.

The public API is `Contract::identity`, `validate_export`, `fit`, `predict`, and
`evaluate`. `fit` returns `FitOutcome::Unavailable` rather than inventing labels
when the identical eligible rows lack the configured minimum groups/classes.
`predict` accepts only `NumericInput`; its serde schema rejects prose fields.

The crate is registered as `crates/grammar-a-baseline` in `grammar/Cargo.toml`.
This crate does not require changes to the native vector or detector crates.
Build and run the synthetic tests on build-host in the coordinator's capped,
zero-swap build job, using this checkout's own build directory:

```sh
cargo test --manifest-path grammar/Cargo.toml -p grammar-a-baseline
```

## Frozen V6 residual warm start

The text model uses 768 V6 activations and pads its input with 1,820 zero coordinates to reproduce the released head dimensions. Train normalization applies inside the residual branch. A 64-unit tanh hidden layer projects back to 768 dimensions, and the raw V6 vector bypasses the residual. Origin, share and attribution use the resulting common vector. The [frozen final Test](../../../docs/a-final-test.md) reports held-out measurements. The [Rust CPU oracle](../../../inference/a-v6-cpu/README.md) documents exact runtime inputs and outputs.

## Cumulative Train extensions

Group source works and their descendants before splitting. Bind each source bundle and roster to the exact text, provenance, feature normalization and serving artifact. Reuse only compatible frozen embeddings. Use new development and evaluation families after an inspected holdout. The [balanced baseline](../../../docs/a-balanced-baseline.md) and [encoder adaptation](../../../docs/a-encoder-adaptation.md) describe the resulting comparisons.

## Frozen input contract

See the [shared contract](SHARED_CONTRACT.md) for versioned numeric inputs, output ranges and document-head semantics. The current public training recipe consumes raw text.

## Export boundary and leakage checks

Keep fitted parameters and source text outside the reference package except for releasable model weights. The package scanner and fixed synthetic control cases check the export boundary. See the [artifact specification](../../../docs/testnet/artifact-spec.md) for the exact file schemas.

## Public A recipe tools

The [public training recipe](../../../docs/testnet/training-guide.md) uses
four examples of this crate. `public_a_bundle` builds a trainer bundle from
the published dataset snapshots named in
`grammar-eval/python/public_a/recipe.json` (rule
`slop_ninja_a_public_bundle_v1`; Test and reference files are never opened).
`prepare_full_a_contract --roster FILE` writes a contract whose AI roster is
the fixed list in FILE rather than the Train generator labels; every
positive-weight Train label must be in it. `fit_full_a_normalization` and
`calibrate_full_a` run unchanged.
