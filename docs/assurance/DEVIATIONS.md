# Deviations

Each rule of `docs/STANDARD.md` that a piece of work does not follow: the rule, why, the role that accepted it, and
until when. IDs run from `DEV-001` and are never reused. A rule broken with no row here is a finding.

| ID | Rule | Why | Accepted by | Until |
|---|---|---|---|---|
| DEV-001 | Section 7, Tests: a suite that misses a planted fault is not finished | A fact in a document (a hazard's sentence, a count, a quotation, a section number) has no test to catch a planted change. A checker who did not write it rereads each fact and reruns each count's recipe. The copy of HZ-1 to HZ-7 in `HAZARDS.md` is compared with the standard by reading | The Tech Lead | A check compares the hazard sentences, and each count in a document has a recipe that a check reruns |
| DEV-002 | Section 11: aim for under 200 changed lines a commit | In `tools/`, a reader of a file format lands in one commit with the first rule that reads it, since a reader with no user fails `deny(warnings)`; seven such commits run from 561 to 958 lines | The Tech Lead | These commits stay as they are; later work keeps to the aim |
| DEV-003 | Section 11: aim for under 200 changed lines a commit | In `verify/vectors/`, the Protobuf wire reader lands with the decoding that is its only user, and XXH64 with the rebuild that is its only user, since a reader with no user fails `deny(warnings)`; those commits are 1,346 and 605 lines | The Tech Lead | These commits stay as they are; later work keeps to the aim |
| DEV-004 | Section 11: aim for under 200 changed lines a commit | In `verify/bench/`, the case reader (646 lines, most of them its tests), the measurement (499) and the fetch lifted from `verify/vectors/` (474) each land as one idea, since a part with no user fails `deny(warnings)` | The Tech Lead | These commits stay as they are |
