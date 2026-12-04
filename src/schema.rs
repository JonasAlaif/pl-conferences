//! What the model must produce, and the checks applied to it.

use chrono::NaiveDate;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

const DATE_PATTERN: &str = r"^[0-9]{4}-[0-9]{2}-[0-9]{2}$";

/// Lets the pipeline decide whether a corrective retry can help at all.
pub trait Extraction {
    /// The page is about the requested conference edition.
    fn is_about(&self) -> bool;
    /// The page claims to contain the data we want.
    fn claims_data(&self) -> bool;
}

impl Extraction for CfpExtraction {
    fn is_about(&self) -> bool {
        self.page_is_about_conference
    }
    fn claims_data(&self) -> bool {
        self.has_submission_deadline && !self.rounds.is_empty()
    }
}

impl Extraction for VolunteerExtraction {
    fn is_about(&self) -> bool {
        self.page_is_about_conference
    }
    fn claims_data(&self) -> bool {
        self.has_volunteer_program && self.application_deadline.is_some()
    }
}

/// Result of extracting a call for papers.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct CfpExtraction {
    /// True if this page is about the requested conference edition (right name and year).
    pub page_is_about_conference: bool,
    /// True if the page states the paper submission deadline for the requested track.
    pub has_submission_deadline: bool,
    /// The conference itself: when and where it takes place.
    #[schemars(required)]
    pub conference: Option<ConferenceInfo>,
    /// One entry per deadline for submitting NEW papers to this track, earliest first. Most conferences have exactly one; some have "Round 1", "Round 2", ... and then every round is listed. A multi-stage review process (reviews, author response, revision, final decision) is still one round, not several.
    pub rounds: Vec<Round>,
    /// Two to five sentences telling an author what they must know and do to submit a paper to this track, as the page states it: what is required of the paper (such as its length and format), how and where it is submitted, how it is reviewed, and what submitting or being accepted obliges them to do. Where the page states rules for several tracks or events at once, keep only what applies to this track and state it plainly. Leave out the dates (they are reported separately), the topics of interest and anything the page does not say; an empty string if the page gives no such details.
    pub submission_details: String,
    /// The exact words on the page that name the paper submission site or system (where authors upload their paper), copied verbatim from the page, including the URL if it is written out there; null if the page names none.
    #[schemars(required)]
    pub submission_site_quote: Option<String>,
    /// Full URL of that submission site: the URL written in those words, or the link those words point to; null otherwise.
    #[schemars(required)]
    pub submission_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ConferenceInfo {
    /// The exact words on the page that give the conference dates, copied verbatim with the dates in them, e.g. "Sun 4 - Fri 9 October 2026".
    pub dates_quote: String,
    /// First day of the conference, YYYY-MM-DD.
    #[schemars(regex(pattern = DATE_PATTERN))]
    pub start_date: String,
    /// Last day of the conference, YYYY-MM-DD.
    #[schemars(regex(pattern = DATE_PATTERN))]
    pub end_date: String,
    /// City where the conference takes place, if stated.
    #[schemars(required)]
    pub city: Option<String>,
    /// Country where the conference takes place, if stated.
    #[schemars(required)]
    pub country: Option<String>,
}

/// Field order matters: the model fills the fields in schema order, so each
/// quote comes before the value it supports (it must find the evidence
/// before committing to a date).
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Round {
    /// Short label such as "Round 1" or "Round 2"; empty if there is only one round.
    pub label: String,
    /// The exact words on the page that state the deadline for submitting new papers to this track, copied verbatim (a short fragment).
    pub submission_deadline_quote: String,
    /// The date exactly as it is written on the page in the same entry as that quote (same line or the line next to it), e.g. "Tue 17 Mar 2026".
    pub submission_deadline_as_written: String,
    /// The same date as YYYY-MM-DD.
    #[schemars(regex(pattern = DATE_PATTERN))]
    pub submission_deadline: String,
    /// If the page states a different date for this same deadline somewhere else (an extension, or an outdated mention), quote that other statement verbatim; null otherwise.
    #[schemars(required)]
    pub submission_deadline_conflict: Option<String>,
    /// The exact words on the page that state the author response / rebuttal period, copied verbatim; null if there is none.
    #[schemars(required)]
    pub author_response_quote: Option<String>,
    /// The period exactly as written on the page in the same entry as that quote, e.g. "Tue 19 - Fri 22 May 2026"; null if there is none.
    #[schemars(required)]
    pub author_response_as_written: Option<String>,
    /// First day of the author response / rebuttal period, YYYY-MM-DD, if any.
    #[schemars(required)]
    #[schemars(regex(pattern = DATE_PATTERN))]
    pub author_response_start: Option<String>,
    /// Last day of the author response / rebuttal period, YYYY-MM-DD, if any.
    #[schemars(required)]
    #[schemars(regex(pattern = DATE_PATTERN))]
    pub author_response_end: Option<String>,
    /// The exact words on the page that state when authors first learn the decision on their submission (accept, reject or revise), copied verbatim; null if not stated.
    #[schemars(required)]
    pub notification_quote: Option<String>,
    /// That date exactly as written on the page in the same entry as the quote, e.g. "Wed 10 Jun 2026"; null if not stated.
    #[schemars(required)]
    pub notification_as_written: Option<String>,
    /// The first date authors learn the decision on their submission to this round (the initial author notification; not later revision decisions, camera-ready or revision deadlines), YYYY-MM-DD, if stated.
    #[schemars(required)]
    #[schemars(regex(pattern = DATE_PATTERN))]
    pub notification: Option<String>,
}

/// Result of extracting a student-volunteer page.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct VolunteerExtraction {
    /// True if this page is about the requested conference edition (right name and year).
    pub page_is_about_conference: bool,
    /// True if the page explains how students can apply to be volunteers at this edition (not just a list of names).
    pub has_volunteer_program: bool,
    /// The exact words on the page that state the deadline for applying as a student volunteer, copied verbatim; null if no deadline is stated.
    #[schemars(required)]
    pub application_deadline_quote: Option<String>,
    /// That date exactly as written on the page in the same entry as the quote, e.g. "Sun 19 Jul 2026"; null if no deadline is stated.
    #[schemars(required)]
    pub application_deadline_as_written: Option<String>,
    /// Deadline for applying as a student volunteer, YYYY-MM-DD; null whenever application_deadline_quote is null.
    #[schemars(required)]
    #[schemars(regex(pattern = DATE_PATTERN))]
    pub application_deadline: Option<String>,
    /// If the page states a different date for this same deadline somewhere else (an extension, or an outdated mention), quote that other statement verbatim; null otherwise.
    #[schemars(required)]
    pub application_deadline_conflict: Option<String>,
    /// Two to four sentences for a student deciding whether to volunteer, as the page states it: who can apply, what volunteers receive and what is expected of them, and how to apply. Leave out contact e-mail addresses and anything the page does not say.
    #[schemars(required)]
    pub how_to_apply: Option<String>,
    /// The exact words on the page that point students to the application form or sign-up page, copied verbatim from the page, including the URL if it is written out there; null if the page has none.
    #[schemars(required)]
    pub application_quote: Option<String>,
    /// Full URL of that application form or sign-up page: the URL written in those words, or the link those words point to; null otherwise.
    #[schemars(required)]
    pub application_url: Option<String>,
}

/// Which entries of a numbered list could fit, best first. One answer
/// replaces a series of "pick one, try it, pick again" calls, and an empty
/// list says that none of them fits.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Ranked {
    /// 0-based indices of every entry that could be what is asked for, most likely first. Leave out entries that clearly are not it. Empty if none fits.
    pub indices: Vec<u32>,
}

/// What one search result is, with respect to the page asked for. Sorting
/// by variant gives the order in which results are worth trying; the last
/// two are not tried at all. A classification, because ranking a list is
/// beyond a small model (asked to rank, it put a submission system first
/// and left the conference's own page out) while naming what each entry is
/// is not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum HitKind {
    /// The very page asked for, on the conference's or track's own website (its call for papers, its dates page, the track's page).
    ThePageAskedFor,
    /// A different page of the conference's own website: its home page, or a joint call covering several tracks.
    OtherPageOfTheConferenceWebsite,
    /// A copy or announcement on a mailing-list archive, a blog or social media.
    CopyOnMailingListOrSocialMedia,
    /// A third-party site that lists many conferences (WikiCFP, dblp, "conferences-computer.science" and the like).
    ThirdPartyListingSite,
    /// Where papers are uploaded: a HotCRP, EasyChair or OpenReview site, not a page describing the call.
    HotcrpEasychairOrOtherUploadSystem,
    /// About another year's edition.
    AnotherYearsEdition,
    /// Not about this conference at all.
    Unrelated,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct HitClass {
    /// 0-based index of the entry.
    pub index: u32,
    pub kind: HitKind,
}

/// One classification per entry of a numbered list of search results.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct HitClasses {
    /// One entry per search result, in the list's order.
    pub entries: Vec<HitClass>,
}

/// Plausible official URLs, used when no search engine answers.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct UrlGuesses {
    /// Up to five full URLs (with scheme) most likely to be the official website of the conference edition.
    pub urls: Vec<String>,
}

/// Punctuation-, whitespace- and case-insensitive containment check used to
/// make sure a quoted fragment really is on the page. Small copying slips
/// are tolerated (a stripped URL, a dropped word) but never in the numbers
/// or in short words such as month and weekday abbreviations, so a quote
/// whose date was altered ("Thu 17 Jul 2025" for "Thu 10 Jul 2025") fails.
pub fn page_contains(page: &str, quote: &str) -> bool {
    // The Markdown the model saw carries no URLs; a quote that kept one
    // from the original text is compared without it.
    static URL: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"https?://\S+").unwrap());
    let q = norm(&URL.replace_all(quote, " "));
    if q.len() < 4 {
        return false;
    }
    let p = norm(page);
    if p.contains(&q) {
        return true;
    }
    let have: std::collections::HashSet<&str> = p.split(' ').collect();
    let tokens: Vec<&str> = q.split(' ').filter(|w| !w.contains('/')).collect();
    let strict = |w: &str| w.chars().any(|c| c.is_ascii_digit()) || w.len() == 3;
    if tokens.iter().any(|w| strict(w) && !have.contains(w)) {
        return false;
    }
    let words: Vec<&str> = tokens.iter().copied().filter(|w| w.len() >= 4).collect();
    let found = words.iter().filter(|w| have.contains(*w)).count();
    words.is_empty() || found * 4 >= words.len() * 3
}

/// Lowercase, whitespace collapsed, punctuation turned into spaces ("July
/// 10, 2025", "July 10 2025" and "double-blind"/"double blind" compare equal).
fn norm(t: &str) -> String {
    t.replace([',', '.', ';', ':', '(', ')', '-', '–', '"', '\'', '*', '|'], " ").split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// True if `text` (a date as written) occurs in the same entry of the page
/// as `quote`: on the line containing the quote or an adjacent line
/// (sidebars put a date on the line before its label). This is what stops a
/// small model from pairing a label with the date of a neighbouring row.
pub fn near_on_page(page: &str, quote: &str, text: &str) -> bool {
    let (q, t) = (norm(quote), norm(text));
    if q.len() < 4 || t.is_empty() {
        return false;
    }
    let lines: Vec<String> = page.lines().map(norm).filter(|l| !l.is_empty()).collect();
    // A table row is an entry on its own: neighbouring rows are exactly the
    // confusion to rule out. Other text gets a window of three lines, since
    // a quote may span two lines and a sidebar puts the date on the line
    // before its label. The quote may be slightly paraphrased (fuzzy match);
    // the date must be there token by token (a bare year would match too
    // many lines).
    let rows: Vec<bool> = page.lines().filter(|l| !norm(l).is_empty()).map(|l| l.trim_start().starts_with('|')).collect();
    for i in 0..lines.len() {
        let is_row = rows[i];
        // Prose and sidebars: three lines, enough for a two-line quote or a
        // sidebar entry, but not two sidebar entries at once.
        let hi = if is_row { i + 1 } else { (i + 3).min(lines.len()) };
        let window: String = (i..hi).filter(|j| is_row || !rows[*j]).map(|j| lines[j].as_str()).collect::<Vec<_>>().join(" ");
        if date_tokens_in(&window, &t) && (window.contains(&q) || page_contains(&window, &q)) {
            return true;
        }
    }
    false
}

/// A "conflicting statement" is kept only if it is on the page and really
/// is another statement of the same deadline with a different date:
/// - one that repeats the accepted date's numbers ("Thursay, 19 Feb 2026"
///   next to "Thu 19 Feb 2026", "ESOP–round 1 May 28" for "May 28, 2026")
///   is the same date;
/// - a restatement names the deadline, so it shares a word with the quote
///   or label ("submission", "round", "ESOP"); a bare date somewhere else
///   on the page ("up till Thu 1 Jul 2027") is some other date;
/// - when the accepted entry names the track, the other one must too (the
///   workshops row of a dates table is not a conflict for the papers row).
fn real_conflict(conflict: &Option<String>, quote: &str, label: &str, accepted_as_written: &str, page: &str, track: &str) -> Option<String> {
    let c = clean_opt(conflict)?;
    if !page.is_empty() && !page_contains(page, &c) {
        return None;
    }
    let cn = norm(&c);
    let have: std::collections::HashSet<&str> = cn.split(' ').collect();
    let accepted = norm(accepted_as_written);
    let has_year = have.iter().any(|t| t.len() == 4 && t.chars().all(|ch| ch.is_ascii_digit()));
    let numbers: Vec<&str> = accepted.split(' ').filter(|t| t.chars().any(|ch| ch.is_ascii_digit()) && (has_year || t.len() != 4)).collect();
    if !numbers.is_empty() && numbers.iter().all(|n| have.contains(n)) {
        return None;
    }
    let date_words: std::collections::HashSet<&str> = accepted.split(' ').collect();
    let names = format!("{} {}", norm(quote), norm(label));
    let names: Vec<&str> = names.split(' ').filter(|w| w.len() >= 3 && !w.chars().any(|ch| ch.is_ascii_digit()) && !date_words.contains(w)).collect();
    if !names.is_empty() && !names.iter().any(|w| have.contains(w)) {
        return None;
    }
    if !page.is_empty() && !track.is_empty() && near_on_page(page, quote, track) && !near_on_page(page, &c, track) {
        return None;
    }
    Some(c)
}

/// Whether every piece of evidence a stored record was built on (each
/// `*_quote` and `*_as_written` in the model's raw answer) is still on the
/// page. When it is, a re-read that comes out differently means the model
/// read another entry of an unchanged page (a page listing two "Author
/// Notification (Round 1)" dates made it flip between runs), not that the
/// page changed; the stored value is kept. False when the raw answer holds
/// no evidence to check.
pub fn evidence_still_on_page(raw: &serde_json::Value, page: &str) -> bool {
    fn walk(v: &serde_json::Value, page: &str, norm_page: &str, checked: &mut usize) -> bool {
        match v {
            serde_json::Value::Object(m) => m.iter().all(|(k, v)| {
                let Some(s) = v.as_str().map(str::trim).filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("null")) else { return walk(v, page, norm_page, checked) };
                if k.ends_with("_as_written") {
                    *checked += 1;
                    date_tokens_in(norm_page, &norm(s))
                } else if k.ends_with("_quote") {
                    *checked += 1;
                    page_contains(page, s)
                } else {
                    true
                }
            }),
            serde_json::Value::Array(a) => a.iter().all(|v| walk(v, page, norm_page, checked)),
            _ => true,
        }
    }
    let mut checked = 0;
    walk(raw, page, &norm(page), &mut checked) && checked > 0
}

/// The URL is written in the page text, and at least half of the longer
/// words of `words` (already normalised) occur within two lines of it.
fn words_next_to_url(page: &str, url: &str, words: &str) -> bool {
    let key = url.trim_end_matches('/').to_lowercase();
    let lines: Vec<String> = page.lines().filter(|l| !norm(l).is_empty()).map(|l| l.to_lowercase()).collect();
    let long: Vec<&str> = words.split(' ').filter(|w| w.len() >= 4).collect();
    if long.is_empty() {
        return false;
    }
    lines.iter().enumerate().filter(|(_, l)| l.contains(&key)).any(|(i, _)| {
        let window = norm(&lines[i.saturating_sub(2)..(i + 3).min(lines.len())].join(" "));
        let have: std::collections::HashSet<&str> = window.split(' ').collect();
        long.iter().filter(|w| have.contains(**w)).count() * 2 >= long.len()
    })
}

/// Every word of `value` is a word of the page ("The Netherlands" on a
/// page saying "Nijmegen, The Netherlands").
fn words_on_page(page: &str, value: &str) -> bool {
    let p = norm(page);
    let have: std::collections::HashSet<&str> = p.split(' ').collect();
    let v = norm(value);
    !v.is_empty() && v.split(' ').all(|w| have.contains(w))
}

/// A month name next to a day number: a line that states a date. English,
/// like the cleaner's relevance signals; on a page in another language the
/// check below simply never fires.
static MONTH_DAY: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
    regex::Regex::new(r"(?i)\b(?P<m1>jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec)[a-z]*\.?\s+(?P<d1>\d{1,2})\b|\b(?P<d2>\d{1,2})(?:st|nd|rd|th)?\s+(?P<m2>jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec)[a-z]*\b").unwrap()
});

/// The date a line states, if it lies strictly between `after` and
/// `before`. The year is the one written on the line, else whichever of
/// the two bounds' years puts the date between them.
fn line_date_between(line: &str, after: NaiveDate, before: NaiveDate) -> Option<NaiveDate> {
    static YEAR: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"\b(20\d\d)\b").unwrap());
    const MONTHS: [&str; 12] = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];
    let c = MONTH_DAY.captures(line)?;
    let (m, d) = match (c.name("m1"), c.name("d1"), c.name("m2"), c.name("d2")) {
        (Some(m), Some(d), _, _) | (_, _, Some(m), Some(d)) => (m.as_str().to_lowercase(), d.as_str().parse::<u32>().ok()?),
        _ => return None,
    };
    let month = MONTHS.iter().position(|x| *x == m)? as u32 + 1;
    let years: Vec<i32> = match YEAR.captures(line).and_then(|y| y[1].parse().ok()) {
        Some(y) => vec![y],
        None => vec![after.year(), before.year()],
    };
    years.into_iter().filter_map(|y| NaiveDate::from_ymd_opt(y, month, d)).find(|x| *x > after && *x < before)
}

/// Lines of the page (blank ones dropped) on which a date as written
/// occurs; a period given as two entries ("Beginning of ..." / "End of
/// ...") is located by its end.
fn locate_written(lines: &[&str], written: &str) -> Vec<usize> {
    let find = |w: &str| -> Vec<usize> {
        let w = norm(w);
        if w.is_empty() { vec![] } else { lines.iter().enumerate().filter(|(_, l)| date_tokens_in(&norm(l), &w)).map(|(i, _)| i).collect() }
    };
    let whole = find(written);
    if !whole.is_empty() {
        return whole;
    }
    written.rsplit(['-', '–']).next().map(find).unwrap_or_default()
}

/// The earliest dated entry of the same list whose date lies strictly
/// between the end of the author response and the chosen notification, or
/// None. By date, not by position: a dates table may list upcoming entries
/// first and past ones after. "The same list" is the lines around the two
/// entries; in a table whose response row has a cell naming the track,
/// only rows with that same cell ("POPL", not "PLMW @ POPL").
fn entry_between(page: &str, response_written: &str, response_end: NaiveDate, notification_written: &str, notification: NaiveDate, track: &str) -> Option<String> {
    let lines: Vec<&str> = page.lines().filter(|l| !norm(l).is_empty()).collect();
    let (rs, ns) = (locate_written(&lines, response_written), locate_written(&lines, notification_written));
    let (i, j) = rs.iter().flat_map(|i| ns.iter().map(move |j| (*i, *j))).filter(|(i, j)| i != j).min_by_key(|(i, j)| i.abs_diff(*j))?;
    let is_row = |l: &str| l.trim_start().starts_with('|');
    let cells = |l: &str| -> Vec<String> { l.split('|').map(norm).filter(|c| !c.is_empty()).collect() };
    let track_n = norm(track);
    let track_cell = if is_row(lines[i]) && !track_n.is_empty() { cells(lines[i]).into_iter().find(|c| format!(" {c} ").contains(&format!(" {track_n} "))) } else { None };
    let (lo, hi) = (i.min(j).saturating_sub(40), (i.max(j) + 40).min(lines.len() - 1));
    let (_, k) = (lo..=hi)
        .filter(|k| *k != i && *k != j && is_row(lines[*k]) == is_row(lines[i]))
        .filter(|k| track_cell.as_ref().is_none_or(|tc| cells(lines[*k]).contains(tc)))
        .filter_map(|k| line_date_between(lines[k], response_end, notification).map(|d| (d, k)))
        .min()?;
    // The entry's words: the row itself, or the dated line with the label
    // line next to it (after it in a sidebar, before it in some lists).
    let mut entry = lines[k].trim().replace("**", "");
    if !is_row(lines[k]) && MONTH_DAY.replace_all(&norm(&entry), "").split(' ').filter(|w| w.len() >= 4 && !w.chars().any(|c| c.is_ascii_digit())).count() == 0 {
        let label = [k + 1, k.wrapping_sub(1)].into_iter().filter(|n| *n < lines.len() && *n != i && *n != j).map(|n| lines[n]).find(|l| !MONTH_DAY.is_match(l));
        if let Some(l) = label {
            entry = format!("{entry} / {}", l.trim().replace("**", ""));
        }
    }
    Some(entry.chars().take(160).collect())
}

/// The lines of the page around a date as written, for asking the model a
/// narrow question about that one entry (see `discover::verify_dates`).
pub fn excerpt_around(page: &str, as_written: &str, quote: &str) -> Option<String> {
    let lines: Vec<&str> = page.lines().filter(|l| !norm(l).is_empty()).collect();
    let at = locate_written(&lines, as_written);
    // Several occurrences (sidebar and prose): the one next to the quote.
    let q = norm(quote);
    let i = at.iter().copied().find(|i| !q.is_empty() && (i.saturating_sub(2)..(*i + 3).min(lines.len())).any(|n| norm(lines[n]).contains(&q))).or(at.first().copied())?;
    let (lo, hi) = (i.saturating_sub(4), (i + 5).min(lines.len()));
    Some(lines[lo..hi].iter().map(|l| l.trim().chars().take(200).collect::<String>()).collect::<Vec<_>>().join("\n"))
}

/// Answer to a narrow question about one dated entry of a page.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct DateCheck {
    /// The words in the excerpt that label the date asked about, copied verbatim.
    pub label: String,
    /// What kind of date that label makes it.
    pub kind: DateKind,
}

/// Kinds of dated entries on a call for papers. Only a positive
/// identification of a wrong kind counts against a date: `Unclear` and
/// `Other` pass, so an excerpt the model cannot read costs nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DateKind {
    /// Deadline for submitting the (full) paper.
    PaperSubmission,
    /// Deadline for registering a title or submitting an abstract, ahead of the paper itself.
    AbstractOrTitleRegistration,
    /// Deadline for submitting a revised version after the reviews.
    Revision,
    /// Deadline for the camera-ready or final version.
    CameraReady,
    /// Date on which authors are told a decision.
    Notification,
    /// Author response or rebuttal period.
    AuthorResponse,
    /// Something else (another event, registration, the conference itself).
    Other,
    /// The excerpt does not make it clear.
    Unclear,
}

/// The day numbers of `start` and `end` occur in `quote` ("Sun 4 - Fri 9
/// October 2026", "October 4–9, 2026", "4th-9th October").
fn days_in_quote(quote: &str, start: NaiveDate, end: NaiveDate) -> bool {
    let q = norm(quote);
    let nums: std::collections::HashSet<u32> = q.split(' ').filter_map(|t| t.trim_end_matches(|c: char| c.is_ascii_alphabetic()).parse().ok()).collect();
    nums.contains(&start.day()) && nums.contains(&end.day())
}

/// The numbers of a date as written agree with the quote it was read from
/// (years are exempt, a quote often omits them).
fn same_numbers(quote: &str, as_written: &str) -> bool {
    let q = norm(quote);
    let have: std::collections::HashSet<&str> = q.split(' ').collect();
    norm(as_written).split(' ').filter(|t| t.chars().any(|c| c.is_ascii_digit()) && t.len() != 4).all(|t| have.contains(t))
}

/// The conflicting statement the model reported, or, when it reported none
/// but its own quote gives a different day than the date it chose ("Apply
/// here by July 12" next to a sidebar saying "Sun 19 Jul 2026"), that
/// quote: the page states both, and the calendar should say so. Asking the
/// model to re-align the two instead was tried; it repeats itself.
fn quote_disagrees(quote: &str, as_written: &str) -> Option<String> {
    (shares_month(quote, as_written) && !same_numbers(quote, as_written)).then(|| quote.to_string())
}

/// The quote names the month (or weekday) of the date as written ("July"
/// for "Jul"), so its numbers are a date, not a round number.
fn shares_month(quote: &str, as_written: &str) -> bool {
    let (q, w) = (norm(quote), norm(as_written));
    let words = |s: &str| s.split(' ').filter(|t| t.len() >= 3 && t.chars().all(char::is_alphabetic)).map(String::from).collect::<Vec<_>>();
    let (qw, ww) = (words(&q), words(&w));
    ww.iter().any(|m| qw.iter().any(|t| t.starts_with(&m[..3]) && m.starts_with(&t[..3])))
}

/// Every token of a date as written ("Mon 8 Sep 2025 - Thu 11 Sep 2025":
/// mon, 8, sep, 2025, thu, 11) occurs as a whole token in `text`. Tolerates
/// the page compressing a range ("Mon 8 - Thu 11 Sep 2025") while a bare
/// "2025" still fails against the wrong line.
fn date_tokens_in(text: &str, date: &str) -> bool {
    let have: std::collections::HashSet<&str> = text.split(|c: char| c.is_whitespace() || c == '-' || c == '–' || c == '(' || c == ')' || c == '|').filter(|w| !w.is_empty()).collect();
    let mut any = false;
    for tok in date.split(|c: char| c.is_whitespace() || c == '-' || c == '–' || c == '(' || c == ')' || c == '|').filter(|w| !w.is_empty()) {
        any = true;
        if !have.contains(tok) {
            return false;
        }
    }
    any
}

/// Checks that a date the model reported is written next to its evidence:
/// `as_written` must be on the page and in the same entry as `quote`,
/// unless the quote itself already states the date.
fn check_written(what: &str, field: &str, page: &str, quote: &str, as_written: &Option<String>, errs: &mut Vec<String>) {
    if page.is_empty() {
        return;
    }
    // A quote that is nothing but the date proves nothing about which
    // entry it came from ("Fri 30 Jul 2027" was once the round-2
    // notification: on the page it is labelled "Revision submission").
    // Two remedies were tried and rejected: refusing bare-date quotes
    // (on prose like "the Round 1 submission deadline **October 15,
    // 2024**" the model keeps quoting the bold date, and the page is
    // lost), and handing the entry's label back in a corrective retry
    // (the model kept its answer even when told the label read "Revision
    // submission", and every page with bare quotes paid for a retry).
    let quote_has_date = quote.chars().any(|c| c.is_ascii_digit());
    match clean_opt(as_written) {
        None if quote_has_date => {}
        None => errs.push(format!("{what} {field}_as_written is missing; copy the date exactly as written next to {quote:?}")),
        Some(w) if !date_tokens_in(&norm(page), &norm(&w)) => errs.push(format!("{what} {field}_as_written {w:?} is not on the page; copy the date exactly as written")),
        Some(w) if !quote_has_date && !near_on_page(page, quote, &w) => errs.push(format!("{what} {field}_as_written {w:?} is not in the same entry as {quote:?}; the date belongs to a different line of the page. Use the date written next to {quote:?}")),
        Some(_) => {}
    }
}

pub fn parse_date(s: &str) -> Result<NaiveDate, String> {
    NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d").map_err(|_| format!("'{s}' is not a valid YYYY-MM-DD date"))
}

fn parse_opt(s: &Option<String>, what: &str, errs: &mut Vec<String>) -> Option<NaiveDate> {
    match s.as_deref().map(str::trim).filter(|s| !s.is_empty() && *s != "null") {
        None => None,
        Some(s) => match parse_date(s) {
            Ok(d) => Some(d),
            Err(e) => {
                errs.push(format!("{what}: {e}"));
                None
            }
        },
    }
}

/// Lifecycle of a conference-year, derived from stored data and today.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    /// Nothing known yet.
    Future,
    /// Conference dates/location known, no paper deadlines yet.
    ConferenceAvailable,
    /// Deadlines known and still ahead (or rebuttal still running).
    DeadlinesAvailable,
    /// The last round's notification (or rebuttal, or submission) has passed: deadlines are final.
    PostRebuttal,
    /// The conference is over.
    Happened,
}

impl Stage {
    /// Active stages are re-collected on every run; the others are archived.
    pub fn active(self) -> bool {
        matches!(self, Stage::Future | Stage::ConferenceAvailable | Stage::DeadlinesAvailable)
    }
    pub fn label(self) -> &'static str {
        match self {
            Stage::Future => "future",
            Stage::ConferenceAvailable => "conference announced",
            Stage::DeadlinesAvailable => "deadlines available",
            Stage::PostRebuttal => "conference upcoming",
            Stage::Happened => "happened",
        }
    }
}

/// The deadlines part of a call for papers, stored as `cfp.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Deadlines {
    pub rounds: Vec<ValidRound>,
    #[serde(default)]
    pub submission_details: String,
    #[serde(default)]
    pub submission_url: Option<String>,
}

impl Cfp {
    /// The deadlines part, if the page had any.
    pub fn deadlines(&self) -> Option<Deadlines> {
        (!self.rounds.is_empty()).then(|| Deadlines { rounds: self.rounds.clone(), submission_details: self.submission_details.clone(), submission_url: self.submission_url.clone() })
    }
}

/// Date after which the stored deadlines can no longer change: the last
/// round's notification (decisions slip, and the call page gains its
/// submission site late), else the end of its rebuttal, else its deadline.
pub fn deadlines_final_after(d: &Deadlines) -> Option<NaiveDate> {
    let last = d.rounds.last()?;
    Some([last.notification, last.response_end, last.response_start].into_iter().flatten().fold(last.submission, NaiveDate::max))
}

/// Conference dates keep being (re)collected until the conference is over.
pub fn conference_active(c: Option<&Conference>, today: NaiveDate) -> bool {
    c.is_none_or(|c| today <= c.end)
}

/// Deadlines keep being (re)collected until the last round's notification.
pub fn deadlines_active(d: Option<&Deadlines>, today: NaiveDate) -> bool {
    d.is_none_or(|d| deadlines_final_after(d).is_none_or(|cut| today <= cut))
}

pub fn stage(conference: Option<&Conference>, deadlines: Option<&Deadlines>, today: NaiveDate) -> Stage {
    if conference.is_some_and(|k| today > k.end) {
        return Stage::Happened;
    }
    match deadlines {
        Some(d) => match deadlines_final_after(d) {
            Some(cutoff) if today > cutoff => Stage::PostRebuttal,
            _ => Stage::DeadlinesAvailable,
        },
        None if conference.is_some() => Stage::ConferenceAvailable,
        None => Stage::Future,
    }
}

/// A recorded change of a stored value between two runs.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Change {
    pub at: chrono::DateTime<chrono::Utc>,
    /// e.g. "round 1 submission", "conference start", "volunteer deadline".
    pub field: String,
    pub old: String,
    pub new: String,
}

fn fmt_opt(d: Option<NaiveDate>) -> String {
    d.map(|d| d.to_string()).unwrap_or_else(|| "none".into())
}

/// Differences in dates and location (prose is ignored) between two records.
pub fn diff_cfp(old: &Cfp, new: &Cfp, at: chrono::DateTime<chrono::Utc>) -> Vec<Change> {
    let mut out = match (old.deadlines(), new.deadlines()) {
        (Some(o), Some(n)) => diff_deadlines(&o, &n, at),
        _ => vec![],
    };
    out.extend(diff_conference(old.conference.as_ref(), new.conference.as_ref(), at));
    out
}

fn conference_text(c: Option<&Conference>) -> String {
    match c {
        Some(c) => format!("{}..{} {}", c.start, c.end, [c.city.clone(), c.country.clone()].into_iter().flatten().collect::<Vec<_>>().join(", ")),
        None => "none".into(),
    }
}

/// Change in conference dates or city. A differently worded country
/// ("United States" vs "California, United States") is not a change; the
/// stored text is simply refreshed.
pub fn diff_conference(old: Option<&Conference>, new: Option<&Conference>, at: chrono::DateTime<chrono::Utc>) -> Vec<Change> {
    let same = match (old, new) {
        (Some(o), Some(n)) => o.start == n.start && o.end == n.end && o.city.as_deref().map(norm) == n.city.as_deref().map(norm),
        (None, None) => true,
        _ => false,
    };
    if same { vec![] } else { vec![Change { at, field: "conference".into(), old: conference_text(old), new: conference_text(new) }] }
}

/// Changes in deadline dates (prose and links are ignored).
pub fn diff_deadlines(old: &Deadlines, new: &Deadlines, at: chrono::DateTime<chrono::Utc>) -> Vec<Change> {
    let mut out = vec![];
    let mut push = |field: String, o: String, n: String| {
        if o != n {
            out.push(Change { at, field, old: o, new: n });
        }
    };
    if old.rounds.len() != new.rounds.len() {
        push("rounds".into(), format!("{} round(s)", old.rounds.len()), format!("{} round(s)", new.rounds.len()));
    }
    for (i, (o, n)) in old.rounds.iter().zip(&new.rounds).enumerate() {
        let r = i + 1;
        push(format!("round {r} submission"), o.submission.to_string(), n.submission.to_string());
        push(format!("round {r} response"), format!("{}..{}", fmt_opt(o.response_start), fmt_opt(o.response_end)), format!("{}..{}", fmt_opt(n.response_start), fmt_opt(n.response_end)));
        push(format!("round {r} notification"), fmt_opt(o.notification), fmt_opt(n.notification));
    }
    out
}

/// Validated, typed version of [`CfpExtraction`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cfp {
    #[serde(default)]
    pub conference: Option<Conference>,
    #[serde(default)]
    pub rounds: Vec<ValidRound>,
    #[serde(default)]
    pub submission_details: String,
    /// Paper submission site, when found on the page or among its links.
    #[serde(default)]
    pub submission_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Conference {
    pub start: NaiveDate,
    pub end: NaiveDate,
    #[serde(default)]
    pub city: Option<String>,
    #[serde(default)]
    pub country: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidRound {
    #[serde(default)]
    pub label: String,
    pub submission: NaiveDate,
    /// Another statement of the submission deadline found on the page, if
    /// the page contradicts itself; shown to calendar users.
    #[serde(default)]
    pub submission_conflict: Option<String>,
    #[serde(default)]
    pub response_start: Option<NaiveDate>,
    #[serde(default)]
    pub response_end: Option<NaiveDate>,
    #[serde(default)]
    pub notification: Option<NaiveDate>,
}

fn clean_opt(s: &Option<String>) -> Option<String> {
    s.as_deref().map(str::trim).filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("null") && !s.eq_ignore_ascii_case("unknown")).map(String::from)
}

/// A URL the model reported is kept only if it is well-formed and appears in
/// `grounding` (the page text plus its link targets).
pub fn grounded_url(u: &Option<String>, grounding: &str) -> Option<String> {
    let u = clean_opt(u)?;
    let parsed = url::Url::parse(&u).ok()?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return None;
    }
    let key = u.trim_end_matches('/').to_lowercase();
    grounding.to_lowercase().contains(&key).then_some(u)
}

/// A link the page hands over to (submission site, application form) is
/// kept only with its evidence: `quote` must be on the page, and `url`
/// must be written inside the quote, or be the target of a link whose
/// anchor text sits inside the quote ("Apply here" resolves to the form
/// behind "here"). Any URL that merely occurs somewhere on the page is not
/// enough: the model then settles for whatever link is left (a site
/// generator's changelog, a paper-matching service).
pub fn grounded_link(quote: &Option<String>, url: &Option<String>, page: &str, links: &[(String, String)]) -> Option<String> {
    let q = clean_opt(quote)?;
    static URL: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"https?://\S+").unwrap());
    let u = clean_opt(url).filter(|u| url::Url::parse(u).ok().is_some_and(|p| matches!(p.scheme(), "http" | "https")));
    // The quote itself: its words minus URLs must be on the page; a quote
    // that is only the URL must be on the page as such. A URL written out
    // in the page text is also accepted when the quote's words stand next
    // to it there, even if the model reworded them ("Submission Web Site:"
    // for a heading reading "SUBMISSION SITE" above the URL).
    if !page.is_empty() {
        let words = norm(&URL.replace_all(&q, " "));
        let on_page = if words.len() >= 4 { page_contains(page, &q) } else { u.as_ref().is_some_and(|u| page.to_lowercase().contains(u.trim_end_matches('/').to_lowercase().as_str())) };
        if !on_page {
            return u.filter(|u| q.to_lowercase().contains(u.trim_end_matches('/').to_lowercase().as_str()) && words_next_to_url(page, u, &words));
        }
    }
    // Written out in the quote: the model's URL is it.
    if let Some(u) = &u {
        if q.to_lowercase().contains(u.trim_end_matches('/').to_lowercase().as_str()) {
            return Some(u.clone());
        }
    }
    // Otherwise the words point to a link: the model never sees link
    // targets (the Markdown carries anchor text only), so the target is
    // resolved here from the anchor text that sits in the quote. The
    // longest such anchor wins ("here" in "Apply here by July 12").
    let qn = format!(" {} ", norm(&q));
    let anchored = links
        .iter()
        .filter(|(text, _)| {
            let t = norm(text);
            t.len() >= 3 && qn.contains(&format!(" {t} "))
        })
        .max_by_key(|(text, _)| norm(text).len())
        .map(|(_, href)| href.clone());
    // Last, a quote that stops short of the URL it labels ("Submission Web
    // Site:" with the address after the colon): the model's URL counts when
    // the page writes it out right next to the quoted words.
    anchored.or_else(|| u.filter(|u| words_next_to_url(page, u, &norm(&q))))
}

/// Check dates parse and are consistent with each other and with `year`.
pub fn validate_cfp(x: &CfpExtraction, year: i32, page: &str, track: &str) -> Result<Cfp, Vec<String>> {
    validate_cfp_links(x, year, page, track, &[], true)
}

/// `links` are the page's `(anchor text, URL)` pairs, for grounding a
/// submission site given as a link rather than written out. `final_pass`
/// is false on the first of the two validation passes: a notification
/// read from the wrong entry is then an error the model gets one chance to
/// correct; on the final pass it is dropped, since a missing notification
/// is better than a wrong one.
pub fn validate_cfp_links(x: &CfpExtraction, year: i32, page: &str, track: &str, links: &[(String, String)], final_pass: bool) -> Result<Cfp, Vec<String>> {
    validate_cfp_tracks(x, year, page, track, &[], links, final_pass)
}

/// The words of `text`, normalised, contain `name` as a whole word
/// ("ESOP-round 1" names ESOP; "ESOPs" does not).
fn names(text: &str, name: &str) -> bool {
    let n = norm(name);
    !n.is_empty() && format!(" {} ", norm(text)).contains(&format!(" {n} "))
}

/// The line of the page the quote sits on (the quote itself when the page
/// is not given).
fn line_of<'a>(page: &'a str, quote: &'a str) -> &'a str {
    let q = norm(quote);
    page.lines().find(|l| !q.is_empty() && norm(l).contains(&q)).unwrap_or(quote)
}

/// A quoted entry that names another of the conference's tracks and not
/// this one is that track's entry: on ETAPS's joint call "Submission
/// deadline for ESOP-round 1" is no TACAS deadline. Returns the track named.
fn other_tracks_entry<'a>(page: &str, quote: &str, track: &str, siblings: &'a [String]) -> Option<&'a str> {
    let line = line_of(page, quote);
    if names(line, track) {
        return None;
    }
    siblings.iter().map(String::as_str).find(|s| names(line, s))
}

/// `siblings`: the conference's other tracks (from `conferences.json`),
/// whose entries on a joint call for papers must not be taken for this
/// track's.
pub fn validate_cfp_tracks(x: &CfpExtraction, year: i32, page: &str, track: &str, siblings: &[String], links: &[(String, String)], final_pass: bool) -> Result<Cfp, Vec<String>> {
    let mut errs = vec![];
    if !x.page_is_about_conference {
        errs.push("page_is_about_conference is false".into());
    }
    // Either deadlines or the conference dates must be there; a page with
    // only dates and location gives a "conference available" record.
    let has_rounds = x.has_submission_deadline && !x.rounds.is_empty();
    if !has_rounds && x.conference.is_none() {
        errs.push("neither a submission deadline nor conference dates found".into());
    }
    let conference = x.conference.as_ref().and_then(|c| {
        let start = parse_date(&c.start_date).map_err(|e| errs.push(format!("conference start_date: {e}"))).ok()?;
        let end = parse_date(&c.end_date).map_err(|e| errs.push(format!("conference end_date: {e}"))).ok()?;
        if start > end {
            errs.push("conference start_date is after end_date".into());
        }
        if start.year() != year && end.year() != year {
            errs.push(format!("conference dates are not in {year}"));
        }
        // Grounding: the dates must be quoted from the page. A model asked
        // for dates a page does not give has invented them (a call for
        // papers without a venue yet once yielded "15-19 August"). With
        // deadlines on the page the invented dates are simply dropped; a
        // page that offers nothing else gets the corrective retry.
        if !page.is_empty() && !(page_contains(page, &c.dates_quote) && days_in_quote(&c.dates_quote, start, end)) {
            let msg = format!("conference dates_quote {:?} is not on the page or does not contain the day numbers of {start} and {end}; quote the words on the page that give the conference dates, or set conference to null if the page does not state them", c.dates_quote);
            if has_rounds {
                log::warn!("dropping the conference dates: {msg}");
            } else {
                errs.push(msg);
            }
            return None;
        }
        // City and country must be words of the page: a location the page
        // does not state is left empty (and looked up on the edition's home
        // page by the caller) rather than taken from the model's memory.
        let stated = |v: &Option<String>| clean_opt(v).filter(|s| page.is_empty() || words_on_page(page, s));
        Some(Conference { start, end, city: stated(&c.city), country: stated(&c.country) })
    });
    // A single round labelled as the first of several is a contradiction:
    // either the other rounds are on the page too, or the label is wrong.
    if has_rounds && x.rounds.len() == 1 {
        let label = x.rounds[0].label.to_lowercase();
        // Any label that numbers the round as the first one, whatever the
        // wording ("Round 1", "Cycle 1", "Phase One", "first deadline").
        let looks_first = label.contains('1') && !label.contains("11") || label.contains("first") || label.contains(" one") || label.ends_with(" i") || label.ends_with(" a");
        if looks_first && !page.is_empty() {
            errs.push(format!("the only round is labelled {:?}: if the page also states a Round 2 (or later) submission deadline for this track, add every round; if there is only one submission deadline, leave the label empty", x.rounds[0].label));
        }
    }
    let mut rounds = vec![];
    for (i, r) in x.rounds.iter().enumerate().take(if has_rounds { usize::MAX } else { 0 }) {
        let what = format!("round {}", i + 1);
        // A round is another track's when its submission deadline is: the
        // deadline is what a round is. Rebuttal and notification lines are
        // often shared and name only one of the tracks they serve ("Paper
        // notification and TACAS mandatory artifact notification" is ESOP's
        // notification too), so they are not checked.
        if let Some(other) = other_tracks_entry(page, &r.submission_deadline_quote, track, siblings) {
            errs.push(format!("{what} submission_deadline_quote {:?} is an entry for the {other} track, not for {track}; use only entries that name {track} or that apply to every track, and leave this round out if {track} has no such entry", r.submission_deadline_quote));
        }
        let Ok(submission) = parse_date(&r.submission_deadline).map_err(|e| errs.push(format!("{what} submission_deadline: {e}"))) else {
            continue;
        };
        // Grounding: the quote must be on the page. (Requiring the date
        // itself inside the quote was tried and rejected: in tables the date
        // sits in another cell, so the model rightly quotes the label.)
        if !page.is_empty() && !page_contains(page, &r.submission_deadline_quote) {
            errs.push(format!("{what} submission_deadline_quote {:?} does not appear on the page; quote the page verbatim", r.submission_deadline_quote));
        } else {
            check_written(&what, "submission_deadline", page, &r.submission_deadline_quote, &Some(r.submission_deadline_as_written.clone()), &mut errs);
        }
        if submission.year() < year - 1 || submission.year() > year {
            errs.push(format!("{what} submission deadline {submission} is not in {} or {year}", year - 1));
        }
        let response_start = parse_opt(&r.author_response_start, &format!("{what} author_response_start"), &mut errs);
        let response_end = parse_opt(&r.author_response_end, &format!("{what} author_response_end"), &mut errs);
        if (response_start.is_some() || response_end.is_some()) && !page.is_empty() {
            match clean_opt(&r.author_response_quote) {
                Some(q) if page_contains(page, &q) => check_written(&what, "author_response", page, &q, &r.author_response_as_written, &mut errs),
                Some(q) => errs.push(format!("{what} author_response_quote {q:?} does not appear on the page; quote the page verbatim")),
                None => errs.push(format!("{what} author response dates are given but author_response_quote is null; quote the page or set them to null")),
            }
        }
        let mut notification = parse_opt(&r.notification, &format!("{what} notification"), &mut errs);
        if notification.is_some() && !page.is_empty() {
            match clean_opt(&r.notification_quote) {
                Some(q) if page_contains(page, &q) => check_written(&what, "notification", page, &q, &r.notification_as_written, &mut errs),
                Some(q) => errs.push(format!("{what} notification_quote {q:?} does not appear on the page; quote the page verbatim")),
                None => errs.push(format!("{what} notification is given but notification_quote is null; quote the page or set notification to null")),
            }
        }
        // The notification is the first decision after the author
        // response. Dates lists are chronological (in either direction),
        // so no other dated entry of this track may lie between the
        // response entry and the notification entry: a small model skips
        // to "Final acceptance notification" past "Conditional Accept
        // Decisions Announced", or to the second of two "Author
        // Notification (Round 2)" entries past the first.
        if let (Some(n), Some(after), Some(rw), Some(nw)) = (notification, response_end.or(response_start), clean_opt(&r.author_response_as_written), clean_opt(&r.notification_as_written)) {
            if let Some(entry) = entry_between(page, &rw, after, &nw, n, track) {
                if final_pass {
                    log::warn!("{what} notification {n} dropped: the page lists {entry:?} between the author response and it");
                    notification = None;
                } else {
                    errs.push(format!("{what} notification {n} is not the first decision after the author response: between the author response and that date the page lists {entry:?}. Use that entry's date as the notification (quote it), unless it is not a decision sent to authors"));
                }
            }
        }
        let mut last = submission;
        for (name, d) in [("author_response_start", response_start), ("author_response_end", response_end), ("notification", notification)] {
            if let Some(d) = d {
                if d < last {
                    errs.push(format!("{what} {name} {d} is before an earlier date {last}"));
                }
                last = d;
            }
        }
        if let Some(c) = &conference {
            if last > c.start {
                // A dates table often writes no year; the model then takes
                // the conference's, which is wrong for a deadline that
                // falls in the autumn before a spring conference.
                errs.push(format!("{what} dates run past the conference start {}: deadlines, rebuttal and notification all come before the conference; a date the page writes without a year belongs to the year in which it precedes the conference ({} for a month later than the conference's)", c.start, c.start.year() - 1));
            }
        }
        // The model's own candidate first; if the rules reject it (a page
        // timestamp, another track's row), the deadline's quote when it
        // names another day than the date chosen.
        let (q, w) = (r.submission_deadline_quote.as_str(), r.submission_deadline_as_written.as_str());
        let submission_conflict = real_conflict(&r.submission_deadline_conflict, q, &r.label, w, page, track).or_else(|| real_conflict(&quote_disagrees(q, w), q, &r.label, w, page, track));
        rounds.push(ValidRound { label: r.label.trim().to_string(), submission, submission_conflict, response_start, response_end, notification });
    }
    for (i, w) in rounds.windows(2).enumerate() {
        if w[1].submission <= w[0].submission {
            errs.push("rounds are not in chronological order".into());
        }
        // Authors learn a round's outcome before the next round closes;
        // a "notification" after that is a later stage (a revised-paper
        // decision, camera-ready) read from the wrong entry.
        if let Some(n) = w[0].notification {
            if n > w[1].submission {
                errs.push(format!("round {} notification {n} is after round {} submission deadline {}; the notification is the first decision of round {}, before the next round's deadline", i + 1, i + 2, w[1].submission, i + 1));
            }
        }
    }
    if errs.is_empty() {
        Ok(Cfp { conference, rounds, submission_details: clean_opt(&Some(x.submission_details.clone())).unwrap_or_default(), submission_url: grounded_link(&x.submission_site_quote, &x.submission_url, page, links) })
    } else {
        Err(errs)
    }
}

/// Validated volunteer result.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Volunteer {
    pub deadline: NaiveDate,
    #[serde(default)]
    pub deadline_conflict: Option<String>,
    #[serde(default)]
    pub how_to_apply: String,
    /// Application form or sign-up page, when found on the page or among its links.
    #[serde(default)]
    pub application_url: Option<String>,
}

/// `conference_end`, when known, bounds the application deadline: volunteers
/// are recruited before the conference, never after.
pub fn validate_volunteer(x: &VolunteerExtraction, year: i32, page: &str, conference_end: Option<NaiveDate>) -> Result<Option<Volunteer>, Vec<String>> {
    validate_volunteer_links(x, year, page, conference_end, &[])
}

pub fn validate_volunteer_links(x: &VolunteerExtraction, year: i32, page: &str, conference_end: Option<NaiveDate>, links: &[(String, String)]) -> Result<Option<Volunteer>, Vec<String>> {
    let mut errs = vec![];
    if !x.page_is_about_conference {
        errs.push("page_is_about_conference is false".into());
    }
    if !x.has_volunteer_program {
        return if errs.is_empty() { Ok(None) } else { Err(errs) };
    }
    let Some(deadline) = parse_opt(&x.application_deadline, "application_deadline", &mut errs) else {
        return if errs.is_empty() { Ok(None) } else { Err(errs) };
    };
    if deadline.year() < year - 1 || deadline.year() > year {
        errs.push(format!("application deadline {deadline} is not in {} or {year}", year - 1));
    }
    if let Some(end) = conference_end {
        if deadline > end {
            errs.push(format!("application deadline {deadline} is after the conference ends ({end}); volunteers are recruited before the conference"));
        }
        // Searching for next year's volunteers finds this year's page, and
        // the model takes it for the edition asked about; its deadline
        // gives it away.
        if deadline < end - chrono::Duration::days(365) {
            errs.push(format!("application deadline {deadline} is more than a year before the conference ({end}): this is the volunteer page of an earlier edition, not of {year}; set page_is_about_conference to false"));
        }
    }
    match clean_opt(&x.application_deadline_quote) {
        Some(q) if page.is_empty() || page_contains(page, &q) => check_written("volunteer", "application_deadline", page, &q, &x.application_deadline_as_written, &mut errs),
        Some(q) => errs.push(format!("application_deadline_quote {q:?} does not appear on the page; quote the page verbatim")),
        None => errs.push("application_deadline is given but application_deadline_quote is null; quote the page or set the deadline to null".into()),
    }
    if errs.is_empty() {
        let (quote, written) = (x.application_deadline_quote.as_deref().unwrap_or(""), x.application_deadline_as_written.as_deref().unwrap_or(""));
        // The words pointing to the form ("Apply here by July 12") are a
        // conflicting statement too when they give a different day than
        // the deadline read from a sidebar ("Sun 19 Jul 2026").
        // Candidates in turn, the first that survives the rules: the
        // model's own, the deadline's quote, the words pointing to the form.
        let form_words = x.application_quote.as_deref().unwrap_or("");
        let deadline_conflict = real_conflict(&x.application_deadline_conflict, quote, "", written, page, "")
            .or_else(|| real_conflict(&quote_disagrees(quote, written), quote, "", written, page, ""))
            .or_else(|| real_conflict(&quote_disagrees(form_words, written), form_words, "", written, page, ""));
        Ok(Some(Volunteer { deadline, deadline_conflict, how_to_apply: clean_opt(&x.how_to_apply).unwrap_or_default(), application_url: grounded_link(&x.application_quote, &x.application_url, page, links) }))
    } else {
        Err(errs)
    }
}

use chrono::Datelike;

#[cfg(test)]
mod tests {
    use super::*;

    fn round(sub: &str, rs: Option<&str>, re: Option<&str>, notif: Option<&str>) -> Round {
        Round {
            label: String::new(),
            submission_deadline: sub.into(),
            submission_deadline_quote: "Submission deadline".into(),
            submission_deadline_as_written: "Thu 10 Jul 2025".into(),
            submission_deadline_conflict: None,
            notification_quote: notif.map(|_| "Final acceptance notification".to_string()),
            notification_as_written: notif.map(|_| "Thu 6 Nov 2025".to_string()),
            author_response_quote: rs.map(|_| "author response period".to_string()),
            author_response_as_written: rs.map(|_| "Mon 8 Sep 2025 - Thu 11 Sep 2025".to_string()),
            author_response_start: rs.map(String::from),
            author_response_end: re.map(String::from),
            notification: notif.map(String::from),
        }
    }

    fn ok_extraction() -> CfpExtraction {
        CfpExtraction {
            page_is_about_conference: true,
            has_submission_deadline: true,
            conference: Some(ConferenceInfo { dates_quote: "Sun 11 - Sat 17 January 2026".into(), start_date: "2026-01-11".into(), end_date: "2026-01-17".into(), city: Some("Rennes".into()), country: Some("France".into()) }),

            rounds: vec![round("2025-07-10", Some("2025-09-08"), Some("2025-09-11"), Some("2025-11-06"))],
            submission_details: "Submit via HotCRP.".into(),
            submission_site_quote: Some("Submit at https://popl26.hotcrp.com/".into()),
            submission_url: Some("https://popl26.hotcrp.com".into()),
        }
    }

    #[test]
    fn urls_are_kept_only_when_on_the_page() {
        let page = "Submission deadline: Thu 10 Jul 2025. author response period Mon 8 Sep 2025 - Thu 11 Sep 2025. Final acceptance notification Thu 6 Nov 2025. Submit at https://popl26.hotcrp.com/";
        let c = validate_cfp(&ok_extraction(), 2026, page, "").unwrap();
        assert_eq!(c.submission_url.as_deref(), Some("https://popl26.hotcrp.com"));
        let c = validate_cfp(&ok_extraction(), 2026, "Submission deadline: Thu 10 Jul 2025. author response period Mon 8 Sep 2025 - Thu 11 Sep 2025. Final acceptance notification Thu 6 Nov 2025", "").unwrap();
        assert_eq!(c.submission_url, None, "a URL that is not on the page is dropped");
        assert_eq!(grounded_url(&Some("javascript:void(0)".into()), "javascript:void(0)"), None);
        // A link is grounded by its quote: the URL written in it, or the
        // target of a link whose anchor text sits in it.
        let links = vec![("here".to_string(), "https://tinyurl.com/splash-issta-sv26".to_string()), ("Program Committee".to_string(), "https://x.org/pc".to_string())];
        let page = "Applications are open: Apply here by July 12. Program Committee";
        assert_eq!(grounded_link(&Some("Apply here by July 12".into()), &Some("https://tinyurl.com/splash-issta-sv26".into()), page, &links).as_deref(), Some("https://tinyurl.com/splash-issta-sv26"));
        assert_eq!(grounded_link(&Some("Apply here by July 12".into()), &Some("https://x.org/pc".into()), page, &links).as_deref(), Some("https://tinyurl.com/splash-issta-sv26"), "the quote's own link beats a URL the model made up");
        assert_eq!(grounded_link(&Some("Apply here by July 12".into()), &None, page, &links).as_deref(), Some("https://tinyurl.com/splash-issta-sv26"), "the model never sees link targets; the anchor in the quote resolves it");
        assert_eq!(grounded_link(&Some("Applications are open".into()), &None, page, &links), None, "no anchor in the quote, no link");
        assert_eq!(grounded_link(&Some("Not on the page".into()), &Some("https://tinyurl.com/splash-issta-sv26".into()), page, &links), None);
        assert_eq!(grounded_link(&None, &Some("https://tinyurl.com/splash-issta-sv26".into()), page, &links), None, "no quote, no link");
        let page = "Submission Web Site: https://icfp27.hotcrp.com";
        assert_eq!(grounded_link(&Some("Submission Web Site: https://icfp27.hotcrp.com".into()), &Some("https://icfp27.hotcrp.com/".into()), page, &[]).as_deref(), Some("https://icfp27.hotcrp.com/"));
        // Reworded label, but the URL is written on the page right under
        // a heading with the same words: accepted. The same rewording
        // around a URL that stands elsewhere is not.
        let page = "#### SUBMISSION SITE\n\nhttps://submissions.floc26.org/cav/\n\nlong text\nmore text\nand more\n\nPolicies: https://www.acm.org/publications/policies";
        let q = Some("Submission Web Site: https://submissions.floc26.org/cav/".to_string());
        assert_eq!(grounded_link(&q, &Some("https://submissions.floc26.org/cav/".into()), page, &[]).as_deref(), Some("https://submissions.floc26.org/cav/"));
        let q = Some("Submission Web Site: https://www.acm.org/publications/policies".to_string());
        assert_eq!(grounded_link(&q, &Some("https://www.acm.org/publications/policies".into()), page, &[]), None);
        // The quote stops at the colon; the URL follows it on the page.
        let page = "*   **Submission Web Site:** https://icfp27.hotcrp.com\n*   **Submission Deadline:** Thu. 25 February 2027\n\nlong text\nmore text\nand more\n\nPolicies: https://www.acm.org/publications/policies";
        let q = Some("Submission Web Site:".to_string());
        assert_eq!(grounded_link(&q, &Some("https://icfp27.hotcrp.com".into()), page, &[]).as_deref(), Some("https://icfp27.hotcrp.com"));
        assert_eq!(grounded_link(&q, &Some("https://www.acm.org/publications/policies".into()), page, &[]), None, "a URL from elsewhere on the page is not the one the quote labels");
        assert_eq!(grounded_link(&q, &Some("https://icfp27.hotcrp.org".into()), page, &[]), None, "a URL the page does not write is not accepted");
    }

    #[test]
    fn the_notification_is_the_first_dated_entry_after_the_response() {
        // A sidebar with two identically labelled notifications and the
        // revision deadline between them (OOPSLA).
        let sidebar = "Wed 7 Apr 2027\nSubmission (Round 2)\n\nTue 15 - Sat 19 Jun 2027\nAuthor Response (Round 2)\n\nFri 2 Jul 2027\nAuthor Notification (Round 2)\n\nFri 30 Jul 2027\nRevision submission (Round 2)\n\nFri 13 Aug 2027\nAuthor Notification (Round 2)";
        let response = "Tue 15 - Sat 19 Jun 2027";
        let d = |s: &str| NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap();
        assert_eq!(entry_between(sidebar, response, d("2027-06-19"), "Fri 2 Jul 2027", d("2027-07-02"), "OOPSLA"), None, "the first entry after the response is fine");
        assert!(entry_between(sidebar, response, d("2027-06-19"), "Fri 30 Jul 2027", d("2027-07-30"), "OOPSLA").unwrap().starts_with("Fri 2 Jul 2027 / Author Notification"));
        assert!(entry_between(sidebar, response, d("2027-06-19"), "Fri 13 Aug 2027", d("2027-08-13"), "OOPSLA").unwrap().starts_with("Fri 2 Jul 2027"));
        // A list that runs backwards, the response given as two entries (POPL 2026).
        let reverse = "Thu 6 Nov 2025\nFinal acceptance notification\n\nThu 2 Oct 2025\nConditional Accept Decisions Announced\n\nThu 11 Sep 2025\nEnd of author response period\n\nMon 8 Sep 2025\nBeginning of author response period";
        let e = entry_between(reverse, "Mon 8 Sep 2025 - Thu 11 Sep 2025", d("2025-09-11"), "Thu 6 Nov 2025", d("2025-11-06"), "POPL").unwrap();
        assert!(e.starts_with("Thu 2 Oct 2025 / Conditional Accept"), "{e}");
        assert_eq!(entry_between(reverse, "Mon 8 Sep 2025 - Thu 11 Sep 2025", d("2025-09-11"), "Thu 2 Oct 2025", d("2025-10-02"), "POPL"), None);
        // A table shared with co-located events, upcoming rows first and
        // past rows after (POPL 2027): judged by date, not position; other
        // tracks' rows do not count, nor does "PLMW @ POPL" for "POPL".
        let table = "| Wed 23 Sep 2026 | VMCAI | Paper Registration |\n| Mon 5 Oct 2026 | POPL | Author notification |\n| Mon 26 Oct 2026 | POPL | Revision deadline |\n| Mon 9 Nov 2026 | POPL | Final acceptance notification |\n| Mon 7 Dec 2026 | PLMW @ POPL | Final Acceptance Decisions |\n| Mon 7 - Thu 10 Sep 2026 | POPL | Author response period |\n| Mon 14 Sep 2026 | PLMW @ POPL | Application deadline |\n| Thu 9 Jul 2026 | POPL | Paper submission deadline |";
        assert_eq!(entry_between(table, "Mon 7 - Thu 10 Sep 2026", d("2026-09-10"), "Mon 5 Oct 2026", d("2026-10-05"), "POPL"), None);
        assert!(entry_between(table, "Mon 7 - Thu 10 Sep 2026", d("2026-09-10"), "Mon 9 Nov 2026", d("2026-11-09"), "POPL").unwrap().contains("Mon 5 Oct 2026"));
        // A date without its year takes the year that puts it in between.
        assert_eq!(line_date_between("Notification: Dec 22", d("2026-12-09"), d("2027-01-15")), Some(d("2026-12-22")));
        assert_eq!(line_date_between("Camera ready: January 5", d("2026-12-09"), d("2027-01-15")), Some(d("2027-01-05")));
        assert_eq!(line_date_between("Author Notification (Round 2)", d("2026-12-09"), d("2027-01-15")), None);
        // Through validation: an error with the entry on the first pass,
        // the notification dropped on the final pass.
        let mut x = ok_extraction();
        x.conference = None;
        x.rounds = vec![round("2027-04-07", Some("2027-06-15"), Some("2027-06-19"), Some("2027-08-13"))];
        let r = &mut x.rounds[0];
        r.submission_deadline_quote = "Submission (Round 2)".into();
        r.submission_deadline_as_written = "Wed 7 Apr 2027".into();
        r.author_response_quote = Some("Author Response (Round 2)".into());
        r.author_response_as_written = Some(response.into());
        r.notification_quote = Some("Author Notification (Round 2)".into());
        r.notification_as_written = Some("Fri 13 Aug 2027".into());
        let errs = validate_cfp_links(&x, 2027, sidebar, "OOPSLA", &[], false).unwrap_err();
        assert!(errs.iter().any(|e| e.contains("Fri 2 Jul 2027")), "{errs:?}");
        assert_eq!(validate_cfp_links(&x, 2027, sidebar, "OOPSLA", &[], true).unwrap().rounds[0].notification, None);
        x.rounds[0].notification = Some("2027-07-02".into());
        x.rounds[0].notification_as_written = Some("Fri 2 Jul 2027".into());
        assert_eq!(validate_cfp_links(&x, 2027, sidebar, "OOPSLA", &[], false).unwrap().rounds[0].notification.map(|d| d.to_string()).as_deref(), Some("2027-07-02"));
    }

    #[test]
    fn a_location_the_page_does_not_state_is_left_empty() {
        let page = "CAV 2026. Main Conference: July 26-29, 2026. Submission deadline: Thu 10 Jul 2025. author response period Mon 8 Sep 2025 - Thu 11 Sep 2025. Final acceptance notification Thu 6 Nov 2025";
        let mut x = ok_extraction();
        x.conference = Some(ConferenceInfo { dates_quote: "July 26-29, 2026".into(), start_date: "2026-07-26".into(), end_date: "2026-07-29".into(), city: Some("Lisbon".into()), country: Some("Portugal".into()) });
        let c = validate_cfp(&x, 2026, page, "").unwrap().conference.unwrap();
        assert_eq!((c.city, c.country), (None, None), "not on the page: not taken from the model's memory");
        let c = validate_cfp(&x, 2026, &format!("{page} in Lisbon, Portugal"), "").unwrap().conference.unwrap();
        assert_eq!((c.city.as_deref(), c.country.as_deref()), (Some("Lisbon"), Some("Portugal")));
    }

    #[test]
    fn another_tracks_entry_on_a_joint_call_is_refused() {
        // ETAPS 2027's joint call, asked for TACAS: the model made a round
        // 1 out of ESOP's first round.
        let page = "*   Submission deadline for ESOP-round 1: May 28, 2026\n*   Submission deadline for ESOP-round 2, iFS, FoSSaCS, TACAS: Thursday, October 15, 2026\n*   Rebuttal for ESOP-round 1: July 20-22, 2026\n*   Notification for ESOP-round 1: August 6, 2026\n*   Paper notification and TACAS mandatory artifact notification: Tuesday, December 22, 2026";
        let siblings = vec!["ESOP".to_string()];
        assert_eq!(other_tracks_entry(page, "Submission deadline for ESOP-round 1", "TACAS", &siblings), Some("ESOP"));
        assert_eq!(other_tracks_entry(page, "Submission deadline for ESOP-round 2, iFS, FoSSaCS, TACAS", "TACAS", &siblings), None, "names this track too");
        assert_eq!(other_tracks_entry(page, "Paper notification and TACAS mandatory artifact notification", "TACAS", &siblings), None);
        assert_eq!(other_tracks_entry("Paper submission: Oct 15", "Paper submission", "TACAS", &siblings), None, "an entry naming no track applies to all");
        assert_eq!(other_tracks_entry(page, "Submission deadline for ESOP-round 1", "ESOP", &["TACAS".to_string()]), None, "asked for ESOP it is ESOP's");
        let mut x = ok_extraction();
        x.rounds[0].submission_deadline_quote = "Submission deadline for ESOP-round 1".into();
        x.rounds[0].submission_deadline_as_written = "May 28, 2026".into();
        x.rounds[0].submission_deadline = "2026-05-28".into();
        x.rounds[0].author_response_quote = None;
        x.rounds[0].author_response_start = None;
        x.rounds[0].author_response_end = None;
        x.rounds[0].notification = None;
        x.rounds[0].notification_quote = None;
        x.conference = None;
        let errs = validate_cfp_tracks(&x, 2027, page, "TACAS", &siblings, &[], true).unwrap_err();
        assert!(errs.iter().any(|e| e.contains("entry for the ESOP track, not for TACAS")), "{errs:?}");
        assert!(validate_cfp_tracks(&x, 2027, page, "ESOP", &["TACAS".to_string()], &[], true).is_ok(), "the same entry is fine for ESOP");
        // ESOP's second round ends with the shared notification line, which
        // names only TACAS: the round is ESOP's, its notification stands.
        let mut y = x.clone();
        y.rounds[0].submission_deadline_quote = "Submission deadline for ESOP-round 2, iFS, FoSSaCS, TACAS".into();
        y.rounds[0].submission_deadline_as_written = "Thursday, October 15, 2026".into();
        y.rounds[0].submission_deadline = "2026-10-15".into();
        y.rounds[0].notification_quote = Some("Paper notification and TACAS mandatory artifact notification".into());
        y.rounds[0].notification_as_written = Some("Tuesday, December 22, 2026".into());
        y.rounds[0].notification = Some("2026-12-22".into());
        let c = validate_cfp_tracks(&y, 2027, page, "ESOP", &["TACAS".to_string()], &[], true).unwrap();
        assert_eq!(c.rounds[0].notification.map(|d| d.to_string()).as_deref(), Some("2026-12-22"), "a shared notification line is not another track's");
    }

    #[test]
    fn a_rounds_notification_precedes_the_next_round() {
        let page = "Submission (Round 1) Wed 14 Oct 2026. Author Notification (Round 1) Fri 18 Dec 2026. Submission (Round 2) Wed 7 Apr 2027. Author Notification (Round 2) Fri 30 Jul 2027.";
        let mut x = ok_extraction();
        x.conference = None;
        x.rounds = vec![round("2026-10-14", None, None, Some("2027-07-30")), round("2027-04-07", None, None, None)];
        for r in &mut x.rounds {
            r.submission_deadline_quote = "Submission".into();
        }
        x.rounds[0].submission_deadline_as_written = "Wed 14 Oct 2026".into();
        x.rounds[1].submission_deadline_as_written = "Wed 7 Apr 2027".into();
        x.rounds[0].notification_quote = Some("Author Notification (Round 2)".into());
        x.rounds[0].notification_as_written = Some("Fri 30 Jul 2027".into());
        let errs = validate_cfp(&x, 2027, page, "").unwrap_err();
        assert!(errs.iter().any(|e| e.contains("after round 2 submission deadline")), "{errs:?}");
        x.rounds[0].notification = Some("2026-12-18".into());
        x.rounds[0].notification_quote = Some("Author Notification (Round 1)".into());
        x.rounds[0].notification_as_written = Some("Fri 18 Dec 2026".into());
        assert!(validate_cfp(&x, 2027, page, "").is_ok());
    }

    #[test]
    fn accepts_consistent_dates() {
        let page = "POPL 2026, Sun 11 - Sat 17 January 2026, Rennes. Submission deadline: Thu 10 Jul 2025. author response period Mon 8 Sep 2025 - Thu 11 Sep 2025. Final acceptance notification Thu 6 Nov 2025";
        let c = validate_cfp(&ok_extraction(), 2026, page, "").unwrap();
        assert_eq!(c.rounds[0].submission, NaiveDate::from_ymd_opt(2025, 7, 10).unwrap());
        assert_eq!(c.conference.unwrap().city.as_deref(), Some("Rennes"));
        // Conference dates the page does not state are dropped when there
        // are deadlines, and rejected (for the retry) when there is nothing else.
        let c = validate_cfp(&ok_extraction(), 2026, "Submission deadline: Thu 10 Jul 2025. author response period Mon 8 Sep 2025 - Thu 11 Sep 2025. Final acceptance notification Thu 6 Nov 2025", "").unwrap();
        assert!(c.conference.is_none(), "invented conference dates are dropped");
        let mut x = ok_extraction();
        x.rounds.clear();
        x.has_submission_deadline = false;
        let errs = validate_cfp(&x, 2026, "POPL 2026 takes place in Rennes.", "").unwrap_err();
        assert!(errs.iter().any(|e| e.contains("dates_quote")), "{errs:?}");
        assert!(validate_cfp(&x, 2026, "POPL 2026, Sun 11 - Sat 17 January 2026, Rennes.", "").unwrap().conference.is_some());
        x.conference.as_mut().unwrap().dates_quote = "January 11–17, 2026".into();
        assert!(validate_cfp(&x, 2026, "POPL 2026 takes place January 11–17, 2026 in Rennes.", "").unwrap().conference.is_some());
        x.conference.as_mut().unwrap().dates_quote = "January 2026".into();
        assert!(validate_cfp(&x, 2026, "POPL 2026 takes place in January 2026 in Rennes.", "").is_err(), "a quote without the days does not ground the dates");
    }

    #[test]
    fn rejects_bad_ordering_and_dates() {
        let mut x = ok_extraction();
        x.rounds[0].notification = Some("2025-08-01".into());
        assert!(validate_cfp(&x, 2026, "", "").unwrap_err().iter().any(|e| e.contains("before an earlier date")));
        let mut x = ok_extraction();
        x.rounds[0].submission_deadline = "2025-02-31".into();
        assert!(validate_cfp(&x, 2026, "", "").is_err());
        let mut x = ok_extraction();
        x.conference.as_mut().unwrap().start_date = "2027-01-11".into();
        x.conference.as_mut().unwrap().end_date = "2027-01-17".into();
        assert!(validate_cfp(&x, 2026, "", "").unwrap_err().iter().any(|e| e.contains("not in 2026")));
        let x = ok_extraction();
        assert!(validate_cfp(&x, 2026, "a page without that date", "").unwrap_err().iter().any(|e| e.contains("does not appear")));
    }

    #[test]
    fn grounding_is_whitespace_and_case_insensitive() {
        assert!(page_contains("Deadline:   Thu 10\n Jul 2025", "thu 10 jul 2025"));
        assert!(page_contains("Submissions due October 10, 2025 (AoE)", "October 10 2025"));
        assert!(!page_contains("nothing here", "Thu 10 Jul 2025"));
        // An altered date never passes, whatever else matches.
        let page = "Important dates. Paper submission deadline: Thu 10 Jul 2025.";
        assert!(page_contains(page, "Paper submission deadline: Thu 10 Jul 2025"));
        assert!(!page_contains(page, "Paper submission deadline: Thu 17 Jul 2025"));
        assert!(!page_contains(page, "Paper submission deadline: Thu 10 Aug 2025"));
        assert!(!page_contains(page, "Paper submission deadline: Thu 10 Jul 2026"));
        // A stripped URL in the quote is still tolerated.
        assert!(page_contains("The deadline is July 10, 2025 anywhere on earth (AoE)", "The deadline is July 10, 2025 anywhere on earth (AoE): https://en.wikipedia.org/wiki/Anywhere_on_Earth"));
    }

    #[test]
    fn stages_follow_the_calendar() {
        let d = |s: &str| NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap();
        let c = validate_cfp(&ok_extraction(), 2026, "Sun 11 - Sat 17 January 2026. Submission deadline: Thu 10 Jul 2025. author response period Mon 8 Sep 2025 - Thu 11 Sep 2025. Final acceptance notification Thu 6 Nov 2025", "").unwrap();
        let (conf, dl) = (c.conference.as_ref(), c.deadlines());
        assert_eq!(stage(None, None, d("2025-01-01")), Stage::Future);
        assert_eq!(stage(conf, dl.as_ref(), d("2025-08-01")), Stage::DeadlinesAvailable);
        assert_eq!(stage(conf, dl.as_ref(), d("2025-09-11")), Stage::DeadlinesAvailable);
        assert_eq!(stage(conf, dl.as_ref(), d("2025-09-12")), Stage::DeadlinesAvailable, "rebuttal over, decision still ahead");
        assert_eq!(stage(conf, dl.as_ref(), d("2025-11-06")), Stage::DeadlinesAvailable);
        assert_eq!(stage(conf, dl.as_ref(), d("2025-11-07")), Stage::PostRebuttal);
        assert_eq!(stage(conf, dl.as_ref(), d("2026-01-18")), Stage::Happened);
        assert_eq!(stage(conf, None, d("2025-08-01")), Stage::ConferenceAvailable);
        assert_eq!(stage(None, dl.as_ref(), d("2025-08-01")), Stage::DeadlinesAvailable);
        assert!(Stage::ConferenceAvailable.active() && !Stage::PostRebuttal.active());
        assert!(deadlines_active(dl.as_ref(), d("2025-11-06")) && !deadlines_active(dl.as_ref(), d("2025-11-07")));
        assert!(conference_active(conf, d("2026-01-17")) && !conference_active(conf, d("2026-01-18")));
        assert!(conference_active(None, d("2030-01-01")) && deadlines_active(None, d("2030-01-01")));
    }

    #[test]
    fn date_must_be_written_next_to_its_quote() {
        // A table where the model could pair a label with a neighbouring row's date.
        let page = "| Tue 19 May - Mon 25 May 2026 | SAS Artifact | Clarification Period |\n| Tue 19 - Fri 22 May 2026 | OOPSLA | Author Response (Round 2) |\n| Wed 10 Jun 2026 | OOPSLA | Author Notification (Round 2) |\n| Submission deadline | Thu 10 Jul 2025 | x |\n| Final acceptance notification | Thu 6 Nov 2025 | x |\n| author response period | Mon 8 Sep 2025 - Thu 11 Sep 2025 | x |";
        assert!(near_on_page(page, "Author Response (Round 2)", "Tue 19 - Fri 22 May 2026"));
        assert!(!near_on_page(page, "Author Notification (Round 2)", "Tue 19 May - Mon 25 May 2026"));
        // Sidebar style: date on the line before its label, quotes spanning two lines.
        let side = "**Fri 10 Oct 2025**\n**Submission (Round 1)**\nTue 2 - Fri 5 Dec 2025\nAuthor Response (Round 1)";
        assert!(near_on_page(side, "Submission (Round 1)", "Fri 10 Oct 2025"));
        assert!(near_on_page(side, "Fri 10 Oct 2025\nSubmission (Round 1)", "Fri 10 Oct 2025"));
        assert!(!near_on_page(side, "Author Response (Round 1)", "Fri 10 Oct 2025"));
        // Punctuation differences are tolerated like everywhere else.
        assert!(near_on_page("Please apply before November 10th, 2025 AoE.", "before November 10th", "November 10th 2025, AoE"));
        // A quote that states the date itself needs no separate entry.
        let mut y = ok_extraction();
        y.rounds[0].submission_deadline_quote = "The submission deadline is 11:59PM July 10, 2025".into();
        y.rounds[0].submission_deadline_as_written = "Thu 10 Jul 2025".into();
        assert!(validate_cfp(&y, 2026, "The submission deadline is 11:59PM July 10, 2025 anywhere on earth.\n\n| Thu 10 Jul 2025 | Submission |\n| Final acceptance notification | Thu 6 Nov 2025 |\n| author response period | Mon 8 Sep 2025 - Thu 11 Sep 2025 |", "").is_ok());
        let mut x = ok_extraction();
        x.rounds[0].notification_as_written = Some("Wed 10 Jun 2026".into());
        let errs = validate_cfp(&x, 2026, page, "").unwrap_err();
        assert!(errs.iter().any(|e| e.contains("not in the same entry")), "{errs:?}");
        assert!(validate_cfp(&ok_extraction(), 2026, page, "").is_ok());
    }

    #[test]
    fn conflict_is_kept_only_for_a_different_date() {
        let page = "Submission deadline: Thu 10 Jul 2025. author response period Mon 8 Sep 2025 - Thu 11 Sep 2025. Final acceptance notification Thu 6 Nov 2025. The deadline is Thursay, 10 July 2025 AoE. The deadline was extended to 17 July 2025. Important dates up till 1 Jul 2026. The deadline is 10 July.";
        let mut x = ok_extraction();
        x.rounds[0].submission_deadline_conflict = Some("Thursay, 10 July 2025 AoE".into());
        assert_eq!(validate_cfp(&x, 2026, page, "").unwrap().rounds[0].submission_conflict, None, "same date restated is not a conflict");
        x.rounds[0].submission_deadline_conflict = Some("The deadline is 10 July".into());
        assert_eq!(validate_cfp(&x, 2026, page, "").unwrap().rounds[0].submission_conflict, None, "same date without the year is not a conflict");
        x.rounds[0].submission_deadline_conflict = Some("deadline was extended to 17 July 2025".into());
        assert_eq!(validate_cfp(&x, 2026, page, "").unwrap().rounds[0].submission_conflict.as_deref(), Some("deadline was extended to 17 July 2025"));
        x.rounds[0].submission_deadline_conflict = Some("up till 1 Jul 2026".into());
        assert_eq!(validate_cfp(&x, 2026, page, "").unwrap().rounds[0].submission_conflict, None, "a date that does not name the deadline is not a conflict");
        x.rounds[0].submission_deadline_conflict = Some("Extended to 24 July 2025".into());
        assert_eq!(validate_cfp(&x, 2026, page, "").unwrap().rounds[0].submission_conflict, None, "a statement not on the page is dropped");
        // A quote whose own day differs from the date chosen is itself the
        // conflicting statement; a round number in the quote is not a day.
        let page = "Submission (Round 1)\nFri 10 Oct 2025\nApply here by July 12. Sun 19 Jul 2026 Application Deadline";
        let mut x = ok_extraction();
        x.conference = None;
        x.rounds = vec![round("2025-10-10", None, None, None)];
        x.rounds[0].submission_deadline_quote = "Submission (Round 1)".into();
        x.rounds[0].submission_deadline_as_written = "Fri 10 Oct 2025".into();
        assert_eq!(validate_cfp(&x, 2026, page, "").unwrap().rounds[0].submission_conflict, None);
        x.rounds[0].submission_deadline_quote = "Apply here by July 12".into();
        x.rounds[0].submission_deadline_as_written = "Sun 19 Jul 2026".into();
        x.rounds[0].submission_deadline = "2026-07-19".into();
        assert_eq!(validate_cfp(&x, 2026, page, "").unwrap().rounds[0].submission_conflict.as_deref(), Some("Apply here by July 12"));
        // A dates table: the workshops row is not a conflict for the papers row.
        let table = "| Thu 9 Jul 2026 | POPL | Paper submission deadline |\n| Fri 24 Jul 2026 | Workshops | Submission deadline |\n| Mon 5 Oct 2026 | POPL | Author notification |";
        let mut y = ok_extraction();
        y.conference = None;
        y.rounds = vec![round("2026-07-09", None, None, None)];
        y.rounds[0].submission_deadline_quote = "Paper submission deadline".into();
        y.rounds[0].submission_deadline_as_written = "Thu 9 Jul 2026".into();
        y.rounds[0].submission_deadline_conflict = Some("Fri 24 Jul 2026 | Workshops | Submission deadline".into());
        assert_eq!(validate_cfp(&y, 2026, table, "POPL").unwrap().rounds[0].submission_conflict, None, "another track's row is not a conflict");
        y.rounds[0].submission_deadline_conflict = Some("Fri 24 Jul 2026 | POPL | Submission deadline".into());
        assert_eq!(validate_cfp(&y, 2026, &format!("{table}\n| Fri 24 Jul 2026 | POPL | Submission deadline |"), "POPL").unwrap().rounds[0].submission_conflict.is_some(), true);
    }

    #[test]
    fn lone_round_labelled_first_is_rejected() {
        let page = "Submission deadline: Thu 10 Jul 2025. author response period Mon 8 Sep 2025 - Thu 11 Sep 2025. Final acceptance notification Thu 6 Nov 2025";
        let mut x = ok_extraction();
        x.rounds[0].label = "Round 1".into();
        let errs = validate_cfp(&x, 2026, page, "").unwrap_err();
        assert!(errs.iter().any(|e| e.contains("the only round is labelled")), "{errs:?}");
        x.rounds[0].label = String::new();
        assert!(validate_cfp(&x, 2026, page, "").is_ok());
    }

    #[test]
    fn volunteer_deadline_must_precede_the_conference() {
        let page = "Application deadline: Wed 16 Sep 2026";
        let x = VolunteerExtraction {
            page_is_about_conference: true,
            has_volunteer_program: true,
            application_deadline_quote: Some("Application deadline".into()),
            application_deadline_as_written: Some("Wed 16 Sep 2026".into()),
            application_deadline_conflict: None,
            application_quote: None,
            application_deadline: Some("2026-09-16".into()),
            how_to_apply: Some("Fill in the form.".into()),
            application_url: None,
        };
        let end = NaiveDate::from_ymd_opt(2026, 1, 16).unwrap();
        let errs = validate_volunteer(&x, 2026, page, Some(end)).unwrap_err();
        assert!(errs.iter().any(|e| e.contains("after the conference ends")), "{errs:?}");
        assert!(validate_volunteer(&x, 2026, page, Some(NaiveDate::from_ymd_opt(2026, 10, 9).unwrap())).unwrap().is_some());
        // Asked about the 2027 edition (October 2027), the search finds the
        // 2026 edition's page: its deadline is over a year early.
        let errs = validate_volunteer(&x, 2027, page, Some(NaiveDate::from_ymd_opt(2027, 10, 15).unwrap())).unwrap_err();
        assert!(errs.iter().any(|e| e.contains("earlier edition")), "{errs:?}");
        // A January conference recruits in the autumn before: still fine.
        assert!(validate_volunteer(&x, 2027, page, Some(NaiveDate::from_ymd_opt(2027, 1, 23).unwrap())).unwrap().is_some());
        // A deadline without its quote is refused: the model must show its evidence.
        let mut y = x.clone();
        y.application_deadline_quote = None;
        assert!(validate_volunteer(&y, 2026, page, None).is_err());
        // Not about the conference: never data.
        let mut z = x.clone();
        z.page_is_about_conference = false;
        assert!(validate_volunteer(&z, 2026, page, None).is_err());
        // The words pointing to the form give another day than the sidebar
        // deadline: they are the conflicting statement, and the form is
        // resolved from the anchor inside them.
        let page = "Applications are open: Apply here by September 9.\n\nImportant Dates\nWed 16 Sep 2026\nApplication deadline";
        let mut w = x.clone();
        w.application_quote = Some("Apply here by September 9".into());
        let links = vec![("here".to_string(), "https://forms.example.org/sv".to_string())];
        let v = validate_volunteer_links(&w, 2026, page, None, &links).unwrap().unwrap();
        assert_eq!(v.deadline_conflict.as_deref(), Some("Apply here by September 9"));
        assert_eq!(v.application_url.as_deref(), Some("https://forms.example.org/sv"));
    }

    #[test]
    fn conference_only_page_is_valid() {
        let mut x = ok_extraction();
        x.has_submission_deadline = false;
        x.rounds.clear();
        let c = validate_cfp(&x, 2026, "", "").unwrap();
        assert!(c.rounds.is_empty() && c.conference.is_some());
        x.conference = None;
        assert!(validate_cfp(&x, 2026, "", "").is_err());
    }

    #[test]
    fn diff_reports_changed_dates_only() {
        let page = "Submission deadline: Thu 10 Jul 2025. author response period Mon 8 Sep 2025 - Thu 11 Sep 2025. Final acceptance notification Thu 6 Nov 2025";
        let a = validate_cfp(&ok_extraction(), 2026, page, "").unwrap();
        let mut x = ok_extraction();
        x.rounds[0].submission_deadline = "2025-07-17".into();
        x.submission_details = "different prose".into();
        let b = validate_cfp(&x, 2026, page, "").unwrap();
        let d = diff_cfp(&a, &b, chrono::Utc::now());
        assert_eq!(d.len(), 1);
        assert_eq!((d[0].field.as_str(), d[0].old.as_str(), d[0].new.as_str()), ("round 1 submission", "2025-07-10", "2025-07-17"));
        assert!(diff_cfp(&a, &a, chrono::Utc::now()).is_empty());
    }

    #[test]
    fn quotes_come_before_their_values_in_the_schema() {
        let s = serde_json::to_string(&schemars::schema_for!(CfpExtraction)).unwrap();
        assert!(s.find("submission_deadline_quote").unwrap() < s.find("\"submission_deadline\"").unwrap(), "{s}");
        assert!(s.find("notification_quote").unwrap() < s.find("\"notification\"").unwrap());
        let v = serde_json::to_string(&schemars::schema_for!(VolunteerExtraction)).unwrap();
        assert!(v.find("application_deadline_quote").unwrap() < v.find("\"application_deadline\"").unwrap());
        assert!(v.find("page_is_about_conference").unwrap() < v.find("has_volunteer_program").unwrap());
    }

    #[test]
    fn schema_has_date_pattern() {
        let s = serde_json::to_value(schemars::schema_for!(CfpExtraction)).unwrap();
        let text = s.to_string();
        assert!(text.contains("^[0-9]{4}-[0-9]{2}-[0-9]{2}$"), "{text}");
    }
}
