# Global Voices source selection

This record documents rights, author roles and limits of the Global Voices collection used in source discovery.

## Collection

The [frozen collection plan](../experiments/global-voices-transfer-v1/collection-plan.json)
selected twenty accounts before article extraction or model scoring. Candidates
came from the active English contributor directory with at least forty displayed
posts. We removed twelve organizational/shared accounts identified during the
metadata review: `publica`, `balkan-diskurs`, `civic-media-observatory`,
`global-voices-cross-post`, `cee`, `global-voices-portuguese`,
`guest-contributor`, `hong-kong-free-press`, `metamorphosis`, `nepalitimes`,
`open-caucasus-media`, and `prachatai`. Among the 31 remaining candidates, we
sorted SHA-256 of `gv-author-transfer-v1:` plus the profile URL and took twenty.
This samples accounts, not verified individual or unaided writers.

The Rust collector fetched two archive pages per account and joined their
writer/translator credits to WordPress content by exact story URL. Ordinary
WordPress author IDs alone omit the custom translator and coauthor roles.
Requests used at least ten seconds between starts, matching the saved
[robots policy](https://globalvoices.org/robots.txt); there were no retries or
redirects. The final extraction reused all 62 hash-checked saved responses and
made zero network requests.

We required a single matching `Written by` credit, a matching API author, public
unprotected publication, and 150–1,500 retained words. We excluded paragraphs
with quotation markers, explicit non-English language metadata, embedded content,
captions and other nonprose structure. Whole paragraphs remain separate; we did
not delete quotation fragments and join the remaining words into new sentences.
The filter is heuristic: it can miss indirect quotations, remove a writer's own
quoted terminology, and change the distribution being measured.

Before scoring, we corrected extraction of HTML line breaks, separated image
permission notices from article-origin notices, and removed a proposed
`category-english` requirement. Cached articles with a single English-page writer
can instead carry Czech or German language tags; those tags do not establish
original composition language. Taxonomy remains in local provenance. No
translator credit observed is weaker evidence than verified original authorship.

| Qualification | Count |
| --- | ---: |
| Account–article observations | 840 |
| Distinct publisher works | 820 |
| Provisionally eligible articles | 456 |
| Selected accounts with twelve eligible articles | 14 of 20 |
| Selected articles | 168 |
| Reference / query articles | 110 / 58 |

Exclusions overlap: 321 observations failed the sole-writer credit rule, 102
contained an article-origin notice requiring review, 97 had a different API
author, 59 failed retained-length bounds, and four shared extracted text with
another distinct work. The [account counts](../experiments/global-voices-transfer-v1/account-eligibility.json)
retain the six unselected accounts and missing-response fields.

For each qualifying account, we took the earliest twelve eligible articles
**within the two scanned pages**, not the writer's earliest twelve works.
They span 2014-11-18 through 2025-07-31 and contain 73,787 retained words,
153–1,376 per article, with median 384. The first approximately two-thirds of
distinct dates supply references; later whole dates supply queries. One writer
therefore has six references and six queries; the other thirteen have eight
and four. Every reference date precedes that writer's first query date.

## Implications for miner data

This screen establishes a usable local attributed-author sample. It does not
establish human-only origin labels or hundreds of qualified writers. The
publisher's default is CC BY 3.0, with attribution and item exceptions; excerpts
published in this repository carry that attribution in `NOTICE`. Source URLs, writer credits, extraction changes and
hashes appear in the [metadata-only manifest](../experiments/global-voices-transfer-v1/source-manifest.json);
article text and profiles remain ignored locally.
[Publisher attribution policy](https://globalvoices.org/about/global-voices-attribution-policy/).
