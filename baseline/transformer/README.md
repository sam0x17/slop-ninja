# B transformation baseline

B takes a source document and reference works in the requested voice. Its research objective is a revision that preserves the original claims, audience, and readability while improving resemblance to independent target-voice writing. Experiments must report the unchanged document alongside every candidate.

## Next experiment

Compare a raw-text revision model and an unchanged control on unseen authors and works. Freeze references, prompts, sampling budgets and scoring before inspecting results. Review the entire revised document for additions, omissions, altered confidence, copied passages and inconsistent terminology. Record the reason for each rejection. Evaluate target-voice resemblance and detector scores separately. See the [study design](SEARCH_DIRECTIONS.md) and [long-form evaluation](LONG_FORM.md).

## Earlier baseline

The [first prompt comparison](RESULTS_V1.md) produced eight revisions. Three passed editorial review. The other five changed meaning even though all eight improved the original style-distance metric. The [bounded edit-menu study](RESULTS_MENU_V1.md) reached 4.14% and 6.90% on its local detector, but neither selected passage met its joint Pangram target. These comparisons used synthetic fixtures and cannot establish performance on unseen authors.

The [document coverage protocol](PROTOCOL_DOCUMENT_V1.md) records exact text spans and overlapping detector windows. Its [synthetic coverage test](RESULTS_DOCUMENT_V1.md) processed 70,200 words with all 218 windows within the detector limit. This tested coverage only.

Historical baseline source, licensed fixtures and measured outputs are stored alongside their protocols. The experimental harness targets Linux and macOS. See the [platform requirements](../../docs/platform-support.md).
