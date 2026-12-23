# Behaviour where other processors differ

When sources disagree, citeprocx follows the explicit text of the CSL specification first, then the official test suite, then the observed output of citeproc-js. This page lists the deliberate differences from citeproc-js 2.5.0. They were found by running it, not by reading its source.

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

Names that are unknown today may come from a later version of CSL, so they do not stop a style from working.
