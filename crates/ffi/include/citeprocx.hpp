// citeprocx.hpp: C++17 interface of citeprocx, a processor for the Citation
// Style Language (CSL).
// Licensed under MIT or Apache-2.0.
//
// It only consists of this file and needs the C library and citeprocx.h.
// Objects free themselves, and failures throw citeprocx::Error, except in
// functions whose names start with `try_`. Everything is UTF-8. Several threads can use the same const object at once, but a Document
// belongs to one thread at a time. An object that was moved from can only be
// assigned to or destroyed.
#ifndef CITEPROCX_HPP
#define CITEPROCX_HPP

#include "citeprocx.h"

#include <cstddef>
#include <cstdint>
#include <memory>
#include <new>
#include <optional>
#include <stdexcept>
#include <string>
#include <string_view>
#include <utility>
#include <variant>
#include <vector>

namespace citeprocx {

namespace detail {

template <auto function> struct Free {
    template <typename T> void operator()(T *handle) const noexcept {
        function(handle);
    }
};

template <typename T, auto function>
using Handle = std::unique_ptr<T, Free<function>>;

using Texts = Handle<cpx_texts, cpx_texts_free>;

inline std::vector<std::string> copy(const cpx_texts *texts) {
    std::vector<std::string> list(cpx_texts_count(texts));
    for (std::size_t i = 0; i < list.size(); ++i) {
        std::size_t length = 0;
        const char *data = cpx_texts_get(texts, i, &length);
        list[i].assign(data, length);
    }
    return list;
}

// Only creating a handle without a cpx_status can give null.
template <typename T> T *created(T *handle) {
    if (handle == nullptr) {
        throw std::bad_alloc();
    }
    return handle;
}

} // namespace detail

/// Why something failed.
class Error : public std::runtime_error {
public:
    Error(cpx_status status, const std::string &message,
          std::optional<std::size_t> offset)
        : std::runtime_error(message), status_(status), offset_(offset) {}

    /// One of CPX_ERROR_...
    cpx_status status() const noexcept { return status_; }
    /// The byte of the input at which the error is, if it has such a place.
    std::optional<std::size_t> offset() const noexcept { return offset_; }

private:
    cpx_status status_;
    std::optional<std::size_t> offset_;
};

/// The value of a function whose name starts with `try_`, or of one reference in
/// Document::render_each, or why there is none.
template <typename T> class Result {
public:
    Result(T value) : content_(std::move(value)) {}
    Result(Error error) : content_(std::move(error)) {}

    explicit operator bool() const noexcept { return content_.index() == 0; }
    /// The value. Only if there is no error.
    T &operator*() { return std::get<0>(content_); }
    T *operator->() { return &std::get<0>(content_); }
    /// The error. Only if there is one.
    const Error &error() const { return std::get<1>(content_); }

private:
    std::variant<T, Error> content_;
};

namespace detail {

template <typename Function>
auto attempt(Function function) -> Result<decltype(function())> {
    try {
        return function();
    } catch (const Error &error) {
        return error;
    }
}

// Calls a function with a place for the error as its last argument.
template <typename Function, typename... Arguments>
void call(Function function, Arguments... arguments) {
    cpx_error *raw = nullptr;
    const cpx_status status = function(arguments..., &raw);
    const Handle<cpx_error, cpx_error_free> error(raw);
    if (status != CPX_OK) {
        std::size_t length = 0;
        std::size_t offset = 0;
        const char *data = cpx_error_message(raw, &length);
        const bool has_offset = cpx_error_offset(raw, &offset);
        throw Error(status, std::string(data == nullptr ? "" : data, length),
                    has_offset ? std::optional(offset) : std::nullopt);
    }
}

// Asks a handle for a text that belongs to it.
template <typename Function, typename T>
std::optional<std::string_view> ask(Function function, const T &handle) {
    std::size_t length = 0;
    const char *data = function(handle.get(), &length);
    return data == nullptr ? std::nullopt
                           : std::optional(std::string_view(data, length));
}

} // namespace detail

/// Upper bounds for the input and the work it causes.
class Limits {
public:
    Limits() : handle_(detail::created(cpx_limits_new())) {}

    /// Sets one of CPX_LIMIT_...
    Limits &set(std::int32_t which, std::size_t value) {
        detail::call(cpx_limits_set, handle_.get(), which, value);
        return *this;
    }
    std::size_t get(std::int32_t which) const noexcept {
        return cpx_limits_get(handle_.get(), which);
    }
    const cpx_limits *c_handle() const noexcept { return handle_.get(); }

private:
    detail::Handle<cpx_limits, cpx_limits_free> handle_;
};

/// The terms, dates and punctuation of a language.
class Locale {
public:
    /// Reads a locale file.
    explicit Locale(std::string_view xml, const Limits &limits = Limits()) {
        cpx_locale *raw = nullptr;
        detail::call(cpx_locale_parse, xml.data(), xml.size(),
                     limits.c_handle(), &raw);
        handle_.reset(raw);
    }
    static Result<Locale> try_parse(std::string_view xml,
                                    const Limits &limits = Limits()) {
        return detail::attempt([&] { return Locale(xml, limits); });
    }

    /// The language, such as `de-AT`. The text belongs to the locale.
    std::optional<std::string_view> lang() const {
        return detail::ask(cpx_locale_lang, handle_);
    }
    const cpx_locale *c_handle() const noexcept { return handle_.get(); }

private:
    detail::Handle<cpx_locale, cpx_locale_free> handle_;
};

/// Year, month and day. A month or day of zero is not known. Months from 13 to
/// 16 are the seasons from spring to winter.
struct Date {
    std::int32_t year = 0;
    std::int32_t month = 0;
    std::int32_t day = 0;
};

/// A person, or an institution if only `literal` is set.
struct Name {
    std::string family;
    std::string given;
    std::string dropping_particle;
    std::string non_dropping_particle;
    std::string suffix;
    std::string literal;
};

/// A reference that is put together field by field.
class Reference {
public:
    /// `type` is one of CSL, such as `article-journal`.
    Reference(std::string_view id, std::string_view type) {
        cpx_reference *raw = nullptr;
        detail::call(cpx_reference_new, id.data(), id.size(), type.data(),
                     type.size(), &raw);
        handle_.reset(raw);
    }

    /// Sets a variable of CSL-JSON, such as `title`, to a text.
    Reference &set(std::string_view variable, std::string_view value) {
        detail::call(cpx_reference_set, handle_.get(), variable.data(),
                     variable.size(), value.data(), value.size());
        return *this;
    }
    /// Sets a variable such as `issued` to a date.
    Reference &set(std::string_view variable, const Date &date) {
        detail::call(cpx_reference_set_date, handle_.get(), variable.data(),
                     variable.size(), date.year, date.month, date.day);
        return *this;
    }
    /// Sets it to a range. An end in the year zero means that it goes on.
    Reference &set(std::string_view variable, const Date &start,
                   const Date &end) {
        set(variable, start);
        detail::call(cpx_reference_set_date_end, handle_.get(),
                     variable.data(), variable.size(), end.year, end.month,
                     end.day);
        return *this;
    }
    /// Adds a name to a variable such as `author`.
    Reference &add(std::string_view variable, const Name &name) {
        if (!name.literal.empty()) {
            detail::call(cpx_reference_add_literal_name, handle_.get(),
                         variable.data(), variable.size(), name.literal.data(),
                         name.literal.size());
            return *this;
        }
        detail::call(cpx_reference_add_name, handle_.get(), variable.data(),
                     variable.size(), name.family.data(), name.family.size(),
                     name.given.data(), name.given.size());
        part(CPX_NAME_DROPPING_PARTICLE, name.dropping_particle);
        part(CPX_NAME_NON_DROPPING_PARTICLE, name.non_dropping_particle);
        part(CPX_NAME_SUFFIX, name.suffix);
        return *this;
    }
    const cpx_reference *c_handle() const noexcept { return handle_.get(); }

private:
    void part(std::int32_t which, const std::string &value) {
        if (!value.empty()) {
            detail::call(cpx_reference_set_name_part, handle_.get(), which,
                         value.data(), value.size());
        }
    }

    detail::Handle<cpx_reference, cpx_reference_free> handle_;
};

/// A list of references.
class References {
public:
    explicit References(const Limits &limits = Limits())
        : handle_(detail::created(cpx_references_new(limits.c_handle()))) {}

    /// Reads a CSL-JSON array, or a single reference.
    static References parse(std::string_view json,
                            const Limits &limits = Limits()) {
        cpx_references *raw = nullptr;
        detail::call(cpx_references_parse, json.data(), json.size(),
                     limits.c_handle(), &raw);
        return References(raw);
    }
    static Result<References> try_parse(std::string_view json,
                                        const Limits &limits = Limits()) {
        return detail::attempt([&] { return parse(json, limits); });
    }

    References &add(const Reference &reference) {
        detail::call(cpx_references_add, handle_.get(), reference.c_handle());
        return *this;
    }
    std::vector<std::string> ids() const {
        cpx_texts *raw = nullptr;
        detail::call(cpx_references_ids, c_handle(), &raw);
        return detail::copy(detail::Texts(raw).get());
    }
    const cpx_references *c_handle() const noexcept { return handle_.get(); }

private:
    explicit References(cpx_references *raw) : handle_(raw) {}

    detail::Handle<cpx_references, cpx_references_free> handle_;
};

/// Where the first field of a bibliography entry stands, such as its number.
enum class SecondFieldAlign : std::int32_t {
    none = CPX_SECOND_FIELD_ALIGN_NONE,
    /// At the margin of the text, with the rest aligned next to it.
    flush = CPX_SECOND_FIELD_ALIGN_FLUSH,
    /// In the margin. The rest starts at the margin of the text.
    margin = CPX_SECOND_FIELD_ALIGN_MARGIN,
};

/// A compiled style. Copies share their content and cost nothing.
class Style {
public:
    /// Reads and compiles a style file. If it has a `parent`, load that style
    /// instead.
    explicit Style(std::string_view xml, const Limits &limits = Limits()) {
        cpx_style *raw = nullptr;
        detail::call(cpx_style_parse, xml.data(), xml.size(),
                     limits.c_handle(), &raw);
        handle_.reset(raw);
    }
    static Result<Style> try_parse(std::string_view xml,
                                   const Limits &limits = Limits()) {
        return detail::attempt([&] { return Style(xml, limits); });
    }
    Style(const Style &other)
        : handle_(detail::created(cpx_style_copy(other.c_handle()))) {}
    Style &operator=(const Style &other) {
        return *this = Style(other);
    }
    Style(Style &&) noexcept = default;
    Style &operator=(Style &&) noexcept = default;
    ~Style() = default;

    /// The texts belong to the style.
    std::string_view id() const {
        return detail::ask(cpx_style_id, handle_).value_or("");
    }
    std::string_view title() const {
        return detail::ask(cpx_style_title, handle_).value_or("");
    }
    /// The identifier of the style to use instead of this one, if any.
    std::optional<std::string_view> parent() const {
        return detail::ask(cpx_style_parent, handle_);
    }
    std::optional<std::string_view> default_locale() const {
        return detail::ask(cpx_style_default_locale, handle_);
    }
    /// Whether citations belong into footnotes or endnotes.
    bool uses_notes() const noexcept {
        return cpx_style_uses_notes(c_handle());
    }
    bool has_bibliography() const noexcept {
        return cpx_style_has_bibliography(c_handle());
    }
    /// Whether all lines of a bibliography entry but the first are indented.
    /// The program that lays out the entries has to do this, and also what the
    /// next three functions tell.
    bool hanging_indent() const noexcept {
        return cpx_style_hanging_indent(c_handle());
    }
    /// The space between two entries, as a multiple of the height of a line.
    std::uint32_t entry_spacing() const noexcept {
        return cpx_style_entry_spacing(c_handle());
    }
    /// The distance of the lines, as a multiple of the height of a line.
    std::uint32_t line_spacing() const noexcept {
        return cpx_style_line_spacing(c_handle());
    }
    /// Whether the first field of an entry stands apart, and how.
    SecondFieldAlign second_field_align() const noexcept {
        return SecondFieldAlign(cpx_style_second_field_align(c_handle()));
    }
    /// The languages of the locale files that a document needs, the most
    /// important one first. They are safe to use in file names.
    std::vector<std::string>
    locales(std::optional<std::string_view> lang = std::nullopt) const {
        cpx_texts *raw = nullptr;
        const std::string_view text = lang.value_or(std::string_view());
        detail::call(cpx_style_locales, c_handle(), text.data(), text.size(),
                     &raw);
        return detail::copy(detail::Texts(raw).get());
    }
    /// Problems that do not keep the style from working.
    std::vector<std::string> warnings() const {
        cpx_texts *raw = nullptr;
        detail::call(cpx_style_warnings, c_handle(), &raw);
        return detail::copy(detail::Texts(raw).get());
    }
    /// CSL-M: names of modules that could hold the rules for these references.
    /// Add those that exist, and ask again.
    std::vector<std::string>
    modules(const References &references,
            std::optional<std::string_view> lang = std::nullopt) const {
        cpx_texts *raw = nullptr;
        const std::string_view text = lang.value_or(std::string_view());
        detail::call(cpx_style_modules, c_handle(), text.data(), text.size(),
                     references.c_handle(), &raw);
        return detail::copy(detail::Texts(raw).get());
    }
    Style &add_module(std::string_view name, std::string_view xml,
                      const Limits &limits = Limits()) {
        detail::call(cpx_style_add_module, handle_.get(), name.data(),
                     name.size(), xml.data(), xml.size(), limits.c_handle());
        return *this;
    }
    const cpx_style *c_handle() const noexcept { return handle_.get(); }

private:
    detail::Handle<cpx_style, cpx_style_free> handle_;
};

/// A reference within a citation.
struct Cite {
    std::string id;
    /// The place in the source, for example a page.
    std::string locator;
    /// The kind of locator, for example `chapter`. Pages if it is empty.
    std::string label;
    std::string prefix;
    std::string suffix;
    /// One of CPX_AUTHORS_..., for a cite whose authors stand in the text.
    std::int32_t authors = CPX_AUTHORS_SHOWN;
};

/// One or more references that are cited at the same place.
struct Citation {
    std::vector<Cite> cites;
    /// The number of its footnote or endnote, or zero in the text.
    std::uint32_t note = 0;
};

namespace detail {

inline Handle<cpx_citation, cpx_citation_free>
convert(const Citation &citation) {
    Handle<cpx_citation, cpx_citation_free> handle(
        created(cpx_citation_new(citation.note)));
    for (const Cite &cite : citation.cites) {
        call(cpx_citation_add, handle.get(), cite.id.data(), cite.id.size());
        const std::pair<std::int32_t, const std::string &> parts[] = {
            {CPX_CITE_LOCATOR, cite.locator},
            {CPX_CITE_LABEL, cite.label},
            {CPX_CITE_PREFIX, cite.prefix},
            {CPX_CITE_SUFFIX, cite.suffix},
        };
        for (const auto &[part, value] : parts) {
            if (!value.empty()) {
                call(cpx_citation_set, handle.get(), part, value.data(),
                     value.size());
            }
        }
        if (cite.authors != CPX_AUTHORS_SHOWN) {
            call(cpx_citation_set_authors, handle.get(), cite.authors);
        }
    }
    return handle;
}

} // namespace detail

/// What a document shows of fields that the data has in several languages.
class Languages {
public:
    Languages() : handle_(detail::created(cpx_languages_new())) {}

    /// Adds the tag of a language for one of CPX_VERSION_...
    Languages &add(std::int32_t version, std::string_view tag) {
        detail::call(cpx_languages_add, handle_.get(), version, tag.data(),
                     tag.size());
        return *this;
    }
    /// Sets the main version for some of CPX_FIELDS_...
    Languages &set_main(std::int32_t fields, std::int32_t version) {
        detail::call(cpx_languages_set_main, handle_.get(), fields, version);
        return *this;
    }
    /// Shows another version behind the main one, between two texts.
    Languages &show(std::int32_t fields, std::int32_t version,
                    std::string_view prefix, std::string_view suffix) {
        detail::call(cpx_languages_show, handle_.get(), fields, version,
                     prefix.data(), prefix.size(), suffix.data(),
                     suffix.size());
        return *this;
    }
    const cpx_languages *c_handle() const noexcept { return handle_.get(); }

private:
    detail::Handle<cpx_languages, cpx_languages_free> handle_;
};

/// The form of all texts of a document. See CPX_FORMAT_... for details.
enum class Format : std::int32_t {
    html = CPX_FORMAT_HTML,
    plain = CPX_FORMAT_PLAIN,
    latex = CPX_FORMAT_LATEX,
    typst = CPX_FORMAT_TYPST,
    rtf = CPX_FORMAT_RTF,
    markdown = CPX_FORMAT_MARKDOWN,
    restructuredtext = CPX_FORMAT_RESTRUCTUREDTEXT,
    runs = CPX_FORMAT_RUNS,
};

/// A new text and the position of its citation or bibliography entry.
struct Change {
    std::size_t index = 0;
    std::string text;
};

/// What an update has changed.
struct Changes {
    std::vector<Change> citations;
    std::vector<Change> entries;
    /// Whether bibliography entries were added, removed or moved.
    bool order = false;
};

/// An entry of the bibliography.
struct Entry {
    std::string id;
    std::string text;
    /// What stands in the left margin, for example `[1] `, without markup.
    std::string label;
};

/// A reference as it looks without any others.
struct Rendered {
    std::string citation;
    /// The entry of the bibliography, or empty if the style has none.
    std::string text;
    /// The label of the entry.
    std::string label;
};

/// The citations and the bibliography of a document. It keeps what it needs of
/// everything that is passed to it.
class Document {
public:
    /// `locales` are the files that Style::locales lists. Without `lang`, the
    /// document has the language of the style.
    explicit Document(const Style &style, const std::vector<Locale> &locales,
                      Format format = Format::html,
                      std::optional<std::string_view> lang = std::nullopt,
                      const Limits &limits = Limits()) {
        const auto handles = pointers(locales);
        const std::string_view text = lang.value_or(std::string_view());
        cpx_document *raw = nullptr;
        detail::call(cpx_document_new, style.c_handle(), text.data(),
                     text.size(), handles.data(), handles.size(),
                     static_cast<std::int32_t>(format), limits.c_handle(),
                     &raw);
        handle_.reset(raw);
    }

    /// Changes the style and the language, but keeps everything else.
    void set_style(const Style &style, const std::vector<Locale> &locales,
                   std::optional<std::string_view> lang = std::nullopt) {
        const auto handles = pointers(locales);
        const std::string_view text = lang.value_or(std::string_view());
        detail::call(cpx_document_set_style, handle_.get(), style.c_handle(),
                     text.data(), text.size(), handles.data(), handles.size());
    }
    /// Sets short forms. See cpx_document_set_abbreviations for the format.
    void set_abbreviations(std::string_view json) {
        detail::call(cpx_document_set_abbreviations, handle_.get(),
                     json.data(), json.size());
    }
    void set_languages(const Languages &languages) {
        detail::call(cpx_document_set_languages, handle_.get(),
                     languages.c_handle());
    }

    /// Sets whether `URL`, `DOI`, `PMID` and `PMCID` become links.
    void set_links(bool links) {
        detail::call(cpx_document_set_links, handle_.get(), links);
    }

    /// Adds references. One with a known `id` replaces the old one.
    void add(const References &references) {
        detail::call(cpx_document_add_references, handle_.get(),
                     references.c_handle());
    }
    /// Adds references from CSL-JSON.
    void add_json(std::string_view json) {
        detail::call(cpx_document_add_json, handle_.get(), json.data(),
                     json.size());
    }
    void remove_reference(std::string_view id) {
        detail::call(cpx_document_remove_reference, handle_.get(), id.data(),
                     id.size());
    }
    /// Sets the references that stand in the bibliography without a citation.
    void set_uncited(const std::vector<std::string> &ids) {
        std::vector<const char *> data;
        std::vector<std::size_t> lengths;
        for (const std::string &id : ids) {
            data.push_back(id.data());
            lengths.push_back(id.size());
        }
        detail::call(cpx_document_set_uncited, handle_.get(), data.data(),
                     lengths.data(), ids.size());
    }

    std::size_t citation_count() const noexcept {
        return cpx_document_citation_count(handle_.get());
    }
    /// Adds a citation in front of the one with this index.
    void insert(std::size_t index, const Citation &citation) {
        detail::call(cpx_document_insert_citation, handle_.get(), index,
                     constant(detail::convert(citation)));
    }
    /// Adds a citation at the end.
    void push(const Citation &citation) {
        detail::call(cpx_document_push_citation, handle_.get(),
                     constant(detail::convert(citation)));
    }
    void replace(std::size_t index, const Citation &citation) {
        detail::call(cpx_document_replace_citation, handle_.get(), index,
                     constant(detail::convert(citation)));
    }
    void remove(std::size_t index) {
        detail::call(cpx_document_remove_citation, handle_.get(), index);
    }
    void move(std::size_t from, std::size_t to) {
        detail::call(cpx_document_move_citation, handle_.get(), from, to);
    }
    void set_note(std::size_t index, std::uint32_t note) {
        detail::call(cpx_document_set_note, handle_.get(), index, note);
    }

    /// Renders everything that has changed since the last update. If it
    /// throws, all texts stay as they were.
    Changes update() {
        cpx_changes *raw = nullptr;
        detail::call(cpx_document_update, handle_.get(), &raw);
        const detail::Handle<cpx_changes, cpx_changes_free> changes(raw);
        return {pair(cpx_changes_citations, cpx_changes_citation_texts, raw),
                pair(cpx_changes_entries, cpx_changes_entry_texts, raw),
                cpx_changes_order(raw)};
    }
    Result<Changes> try_update() {
        return detail::attempt([&] { return update(); });
    }
    /// The texts of all citations as of the last update.
    std::vector<std::string> citations() const {
        cpx_texts *raw = nullptr;
        detail::call(cpx_document_citations,
                     static_cast<const cpx_document *>(handle_.get()), &raw);
        return detail::copy(detail::Texts(raw).get());
    }
    /// The bibliography as of the last update.
    std::vector<Entry> bibliography() const {
        cpx_texts *raw_ids = nullptr;
        cpx_texts *raw_texts = nullptr;
        detail::call(cpx_document_bibliography,
                     static_cast<const cpx_document *>(handle_.get()),
                     &raw_ids, &raw_texts);
        const detail::Texts id_list(raw_ids);
        const detail::Texts text_list(raw_texts);
        cpx_texts *raw_labels = nullptr;
        detail::call(cpx_document_labels,
                     static_cast<const cpx_document *>(handle_.get()),
                     &raw_labels);
        const detail::Texts label_list(raw_labels);
        return combine<Entry>(raw_ids, raw_texts, raw_labels);
    }
    /// Renders each reference as if it were the only one in a document that
    /// cites it once. The references are not added. One that exceeds a limit has
    /// an error in its place. See cpx_document_render_each.
    std::vector<Result<Rendered>> render_each(const References &references) {
        return rendered(cpx_document_render_each, references.c_handle());
    }
    /// The same with references from CSL-JSON.
    std::vector<Result<Rendered>> render_each_json(std::string_view json) {
        return rendered(cpx_document_render_each_json, json.data(),
                        json.size());
    }
    /// Renders a citation without adding it, for example for a preview.
    std::string render(const Citation &citation) {
        cpx_texts *raw = nullptr;
        detail::call(cpx_document_render_citation, handle_.get(),
                     constant(detail::convert(citation)), &raw);
        auto texts = detail::copy(detail::Texts(raw).get());
        return texts.empty() ? std::string() : std::move(texts.front());
    }

private:
    static std::vector<const cpx_locale *>
    pointers(const std::vector<Locale> &locales) {
        std::vector<const cpx_locale *> handles;
        for (const Locale &locale : locales) {
            handles.push_back(locale.c_handle());
        }
        return handles;
    }
    // The handle lives until the end of the call in which this is used.
    template <typename Handle>
    static const cpx_citation *constant(const Handle &handle) {
        return handle.get();
    }
    /// `source` is what the function expects behind the document.
    template <typename Function, typename... Source>
    std::vector<Result<Rendered>> rendered(Function function,
                                           Source... source) {
        cpx_texts *raw_citations = nullptr;
        cpx_texts *raw_entries = nullptr;
        cpx_texts *raw_labels = nullptr;
        cpx_texts *raw_errors = nullptr;
        detail::call(function, handle_.get(), source..., &raw_citations,
                     &raw_entries, &raw_labels, &raw_errors);
        const detail::Texts citation_list(raw_citations);
        const detail::Texts entry_list(raw_entries);
        const detail::Texts label_list(raw_labels);
        const detail::Texts error_list(raw_errors);
        auto items = combine<Rendered>(raw_citations, raw_entries, raw_labels);
        const auto errors = detail::copy(raw_errors);
        std::vector<Result<Rendered>> results;
        for (std::size_t i = 0; i < items.size() && i < errors.size(); ++i) {
            if (errors[i].empty()) {
                results.push_back(std::move(items[i]));
            } else {
                results.push_back(
                    Error(CPX_ERROR_LIMIT, errors[i], std::nullopt));
            }
        }
        return results;
    }
    /// Makes an item of the texts at each place of three lists.
    template <typename Item>
    static std::vector<Item> combine(const cpx_texts *a, const cpx_texts *b,
                                     const cpx_texts *c) {
        auto first = detail::copy(a);
        auto second = detail::copy(b);
        auto third = detail::copy(c);
        std::vector<Item> items;
        for (std::size_t i = 0;
             i < first.size() && i < second.size() && i < third.size(); ++i) {
            items.push_back({std::move(first[i]), std::move(second[i]),
                             std::move(third[i])});
        }
        return items;
    }
    template <typename Positions, typename List>
    static std::vector<Change> pair(Positions positions, List list,
                                    const cpx_changes *changes) {
        std::size_t count = 0;
        const std::size_t *indices = positions(changes, &count);
        auto texts = detail::copy(list(changes));
        std::vector<Change> all;
        for (std::size_t i = 0; i < count && i < texts.size(); ++i) {
            all.push_back({indices[i], std::move(texts[i])});
        }
        return all;
    }

    detail::Handle<cpx_document, cpx_document_free> handle_;
};

/// A piece of text that looks the same everywhere.
struct Run {
    std::string text;
    /// Put together from CPX_LOOK_...
    std::uint32_t look = 0;
    /// The target of the link to which it belongs, or empty.
    std::string link;
};

/// Takes a text of a document with Format::runs apart.
inline std::vector<Run> parse_runs(std::string_view text) {
    cpx_runs *raw = nullptr;
    detail::call(cpx_runs_parse, text.data(), text.size(), &raw);
    const detail::Handle<cpx_runs, cpx_runs_free> handle(raw);
    auto texts = detail::copy(cpx_runs_texts(raw));
    const std::uint32_t *looks = cpx_runs_looks(raw);
    auto links = detail::copy(cpx_runs_links(raw));
    std::vector<Run> runs;
    for (std::size_t i = 0; i < texts.size(); ++i) {
        runs.push_back({std::move(texts[i]), looks[i], std::move(links[i])});
    }
    return runs;
}

} // namespace citeprocx

#endif // CITEPROCX_HPP
