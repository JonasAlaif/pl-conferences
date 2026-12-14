# pl-conferences

Important dates for programming-languages conferences, collected automatically
every week by a small local language model running on a GitHub Actions runner,
and published as calendar files.

**Subscribe to everything:** add this URL to your calendar app as a subscription:

```
https://raw.githubusercontent.com/JonasAlaif/pl-conferences/main/all.ics
```

Or in one click: [add to Google Calendar](https://calendar.google.com/calendar/r?cid=d2ViY2FsOi8vam9uYXNhbGFpZi5naXRodWIuaW8vcGwtY29uZmVyZW5jZXMvYWxsLmljcw)
(Google fetches the feed from the site, which is republished on every run) ·
[webcal link](webcal://jonasalaif.github.io/pl-conferences/all.ics) for Apple
Calendar and others.

Per-conference calendars live under `conferences/<CONF>/<TRACK>/<YEAR>/` as
`conference.ics` (conference dates and location), `cfp.ics` (submission
deadline, rebuttal, notification per round, with the submission site linked)
and `volunteer.ics` (student-volunteer application deadline with the sign-up
page linked), each next to the JSON the model produced and the page it came
from.

<!-- maintenance:start -->
Last run: 2026-12-14. **Maintenance codes active: E002, E008, E009** - see [MAINTENANCE.md](MAINTENANCE.md).
<!-- maintenance:end -->

## The site

Every run regenerates **https://jonasalaif.github.io/pl-conferences/** from
the data in this repository: upcoming dates, one row per conference-year with
its deadlines, conference dates, volunteer deadline and links (call for
papers, submission site, sign-up page, per-year `.ics` files), and the
calendar subscription. The page is in `docs/` and deployed by the workflow.

## How it works

1. `conferences.json` lists each conference, its research-paper track and the
   first year to collect. It is the only hand-edited file. A conference with
   several tracks (ETAPS: ESOP, TACAS) is listed once per track; the first
   entry is its primary track, whose records supply what belongs to the
   conference rather than a track (its dates and the student-volunteer
   deadline), and only the primary track searches for the volunteer page.
2. For every conference and every year up to next year that has no result yet
   (a bounded batch per run), the pipeline searches the web (DuckDuckGo, Brave and Bing HTML result pages,
   no API keys), asks the model what each hit is (the page looked for, another
   page of the conference site, a mailing-list copy, a listing site, an upload
   system, another year, unrelated: a classification, since ranking a list
   is beyond a small model), tries the hits in that order, converts the page
   to Markdown and asks the model for the dates as schema-constrained JSON.
   A track with a name of its own (TACAS at ETAPS) is looked for by its own
   page, not the conference's joint call.
   If the chosen page has no deadline, the model picks a link to follow.
   For every date the model must first quote the words on the page and copy
   the date exactly as written there; validation checks that the two sit in
   the same entry of the page (same or adjacent line), which stops a small
   model from pairing a label with a neighbouring row's date on dense tables.
   Links work the same way: for the submission site and the volunteer
   sign-up form the model quotes the words that name them, and the URL is
   kept only if it is written in that quote or is the target of a link whose
   anchor text sits in it ("Apply here" resolves to the form behind "here").
   The model is never asked to pick a link from the page's link list.
3. Dates are checked for consistency (ordering, year, calendar validity); on
   failure the model gets one corrective retry. One extraction yields two
   records with separate lifecycles: `conference.json` (dates, location) and
   `cfp.json` (deadlines, submission details and link). Each is written with
   its calendar, the fetched page (`*.html`) and the Markdown the model saw
   (`*.md`), and committed. A page with only the conference dates still
   produces the conference record; deadlines keep being looked for.
4. Every conference-year has a stage derived from its data and the date:
   *future* (nothing known), *conference announced* (dates and location, no
   deadlines yet), *deadlines available* (shown on the site as *submission
   upcoming* while the last round's deadline is ahead, then *under
   review*), *conference upcoming* (the last round's
   notification has passed, so the deadlines are final) and *happened*.
   Conference dates stay active until the conference is over, deadlines
   until the last round's notification. Missing parts are looked for first (a search that
   found nothing is repeated after a week); stored parts are re-checked
   every two weeks, each starting from its stored source page: if a value
   changed, the JSON keeps a history entry and the calendar event says
   "Changed <date>: was <old>". Archived parts are never touched again.
   Volunteer pages open late, so that pass stays active until the conference
   has happened or the application deadline has passed; a negative result is
   retried after three weeks.
5. Anything that worked only through a fallback is flagged with a maintenance
   code in [MAINTENANCE.md](MAINTENANCE.md) (regenerated every run) and in the
   affected calendar entry, so the repository can be fixed before the fallback
   also breaks. Failures are retried monthly until the year is over, then
   abandoned; nothing needs manual clean-up. Runs are twice weekly and
   bounded, so a failed attempt is retried within days. A model answer that cannot be
   parsed, or an error on one conference, only skips that conference-year;
   three errors in a row abort the run, and whatever was written is still
   committed.

Maintenance codes: E001 fallback search backend used (primary parsed
nothing), E002 no search backend answered (URLs derived from earlier
editions or guessed by the model), E004 a page needed headless Chrome and
Chrome was missing or failed, E006 conference-year
not found three runs in a row after its year began, E007 llama.cpp or the
model fetched from a fallback source because this repository's own copy was
missing or damaged, E008 primary search backend throttled the runner, E009
invalid TLS certificate ignored.

### The model and llama.cpp are kept in this repository

A run depends on GitHub only. The model is stored as assets of a release of
this repository, made once by the "Store a model in a release" workflow
(`.github/workflows/model-vault.yml`): GitHub release assets have no limit
on total size or bandwidth, but each file must be under 2 GiB, so the model
is kept in llama.cpp's split format (`NAME-00001-of-0000N.gguf`, ...), which
llama.cpp loads directly, with a manifest of checksums. That workflow also
checks, tensor by tensor, that the splits hold exactly the model they were
made from (`.github/scripts/same_gguf.py`). The pinned CPU build of
llama.cpp is copied into a release of its own by the scrape workflow's plan
job the first time it is used. Each worker downloads both from these
releases (about a minute for the model) and verifies the checksums; only if
a release is missing or damaged does it fall back to the original source at
the pinned version, and the run is flagged E007. GitHub's cache would not
do: its 10 GB per repository is smaller than the model, and quantised
weights barely compress (zstd leaves 89%).

Model: [Qwen4-35B-A3B](https://huggingface.co/unsloth/Qwen4-35B-A3B-GGUF)
(35B parameters, 3B used per token) in Unsloth's 2-bit UD-IQ2_XS
quantisation, run by [llama.cpp](https://github.com/ggml-org/llama.cpp)'s
`llama-server`, CPU only, with structured output through its JSON-schema
`response_format`. The pipeline talks to the server at `PLC_LLM_URL`
(default `http://localhost:8080`); `PLC_MODEL` is the name recorded with each
extraction. Other knobs: `PLC_SEARCH_GAP` for the seconds between
search-engine requests, `PLC_NO_SEARCH=1` to exercise the no-search-engine
fallbacks (URLs derived from earlier editions, then model guesses, then
link-following). Each invocation attempts at most `PLC_MAX_ITEMS`
conference-years, discovery of missing data before re-validation of stored
data and the least recently attempted first, stops starting new ones after
`PLC_TIME_BUDGET_MIN` (default 180) minutes, and fetches at most six pages
per attempt; the rest waits for the next run. This keeps every worker far
from the job timeout, lets a backlog (a new conference in
`conferences.json`, a new year) drain over a few weeks, and means
re-checking this year's conferences can never crowd out next year's calls
for papers.

Why this model: it was compared with Gemma 4 26B-A4B (Google's 4-bit
quantisation-aware build) and the previous Qwen3.5-4B. All three pass the
accuracy harness; Qwen4 wrote the most complete and accurate submission and
volunteer descriptions on the stored pages (Gemma condensed more but garbled
rules for joint calls), and on the runner it reads pages about 1.6 times
faster than Gemma. Larger quantisations of it do not fit: the main weights
must stay in the runner's page cache.

The workflow runs one worker per conference in parallel (`--conference NAME`,
`PLC_MAX_ITEMS` 2: this year and next). Workers never touch git; each
uploads its own `conferences/NAME/` directory and its `state.json` as an
artifact, and a single gather job copies the (disjoint) directories together,
merges the state files newest-attempt-wins (`pl-conferences merge-state`),
rebuilds the outputs (`pl-conferences regenerate`) and makes the one commit.
A workflow-level concurrency group keeps two runs from overlapping, so the
only thing that can race the push is a person pushing during a run, which
the gather job handles by rebasing and retrying. `PLC_THINK=1`
enables the model's built-in reasoning; it is off (and the server is started
with `--reasoning off`) because on a CPU thinking costs minutes per page and
the harness showed no accuracy gain.

Resources, measured on runners (16 GB, 4 vCPUs): the model is about 23 GB
on disk, 12 GiB of main weights and a 10.7 GiB n-gram table. llama.cpp maps
the files into memory instead of loading them, keeps the main weights in
the page cache and reads rows of the n-gram table from disk as they are
needed; the server's own memory stays near 0.9 GB, at least 14 GB stays
reclaimable, nothing is swapped, and while a page is read the disk reads
stay under 2 MiB/s with the CPU 99% busy. Weight repacking (llama.cpp's
default, a faster layout for the CPU) is switched off: the repacked copy is
memory that cannot be reclaimed, and on this runner it ended in heavy
swapping. GitHub gives runners different processors: pages are read at 20
tokens/s on the slower ones and 33 on the faster, and answers written at
5-6 tokens/s, so a call-for-papers page (up to about 6K tokens after
cleaning and budgeting: programme, paper lists and committees are dropped
first) costs 2-5 minutes and a conference-year (search, pages, link
choices, volunteer pass) about 10-30 minutes. Fetching and verifying the
model takes each worker 3-5 minutes. Hence one worker per conference in
parallel, twice a week, two conference-years per track, against a
330-minute job timeout.

## Things to know

- Every calendar entry opens with a note that it was extracted by a language
  model and links the page it came from; treat the source as authoritative.
  If a page states two different dates for the same deadline, the entry
  quotes the other statement as a note.
- A calendar application keeps the copy of an event it already has unless
  the feed says the event was revised. `calendar-state.json` records what
  was last published for every event (a hash of its title, description,
  location and dates); when that changes, the event's `SEQUENCE` goes up and
  its `LAST-MODIFIED` and `DTSTAMP` move to the time of the run, while its
  `UID` stays, so subscribers see the event change instead of keeping the
  old one or getting a second one. Unchanged events are written byte for
  byte as before. Google Calendar fetches a subscribed feed about once a
  day, so a change takes up to a day to appear there.
- Deadlines are filed under the track, which is what one submits to
  (`[OOPSLA 27] R1 Submission Deadline`, `[ESOP 27] Rebuttal`); the
  conference dates and the volunteer deadline under the conference
  (`[SPLASH 27] Conference`). When the two names differ, the description says
  which conference a track belongs to, or where a conference's deadlines are
  filed.
- A page that lists the same label twice can defeat the model: OOPSLA's
  dates list has two "Author Notification (Round 2)" entries (the second is
  the decision on revised papers) with the revision deadline between them,
  and a small model settles on the wrong one however it is asked. Two rules
  on the dates settle it instead: a round's notification must precede the
  next round's deadline, and the notification is the first dated entry after
  the author response in the same list (an entry of the same track dated
  between the two means a later decision was chosen). A re-read that
  disagrees while the page still states the stored date keeps the stored
  date rather than flip-flopping.
- Search result pages are fetched with the system's `curl` and a User-Agent
  that names this repository, not with the program's own HTTP client.
  Measured from GitHub's runners (one client per fresh runner), DuckDuckGo
  answered the program's client with its "bots use DuckDuckGo too" challenge
  36 times out of 36, whatever the TLS library, HTTP version or User-Agent,
  and served curl 36 times out of 36. A challenge or a throttling status is
  never worked around: the engine is left alone for a while and the next one
  is asked (E008, E001). `pl-conferences search "<query>"` shows which engine
  answers.
- The workflow's commit favours the run's files over concurrent hand edits to
  the same files (`git pull --rebase -X theirs`); edit `state.json` or a record
  by hand only between runs.
- Runs are twice a week partly because GitHub evicts caches unused for seven
  days: a monthly cadence would rebuild the program from scratch every time.
- Renaming a conference or track in `conferences.json` changes the calendar
  UIDs, so subscribers see the events twice; prefer adding a new entry.
- Maintenance codes: see [MAINTENANCE.md](MAINTENANCE.md); E011 marks a
  conference-year that errored in two consecutive runs.

## Running locally

The pipeline needs a running `llama-server` with the model. Get the model
from this repository's release (as the workflow does) or from the hub, and
a llama.cpp build with Qwen4 support (b12973 or later; Unsloth Studio
bundles one under `~/.unsloth/llama.cpp`):

```bash
GITHUB_REPOSITORY=JonasAlaif/pl-conferences .github/scripts/fetch_model.sh model-Qwen4-35B-A3B-UD-IQ2_XS ~/models/qwen4
```

```bash
llama-server -m ~/models/qwen4/Qwen4-35B-A3B-UD-IQ2_XS-00001-of-00008.gguf -c 16384 -np 1 -fa on --no-repack --cache-ram 0 --reasoning off --port 8080
```

```bash
cargo run --release -- --conference POPL --year 2026 --dry-run
```

Add `--device none -ngl 0 -t 4` to the server to run on the CPU only, as on
the runner.

`--dry-run` searches, extracts and logs everything but writes nothing.
Without it the run writes into `conferences/`, `all.ics`, `state.json`,
`MAINTENANCE.md` and the tables in this README. `--root DIR` points at a
different checkout (handy for experiments), `--no-volunteer` skips the
volunteer pass.

Debugging helpers:

```bash
cargo run -- clean page.html                       # the Markdown the model sees
cargo run -- extract page.html POPL 2026 POPL      # run extraction on a saved page
cargo run -- fetch https://example.org/cfp         # fetch (with Chrome fallback) and clean
cargo run -- search "POPL 2027 call for papers"    # which search engine answers, and its hits
cargo run -- sections page.html                    # relevance scores used when a page must be cut
cargo test                                         # offline tests on saved fixtures
cargo test --test live -- --ignored --nocapture    # live accuracy harnesses against the running llama-server
```

The live harness has four parts: `extraction_accuracy` (twelve saved
call-for-papers and dates pages with known deadlines, submission sites and
conference dates), `volunteer_accuracy` (four volunteer pages with known
deadlines and sign-up forms plus a namesake page that must be rejected),
`discovery_scenarios` (recorded multi-page situations from a full
verification of the stored data, run through the production discovery code
with fetching served from `tests/fixtures/pages/map.json` and no search
engine: a site named only on a neighbouring page, a rejected page that links
to the right one, a page that names no site) and `hit_ranking` (recorded
search results, where the official page or the track's own page must come
first).
`PLC_RUNS` repeats each case, `PLC_CASE` filters by fixture name. Run it after
touching the schema, the prompts or the cleaning; a change is kept only if the
pass count does not drop.

## Layout

```
conferences.json        input
state.json              per conference-year attempt log (drives retries and maintenance codes)
calendar-state.json     what was last published per event (drives SEQUENCE and LAST-MODIFIED)
all.ics                 aggregate calendar
MAINTENANCE.md          active maintenance codes and recent outcomes
conferences/…/conference.{json,ics,html,md}  dates and location + provenance, calendar, source page
conferences/…/cfp.{json,ics,html,md}         deadlines, submission details and link
conferences/…/volunteer.{json,ics,html,md}   student-volunteer deadline and sign-up link
src/                    the Rust pipeline (search, discover, fetch, clean, llm, schema, ics, state)
tests/fixtures/         saved pages for offline tests
```
