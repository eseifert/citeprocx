# Output formats

A document writes all its texts in one format. Each text is a part of a paragraph or a list entry, never a whole file, so the application puts it where it belongs. In every format, characters from the data that would have a meaning are escaped, so a title cannot add a tag or a command.

| Format | In Rust | In C | What the application has to do |
|---|---|---|---|
| HTML | `Html` | `CPX_FORMAT_HTML` | Give the classes `csl-block`, `csl-left-margin`, `csl-right-inline` and `csl-indent` a look |
| Plain text | `Plain` | `CPX_FORMAT_PLAIN` | Escape it before it goes into another format |
| LaTeX | `Latex` | `CPX_FORMAT_LATEX` | Define four commands, see below |
| Typst | `Typst` | `CPX_FORMAT_TYPST` | Nothing |
| RTF | `Rtf` | `CPX_FORMAT_RTF` | Put it into a document with a header |
| Markdown | `Markdown` | `CPX_FORMAT_MARKDOWN` | Allow the HTML tags `em`, `strong`, `sup`, `sub` and `span` with a style, which stand for what Markdown lacks |
| reStructuredText | `ReStructuredText` | `CPX_FORMAT_RESTRUCTUREDTEXT` | Define roles, see below |
| Runs | `Runs` | `CPX_FORMAT_RUNS` | Take them apart with `runs` or `cpx_runs_parse`, and draw them |

Runs are for programs that draw text themselves, such as word processors. A run is a piece of text with the same look everywhere.

## Layout of the bibliography

A style also says how the list of entries looks. The texts do not contain this, because only the application knows its margins and the height of a line. It has to ask the style:

| In Rust | In C | Meaning |
|---|---|---|
| `hanging_indent` | `cpx_style_hanging_indent` | All lines of an entry but the first are indented |
| `entry_spacing` | `cpx_style_entry_spacing` | The space between two entries, as a multiple of the height of a line. It is 1 if the style does not say it, and can be 0 |
| `line_spacing` | `cpx_style_line_spacing` | The distance of the lines, as a multiple of the height of a line. It is 1 if the style does not say it |
| `second_field_align` | `cpx_style_second_field_align` | The first field of an entry, such as its number, stands apart. With `flush` it starts at the margin of the text and the rest is aligned next to it. With `margin` it stands in the margin |

The other languages have the same properties, with names in their usual form, such as `hangingIndent` in JavaScript.

If a style has a `second_field_align`, each entry marks the first field and the rest as blocks, as `csl-left-margin` and `csl-right-inline` in HTML.

## LaTeX

The output is for text mode and was tested with pdfLaTeX and LuaLaTeX. With pdfLaTeX, use `\usepackage[T1]{fontenc}`. Styles can put a label into the margin or start new lines within an entry. LaTeX has no commands for this, so the document defines them. The names are those that Pandoc uses, and simple definitions are:

```latex
\newcommand{\CSLBlock}[1]{\par #1\par}
\newcommand{\CSLIndent}[1]{\par\hspace*{2em}#1\par}
\newcommand{\CSLLeftMargin}[1]{\makebox[3em][l]{#1}}
\newcommand{\CSLRightInline}[1]{#1}
```

## reStructuredText

Markup cannot be nested here, so each combination of looks has a role of its own. Italic, bold, superscript and subscript text needs no definition. The names of all others start with `csl` and list the looks in this order: `italic` or `oblique`, `bold` or `light`, `small-caps`, `underline`, `sup` or `sub`. A document only needs to define those that its style uses, for example:

```rst
.. role:: csl-small-caps
.. role:: csl-italic-bold
.. role:: csl-italic-sup
```

The writer for HTML turns a role into a class of the same name.
