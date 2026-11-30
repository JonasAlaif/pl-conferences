# Maintenance status

This file is regenerated on every run from `state.json`. Each code marks a fallback path that worked but suggests the primary mechanism needs a look. Codes disappear once the primary path works again.

Last run: 2026-11-30 13:22 UTC

## E009

The page's TLS certificate was invalid and was ignored. Check whether the conference site moved; the source URL is in the JSON next to the calendar.

- `SPLASH/OOPSLA/2027/volunteer` (last seen 2026-11-23)

## E010

The Ollama registry now serves a different build for the pinned model tag (manifest digest changed). Re-run the accuracy harness (`cargo test --test live -- --ignored`) and update `MODEL_DIGEST` in `.github/workflows/scrape.yml` if results are still good.

- `(workflow)` (last seen 2026-11-30)

## Recent outcomes

| Conference-year | Outcome | Attempts | Last attempt | Note |
|---|---|---|---|---|
| `LICS/LICS/2027/cfp` | ok | 21 | 2026-11-30 | re-checking stored page https://www.conferences-computer.science/lics/2027/; looking for the location on https://www.conferences-computer.science/lics/; validation failed: round 1 author response dates are given but author_response_quote is null; quote the page or set them to null; round 1 notification is given but notification_quote is null; quote the page or set notification to null; round 1 notification 2027-06-21 is before an earlier date 2027-06-24; validation failed again: round 1 author response dates are given but author_response_quote is null; quote the page or set them to null; round 1 notification is given but notification_quote is null; quote the page or set notification to null; round 1 notification 2027-06-21 is before an earlier date 2027-06-24; 3 candidate link(s) for the call for papers of the LICS track of LICS 2027; looking for the submission site on https://www.conferences-computer.science/lics/2027/cfp/LiCS-2027.txt |
| `POPL/POPL/2027/cfp` | ok | 10 | 2026-11-30 | re-checking stored page https://popl27.sigplan.org/dates; 3 candidate link(s) for the call for papers of the POPL track of POPL 2027; looking for the submission site on https://popl27.sigplan.org/track/POPL-2027-popl-research-papers; validation failed: round 1 author_response_as_written "Mon 7 - Thu 10 Sep 2026" is not in the same entry as "As in previous years, authors will have a multi-day period to respond to reviews, as indicated in the Important Dates table."; the date belongs to a different line of the page. Use the date written next to "As in previous years, authors will have a multi-day period to respond to reviews, as indicated in the Important Dates table."; validation failed again: round 1 author_response_as_written "Mon 7 - Thu 10 Sep 2026" is not in the same entry as "As in previous years, authors will have a multi-day period to respond to reviews, as indicated in the Important Dates table."; the date belongs to a different line of the page. Use the date written next to "As in previous years, authors will have a multi-day period to respond to reviews, as indicated in the Important Dates table." |
| `SPLASH/OOPSLA/2027/volunteer` | notfound | 6 | 2026-11-23 | model found no plausible search hit; trying them in the engine's order; https://splashforward.org/student-volunteer-opportunities/ is not about SPLASH 2027 (OOPSLA); https://splashe14.com/volunteers/ is not about SPLASH 2027 (OOPSLA) |
| `CAV/CAV/2027/volunteer` | notfound | 6 | 2026-11-23 | model found no plausible search hit; trying them in the engine's order; https://www.cavavolunteer.org/cava is not about CAV 2027; https://cavscare.org/champions/ is not about CAV 2027 |
| `PLDI/PLDI/2027/volunteer` | notfound | 6 | 2026-11-23 |  |
| `LICS/LICS/2027/volunteer` | notfound | 5 | 2026-11-23 |  |
| `ICFP/ICFP/2027/volunteer` | notfound | 6 | 2026-11-23 | 3 candidate link(s) for the page explaining how students apply to be student volunteers at ICFP 2027; following link https://icfp27.sigplan.org/profile/martlubbers; following link https://icfp27.sigplan.org/profile/darshalshetty; following link https://icfp27.sigplan.org/signup |
| `ETAPS/ESOP/2027/volunteer` | notfound | 6 | 2026-11-23 |  |
| `ETAPS/ESOP/2027/cfp` | ok | 10 | 2026-11-19 | re-checking stored page https://etaps.org/2027/cfp/; 3 candidate link(s) for the call for papers of the ESOP track of ETAPS 2027; looking for the submission site on https://etaps.org/2027/esop; submission site https://esop27.hotcrp.com/ taken from https://etaps.org/2027/esop |
| `ETAPS/TACAS/2027/cfp` | ok | 5 | 2026-11-19 | re-checking stored page https://etaps.org/2027/cfp/; 1 candidate link(s) for the call for papers of the TACAS track of ETAPS 2027; looking for the submission site on https://etaps.org/2027/tacas; https://etaps.org/2027/conferences/tacas/ is not about ETAPS 2027 (TACAS) |
| `ICFP/ICFP/2027/cfp` | ok | 10 | 2026-11-19 | re-checking stored page https://icfp27.sigplan.org/; 2 candidate link(s) for the call for papers of the ICFP track of ICFP 2027; looking for the submission site on https://icfp27.sigplan.org/track/icfp-2027-icfp-papers; submission site https://icfp27.hotcrp.com taken from https://icfp27.sigplan.org/track/icfp-2027-icfp-papers |
| `PLDI/PLDI/2027/cfp` | ok | 11 | 2026-11-19 | re-checking stored page https://pldi27.sigplan.org/; validation failed: round 1 author_response_start 2027-02-16 is before an earlier date 2027-04-15; validation failed again: round 1 author_response_start 2027-02-16 is before an earlier date 2027-04-15; stored page yields no deadlines; searching |
| `SPLASH/OOPSLA/2027/cfp` | ok | 11 | 2026-11-19 | re-checking stored page https://conf.researchr.org/track/splash-2027/splashoopsla2027; validation failed: round 2 notification 2027-07-30 is not the first decision after the author response: between the author response and that date the page lists "Fri 2 Jul 2027 / Author Notification (Round 2)". Use that entry's date as the notification (quote it), unless it is not a decision sent to authors |
| `CAV/CAV/2027/cfp` | ok | 11 | 2026-11-19 | re-checking stored page https://conferences.i-cav.org/2027/; 5 candidate link(s) for the call for papers of the CAV track of CAV 2027; looking for the submission site on https://conferences.i-cav.org/2027/cfp/ |
| `POPL/POPL/2027/volunteer` | ok | 6 | 2026-10-29 | re-checking stored page https://popl27.sigplan.org/track/POPL-2027-student-volunteers |
| `ETAPS/TACAS/2026/cfp` | ok | 1 | 2026-09-17 | 5 candidate link(s) for the call for papers or important dates of the TACAS track of ETAPS 2026; following link https://etaps.org/2026/cfp; dropped the conflicting statement "TACAS mandatory artifact submission deadline: October 30, 2025": it is a "other" date, not the paper deadline |
| `SPLASH/OOPSLA/2026/cfp` | ok | 8 | 2026-09-17 | re-checking stored page https://2026.splashcon.org/track/oopsla-2026 |
| `SPLASH/OOPSLA/2026/volunteer` | ok | 1 | 2026-09-16 | trying volunteer link https://2026.splashcon.org/track/splash-issta-2026-student-volunteers from the conference page; model picked link https://conf.researchr.org/committee/splash-issta-2026/splash-issta-2026-student-volunteers-student-volunteer-committee as the application form or sign-up page where students apply to be student volunteers at SPLASH 2026; not a general information page |
| `LICS/LICS/2026/cfp` | ok | 1 | 2026-09-16 | https://lics.siglog.org/ is not about LICS 2026 |
| `ETAPS/ESOP/2026/cfp` | ok | 1 | 2026-09-16 |  |
| `CAV/CAV/2026/cfp` | ok | 1 | 2026-09-15 |  |
| `CAV/CAV/2026/volunteer` | notfound | 1 | 2026-09-15 | trying volunteer link https://submissions.floc26.org/cav/ from the conference page; fetch https://submissions.floc26.org/cav/ failed: GET https://submissions.floc26.org/cav/: HTTP 403 Forbidden; https://taoscav.org/volunteer is not about CAV 2026; fetch https://i-cav.org/cavlinks/who-are-we/ failed: GET https://i-cav.org/cavlinks/who-are-we/: HTTP 404 Not Found; fetch https://www.cavscare.org/champions-of-the-community failed: GET https://www.cavscare.org/champions-of-the-community: HTTP 404 Not Found |
| `ICFP/ICFP/2026/cfp` | ok | 1 | 2026-09-15 | following link https://icfp26.sigplan.org/; following link https://icfp26.sigplan.org/track/icfp-2026-icfp-papers |
| `ICFP/ICFP/2026/volunteer` | ok | 1 | 2026-09-15 | trying volunteer link https://icfp26.sigplan.org/track/icfp-2026-icfp-volunteers from the conference page |
| `PLDI/PLDI/2026/cfp` | ok | 1 | 2026-09-15 | following link https://pldi26.sigplan.org/attending/Information-for-Presenters |
| `PLDI/PLDI/2026/volunteer` | ok | 1 | 2026-09-15 | trying volunteer link https://pldi26.sigplan.org/track/pldi-2026-student-volunteering from the conference page |
| `POPL/POPL/2026/cfp` | ok | 1 | 2026-09-15 | following link https://conf.researchr.org/track/POPL-2026/POPL-2026-popl-research-papers |
| `POPL/POPL/2026/volunteer` | ok | 1 | 2026-09-15 | trying volunteer link https://popl26.sigplan.org/track/POPL-2026-student-volunteers from the conference page |
