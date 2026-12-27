# Behaviour where other processors differ

When sources disagree, citeprocx follows the explicit text of the CSL specification first, then the official test suite, then the observed output of citeproc-js. This page lists the deliberate differences from citeproc-js 2.5.0. They were found by running it, not by reading its source.

- **All styles:** [Reading styles](#reading-styles), [Reading references](#reading-references), [Elements and formatting](#elements-and-formatting), [Citations and bibliography entries](#citations-and-bibliography-entries), [Authors in the text](#authors-in-the-text), [Groups of cites](#groups-of-cites), [Ambiguous cites](#ambiguous-cites), [Labels](#labels), [Positions of cites](#positions-of-cites), [Sorting](#sorting), [Text case](#text-case), [Rendering dates](#rendering-dates), [Numbers](#numbers), [Names](#names)
- **Styles of CSL-M,** for legal and multilingual citations: [Containers](#containers-in-csl-m), [References without an entry](#references-without-an-entry-in-csl-m), [Parallel cites](#parallel-cites-in-csl-m), [Titles](#titles-in-csl-m), [Modules for jurisdictions](#modules-for-jurisdictions-in-csl-m), [Layouts by language](#layouts-by-language-in-csl-m), [Translations and reprints](#translations-and-reprints-in-csl-m), [Conditions](#conditions-of-csl-m), [Labels in numbers](#labels-in-numbers-of-csl-m), [Several publishers](#several-publishers-in-csl-m), [Groups with a test](#groups-with-a-test-in-csl-m), [Fields in several languages](#fields-in-several-languages), [Abbreviation lists](#abbreviation-lists), [Institutions](#institutions-in-csl-m)

Each table has the input, then what both processors do with it. The paragraphs describe citeprocx.

## Reading styles

| Input | citeproc-js | citeprocx |
|---|---|---|
| Macro that is defined twice | uses the first one | error in plain CSL, warning in CSL-M |
| Call to a macro that is not defined | renders nothing | error in plain CSL, warning in CSL-M |
| Macros that call each other in a circle | works if they are never rendered | error |
| Second `cs:if` in a `cs:choose` | reads it as `cs:else-if` | error in plain CSL, warning in CSL-M |
| `cs:if` without a condition | renders both that branch and the next one | error |
| Unknown condition, such as `foo="bar"` | renders both that branch and the next one | never true, with a warning |
| Conditions of CSL-M in a plain style | works | never true, with a warning |
| Two sources on `cs:text`, or none | uses one of them, or renders nothing | error |
| Unknown variable, term or item type | silently counts as not set | the same, with a warning |
| Unknown attribute | ignored | ignored |

A plain style is one with `version="1.0"`, a CSL-M style has `version="1.1mlz1"`. All published styles compile under these rules. The errors only concern plain styles that violate the CSL schema, where silently rendering something else would hide the mistake. CSL-M gets warnings instead because published files contain these violations.

With `match="all"`, which is the default, the specification asks that a condition is true for all given values. By the letter, `type="book webpage"` could then never be true, because a reference has only one type. Many published styles write this and mean one of the types. citeprocx reads it this way too, like citeproc-js. Other conditions with several values follow the specification.

Some styles escape characters twice, such as `&amp;#160;` for a no-break space. As in citeproc-js, numbers of characters, `&amp;lt;`, `&amp;gt;` and `&amp;quot;` are read as the characters they stand for.

A term that CSL does not know, such as `number-01`, can be used if the style defines it in its own `cs:locale`. This follows citeproc-js and its tests.

Names that are unknown today may come from a later version of CSL, so they do not stop a style from working.

## Reading references

| Input | citeproc-js | citeprocx |
|---|---|---|
| `raw` date with other words, such as `Published March 2020` or `2020a` | finds the date in it and drops the rest | shows the text as it is |
| `raw` date with `c.` or `ca.`, such as `c. 1850` | the year alone | an uncertain date, as both do for `circa 1850` |
| `raw` date with names of months in other languages, such as `Juni 2020` | recognizes those that start like the English ones | shows the text as it is |
| `raw` range with an en dash, such as `2019–2020` or `March–April 2020` | only one of the years or months | the range |
| `raw` date with impossible parts, such as `2005-13-40` | uses some of the parts | shows the text as it is |
| `raw` date with a time after a space, such as `2005-12-15 10:10` | reads the 10th as the day | ignores the time |
| Date given as a string instead of an object | counts as missing | reads it like `raw` |
| Zeros in `date-parts`, such as `[2005, 0, 0]` | renders the zeros | unknown month and day |
| `circa` with the text `"0"` | uncertain | not uncertain |
| `season` with a number other than 1 to 4 | shows the number | ignored |
| `event-title` in the data if the style asks for `event`, or the other way round | counts as missing, so many styles show no conference: `Presented at` | both are the same variable, because the specification calls `event` a deprecated variant of `event-title` |

The labels `p.` and `pp.` at the start of `page`, `vol.` at the start of `volume` and `no.` at the start of `issue` are left out, because the style decides about them. Otherwise, `pp. 5-7` would become `p. pp. 5-7`. citeproc-js does the same, but only in lower case and with both the period and a space.

A `DOI` that is stored as an address such as `https://doi.org/10.1000/xyz`, or as `doi:10.1000/xyz`, is read without what stands in front of `10.`, because the style decides about that as well. citeproc-js keeps it, so most styles show `https://doi.org/https://doi.org/10.1000/xyz`. The test `textcase_RepeatedTitleBug` of the CSL project expects this address, although it leads nowhere and the test is about something else.

Numeric dates, ranges such as `2004/2006`, the marks `~` and `?`, open ranges and seasons as months 13 to 24 are read as in citeproc-js. So are dates in English, such as `March 4, 2020`, `4 Mar. 2020`, `2020 Mar 4`, `Spring 2020`, `March-April 2020` and `44 BC`.

Variables in the text of `note` are read, because Zotero and other programs store what they have no field for there. They stand at the start as lines such as `event-date: 2004-10-01`, with at most one line of other text in front, or anywhere as `{:event-date: 2004-10-01}`. A name is written as `Family || Given`, and several names of a variable stand on consecutive lines. A date in the note replaces the one that the variable has, and `type` replaces the type. Any other variable that already has a value of its own keeps it. What was read is no longer part of the note. citeproc-js does the same, except that it also removes lines with unknown names, which citeprocx leaves in the note.

The address of a DOI, such as `https://doi.org/10.1000/xyz`, answers a request for `application/vnd.citationstyles.csl+json` with the data of Crossref, which differs from CSL-JSON in two points. citeprocx reads both, and citeproc-js neither:

- An organization in a list of names has `name` instead of `literal`. Some publishers also name the universities of the authors there, which then look like authors.
- The types have other names. For example, `journal-article` is `article-journal`, `proceedings-article` is `paper-conference`, `monograph` is `book`, `dissertation` is `thesis` and `posted-content`, a preprint, is `article`. Types without a counterpart, such as `component`, stay unknown.

A line break or tab in a value is read as one space together with the white space around it, because it mostly comes from the indented XML of a publisher. citeproc-js turns line breaks into spaces but keeps the indentation as no-break spaces.

`&amp;` in a value is read as `&`, also if it is escaped twice as in `&amp;amp;`. About 3% of the works at Crossref have it, as in `Public Money &amp; Management`, and hardly any real title does. citeproc-js shows it as it is. Other escapes such as `&lt;` stay as they are in both.

Fields whose value makes no sense for their variable, such as a list where a text belongs, are left out. Malformed JSON and references without an `id` are errors.

## Elements and formatting

| Input | citeproc-js | citeprocx |
|---|---|---|
| `text-case` on `cs:text` with a macro | ignored, so the style `bibtex` makes keys such as `Doe_2020` | applied to the output of the macro, as the specification allows: `doe_2020` |
| `text-case` on `cs:date` | ignored | applied to the whole date, as the specification allows |
| Quotation marks of nested elements that both have `quotes="true"` | the same marks twice | outer and inner marks alternate |
| `strip-periods` for a macro or group with an address | `URL` and `DOI` keep their periods | the same, although the specification speaks of any periods. The address would lead nowhere without them |
| Quotation marks and apostrophes in a number variable that starts with a digit, with `cs:text`, as in `2nd "revised" edition` | stay straight, except in `edition` | become typographic as in all other text |
| `strip-periods` for a period between two digits, as in the section `50.1` | kept in `cs:number` and in variables for numbers | always kept, because it belongs to the number |
| `strip-periods` on a macro or group, for affixes and months within it | removes none of their periods | removes them, because the specification says that the attribute of a parent also affects affixes |
| `quotes="false"` on a title with single quotation marks inside | changes them to double ones | makes no difference, because it is the default |
| Brackets of a style that do not fit together, such as the prefix `[` and the suffix `)` | corrected, but sometimes also where they fit: `(https://example.org/a_b, 10 mars 2021]` | shown as the style has them |
| `strip-periods="false"` on a text in quotation marks | keeps a comma or period behind it out of the quotation marks | makes no difference, because it is the default |
| A comma or period from another element behind a text that the style formats and puts in quotation marks, if the locale puts it inside of the marks | stands outside of the marks or of the formatted text, as in `“<i>A</i>”, B` or `“<i>A</i>,” B` | stands inside of both: `“<i>A,</i>” B`. As in citeproc-js, it stands behind markup in a title: `“CO<sub>2</sub>,” B` |
| The same with a comma or period at the start of the suffix that the user gives to a cite | stands outside of the marks | stands inside of them, like any other. A `?` or `!` stays outside in both processors, because it is no part of the title |
| A period or colon behind a `?` or `!` in italics or quotation marks, as in `<i>Why?</i>` and `: ` | both are kept, `<i>Why?</i>: 3`, but without the format only the `?`: `Why? 3` | only the `?` is kept in both cases |
| `vertical-align="baseline"` within a superscript | `<span style="baseline">` | `<span class="baseline">`, as the test suite expects |
| `font-weight="light"` | no markup | `font-weight:lighter` |
| `DOI` with characters such as `<` or `#`, which old ones have, behind the prefix `https://dx.doi.org/` or `http://doi.org/` | shown as they are, which breaks the address | become `%3C` or `%23`, as in both processors behind `https://doi.org/`. What is encoded already stays as it is |
| Markup around quotation marks of another language, as in `<i>The ‘Tribe’</i>` in a German document | is shown as text: `&lt;i&gt;` | is read as markup |
| Links, if the application asks for them | `URL` and `DOI`. A `URL` without a scheme and everything else in these two variables gets a link to `https://doi.org/`, also `javascript:alert(1)`. Characters such as `<` in a DOI are encoded twice, so the link does not work | also `PMID` and `PMCID`, as the specification wants. Only addresses with `http://` or `https://` and identifiers with the right form become links, and special characters are encoded once. Links are off by default, although the specification prefers them, because they would change the output of applications that make links themselves |
| The start of a link from a prefix such as `http://dx.doi.org/` | begins behind the prefix. Only `https://doi.org/` belongs to the link | contains the start of the address, as the specification wants |
| `URL` with `form="short"` | only the host, as in `https://example.org` | the whole address, which leads to the source. The specification has no short form for it |
| Markup and quotation marks in `URL` and `DOI` | read like those of a title, which breaks some addresses | kept as they are |
| A space at the end of a formatted element and one at the start of the next, as in `<i>A</i> ` and ` B` | both are kept | one is kept, as between elements without a format |
| A delimiter that starts with punctuation behind a suffix with other punctuation, such as `:` behind `;` | both are kept, as in `;:` | one is kept, by the same rules as between a suffix and a prefix, for which both processors agree |
| A period or comma at the end of an element, and one with a space at the end of the group around it, as in `.` and `. ` | the space is lost: `A.3` | the space is kept: `A. 3` |
| A prefix `; ` behind a period that two nested elements both have as their suffix | is left out, as in `A. B` | is kept, as in `A.; B` and behind a single suffix |
| A no-break space from one element and a plain one from the next | both are kept | the no-break space is kept, as one of two equal spaces |
| Two spaces in a row | become a no-break space and a space | are kept. In a CSL-M style the first one becomes a no-break space, as the tests of CSL-M expect |
| A plain space inside of French quotation marks or in front of `;`, `:`, `?` and `!` in the text of a reference or in a `term` or `value` | becomes a narrow no-break space in most cases | is kept, because the text belongs to the user or the author of the style. In a CSL-M style it becomes narrow, as the tests of CSL-M expect |

`cs:text` reads the markup and quotation marks in a number variable, while `cs:number` shows them as they are if the text starts with a digit, as in `1<sup>er</sup>`. This follows the test suite and citeproc-js. In a CSL-M style, `cs:number` reads the markup of a text that is not numeric, and removes the space around single hyphens in it, as the tests of CSL-M expect.

A macro is treated like `cs:group`: it is left out if it asks for variables and all of them are empty.

Rendering one cite or bibliography entry stops with an error if it exceeds the limits on work or on the size of the output. The limits count elements and bytes, not time, so the result does not depend on the machine.

The defaults come from measurements. One cite or entry may take 100,000 steps. All 2,914 published styles need at most 1,199, even for a reference with every field and 100 people in each role, and a style that shows 3,000 authors needs 3,269. All cites and entries of a document may take 10,000 steps on average, so the limit grows with the document. This is counted for each update, and it includes the sort keys and the first comparison of ambiguous cites. An edit takes less work than a new document, so a document close to the limit can be edited, but refused as a whole.

## Citations and bibliography entries

| Input | citeproc-js | citeprocx |
|---|---|---|
| A citation or a bibliography entry for which the style renders nothing | an English error message, or no entry if the bibliography is not numbered | an empty text, so that the application can decide what to show |
| A cite without any text next to others | the same message in its place: `([CSL STYLE ERROR: …]; Doe)` | left out with its delimiter: `(Doe)` |
| `display` in a citation, outside of groups and macros | splits the citation into blocks | is ignored, because the specification has it for bibliography entries only |
| `second-field-align` in a style that also uses `display` in the bibliography | an error in many cases | `display` wins and `second-field-align` has no effect on that entry |

A space is added between a cite and its prefix or suffix where a word would otherwise touch it. The delimiter of the style is left out in front of a prefix that starts with punctuation, as in `, and `. A delimiter such as `; ` becomes a space between a suffix that ends with a period and a prefix that starts with a capital, as in `See Smith 1990 for details. See also Brown 2010`. citeproc-js does this for every suffix with a period, also for one such as `ff.` in front of an ordinary cite. In note styles, a term at the start of a citation or behind a prefix that ends a sentence gets a capital, as in `Ibid.`. So does a term at the start of a bibliography entry, as in `Anonymous`. Affixes of the style and the citation number may stand in front of it, and a `text-case` of its own turns this off. A prefix of one word, such as `cf.`, does not end a sentence. All of this follows citeproc-js, because the specification does not mention it.

A locator can start with one of the abbreviated labels `app.`, `art.`, `bk.`, `ch.`, `col.`, `fig.`, `fol.`, `l.`, `n.`, `no.`, `op.`, `p.`, `pp.`, `para.`, `pt.`, `r.`, `sec.`, `supp.`, `sv.`, `tbl.`, `tit.`, `vol.` and `vrs.`, which then replaces the given label. In a CSL-M style, it can also start with `rn.`, `sch.`, `subch.`, `subpara.` or `subsec.`, as the specification of CSL-M says, although citeproc-js does not know these. In a plain style, labels further inside are ordinary text.

A cite shows its locator only the first time that the style asks for it, together with labels and other texts in the group around the later ones. The condition `variable="locator"` stays true. The specification of CSL-M says so, and in plain styles this follows citeproc-js, because some of them would repeat it by mistake: `(Doe 2001: 5 5)`.

The locator of a CSL-M style can contain a date and another text behind a `|`, as in `123|2010-12-01 extra`. They become `locator-date` and `locator-extra`. If they differ from those of the cite before, the position is `subsequent` and not `ibid`.

| Input | citeproc-js | citeprocx |
|---|---|---|
| `123\|2010-12-01` in a plain style | is split as well | is an ordinary text |
| An impossible date, such as `123\|2010-13-45` | shows a part of it | is the text `locator-extra` |
| The same page with another date, `123\|2010-12-01` and then `123\|2011-12-01` | `ibid`, which hides the new date | `subsequent` |
| `locator-date` or `locator-extra` in the reference data | replaces the date of the cite | is ignored |

In a CSL-M style, the `section` of a reference with the type `bill`, `gazette`, `legislation`, `regulation` or `treaty` is the start of its locator: with the section `12` and the locator `para. 6`, `cs:label` and `cs:number` for `locator` show `sec. 12 para. 6`. A section without a label is a `section`, and a locator without a label continues it, as in `sec. 12(4)`. The sections of one law count as one reference for positions and for `first-reference-note-number`, so a cite of another section can become `ibid. sec. 13`. All of this follows citeproc-js and its tests, because the specification of CSL-M does not mention it. The entries of the bibliography do not show such a locator.

| Input | citeproc-js | citeprocx |
|---|---|---|
| Locator `, 7` for a law with the section `p. 825` | `p. 825 p., 7` | `pp. 825, 7` |
| A label that has no abbreviation, such as `canon`, behind a section | `sec. 12 undefined 4` | `sec. 12 canon. 4` |
| `sec. 12-14` or `sec. 12, 13` with a locator that continues it, such as `(4)` | plural label | singular label |
| Cites that only differ in the section of the law | are ambiguous | are not |
| `section` of a law in an entry, if the data has no label such as `sec.` | shows `sec.` | shows the text of the data |

`first-reference-note-number` is empty in the note that has the first cite itself, because the specification calls it the number of a preceding note.

With `second-field-align`, the first element of the layout goes into the left margin (`csl-left-margin`) and the rest next to it (`csl-right-inline`). An element counts even if it is a `cs:group` or a macro that contains more than one field, but `cs:choose` does not. If an affix behind it starts with a punctuation mark, this mark stays in the margin, as in `[8],`. If an entry ends with a block, whether from this option or from `display`, the suffix of the layout belongs to this block. This follows citeproc-js.

`display` only has an effect on the outermost elements of the layout, also within `cs:choose`. Within a group or a macro it is ignored. This follows citeproc-js.

Spaces at the end are left out in citations and in entries with `second-field-align`, but kept in other entries.

If the names of an entry repeat those of the entry before, `subsequent-author-substitute` takes their place. The names in the data have to be the same, because `A. Smith` can be Ada or Adam. Names hidden behind "et al." are not compared, as in citeproc-js. Only the names count, not a label such as "ed.", which stays, or "et al.", which is replaced as well. A variable that stands in for missing names, such as the title, is treated like one name. A term such as "Anonymous" is never replaced, because two such works need not have the same author. All of this follows citeproc-js.

In CSL-M the court of a case is a name, `authority`. It is only replaced at the start of an entry, not in the middle as in `Doe v. Roe 93 S. Ct. 705 (Supreme Court 1973)`. citeproc-js replaces no names at all if another text stands in front of them, but the specification speaks of the first `cs:names` that is rendered.

An empty `subsequent-author-substitute` turns the first entry of an author into a heading. The space between the names and the rest is left out of the other entries, while citeproc-js keeps it in front of their first block.

### Containers in CSL-M

- `consolidate-containers` on `cs:bibliography` has a list of types. References with one of these types share an entry if they are from the same container, which means that `type`, `container-title`, `publisher` and `edition` are the same. The entry shows the first of them in the order of the bibliography.
- References with the types `bill`, `gazette`, `legislation`, `regulation` and `treaty` always share an entry if they are parts of one law. For them, `title`, `container-title`, `jurisdiction`, `volume`, `genre`, `issued` and `original-date` must be the same.
- The conditions `container-multiple` and `container-subsequent`, the position `container-subsequent` and the variable `first-container-reference-note-number` work for the types in `consolidate-containers` and in `track-containers` on `cs:style`. The variable has no value in the first cite from a container.

| Input | citeproc-js | citeprocx |
|---|---|---|
| `citation-number` of a reference that shares an entry | a number that no entry has | the number of the entry |
| References without a `container-title` | are from the same container | have no container |
| Position `container-subsequent` for parts of a law whose type is not in one of the lists | true | false, as the specification of CSL-M says |
| `container-multiple` for parts of a law whose type is in one of the lists | false | true, as the specification of CSL-M says |
| `container-multiple` in a citation | an error | the same as in the bibliography |

### References without an entry in CSL-M

With `exclude-types` on `cs:bibliography`, references of these types have no entry in the bibliography. `exclude-with-fields` does the same for references that have one of these variables. The specification of CSL-M has withdrawn it, but its test suite still has a test for it.

| Input | citeproc-js | citeprocx |
|---|---|---|
| `citation-number` if some references have no entry | the numbers of the entries have gaps | the numbers of the entries have no gaps, and references without an entry come behind them |

### Authors in the text

A cite can leave out its first names or show nothing else, for a sentence such as "Doe (1999) says". In the citation data of CSL these are the properties `suppress-author` and `author-only`, in citeprocx they are the values `Hidden` and `Only` for the authors of a cite. The names include what the style puts in their place, for example an editor or a title. In styles that cite with numbers, a cite with nothing but names is empty.

| Input | citeproc-js | citeprocx |
|---|---|---|
| Two cites of one citation, the first with only the names and the second without them | the second one is left out: `Doe` | both are shown, so that one citation is enough for a sentence: `Doe (1999)`. In a citation with such names, the cites without names come first, in whatever order the style sorts |
| Several cites with only the names | the first one | all of them, with the delimiter of the style: `Doe; Roe` |
| Only the names, if `cs:names` has affixes, such as `: ` behind the names | shown: `Doe: ` | left out: `Doe`, because they separate the names from the rest of the cite |
| Only the names, if a title in italics stands in for them | the title without its format | the title with its format |
| A cite in a note behind one with only the names | counts as a repeated cite and is short | is a first cite, because the names alone do not tell the reader which work is meant |

If all cites of a citation leave out the names and the style shows nothing else, as the MLA style does, the citation is empty.

## Groups of cites

| Input | citeproc-js | citeprocx |
|---|---|---|
| Cites with the same names that do not stand next to each other, in an in-text style with `cite-group-delimiter` or with `collapse` by year | stay where they are and do not form a group | are moved behind the first of them, as the specification says. In note styles they stay where they are |
| A cite without names behind one with names, in a style with `collapse` by year | belongs to the group of the cite in front of it: `(Doe, 2005, 1987)`. With `collapse="year-suffix"` and the same year for both, it is missing: `(Doe, 2005)` | does not belong to a group: `(Doe, 2005; 1987)` |
| `after-collapse-delimiter` behind a single cite with `collapse="year"` | used | the delimiter of the layout, because the specification only uses the other one behind a collapsed group |
| `after-collapse-delimiter` without `cite-group-delimiter` | the delimiter of the layout stands within a group | `, ` stands within a group, which is the default of the specification |
| `collapse="year-suffix"` with a locator | the letter alone stands in front of the locator: `2000a, b, p. 5` | the year is repeated for this cite and for the next one, as in the example of the specification: `2000a, 2000b, p. 5, 2000c` |
| `collapse="year-suffix"` with a prefix or suffix of the user, or with text behind the letter | the letter alone, with this text | the year is repeated |

A range of citation numbers has at least three numbers, and its cites may only differ in the number. A locator that the style shows, a suffix, or a prefix on any but the first cite ends it. In note styles, the delimiter of the layout also stands within a group if there is no `cite-group-delimiter`. If a cite follows one with a locator in the same group, `after-collapse-delimiter` stands between them. A cite of which a collapsed group leaves nothing to show is left out. A range of year suffixes has at least three letters. If there is no `year-suffix-delimiter`, but a `cite-group-delimiter`, the latter stands between year suffixes. All of this follows the test suite and citeproc-js.

### Parallel cites in CSL-M

A series is a run of cites in one citation whose references belong together, such as reports of one decision in several journals. The first reference names the others in the field `seeAlso`, which holds their ids. If a reference comes again, another series begins.

- `parallel-first` leaves out a group if the cite in front has the same values, and `parallel-last` if the next cite has. All variables of the list must agree, and at least one of them must have a value. If a group has both attributes, only the first one counts, because otherwise no cite would show it.
- `parallel-last-to-first` makes the following cites treat its variables in `parallel-last` like those in `parallel-first`.
- `no-repeat` compares with the cite in front if the cite does not belong to a series.
- `parallel-delimiter-override` stands in front of every cite of a series except the first one, and in front of a cite that leaves out a group with `no-repeat`. `parallel-delimiter-override-on-suppress` replaces it if the group is left out.
- Directly behind a series, a cite of its first reference is an "ibid.".
- If the style has one of the `parallel-` attributes, the references of a series share an entry of the bibliography at the place of the first one, with its number. Between them stands `parallel-delimiter-override` or a comma. The specification of CSL-M does not mention this. A reference that belongs to several series joins the entry of the first one, and one that begins a series keeps its own entry.

| Input | citeproc-js | citeprocx |
|---|---|---|
| Left-out groups without a delimiter for this case | often no delimiter at all | the delimiter of the layout |
| `parallel-first` and `parallel-last` without a series | often still leave out groups | no effect, as the specification of CSL-M says |
| Entry for a series if one of its references is also cited alone or in another series | some references have two entries, and entries behind it lose groups with `parallel-last` | every reference has one entry, and all entries are complete |
| `citation-number` for a series | each reference has its own | all have that of the entry |
| `no-repeat` within a series | leaves out groups | no effect, as the specification of CSL-M says |
| `parallel-first` with several variables, one of which neither reference has | no effect | the others decide |
| `no-repeat="issued"` for dates that only share the year | leaves out the group | shows it |
| These attributes in a style without CSL-M | the same effect | no effect |

## Ambiguous cites

Cites are ambiguous if their short forms are equal, even if both are empty. This is the text of a repeated cite without locator, affixes, format and access date. The section of a law in a CSL-M style is part of it, and so is `first-reference-note-number`: `Doe, supra note 1` and `Doe, supra note 2` cannot be confused. citeproc-js counts this number as well, but it often misses that two references have the same one. References that only stand in the bibliography count as well.

Ambiguous cites are told apart in the order of the specification: first the names that are shown anyway are expanded, then hidden names are added one by one and expanded if necessary. Whenever this splits a set of equal cites, the smaller sets go on from there. A set only keeps the names that split it from others, so names that did not help in the end are hidden again. The bibliography shows these names as well. What is left is tried with the conditions `disambiguate="true"`, of which one more is true in each round, and gets year suffixes in the end.

The work for this is limited, and every 8 bytes of text that have to be compared count as one more step. A document that needs more is refused with an error. The default is 5,000,000 steps and 1,000 more for each reference, so the limit grows with the document. Synthetic documents with many equal names take 41 steps for each of 1,000 references and 132 for each of 50,000. References that are made to be told apart as slowly as possible reach the limit after about half a second, measured once with 1,500 references of 300 names each while other programs were running.

| Input | citeproc-js | citeprocx |
|---|---|---|
| Year suffix for a range of years | not shown | behind the first year, as the specification says: `1999a–2001` |
| Year suffix with a `givenname-disambiguation-rule` other than `by-cite`, if given names were added to the cite | not shown, so the cites stay ambiguous | shown |
| Year suffix if `cs:date-part` has the `text-case` `capitalize-first`, `capitalize-all` or `title` | becomes a capital: `1999A` | stays small, because the year in front of it is the first word |
| Year suffix without `cs:text` for it, if the year has affixes | repeats the affixes of the year: `1999.a.` | stands directly behind the year: `1999a.` |
| `disambiguate-add-givenname` with the rule `by-cite`, but without `disambiguate-add-names`, if only a later name tells the cites apart | stay ambiguous, or get a year suffix: `Smith & Doe 2005a` | the first name that tells them apart is expanded, as the specification says: `Smith & Jane Doe 2005` |
| Rules that end in `-with-initials` in a style without `initialize-with` | initials without periods: `A Smith` | no names are expanded, as the specification says |
| Names that only differ in a suffix such as "Jr." | stay ambiguous | the full name with the suffix is shown |
| Rules such as `all-names`, and names hidden behind "et al." | also expand names that only look like a hidden one | only compare names that are shown, as the specification says |
| Rules that end in `-with-initials`, where the initials do not tell all names apart | expand all of them | leave those that stay ambiguous in their original form, as the specification says |
| Condition `disambiguate="true"` that does not tell the cites apart | true if the style has no year suffixes | false, as the specification only renders the content if it disambiguates |
| Condition `disambiguate="true"` that tells only some of the cites apart, in a style with year suffixes | false | true, because the specification tries it before year suffixes |

A `year-suffix` in the reference data is ignored, as in citeproc-js, because the letters depend on the document.

## Labels

If a reference has no `citation-label`, one is made from the letters of up to four names and two digits of the year, as in `RoNo78`. The specification leaves the details open, so this follows citeproc-js. Without a year, the label has no digits, as in `Roe`, while citeproc-js writes `Roe00` as for the year 2000. Chinese names keep their characters, as in `王01`, which citeproc-js leaves out.

| Input | citeproc-js | citeprocx |
|---|---|---|
| Label for a reference without an author | an error | made from the editors or, if there are none, from the title |
| Label for a reference without a year | ends with `00` | has no digits |

## Positions of cites

| Input | citeproc-js | citeprocx |
|---|---|---|
| A repeated cite in a note with a lower number than that of the first cite, as in documents whose notes start again in each chapter | `first` | `subsequent`, because the order of the document counts |
| A cite that repeats the last one of a citation with several cites in the same note | `ibid` | `subsequent`, because the specification wants a previous citation with a single cite |

In all other cases the note numbers only matter for `near-note` and for `ibid`, which is not used if a note without a citation stands in between or if the last note has more than one cite. Citations in the text and in the notes have positions of their own: a reference that was cited in the text is still `first` in a note, and the other way round. The specification does not mention this case, so this follows citeproc-js and the test suite.

## Sorting

Sort keys are compared by the collation rules of the language of the document. The specification leaves the details open, so they follow citeproc-js: case, accents, markup and punctuation do not count, digits are compared as numbers, and keys that only differ in these points are equal, so that the next key decides. References without a value come last in both directions. Where cites with equal keys do not form groups, they stay in the order of the citation.

Names in a key are written with the family name first, without labels, the word for "and" and "et al.". A key for a name variable follows the options for "et al." and initials of its `cs:citation` or `cs:bibliography`. A key that counts names is 0 if there are none, so it does not count as missing. All dates in a key become numbers with the parts that the style shows, so affixes and the order of the parts do not matter. A term, an affix or another text of the style does not count if nothing but a date follows it in the same macro, so `c. 1999` stands between 1998 and 2000. In a macro around this one it counts, as the numbers do with which some styles sort their references into groups. This follows citeproc-js, because the specification treats such a date like one that a key names directly.

Where names are told apart in the whole document, which is every `givenname-disambiguation-rule` but `by-cite`, the initials or given names that a cite needs are part of the key. So `A. Doe` comes before `Z. Doe` although the style only asks for the family name. Names that are added in front of "et al." are not part of it.

| Input | citeproc-js | citeprocx |
|---|---|---|
| A `term` or `value` that stands in for a missing name or date in a key, for example "Anonymous" or "n.d." | the key counts as missing | sorted by this text |
| Names or other fields next to a date in the same macro | do not count, only the date does | count first, because the key is the text that the macro would show |
| A macro with a date that it does not show for a reference, for example because the date belongs to another type | the key counts as missing, so titles are not sorted in styles whose macro for titles has a date for laws | sorted by the text that the macro shows |
| A date directly behind names in a key, without a space or a delimiter | belongs to the last word, so `Doe & Roe 2014` comes before `Doe 2014` | is a word of its own, so works of one author come before those with others |
| A date that is only a text, such as `early 1996` or `in press`, in a key | as `raw` sorted by its year, as `literal` counts as missing | sorted by the first year in the text in both cases. Without a year it counts as missing |
| Two dates in the same macro, as in `1888/2001` | compared as one long number, so they come after all single dates | sorted by the first date |
| A family name without letters, such as `-` or `…` where the data has none | comes before all letters | does not count, so the given name decides, as for a name that only has a given name |
| A space at the start of a key, for example from a prefix | comes before all letters | does not count |
| Cites with equal keys in an in-text style with `cite-group-delimiter` or with `collapse` by year | sorted by the names as they are shown, so `A. Zeck` comes before `J. Abel`. Cites with a title instead of names come last | sorted by the names as in other keys, with the family name first, or by what stands in for them. In both, names behind "et al." do not count |
| The same, if the style has more than one key | the names count more than the second key | the names only decide if all keys are equal, because the specification says that keys are used in sequence |
| A descending date as the first key in such a style | works without a date come first, and those of the same authors in ascending order | works without a date come last as with all other keys, and those of the same authors in descending order |

### Titles in CSL-M

- `title-main` and `title-sub` are the two parts of `title`. The main title ends with `title-short` if a separator stands behind it, and else in front of the only separator. A title with several of them stays whole, because nothing tells which one is right. Separators are `: `, `. `, `? `, `! `, `—`, and a colon, `-`, `--` or `—` between spaces. A period behind a capital letter is none, as in `U.S. policy` and `E. coli`. The marks `?` and `!` belong to the main title.
- In `title`, a colon behind a space moves to the left, and `-`, `--` or `—` between spaces becomes `—` without them, if it stands in front of the subtitle and no other separator follows.
- `leading-noise-words` on `cs:text` with `title` drops the words at the start that the locale has in its list, or moves them to the end with `demote`, as in `Cat, The`. A title that only consists of such words keeps the last one.

The specification of CSL-M only describes the last of these rules. The others follow its test suite and citeproc-js, except for these cases:

| Input | citeproc-js | citeprocx |
|---|---|---|
| `The role of DNA: a review`, with a capital letter in front of the separator | has no subtitle | has a subtitle, except behind a period |
| `Low tide -- high tide` with a `text-case` other than `sentence` | keeps the marks as typed | `Low Tide—High Tide`, as without `text-case` |
| Subtitle with `text-case="sentence"` | starts with a capital: `Low tide: High tide` | `Low tide: high tide`, because the specification of CSL only gives the first word a capital |

## Text case

| Input | citeproc-js | citeprocx |
|---|---|---|
| Title case for a capitalized stop word, as in `Cats And Dogs` | unchanged | `Cats and Dogs`, as the specification says. A stop word in capitals, such as the last one in `Vitamin A test`, and `Ca` for calcium are unchanged |
| Title case for `v` and `vs` without a period | lower case | `V` and `Vs`, as the list of stop words in the CSL schema only has `v.` and `vs.` |
| Title case for stop words of several parts, such as `due to` | only parts that are stop words themselves | the whole phrase is in lower case, as the specification says |
| Terms, labels and other texts of the style in front of a Turkish reference, such as `in` with a capital | `İn` | `In`, unless the locale is Turkish as well |
| Title case for `et al.` at the end of a title | `et Al.` | `et al.`, although the specification capitalizes the last word |
| Words behind `_`, `*` or `~`, as in `*the* tides` | never capitalized | capitalized like others |
| Title case for names with a period inside, such as `node.js` or `example.com` | `Node.Js`, `Example.Com` | `Node.js`, `Example.com`, because this is one word |
| Title case for several words with a single letter in front of a hyphen, such as `the e-book and the e-mail` | only capitalizes the first of them: `The E-Book and the e-Mail` | capitalizes all of them: `The E-Book and the E-Mail` |
| Title case for a word with a part in brackets, such as `(re)reading` | `(Re)Reading` | `(Re)reading`, because this is one word |
| A `term` at the start of a cite in a note, behind names that are missing or that the document leaves out with `suppress-author` | stays small: `translated by` | gets a capital as the first word, as without such names |
| Capitalizing a text that starts with a quotation mark | unchanged | changes the first letter |
| Sentence case for a text in capitals, such as `THE TIDES` | `THE tides` | `The tides`, as the specification says. A single word such as `DNA` is unchanged |
| Sentence case for a first word such as `iPhone` | `IPhone` | unchanged, as the specification says |

Title case only applies to English references. One without a `language` counts as written in the language of the document, which is the `default-locale` of the style if the application chooses no other. Terms, labels, ordinals, months and other texts of the style are no part of the reference, so they have title case if the style asks for it, as in `In R. Roe (Ed.), Das Wattenmeer`. Besides codes such as `en-US`, `eng` and `English` in `language` count as English, and of several languages the first one decides, because many databases export these. citeproc-js reads every language that starts with `en` as English.

Title case leaves a text in capitals as it is, such as the journal names `PLOS ONE` and `IEEE ACCESS` or a title with `DNA` in it. According to the specification, only the first letter of each word would stay a capital, as in `Plos One`. But the test `bugreports_UndefinedNotString` of the CSL project, citeproc-js and pandoc all leave such texts alone, and nobody can restore a wrong small letter except by changing the data.

In title case, a word that starts with an apostrophe, as in `rock 'n roll`, keeps its small letter. So does one that is or starts with a single letter, except at the start of a title, behind a colon or in front of a hyphen: `A 5 m Wave, e.g. X-Ray`. Words directly behind one of the signs `&`, `@`, `#`, `$`, `\`, `^`, `=` and `{` never change, because they are code or names, as in `$x$`, `&amp;` and `#metoo`. A single Greek letter is a symbol and does not change either. All of this follows citeproc-js.

`skip-words` on `cs:style-options` of a CSL-M style replaces the English words that stay in lower case, with commas between them. The list comes from the locale in which the reference is rendered. A phrase such as `according to` is recognized by its first two words, while citeproc-js ignores phrases of several words.

In a CSL-M style, title case has no effect on references with a `jurisdiction` or with the types `bill`, `gazette`, `legal_case`, `legislation` and `regulation`, because the names of cases and laws have capitals of their own. The specification of CSL-M does not mention this, so it follows citeproc-js. That also does it for every reference with a `jurisdiction` in plain styles, where citeprocx follows the specification of CSL.

In a style of the class `note`, a `term` that is the first word of a cite gets a capital letter, as in `Translated by Jane Doe`. The specification does not mention this, so it follows citeproc-js. Other texts of the style, such as a `value` or the label of names, stay as they are.

Sentence case changes all other words to lower case. The specification only does this for texts in capitals, but the test suite and citeproc-js do it for every text.

## Rendering dates

| Input | citeproc-js | citeprocx |
|---|---|---|
| A range from BC to AD | the first year without its era | both years with their era |
| A suffix of the year, for example in Chinese and Japanese, if the year has an era | in front of the era: `50. BC`, `50年公元前` | behind it, because the era belongs to the year: `50 BC.`, `50公元前年` |
| `form="short"` for years before 1000 | `undefined` | the full year |
| An open range, or one whose ends are not equally exact, given in `date-parts` | an error | is rendered, an open one as in `2000–` |
| The delimiter of a range if the largest part that differs does not stand last, as in `May 3 to July 9, 2001` with a delimiter for months | an en dash or that of a smaller part | that of the largest part, as the specification says |
| A prefix of the month or day behind the year of the second date, as in `2001-05-03/2002-07-09` | is lost: `200207-09` | is shown |
| A season given as month 13 to 16 in a numeric format | left out | the name of the season, as for `season` |
| Affixes of `cs:date-part` in a localized format | replace those of the locale | are ignored, because the specification forbids them |

A season given as a text, such as `Spring`, stands in the place of the month if the date has none. As in citeproc-js, it is no value of its own: a `cs:group` or macro that would show only this text shows nothing. APA therefore prints `(2019)`, but MLA `Spring 2019`.

If both ends of a range are in the same era, only the last year has it, as in `1000–900 BC`. The specification puts the era behind every such year, but does not mention ranges, so this follows citeproc-js.

A date that is only a text, such as `forthcoming`, stands in the place of the year and has its look, but not the affixes of a localized format. A `cs:date` without a year shows nothing for it, so that styles with separate elements for the year and the day do not repeat the text. This is as in citeproc-js.

`form="imperial"`, which CSL-M knows, counts the years of the Japanese eras from 明治 to 令和, as in `昭和58年10月7日`. Days before 8 September 1868 keep the usual year. A date without a day belongs to the era in which its month or year begins. citeproc-js does not know 令和, and it fails if the locale has no date format with this form. citeprocx then uses the one for `text`, because the official locales have none.

`year-range-format` in a CSL-M style shortens ranges of years like `page-range-format` those of pages, as in `1978–83`. It has no effect if months or days stand between the years, on `form="short"`, and on years before 1000, whose era is shown.

If `cs:number` in a CSL-M style shows a `collection-number` that is the year of a legal case, as in `[1999] 2 S.C.R.`, the year from `issued` is left out in the rest of the cite. The specification of CSL-M speaks of `collection-title` here, but its test and citeproc-js use `collection-number`. `disable-duplicate-year-suppression` on `cs:style` lists the countries where the year stays. citeproc-js does the same in plain styles, shows the year again if the style asks for it twice, and also leaves out ranges of years, whose end would be lost.

With `date-parts="month-day"`, which CSL-M knows, the suffix in front of the missing year is left out, as in `April 1` for the format `April 1, 2000`. This follows citeproc-js and its tests.

Only the parts between the first and the last one that differ are written twice in a range, as in `March 5–April 8, 2000`.

## Numbers

| Input | citeproc-js | citeprocx |
|---|---|---|
| Is `2,3` without a space numeric? | no | yes, as the specification says |
| Commas in front of thousands, as in `1,012-1,019` | the text stays as it is and has the singular label | a range of two numbers: `pp. 1,012–1,019` |
| Pages with several parts, as in `36:1-36:15` or `10.5-10.7` | the text stays as it is and has the singular label | a range of two numbers: `pp. 36:1–36:15`, because the specification uses the plural for several numbers |
| A range of Roman numerals in capitals, such as `VII-VIII` | singular label | plural label: `pp. VII–VIII` |
| A range with more text behind it, such as `12-15 passim` | keeps the hyphen, except in some cases such as `177-185 vol.1` | has a dash: `pp. 12–15 passim` |
| An issue with a part that is no number for the specification, such as `4, Pt.1` | plural label | singular label |
| A list that ends with an ordinal, such as `12, 2nd printing` | plural label | singular label, because the ordinal does not continue the list |
| Is a number with a dash at its start or end numeric, such as `-5` or `1-`? | yes, and the first dash is lost | no, it is shown as it is |
| Is `1-B` numeric? | yes, and becomes `1st-B` as an ordinal | no |
| Labels inside of a number in a plain style, such as `7, p. 3-8` | are recognized, which gives `7th, pp. 3–8` as an ordinal | are ordinary text, so the number is not numeric and stays as it is |
| Roman numerals from 4000 on | `mmmm` | Arabic digits |
| A label for an empty variable, such as `page` in front of a locator | shown, except in a group without any other text | not shown, as the specification says |
| A short form or symbol that the locale of the document does not have, such as `retrieved` or the symbol for `chapter` in German | another form in this language: `abgerufen`, `Kap. 3` | the English one, `rtvd.` and `c. 3`, because the specification looks in all locales for one form before it tries the next form |
| Ordinals in a language without neuter forms, for a noun without a gender such as `edição` in the Portuguese locale | the feminine form | the same. The specification does not say it |
| Ordinals in a style that defines only some of the `ordinal` terms | uses those of the locale file, or the plain `ordinal` of the style for every number | only uses those of the style, because the specification says that they replace all others |
| Spaces around a hyphen in a number variable that starts with a word, such as `Suppl. 1 - 6` or `Part A - Revised` | are removed: `Part A-Revised` | stay, because the hyphen can be a dash between words |
| A range in a volume or issue whose ends have the same letters, such as `S1-S4` | loses the letters: `1–4` | `S1–S4` |
| Several hyphens, such as `1-2-3` | `1-2–3` | `1-2-3`, because it is not a range |
| A dash typed by the user, as in `12–15`, for a locator or a volume in a language whose ranges have another sign, such as French or Chinese | stays, while a hyphen and the dashes of `page` become the sign of the language | becomes this sign as well, so that all ranges look the same |

A dash between single letters behind digits is part of the number, as in `12a-c`, and so is a colon in front of letters, as in `12:xx`. This follows the test suite.

The variable `page-first` is the text in front of the first dash, comma, semicolon or `&` in `page`, as in `1,012` for `1,012-1,019`. citeproc-js does not end it at `;` and at rare dashes such as `—`, and ignores a `page-first` in the data.

Hyphens in ranges become dashes even if the style does not set `page-range-format`. The specification asks for this only with that option, but the test suite and citeproc-js do it always. The term `page-range-delimiter` also stands in ranges of volumes and other numbers, as in citeproc-js, so that a reference does not mix two kinds of dashes. The `number` of a reference with the type `legal_case` keeps its hyphens as in citeproc-js, because docket numbers such as `12-345` are no ranges.

### Modules for jurisdictions in CSL-M

A CSL-M style calls macros such as `juris-main` for the parts of legal cites. For a reference with a `jurisdiction`, a style module can replace them. `Style::modules` names the modules that a list of references could need, and `Style::add_module` adds one of them. The names are those of the published files without `juris-` and `.csl`, for example `us+ny` for `us:ny`. citeprocx loads nothing itself. An open document gets a new module with `Document::set_style` and a copy of the style.

- For `us:ny`, the module `us+ny` comes first, then `us`. The module `us` is also the last choice for all other jurisdictions. References with the types `bill`, `gazette`, `legal_case`, `legislation` and `regulation` belong to `us` if they name no jurisdiction. As in citeproc-js, the variables `jurisdiction` and `country` then have this value, and the conditions for them are true. The specification of CSL-M says nothing about such references, but most published styles only use the modules if the variable has a value.
- With `jurisdiction-preference="de deAT"`, `at-deAT` comes before `at-de` and `at`. The specification of CSL-M wants the first variant to come first, but published styles and citeproc-js do it this way.
- Only a module whose `types` contain that of the reference is used. If it has no such list, it is for `bill`, `gazette`, `hearing`, `legal_case`, `legislation`, `patent`, `regulation` and `report`. If the module does not fit, the one that it names as `fallback` comes next.
- A module replaces all of `juris-pretitle`, `juris-title`, `juris-main` and `juris-tail`, the same with `-short` behind them, and `juris-locator`. What it does not define stays empty. If it calls other macros, those of the style come before its own.
- Nothing else of a module has an effect. Its terms, dates and options are ignored, and those of the style count.
- Codes of jurisdictions that are not safe in the name of a file have no module.

No specification describes this, so it follows the output of citeproc-js. There are two differences:

| Input | citeproc-js | citeprocx |
|---|---|---|
| `at-LegCit` is not for the type of the reference, but `at` is | the next larger jurisdiction | `at` |
| A macro that only the module defines, except those that it replaces | empty | rendered |

### Layouts by language in CSL-M

A `cs:layout` with `locale` is for the references whose `language` is in its list. A code without a region such as `de` stands for all regions, and a reference with such a code also matches the main region, here `de-DE`. The first layout that fits is used, and all terms, dates and quotation marks in it follow the language. For a translation, as in `de>en` or `en<de`, the original language counts. In a citation the prefix comes from the layout for all languages, the delimiter from the cite in front of it, and the suffix from the last cite.

The condition `locale` compares languages in the same way, and its branch follows the language that it finds. A reference without a language counts as one in the language of the document here. `default-locale="true"` on `cs:date` and on a term of `cs:text` goes back to the language of the document.

`Style::locales` names the locale files for all these languages. A style can have layouts for up to 64 languages.

| Input | citeproc-js | citeprocx |
|---|---|---|
| Terms in `locale="ru de"` for a German reference | Russian, the first language in the list | German, because the specification asks for the appropriate language |
| `locale="de-AT de"` for `de-DE` | Austrian terms | Austrian terms, because the style names this variant first |
| `locale="en"` for an English reference in an English document | the layout for all languages | the layout for English |
| Dates and quotation marks in a branch with the condition `locale` | only names of months change | everything follows the language |
| `locale="de fr" match="none"` for an English reference | German terms | the language does not change |
| The condition `locale="de"` for `de>en` | false | true, as in a layout |
| Dates in a style whose first layout is for another language, such as Russian | in the Russian order and with `г.`, even in English entries | in the language of the entry |
| `language` written as `DE` | not found in any list | the same as `de` |

### Translations and reprints in CSL-M

A reference with two languages such as `"language": "fr>en"` can contain a second edition of the work. `cs:alternative` is only rendered if the data has one, and `cs:alternative-text` in it renders this edition with the layout for its language. The second edition has the type and the `id` of the first one, and otherwise only these fields:

- variables with the prefix `alt-`, as in `"alt-publisher": "Polity Press"` or as a line of the `note`. `alt-type` changes the type,
- texts that `multi` has in the language of the translation. A version for exactly this language comes before those for other regions, and `alt-` before both.

It counts as a first cite without a locator. The condition `context="alternative"` is true within `cs:alternative`. Cites are told apart and sorted without the second edition.

The specification of CSL-M lists these elements as withdrawn, but published styles use them. The details follow citeproc-js, except for these cases:

| Input | citeproc-js | citeprocx |
|---|---|---|
| `cs:alternative-text` outside of `cs:alternative` | an endless recursion | renders nothing |
| Affixes and formats of `cs:alternative-text` | no effect | have an effect |
| `multi` has a title for `en-GB` only, and the language is `fr>en` | the original title | the title for `en-GB` |
| `language="fr > en"` with spaces | no second edition | a second edition |
| Codes that are no languages, as in `xx1>yy` | a second edition | none |
| The variable `language` of the first edition | `en` | `fr>en`, as it stands in the data |
| Title case for the first edition with `en>fr` and `fr>en` | off and on, by the language of the translation | on and off, by the original language |
| Names behind `cs:alternative` that are shortened by `et-al-min`, in a citation | shows as many names as the last list in front of it had | uses `et-al-use-first` |

### Conditions of CSL-M

`match="nand"` is true if at least one test fails. The specification of CSL-M does not mention it, but its tests use it. `country` is the part of `jurisdiction` in front of the first `:`. Styles show the short forms of both next to each other, so `jurisdiction` with `form="short"` shows nothing if it is only a country. A group around it is still shown, and only disappears if the reference has no jurisdiction at all. In conditions `jurisdiction` must be equal as a whole. If several `cs:court-class` match, the first one counts.

`disambiguate="check-ambiguity-and-backreference"` is true in a cite if `disambiguate="true"` is needed to tell its reference from others and the document has other cites of it. A style can use it to introduce a name for later cites, as in `[hereinafter “His Book”]`. The specification of CSL-M describes it as a test for cites that are still ambiguous with the number of their note, and its test suite also expects that the reference is cited again.

| Input | citeproc-js | citeprocx |
|---|---|---|
| `genre` | true for every value, and the text behind it is broken | compares the value |
| `has-year-only` for a date that is only a text | true | false, because it has no year |
| `is-plural="author editor" match="any"` | false if one of them has a single name | true if one of them has several names |
| `is-multiple` for `5 vols.` | false | true, because it contains a space, as the specification of CSL-M says |

### Labels in numbers of CSL-M

In a CSL-M style, `issue`, `locator`, `number`, `page`, `page-first`, `section`, `supplement` and `volume` can contain labels, as in `ch. 10 para. 1-6`. The abbreviations are those of locators and `rn.`, `sch.`, `subch.`, `subpara.` and `subsec.`. A space must follow the period.

- A label at the start of `locator`, `number`, `page` and `page-first` replaces the one of the variable, so `cs:label` shows it. Only `page` shows it together with the number, because nothing else would tell that these are no pages, unless the style asks for this label with the condition `page`.
- The other variables always have their own label. It is left out of the text, so that `cs:label` and `cs:number` turn the section `sec. 12` into `sec. 12` and not into `sec. sec. 12`. A text that starts with another label stays as it is.
- Labels further inside are written with the terms of the style, in the plural if several numbers follow: `10 para. 1-6` becomes `10 paras. 1–6`. They have the form of the `cs:label` for the same variable if it mentions one, and the short form otherwise and always for `page`.
- An abbreviation that is not known stays as it is, as in `10 pos. 1-6`.
- Such a text is numeric if all its parts are. A `form` such as `ordinal` only applies to the numbers of the first label, and only these decide about the plural of `cs:label`.
- A term that contains `%s` stands around each number, as in `[1]–[6]` for `[%s]`, but around an edition as a whole, as in `2–3 edn.` for `%s edn.`. Then `cs:label` shows nothing, and the number does not need one. The specification of CSL-M does not mention `%s`, so this follows citeproc-js. In a plain CSL style `%s` has no meaning.

- `label-form` changes the form of all `cs:label` within a macro or a group, also in `cs:names`, and with them the form of the labels inside of their numbers. If several elements have it, the outermost one wins. A label with `form="static"` keeps this form. On `cs:number` it changes the labels inside of the number. Terms of `cs:text` keep their own form.
- `substring="-3"` on `cs:number` renders the last three characters, and `substring="3"` leaves out the first three. The rest of the number is not formatted. No specification mentions it, but published styles use it for patents, as in `the ’575 Patent`.
- `gender` on `cs:number` replaces the gender of the noun in ordinals, as in `1er` and `1re`. The specification of CSL-M does not mention it, but its test suite does.
- `label-capitalize-if-first` on a macro or a group gives every label within it a capital, whatever its place.

The specification of CSL-M gives only a part of these rules. The others follow its tests and citeproc-js, except for these cases:

| Input | citeproc-js | citeprocx |
|---|---|---|
| `subpara. 4` | is ordinary text | has a label, as the specification of CSL-M says |
| `page-first` for the pages `ch. 5` | has the label "page" and is not numeric | has the label "chapter" and is numeric |
| `ch. 5 n. 3 & 4` in other variables, such as `volume` | `ch. 5 nn. 3 & 4` with `cs:number` | stays as it is |
| `label-form` on `cs:number` | has no effect | changes the labels inside of the number, as the specification of CSL-M says |
| A label behind a macro with `label-form` | keeps the form of the macro | has its own form |
| `label-capitalize-if-first="false"` | is the same as `true` | has no effect |
| `cs:text` with `supplement`, if its term contains `%s` | shows the number alone | puts the term around it, as for the other variables |
| `%s` in a term of a plain CSL style | stands for the number | is shown as it is |

### Several publishers in CSL-M

`subgroup-delimiter` on a `cs:group` that contains nothing but `cs:text` for `publisher` and `publisher-place` joins every publisher with its own place, as in `New York: Knopf; London: Faber` for `Knopf; Faber` and `New York; London`. Both fields must have the same number of parts, separated by semicolons. `subgroup-delimiter-precedes-last` and `and` work as in a list of names. This follows the specification of CSL-M; citeproc-js fails with an error.

### Groups with a test in CSL-M

`require` and `reject` on a `cs:group` look at what stands in front of the group and at the first term or `cs:text value` in it. The specification of CSL-M describes `comma-safe` and `comma-safe-numbers-only`, and citeprocx follows it. It leaves some cases open, which are treated like in citeproc-js:

- The text in front ends with a number if its last character is a digit that is neither a suffix nor raised or lowered. A number with `form="roman"` counts as well.
- A term is "romanesque" if it starts with a letter that is not Chinese, Japanese or Korean. All other terms are symbols, also those with `%s`.
- A number with a prefix such as `(` counts as a symbol if the group has no term.
- `empty-label` is true if the group has neither a term nor a `cs:text value`. `empty-label-no-decor` also accepts a term with `%s`. The specification calls both deprecated, but published styles use them.

A group that fails its test uses up no variables, so a locator in it can still appear elsewhere. A group that passes its test does not count as the text in front of the next one. Styles often use two groups with the same content and opposite tests, of which only one may appear.

| Input | citeproc-js | citeprocx |
|---|---|---|
| `comma-safe-numbers-only` for a group that only has names | can be true | false, because the group renders no number, as the specification says |
| `comma-safe-numbers-only` behind a number, for a range such as `5-7` | false, so the comma is missing: `Act 2 5–7` | true, as for `5` and `5, 7`: `Act 2, 5–7` |
| A number within a `cs:group` with `vertical-align="sup"` in front of the test | is a number | is none, like a number that is raised itself |

## Names

| Input | citeproc-js | citeprocx |
|---|---|---|
| `et-al-use-last="true"` if only one name is left in front of the ellipsis | `A Aa … E Ee` | `A Aa, … E Ee`, because the specification asks for the delimiter |
| `et-al-use-last="true"` with an `et-al-use-first` that is only one less than `et-al-min`, such as 2 and 3 | shows one name less in front of the ellipsis | shows as many as the style asks for. If only one name is hidden, "et al." takes its place, because the specification wants at least two |
| `et-al-subsequent-min` that is greater than `et-al-min` | also counts for the first cite, which shows more names than the style asks for | only counts for later cites, as the specification says |
| `et-al-use-first="0"` with `cs:substitute` | nothing, or the first name in some styles with `disambiguate-add-names`: `Roe et al.` | what `cs:substitute` shows, because the list of names is empty |
| `form="short"` with `demote-non-dropping-particle="display-and-sort"` | `Beek, van` | `van Beek`, as the specification says |
| Format and affixes of a `cs:names` without children in `cs:substitute` | ignored, only those of the element around it count | both are used |
| The same behind a macro or another element that contains a `cs:names` with children, but shows nothing | has the look of that `cs:names` | looks like the element around `cs:substitute` |
| `font-variant="normal"` or `font-style="normal"` on `cs:et-al` or `cs:name`, if `cs:names` has another format | has no effect | ends the format of `cs:names` |
| Affixes and formats of `cs:name` in a list that is shortened to "et al." | stand around the list once more: `! ! A, ! B, et al.` and `<i><i>A</i> et al.</i>` | only stand around each name: `<i>A</i> et al.` |
| Two names with the same initials in one entry of the bibliography, in a style with `disambiguate-add-givenname` | both given names in full | initials, as the style says, because only cites have to be told apart |
| A term for "et al." that starts with a bracket | stands directly behind the name: `Doe[et al.]` | a space stands between them: `Doe [et al.]` |
| `et-al` with a format, if the term is in Chinese, Japanese, Korean, Hindi, Armenian or Georgian | no format, so `<et-al font-style="italic"/>` shows `Smith等` | the format of the style: `Smith<i>等</i>` |
| Words for "and" and "et al." in Hebrew, Hindi, Armenian or Georgian behind a name | no space and no delimiter: `SmithוDoe`, `Smithואחרים` | a space, as these languages have between words |
| `initialize="false"` for initials with a hyphen, such as `K.-S.` | `K. S.` | `K.-S.`, unless `initialize-with-hyphen` is `false`, as with `initialize="true"` in both processors |
| Given names with the hyphen `‐` (U+2010) or `‑` (U+2011) that many publishers use, as in `Jean‐Luc` and `J.‐L.` | `J.` and `J. ‐L.` | `J.‐L.` for both, because it is a hyphen like any other |
| A period that stands alone behind an initial, as in `T .` | a second period: `T. .` | `T.` |
| `after-inverted-name` behind an institution or a name with only one part | counts as inverted: `Plato, and Jane Doe` | is not inverted: `Plato and Jane Doe` |
| Names in Latin letters in a reference whose `language` is Chinese, Hungarian, Japanese or Vietnamese | `Doe Jane`, also with `name-as-sort-order` | as in all other references, because the specification lets only the style and the letters of the name decide |
| `form="short"` for a name that only has a given name | nothing | the given name |
| Affixes of `cs:name` around an institution or another `literal` name | left out | are shown, because the specification has them for every name |
| `editor translator` with the same names for both and no `cs:label` | the names twice | the names once, as the specification says |
| A term in `cs:substitute` that is defined as an empty text | ends the search, so nothing is shown | the next element is tried, because the specification asks for the first result that is not empty |
| `cs:names` with children of its own in `cs:substitute`, but without a `cs:name-part` | takes over the `cs:name-part` of the element around it | has only its own look, because the specification lets only elements without children inherit |

Particles in lower case at the start of a family name or at the end of a given name are recognized, as in `van Gogh` and `Alexander von`, and so is a suffix behind a comma in the given name, as in `Martin Luther, Jr.`. A suffix such as "Jr." loses its periods if `initialize-with` has none. A given name that is written in full to tell cites apart is shown as it was entered, so `initialize-with` does not change initials in it unless the style has `initialize="false"`. A family name in straight quotation marks, such as `"van Gogh"`, is not split. `parse-names` set to `false` turns all of this off. Names in Chinese, Japanese and Korean script are written with the family name first and without a space. Given names in Hebrew and Arabic script are shortened to initials like those in Latin script. In other scripts without capitals, such as Thai and Devanagari, they stay in full, where citeproc-js shortens some and writes others in the order of Chinese. A name with only a given name has the format of given names.

In a CSL-M style, `name-as-sort-order` on `cs:style-options` lists languages whose names have the family name first in any text, and `name-never-short` those without a short form. The language of a name is `main` in its `multi`, or else the one of the reference. The lists of all `cs:locale` elements of the style count together, because they describe the names and not the language of the document. The names have no suffix then. citeproc-js uses the first list for plain styles as well, puts the family name of Japanese and Chinese names first even without a list, and ignores the second one except for transliterated names.

In documents in Czech, French and Russian, a no-break space stands between a particle and the family name. This follows citeproc-js, because the specification does not mention it.

No space is added around a word for "and" in Chinese, Japanese or Korean, nor around a sign such as `、`. In a CSL-M style, the delimiter in front of it is left out as well unless the style has `delimiter-precedes-last="always"`, as in `葉俊榮, 林子儀與簡資修`. There the same applies to words that start with a sign other than `&`, as in `Meyer/Santos`. This follows the tests of CSL-M and a published style. citeproc-js does this in plain styles, too, but the specification of CSL asks for the delimiter.

The format and the affixes of `cs:name` apply to each name, as in `[A], [B]`, and not to the delimiters, the word for "and" or "et al.". They also surround what `subsequent-author-substitute` puts in the place of single names.

A `cs:names` without children in `cs:substitute` looks like the element around it, with its affixes, format and label. This also holds within `cs:choose` and `cs:group`, but not within a macro. The specification does not mention these cases, so this follows citeproc-js.

The first element in `cs:substitute` with a result ends the search. The elements in a branch of `cs:choose` are tried one by one as well, because the Chicago styles list the editor and the translator there, and citeproc-js agrees. A `cs:group` or a macro is a single element, which is shown as a whole. citeproc-js shows only a part of such a group.

If the names of `editor` and `translator` are the same but the term `editortranslator` is empty, both are shown with their own labels. This follows the test suite.

`require-match="true"` on `cs:names` of a CSL-M style only shows `editor` and `translator` if they are the same and the term exists. Afterwards they are left out in the rest of the cite. If they differ, `cs:substitute` follows, and both stay available. The specification of CSL-M allows any two variables for which the locale has a common term, but `editortranslator` is the only such term in the official locales, so citeprocx supports no other pair.

`year-suffix` counts as a variable with a value when `cs:group` decides whether it is left out, also if there is no letter. The specification makes no exception, but many styles put it behind the term for "no date", which would never appear. A group or macro therefore keeps this term, even if other variables in it are empty, such as the `original-date` behind it. This follows the test suite and citeproc-js.

## Fields in several languages

The data can have transliterations and translations of a field in `multi`, as in Jurism. `Document::set_multilingual` says which of them are shown. Without it, only the original is. This works with every style. The setting names the main version for persons, institutions, titles, journals, publishers and places, and additional versions with the texts around them, as in `Minpō (民法) [Civil Code]`. The tags of the wanted languages come from the application and from the `default-locale` of the style, as in `en-US-x-translit-ja-alalc97-x-translat-en-x-sort-ja-Hrkt`. A version in `ja` also counts for `ja-alalc97`. If the data has the main version of a text, an additional translation can also be in the language of the document.

- If the data does not have the main version, the original takes its place. An additional version is left out if it is missing or the same as the main one.
- The affixes, quotation marks, italics and bold type of an element only apply to the main version, but the other formats to all. Punctuation at the start of the suffix stands behind all versions.
- `text-case` follows the language of each version. The language of the original is the one in `main` of `multi`, or else that of the reference.
- The short form of a title in another version is the title in that version if the data has no short form there. `title-short` never has additional versions.
- If the style tests the position of cites, only the first cite of a reference has additional versions.
- The additional versions of a name stand within the format of `cs:name`, and each one has the order of its own language. If this order puts the family name first, a transliterated or translated name is not shortened to initials.
- Cites are told apart by the names that they show, so two people with the same transliteration count as the same name.
- References are sorted by the original, unless a tag with `x-sort` or the application asks for another version.
- Conditions always test the original.
- In a CSL-M style, `font-style` on `cs:text` has no effect on a variable whose text is only in Chinese, Japanese or Korean, because these languages have no italics. citeproc-js does this in plain styles as well, where citeprocx follows the style.

The specification of CSL-M does not describe any of this. These rules follow the tests of CSL-M and citeproc-js, except for these cases:

| Input | citeproc-js | citeprocx |
|---|---|---|
| Suffix that starts with a comma or a period, with additional versions | is lost | stands behind the last version |
| Suffix that starts with `;` or `:`, with additional versions | stands behind the main version | stands behind the last version |
| Additional transliteration that is missing | a translation into the language of the document takes its place | is left out |
| Upper and lower case in tags | counts | does not count |
| Short form of a container title as an additional version | the whole title | `container-title-short` |
| `container-title` with `form="short"` for a `legal_case` in a CSL-M style | the whole title | `container-title-short` |

## Abbreviation lists

`Document::set_abbreviations` takes lists of short forms in the format of Juris-M: a jurisdiction or `default`, then a category, then the long and the short form. A reference uses the list of its `jurisdiction`, such as `us:ny`, then `us` and then `default`. Codes with more than 128 bytes only use `default`. The lists work with every style, because users also want them for the names of journals.

| Category | Used for |
|---|---|
| `container-title`, `collection-title` | these variables with `form="short"`, and `archive` with the first of them |
| `title` | `title`, `title-short`, `event`, `genre` and `medium` with `form="short"` |
| `place` | `publisher-place`, `event-place`, `archive-place`, `jurisdiction` and `country` with `form="short"`. For the last two, the long form can be in upper case |
| `institution-part` | `publisher` with `form="short"`, and institutions with `institution-parts` |
| `institution-entire` | institutions with `form="short"`, and if there is no entry, `institution-part` |
| `number` | `volume`, `issue`, `number`, `page`, `edition` and other numbers in every form |
| `hereinafter` | the variable `hereinafter`, by the `id` of the reference |
| `classic` | the authors and the title of a reference with the type `classic`, written as `Ann Doe, Ben Roe, Title` |

An entry comes before `title-short` and `container-title-short` of the reference, and stands in for them if they are missing. `!publisher,genre>>>Text` as the short form leaves out these variables in the rest of the cite. `!authority:N.Y.>>>N.Y.S.2d` only removes the text `N.Y.` from the short form of the institutions in `authority`, so that `N.Y. Ct. App.` becomes `Ct. App.`. The condition `cite-form="1"` is true if the short form of `container-title`, `title` or `collection-title` has this number, as in `#1>>>Text`. Both can stand together, as in `#1!publisher>>>Text`. citeproc-js only knows the number after the style has shown the short form.

This follows the output of citeproc-js, because no specification describes the lists. The differences are:

| Input | citeproc-js | citeprocx |
|---|---|---|
| `title-short` with `form="short"`, if there are entries for `title` and for `title-short` | the entry for `title`, but for legal cases that for `title-short` | the entry for `title-short` |
| The long forms `us` and `us:ny` in lower case | not found | found |
| `!publisher>>>Text` for a number | shown as it is | read as for other variables |
| An institution whose short form is empty | ends the search in `cs:substitute` | the next element is tried |
| `form="short"` together with `institution-parts="short-long"` | mixes both kinds of short forms | `form` has no effect |
| `institution-parts="short-long"` for an institution without a short form | the same name twice, as in `(Pytheas) Pytheas` | the name once |

### Institutions in CSL-M

A name that is a `literal` or has `isInstitution` is that of an institution. Its parts are separated by `|`, and `cs:institution` chooses among them and gives them their look. The affixes and formats of `cs:name` only apply to institutions if there is no `cs:institution`. `cs:names` also takes a variable with a plain text, such as `authority`, for the name of an institution. As a name, `authority` has no text for `cs:text`.

`part-separator` stands between the parts, or else the `delimiter` of `cs:institution`. This `delimiter` also stands in front of every institution, and `and` in front of the last one. What `cs:institution` does not set comes from `cs:name`.

Persons are not grouped with the institution that follows them. The specification of CSL-M describes this, but also says that citeproc-js has given it up. `cs:with` therefore has no effect.

| Input | citeproc-js | citeprocx |
|---|---|---|
| `delimiter` of `cs:institution` between several institutions and between their parts | only in front of the last institution | everywhere, as the specification of CSL-M says |
| `substitute-use-first="1" use-last="1"` for an institution without persons | the last part | the first and the last part, as the specification of CSL-M says |
| `if-short="true"` for an institution without a short form | the look is used | the look is not used, as the specification of CSL-M says |
| `suppress-min="0"` | no effect | no effect, although the specification of CSL-M wants to leave out all persons or all institutions, because the test suite of CSL-M expects them |
| `stop-last` | an effect together with a `use-first` above 1 | no effect, because the specification of CSL-M does not mention it |
| `stop-first` together with `use-last` and short forms | leaves out this number of parts at the start, and shows the others in the long form | leaves them out as well, and shows the others in the short form that the style asks for |
| `delimiter-precedes-last` of `cs:name` in front of an institution | no effect | the same effect as in front of a person |
