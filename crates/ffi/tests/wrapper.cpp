// Calls everything in citeprocx.hpp. `run.sh` builds it with sanitizers.
#include <citeprocx.hpp>

#include <cstdlib>
#include <iostream>
#include <thread>

namespace cpx = citeprocx;

static void check(bool condition, const char *text, int line) {
    if (!condition) {
        std::cerr << "line " << line << ": " << text << '\n';
        std::exit(1);
    }
}
#define CHECK(condition) check((condition), #condition, __LINE__)

template <typename Function>
static cpx::Error failure(Function function) {
    try {
        function();
    } catch (const cpx::Error &error) {
        return error;
    }
    return {CPX_OK, "nothing was thrown", std::nullopt};
}

static const std::string_view STYLE = R"(
<style xmlns="http://purl.org/net/xbiblio/csl" class="note" version="1.0" default-locale="en-GB">
<info><id>http://example.org/a</id><title>A</title></info>
<citation><layout delimiter="; "><names variable="author" suffix=": "/><text variable="title" font-style="italic"/><text variable="locator" prefix=", "/></layout></citation>
<bibliography hanging-indent="true" entry-spacing="0"><layout><names variable="author" suffix=": "/><text variable="title"/><date variable="issued" prefix=", "><date-part name="year"/></date></layout></bibliography>
</style>)";
static const std::string_view DEPENDENT = R"(
<style xmlns="http://purl.org/net/xbiblio/csl" version="1.0"><info><id>b</id><title>B</title>
<link rel="independent-parent" href="http://example.org/a"/></info></style>)";
static const std::string_view LOCALE = R"(
<locale xmlns="http://purl.org/net/xbiblio/csl" version="1.0" xml:lang="en-US"><terms><term name="and">and</term></terms></locale>)";

static void styles() {
    const cpx::Style style(STYLE);
    CHECK(style.id() == "http://example.org/a" && style.title() == "A");
    CHECK(!style.parent() && style.default_locale() == "en-GB");
    CHECK(style.uses_notes() && style.has_bibliography());
    CHECK(style.hanging_indent() && style.entry_spacing() == 0);
    CHECK(style.line_spacing() == 1);
    CHECK(style.second_field_align() == cpx::SecondFieldAlign::none);
    CHECK(style.locales().front() == "en-GB");
    CHECK(style.locales("fr").front() == "fr-FR");
    CHECK(style.warnings().empty());
    const cpx::Style dependent(DEPENDENT);
    CHECK(dependent.parent() == "http://example.org/a");
    CHECK(failure([&] { dependent.locales(); }).status() == CPX_ERROR_ARGUMENT);

    cpx::Style copy = style;
    copy = dependent;
    copy = cpx::Style(style);
    CHECK(copy.id() == style.id());
    CHECK(style.modules(cpx::References()).empty());
    CHECK(cpx::Locale(LOCALE).lang() == "en-US");
}

static void errors() {
    const cpx::Error syntax = failure([] { cpx::Style("<style"); });
    CHECK(syntax.status() == CPX_ERROR_SYNTAX);
    CHECK(syntax.offset() && syntax.what()[0] != '\0');
    CHECK(failure([] { cpx::Locale("<a/>"); }).status() == CPX_ERROR_INVALID);
    cpx::Limits limits;
    limits.set(CPX_LIMIT_XML_BYTES, 10);
    CHECK(limits.get(CPX_LIMIT_XML_BYTES) == 10);
    CHECK(failure([&] { cpx::Style(STYLE, limits); }).status() == CPX_ERROR_LIMIT);
    CHECK(failure([] { cpx::References::parse("[1]"); }).status() == CPX_ERROR_INVALID);
    CHECK(failure([] { cpx::Reference("a", "\xff"); }).status() == CPX_ERROR_ARGUMENT);

    CHECK(cpx::Style::try_parse(STYLE)->id() == "http://example.org/a");
    const auto broken = cpx::Locale::try_parse("");
    CHECK(!broken && broken.error().status() == CPX_ERROR_SYNTAX);
    CHECK((*cpx::References::try_parse("[]")).ids().empty());
    limits.set(CPX_LIMIT_XML_BYTES, 10000).set(CPX_LIMIT_RENDER_STEPS, 1);
    cpx::Document document(cpx::Style(STYLE), {}, cpx::Format::html, "en", limits);
    document.add_json(R"({"id":"a","type":"book","title":"Eins"})");
    document.push({{{"a", "", "", "", ""}}, 0});
    CHECK(document.try_update().error().status() == CPX_ERROR_LIMIT);
}

static cpx::References references() {
    cpx::Name name;
    name.family = "Beethoven";
    name.given = "Ludwig";
    name.dropping_particle = "van";
    cpx::Name institution;
    institution.literal = "ACME";
    cpx::Reference a("a", "book");
    a.set("title", "Eins").add("author", name).add("author", institution);
    a.set("issued", cpx::Date{2020}, cpx::Date{2021});
    cpx::Reference b("b", "book");
    b.set("title", "Zwei").set("issued", cpx::Date{1999, 1, 2});
    cpx::References list;
    list.add(a).add(b);
    return list;
}

static void documents() {
    std::vector<cpx::Locale> locales;
    locales.emplace_back(LOCALE);
    cpx::Document document(cpx::Style(STYLE), locales);
    CHECK((references().ids() == std::vector<std::string>{"a", "b"}));
    document.add(references());
    document.add_json(R"({"id":"c","type":"book","title":"Drei"})");
    document.push({{{"a", "3", "chapter", "see ", " etc."}, {"b", "", "", "", ""}}, 1});
    document.set_uncited({"c"});
    cpx::Changes changes = document.update();
    CHECK(changes.order && changes.citations.size() == 1 && changes.entries.size() == 3);
    CHECK(changes.citations[0].text ==
          "see Ludwig van Beethoven, ACME: <i>Eins</i>, 3 etc.; <i>Zwei</i>");
    CHECK(document.citations()[0] == changes.citations[0].text);
    const auto entries = document.bibliography();
    CHECK(entries.size() == 3 && entries[0].id == "a");
    CHECK(entries[0].text == "Ludwig van Beethoven, ACME: Eins, 2020–2021");
    CHECK(entries[1].text == "Zwei, 1999");

    const cpx::Citation c{{{"c", "", "", "", ""}}, 2};
    CHECK(document.render(c) == "<i>Drei</i>");
    const cpx::Citation text{{{"a", "", "", "", "", CPX_AUTHORS_ONLY},
                              {"a", "3", "", "", "", CPX_AUTHORS_HIDDEN}},
                             0};
    CHECK(document.render(text) == "Ludwig van Beethoven, ACME <i>Eins</i>, 3");
    document.insert(0, c);
    document.move(0, 1);
    document.set_note(1, 3);
    document.replace(1, {{{"b", "", "", "", ""}}, 3});
    CHECK(document.citation_count() == 2);
    document.remove(1);
    document.set_uncited({});
    document.remove_reference("c");
    CHECK(failure([&] { document.remove_reference("a"); }).status() == CPX_ERROR_INVALID);
    document.set_abbreviations(R"({"default":{"title":{"Zwei":"Z."}}})");
    document.set_style(cpx::Style(STYLE), locales, "de");
    changes = document.update();
    CHECK(document.bibliography().size() == 2);

    cpx::Document moved = std::move(document);
    document = cpx::Document(cpx::Style(STYLE), {}, cpx::Format::plain, "en");
    CHECK(moved.citation_count() == 1 && document.citation_count() == 0);
}

static void separate_references() {
    std::string xml(STYLE);
    const std::string start = R"(entry-spacing="0"><layout>)";
    xml.replace(xml.find(start), start.size(),
                R"(entry-spacing="0" second-field-align="flush"><layout>)"
                R"(<text variable="citation-number" suffix=". "/>)"
                R"(<text variable="DOI" prefix="doi:" suffix=" "/>)");
    cpx::Document document(cpx::Style(xml), {}, cpx::Format::runs);
    document.set_links(true);
    const auto data = cpx::References::parse(
        R"([{"id":"a","type":"book","title":"A","DOI":"10.1/a"},{"id":"b","type":"book","title":"B"}])");
    auto rendered = document.render_each(data);
    CHECK(rendered.size() == 2 && rendered[1]->label == "1. ");
    std::string link;
    for (const cpx::Run &run : cpx::parse_runs(rendered[0]->text)) {
        link += run.text == "10.1/a" ? run.link : "";
    }
    CHECK(link == "https://doi.org/10.1/a");
    document.add(data);
    document.set_uncited({"a", "b"});
    document.update();
    const auto entries = document.bibliography();
    CHECK(entries.size() == 2 && entries[1].id == "b" && entries[1].label == "2. ");
    CHECK(cpx::parse_runs(rendered[1]->citation)[0].text == "B");
    CHECK(document.render_each_json(R"({"id":"c","title":"C"})")[0]->label == "1. ");
    CHECK(document.citation_count() == 0);

    cpx::Limits limits;
    limits.set(CPX_LIMIT_OUTPUT_BYTES, 20);
    cpx::Document small(cpx::Style(STYLE), {}, cpx::Format::html, std::nullopt, limits);
    const std::string title(30, 'x');
    auto each = small.render_each_json(R"([{"id":"a","title":"A"},{"id":"b","title":")" +
                                       title + R"("},{"id":"c","title":"A"}])");
    CHECK(each.size() == 3 && each[0] && !each[1] && each[2]);
    CHECK(each[1].error().status() == CPX_ERROR_LIMIT);
    CHECK(each[0]->text == each[2]->text);
}

static void languages() {
    cpx::Document document(cpx::Style(STYLE), {}, cpx::Format::runs);
    document.add_json(
        R"({"id":"a","type":"book","title":"Война","multi":{"_keys":{"title":{"en":"War"}}}})");
    cpx::Languages settings;
    settings.add(CPX_VERSION_TRANSLATION, "en")
        .set_main(CPX_FIELDS_TITLES, CPX_VERSION_ORIGINAL)
        .show(CPX_FIELDS_TITLES, CPX_VERSION_TRANSLATION, " [", "]");
    document.set_languages(settings);
    document.push({{{"a", "", "", "", ""}}, 0});
    document.update();
    std::string text;
    for (const cpx::Run &run : cpx::parse_runs(document.citations()[0])) {
        CHECK(run.look == (text.empty() ? CPX_LOOK_ITALIC : 0U));
        text += run.text;
    }
    CHECK(text == "Война [War]");
}

static void threads() {
    const cpx::Style style(STYLE);
    std::vector<std::thread> all;
    for (int i = 0; i < 4; ++i) {
        all.emplace_back([&style] {
            cpx::Document document(style, {}, cpx::Format::plain);
            document.add(references());
            document.push({{{"b", "", "", "", ""}}, 0});
            document.update();
            CHECK(document.citations()[0] == "Zwei");
        });
    }
    for (std::thread &thread : all) {
        thread.join();
    }
}

int main() {
    CHECK(cpx_abi_version() == CPX_ABI_VERSION);
    styles();
    errors();
    documents();
    separate_references();
    languages();
    threads();
}
