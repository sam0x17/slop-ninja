# Shared A on fresh source families

The October 26, 2026 experiment measured a shared text encoder on a source-family split. Its selected warm text residual had mean balanced Development involvement Brier 0.03791. The [frozen final Test](a-final-test.md) records the subsequent evaluation.


The [frozen final-Test evaluation](a-final-test.md) is complete. This page retains
Development evidence and the selection rationale; final quality and coverage
are reported separately. The selected model remains `warm_text`, and Test is
excluded from all further fitting and selection.

A subsequent Train expansion to 1,264 queries from 108 works completed all six
matched residual fits and Rust replays. It worsened Development involvement and
share performance; the earlier text-only selection remains current. The new
examples and fitted artifacts are retained. See the Train-expansion comparison
below; more data with a different domain mix is not a pure sample-count test.

A subsequent [source admission](a-training-data-admission.json) added 196
historical records from original V6 Train and 29 independent books, growing the
available source-work pool from 108 to 333. The books add works for five existing
writer profiles; individual writers in the other sources remain masked.
Three uncertain or editorially mixed editions were excluded. Exact sources,
rights, byte spans and cumulative duplicate checks are retained. The completed
comparison below left the earlier model selected before final Test opened.

## Source-size comparison

The three nested levels contain 845, 1,469 and 3,629 Train queries from 72, 132
and 333 independent works. Each retains the original 12 works at half the loss
mass; five added source strata receive one tenth each, with equal family and
observed-origin weights inside each stratum. All descendants follow their work.
Features, normalization, profiles, initialization, architecture, optimizer and
250-step budget are frozen. The table averages seeds 17/29/41 on the unchanged
288-query, 16-family Development population; Calibration alone fits temperatures
and attribution thresholds.

| Input and Train works | Balanced involvement Brier ↓ | Human FPR at 0.5 ↓ | Share MAE, points ↓ |
| --- | ---: | ---: | ---: |
| Earlier text residual, 12 | 0.03791 | 2.08% | 8.46 |
| Text, 72 | 0.05047 | 7.29% | 8.70 |
| Text, 132 | 0.04618 | 3.13% | 8.45 |
| Text, 333 | 0.04390 | 5.21% | 8.18 |

Full-data text known-generator top-1 reaches 80.21%, up from 77.21% for the
earlier selection (paired gain 2.99 points [1.17, 4.82]). Known-human top-1 is
30.16%, versus 31.15%; its interval includes zero. The small share-MAE gain over
the earlier selection also has an interval spanning zero. Conditional identity
metrics score documented roles even when predicted involvement is low; they do
not qualify attribution, open-set behavior or rare false-positive guarantees.
The source-size comparison measured origin, calibration, share, retrieval and fallback for each seed on Development and Calibration.

Final evaluation used the reserved works and generator with that frozen
sixteen-configuration, three-seed roster. No further model or threshold selection
may use that Test population.

## Data and experiment

The [public snapshot](../datasets/a-balanced-20261026-v1/README.md) contains 937
records from 54 independent source works: 215 Train queries, 288 Development,
414 Calibration and 20 independent reference excerpts. Twelve known-writer
Train references are present in the 929-record fitting/export population; eight
withheld-writer references remain separate from fitting and normalization.
Six known writers have independent works in each partition. Withheld writers
differ between Development, Calibration and reserved Test. Source works and
every descendant remain in one split.

Qwen3.6-35B-A3B and Phi-4-mini-instruct generated comparable scratch, requested
20%, requested 60%, and full-rewrite examples. Gemma-3-4B-it is Calibration-only;
Mistral-7B-Instruct-v0.3 is reserved for Test. Exact quantizations, weight hashes,
runtime/sampler identities and source rights are retained. Generation produced
829 of 832 planned non-Test outputs; three failed Phi scratch tasks remain
explicit exclusions. No detector selected generated outputs.

Share targets count final words inside exact generated replacement spans divided
by all final words. Original/replacement/assembled bytes and bounds are retained.
Requested rewrite percentage is not the target. A complete source-conditioned
rewrite remains mixed history even at 100% replacement share. Pangram outputs
are observations, never labels. There are 96 fractional Train targets; all 215
Train queries supervise origin and share, 168 supervise human identity, and
191 supervise generator identity. Missing contributor targets are masked.

## Development quality

Involvement Brier below uses the declared family-and-origin balancing. Human FPR
uses cutoff 0.5 and 32 human excerpts from 16 works. Share MAE uses natural
equal-family weights and measured span targets. Ranges include every seed.

| Candidate | Involvement Brier ↓ | Human FPR ↓ | Share MAE, percentage points ↓ |
| --- | ---: | ---: | ---: |
| Frozen V6, unchanged historical calibration | 0.13809 | 12.5% | Not provided |
| Text-only joint | 0.04103–0.04626 | 6.3–9.4% | 12.66–13.41 |
| Uniform three-origin prior | 0.22222 | 100% | Untrained diagnostic |

## Function-preserving V6 comparison

| Warm-start candidate | Balanced involvement Brier ↓ | Human FPR at 0.5 ↓ | Share MAE, points ↓ |
| --- | ---: | ---: | ---: |
| V6 + text-only residual | 0.03664–0.03910 | 0–3.1% | 8.27–8.73 |

Warm text known-writer top-1 is 30.4–31.5%, known-generator top-1 is 76.2–78.1%,
and independent known-writer retrieval is 25.6–29.2%. Conditional identity remains
weak: known-human fallback is 89.3–95.8%, and known-generator fallback is
73.0–80.5%. These are not customer-profile or open-generator qualifications.

The representative warm text adapter/heads occupy 1,811,040 bytes as loaded Rust
f64 numeric weights, including normalization; exported JSON is 6,886,569 bytes.
Head-only p50/p95 latency is 0.076/0.082ms. Its maximum replay difference is
0.0000187 percentage points. These measurements exclude the unchanged roughly
598MB ModernBERT weight dependency, tokenizer and first-time encoder execution.
The [full Rust CPU path](../inference/a-v6-cpu/QUALIFICATION.md) now passes a
fixed synthetic suite for this selected text artifact. Cloudflare execution
remains unqualified; head-only timing does not represent full inference.

## Selected residual single-task controls

The [matched adaptation controls](a-residual-controls-results.json) compare the
selected text residual's existing joint fits with three origin-only and three
attribution-only fits. Data, architecture, frozen V6 initialization, Train
weighting, seeds and 250-step budget match. Origin-only selects checkpoints by
Dev involvement Brier; attribution-only selects by Dev conditional supervised
cross-entropy and fits no origin temperature. All controls inherit V6's prior
origin supervision, so this measures adaptation tradeoffs rather than training
independent representations from scratch. Unused heads are frozen and marked
untrained; the controls are not complete A candidates or selection inputs.

Origin-only balanced Dev Brier is 0.03817–0.03984, versus joint's
0.03664–0.03910. Joint-minus-origin-only averages −0.00112, with 95% family
interval [−0.00378, +0.00149]: a detection gain is uncertain. Joint human top-1
improves by 2.38 percentage points [−3.17, +7.34] over attribution-only, also
uncertain. Known-generator top-1 improves by 5.34 points [+2.34, +8.59], comparing
joint's 76.2–78.1% against attribution-only's 70.7–72.7%. Sharing supervision
helps generator classification on these Development families; it does not
establish a general mutual benefit, stronger writer identification, or parity.

All six new fits passed the unchanged 929-input initial-origin gate and twelve
Dev/CAL Rust replays. Twenty-six synthetic Python tests and six focused Rust
loader tests passed, including inactive-head behavior, protocol binding,
cross-language replay and bit-identical default-joint synthetic updates against
the frozen earlier trainer. Six summary tests also passed. Artifacts and source
snapshots remain in ignored `train-scale/controls-selected-v1/`. No new detector
calls or final-Test reads occurred; selection remains the earlier joint text
residual. New independent data remains necessary.

## Train-expansion comparison

The [cumulative augmentation snapshot](../datasets/a-train-augmentation-20261026-v1/README.md)
adds 1,049 admitted examples from 96 historical V6 Train roots: 96 human proxies
and 953 generated descendants. All 960 generation tasks are accounted for;
seven duplicate or unchanged outputs were excluded before fitting. The original
215 Train queries remain, giving 1,264 queries from 108 source families, including
669 fractional-share targets. Individual authors of the added sources are
unestablished, so their human-attribution targets remain masked. The new data do
not expand the six known writer profiles. Frozen Development (288), Calibration
(414) and independent reference (12) inputs remained unchanged; Test was
unopened during this comparison. Original V6 exposure remains explicit.

All 1,978 inputs passed the initial V6 probability check (CPU maximum error
2.07e-7, tolerance 1e-6); every fit also passed on its CUDA training device.
Vocabulary, normalization, architecture, initialization, three seeds and 250
full-batch optimizer steps match the earlier residual experiment. Source-family
and within-family origin balancing is unchanged. This adds different domains
and rewrite histories as well as more examples, so it cannot isolate dataset
size as the cause. The [training expansion excerpt](a-train-scale-results.json) records the three text-only fits, their paired family intervals, metrics and artifact hashes.

| Training population and input | Balanced involvement Brier ↓ | Human FPR at 0.5 ↓ | Share MAE, points ↓ |
| --- | ---: | ---: | ---: |
| Original Train, text residual | 0.03664–0.03910 | 0–3.1% | 8.27–8.73 |
| Expanded Train, text residual | 0.07354–0.08332 | 12.5–18.8% | 10.40–11.30 |

## Fixed source-mixture comparison

Uniform family weighting made the original 12 works only 12/108 (11.1%) of Train
loss mass after adding 96 works. One predeclared 50/50 original/added cohort
weighting was tested, with equal family and observed-origin weights inside each
cohort. All 1,264 examples, numeric inputs, supervision, initialization, seeds and
250 optimizer steps remain identical to the expanded comparison. Dev/CAL weights
are unchanged. Missing-target masks renormalize each task separately; all named
human supervision still comes from original Train. No ratio sweep was performed.

| Expanded Train weighting and input | Balanced involvement Brier ↓ | Human FPR at 0.5 ↓ | Share MAE, points ↓ |
| --- | ---: | ---: | ---: |
| Uniform family, text | 0.07354–0.08332 | 12.5–18.8% | 10.40–11.30 |
| 50/50 cohorts, text | 0.04517–0.04830 | 6.3–9.4% | 8.43–8.96 |

The [mixture comparison](a-cohort-mixture-results.json) and the [comparison against original Train](a-cohort-mixture-original-results.json) give Development and Calibration results for each text-only seed. All 1,978 initial predictions again satisfy the unchanged V6 equivalence gate. Known-writer top-1 ranges
26.2–32.7% and known-generator top-1 77.7–80.5%. Selected epochs are 58–87, with
later overfitting still visible. The existing 702 paid observations were reused;
there were no extra Pangram calls. Exact protocols, weights, checkpoints and
per-row predictions are retained under ignored `train-scale/mixture-v1/` inside
the current task root. `run.sh` reproduces the fits; `final-evidence/` retains
the final aggregate reports, source snapshots and validation receipts. Eighteen
synthetic Python tests, six Rust summary tests, and rejection checks for unmarked
mixture fits and unmatched populations passed. Original observations are intact.

This isolates source weighting as one contributor to the regression. It does
not establish a sufficient dataset size: 108 works and repeated rewrites remain
limited, particularly for six named writers and 16 Development families. Further
growth should add independent works and established writers across balanced
genres, preserve whole-work splits, and retain learning curves. No number of
variants from the same source establishes independent generalization evidence.

## Pangram interpretation

All 702 exact Development/Calibration texts have permanently retained successful
Pangram observations: selector `pangram-4`, returned version `4.1`. Reuse audits
found no matching earlier text; exactly 702 distinct POSTs were made. Inputs,
intents, raw exchanges, task identities, timing and digests remain in ignored
storage. No quota-stop or uncertain request
occurred. No paid rerun is needed for these comparisons.

Pangram does not separately expose our AI-share and any-AI-confidence meanings.
Its raw nonhuman content fraction has **5.23-point MAE** against our measured
replacement-share convention, and zero observed human flags at 0.5. Our shared
models have not matched that share result. The conventions are not identical,
and zero flags among 32 excerpts is not a rare-FPR guarantee.

The isotonic fit combines tied CAL fractions, then uses weighted
pool-adjacent-violators with linear interpolation and clamped endpoints. Its
weights match the declared family/origin balancing. The option was added after
the original Development comparison was inspected, so this is an exposed
diagnostic, not an independently predeclared result. Intervals hold the fitted
CAL map fixed and exclude calibration-estimation uncertainty. This diagnostic
did not qualify Test inference. Nine synthetic tests cover weights, ties,
monotonicity, endpoint behavior and CAL/Development separation; all six legacy
default-mode replays are byte-identical. Neither proxy is a training label or
native Pangram confidence. Production histories and exact spans remain the ground
truth, and Pangram remains ahead on this comparison.

## Runtime and reproduction

Frozen V6 feature extraction took 28m41s with 1,142,536 KiB peak process RSS. The seed-17 numeric head took 0.062/0.065 ms at p50/p95 in Rust. First-request latency also includes tokenization and the encoder.

The [Development excerpt](a-balanced-baseline-results.json) covers the text heads, frozen V6, Pangram and the checkpoint selection. The [warm-start excerpt](a-warm-start-results.json) gives the three text-only fits and their paired estimates. Each excerpt records the SHA-256 of the original report and the JSON Pointer to each copied value. The dataset snapshot records source and generation provenance. Private fitted
weights and recovery artifacts stay under the recorded `a-parity-stage2-20261026`
task root's `new-cohort/`, including immutable extraction receipts, copied
trainer source, checkpoints, numeric contracts and Rust reference predictions.
