# Reusable A data

Keep exact text, source-family relationships, production history, splits, rights and exposure records for each admitted document. Add independent works when expanding the corpus. Keep descendants together and preserve existing evaluation reservations.

Private corpora, fitted profiles and live provider records remain in ignored
`data/grammar-private/`. Redistributable publication snapshots use `datasets/`
only after rights and provenance checks. The original recovered V6 release and
its datasets remain immutable. Existing paid Pangram observations remain
permanent evidence; compression does not authorize replacement or deletion.

The completed encoder experiment's 4,157 Train queries from 357 works are
reconstructible from the [published training index](../datasets/a-retained-train-20261026-v1/training-reconstruction.json).
Its compressed membership preserves original fit order, text hashes, source
groups and all target/role masks, referencing four separately checksummed
snapshots. Public identity-index meanings are retained without private profile
vectors or weights. These are the original fitting inputs, not a new training
population; source licenses and historical/exposure caveats remain in each row.

Use private storage for fitted models and restricted evidence. The [Rust artifact store](../tools/artifact-store/README.md) packages immutable files and directory trees, transfers content-addressed bundles and checks restored bytes against their manifests. Keep a local copy until an independent remote restore succeeds.

Published dataset payloads are stored as lossless zstd throughout published Git
history. Their original decoded paths and checksums remain the compatibility
contract. Use the [Rust dataset storage utility](../tools/dataset-storage/README.md)
to verify archives or restore a snapshot before running existing readers.
The migration preserves split assignments, exposure records, decoded paths and checksums. Old commit IDs in frozen receipts are mapped in the [dataset history notes](dataset-history-compression.md).

Training JSONL, manifests, generation/span provenance and other immutable text
artifacts can also be archived byte-for-byte with Zstandard. Small index databases
remain queryable; active tensors and checkpoints need not be compressed if it
would slow fitting or save little. Keep original paths while live jobs, manifests
or recovery commands depend on them. No command here deletes source files.
