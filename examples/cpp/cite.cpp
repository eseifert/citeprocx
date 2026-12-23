// Cites two references that the program puts together itself.
//
//   c++ -std=c++17 cite.cpp $(pkg-config --cflags --libs citeprocx) -o cite
//   ./cite apa.csl locales-en-US.xml
#include <citeprocx.hpp>

#include <fstream>
#include <iostream>
#include <iterator>

// The library does not open files.
static std::string read_file(const char *path) {
    std::ifstream file(path, std::ios::binary);
    if (!file) {
        throw std::runtime_error(std::string("cannot open ") + path);
    }
    return {std::istreambuf_iterator<char>(file), {}};
}

int main(int argc, char **argv) try {
    if (argc != 3) {
        std::cerr << "usage: " << argv[0] << " STYLE LOCALE\n";
        return 1;
    }
    const citeprocx::Style style(read_file(argv[1]));
    std::vector<citeprocx::Locale> locales;
    locales.emplace_back(read_file(argv[2]));
    citeprocx::Document document(style, locales, citeprocx::Format::markdown);

    citeprocx::Name author;
    author.family = "Beethoven";
    author.given = "Ludwig";
    author.dropping_particle = "van";
    citeprocx::Reference book("a", "book");
    book.set("title", "Letters")
        .add("author", author)
        .set("issued", citeprocx::Date{1810});
    citeprocx::Reference article("b", "article-journal");
    article.set("title", "On citations")
        .set("container-title", "Journal of Examples")
        .set("page", "1-9")
        .set("issued", citeprocx::Date{2020, 5, 17});
    document.add(citeprocx::References().add(book).add(article));

    document.push({{{"a", "12", "", "see ", ""}}, 0});
    document.push({{{"b", "", "", "", ""}}, 0});
    // A program that edits a document only has to replace these texts.
    for (const auto &change : document.update().citations) {
        std::cout << change.index << ": " << change.text << '\n';
    }
    for (const auto &entry : document.bibliography()) {
        std::cout << entry.text << '\n';
    }
    return 0;
} catch (const std::exception &error) {
    std::cerr << "error: " << error.what() << '\n';
    return 1;
}
