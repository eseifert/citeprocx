# Changes of the rendered text

Applications that store rendered texts, or compare them in their tests, need to know what a new version renders in another way. This page lists it for every version since 0.6.0 that changes texts, and the [changelog](../CHANGELOG.md) has a summary.

The lists come from [`conformance changes`](../conformance/README.md#changes-of-the-text-since-an-older-version). For each [test case](../conformance/corpus/README.md) with another result than before, it renders references like those of the case in all published styles, with both versions. "Styles" is the number of styles in which a text differs, and the example is an excerpt from one of them. How many documents change is another question, because only those with such references do.

No test covers all data, so a text can also change in a way that is not listed. To find such changes, both versions render the same document in all styles as well, and a random one in each style.

## 0.6.0

Compared with 0.5.0 in 2,914 styles. In the sample and random documents, 1 of 67,697 citations and 4 of 5,828 bibliographies differ, all of them because of the last two rows.

| Styles | Before | After | Example | Reason |
|---|---|---|---|---|
| 2913 | `(Doe, 1982)` | `(Doe & Tide Survey Group, 1982)` | `apa` | The address of a DOI answers with CSL-JSON in which organizations have a name instead of literal. Without it, their works would have no author. (`data_OrganizationsOfCrossref`) |
| 2909 | `Dalman, A. (1981). Oxides(           IV         ) and	more (2nd ed.). Example University…` | `Dalman, A. (1981). Oxides( IV ) and more (2nd ed.). Example University…` | `apa` | Publishers indent the markup in their XML, and Crossref hands this on. The specification has no line breaks within a value, so each is a space together with the white space around it. (`data_LineBreaksInAText`) |
| 2900 | `…observed in coastal glaciers. In Journal of Coastal Research Letters (Vol. 12, Issue 4, pp. 1021–1034). https://doi.org/10.5555…` | `…observed in coastal glaciers. Journal of Coastal Research Letters, 12(4), 1021–1034. https://doi.org/10.5555…` | `apa` | The address of a DOI answers with the types of Crossref, which are not those of CSL. Styles have no rules for them, so an article would look like a book. (`data_TypesOfCrossref`) |
| 2870 | `…introduction. (1983). In Tides &amp; Harbours (2nd ed.). Example…` | `…introduction. (1983). In Tides & Harbours (2nd ed.). Example…` | `apa` | About 3% of the works at Crossref have `&amp;` in their data, some of them `&amp;amp;`. No reader wants to see it. (`data_EscapedAmpersands`) |
| 2697 | `…An introduction (2nd ed., p. 7, 9 passim). Example University…` | `…An introduction (2nd ed., pp. 7, 9 passim). Example University…` | `apa` | The specification uses the plural if the content has several numbers, also if it is not numeric. Crossref has pages such as 177-185 vol.1 for proceedings. An ordinal does not continue a list. (`numbers_TextBehindTheLastNumber`) |
| 2664 | `…An introduction (2nd ed., p. 10.5-7). Example University Press…` | `…An introduction (2nd ed., pp. 10.5–7). Example University Press…` | `apa` | Journals without issues number the pages of each article, as in 36:1-36:15. These are two numbers for the specification, so the label is plural and the hyphen becomes a dash. (`numbers_PagesOfAnArticle`) |
| 2409 | `Doe, T. . (1981). The grammar of maps…` | `Doe, T. (1981). The grammar of maps…` | `apa` | The period belongs to the initial, which has one from the style already. (`names_SpaceInFrontOfThePeriodOfAnInitial`) |
| 2365 | `العزي, غسان. (1983). The grammar of maps…` | `العزي, غ. (1983). The grammar of maps…` | `apa` | The specification shortens given names in any script. A small letter tells a particle from a name, but Hebrew and Arabic have no capitals. (`names_InitialsInScriptsWithoutCapitals`) |
| 2330 | `(Jean. Moreau, 1984)` | `(Moreau, 1984)` | `apa` | Many publishers use the hyphen that Unicode has in addition to that of ASCII. It joins the parts of a name in the same way, so no part of the name may get lost. (`names_TypographicHyphenBetweenInitials`) |
| 544 | `Dalman, Ada. 1981. Plos One. 2nd ed. Example University…` | `Dalman, Ada. 1981. PLOS ONE. 2nd ed. Example University…` | `chicago-author-date` | Many abbreviations stand in such titles, and their capitals would be lost. The specification asks for small letters, but bugreports_UndefinedNotString of the test suite expects the capitals. (`textcase_TitleInCapitals`) |
| 544 | `…1981. Substitution of Pb for ca in Oxides. 2nd ed. Example…` | `…1981. Substitution of Pb for Ca in Oxides. 2nd ed. Example…` | `chicago-author-date` | The abbreviation of circa has a small letter, so Ca in a title is calcium. Other stop words lose their capital, as the specification says. (`textcase_SymbolThatIsAStopWord`) |
| 11 | `[5] ———. Tides. C. doi:10.5555/ice…` | `[5] Anon. Tides. C. doi:10.5555/ice…` | `serdica-journal-of-computing` | A term is no name, also if it comes from a macro as in 19 styles. A macro with a title is replaced. (`names_AnonymousFromAMacroIsNotReplaced`) |
| 0 | `Why tides?..` | `Why tides?...` | only the test | An ellipsis shows that a title goes on. It keeps its three dots behind other signs, and there are never more than three. (`quotes_EllipsisBehindOtherPunctuation`) |
