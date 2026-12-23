/* Renders one citation and the bibliography of a CSL-JSON file.
 *
 *   cc cite.c $(pkg-config --cflags --libs citeprocx) -o cite
 *   ./cite apa.csl locales-en-US.xml references.json
 */
#include <citeprocx.h>
#include <stdio.h>
#include <stdlib.h>

/* The library does not open files. */
static char *read_file(const char *path, size_t *length) {
    FILE *file = fopen(path, "rb");
    char *data = NULL;
    long size = -1;
    if (file != NULL && fseek(file, 0, SEEK_END) == 0) {
        size = ftell(file);
        rewind(file);
    }
    if (size >= 0 && (data = malloc((size_t)size + 1)) != NULL) {
        *length = fread(data, 1, (size_t)size, file);
    }
    if (file != NULL) {
        fclose(file);
    }
    return data;
}

static void print(const cpx_texts *texts) {
    for (size_t i = 0; i < cpx_texts_count(texts); i++) {
        size_t length;
        const char *text = cpx_texts_get(texts, i, &length);
        printf("%.*s\n", (int)length, text);
    }
}

int main(int argc, char **argv) {
    char *files[3] = {NULL, NULL, NULL};
    size_t lengths[3] = {0, 0, 0};
    cpx_error *error = NULL;
    cpx_style *style = NULL;
    cpx_locale *locale = NULL;
    cpx_references *references = NULL;
    cpx_texts *ids = NULL, *citations = NULL, *entries = NULL;
    cpx_document *document = NULL;
    cpx_citation *citation = cpx_citation_new(0);
    int result = EXIT_FAILURE;

    if (argc != 4) {
        fprintf(stderr, "usage: %s STYLE LOCALE REFERENCES\n", argv[0]);
        goto end;
    }
    for (int i = 0; i < 3; i++) {
        files[i] = read_file(argv[i + 1], &lengths[i]);
        if (files[i] == NULL) {
            perror(argv[i + 1]);
            goto end;
        }
    }

    if (cpx_style_parse(files[0], lengths[0], NULL, &style, &error) ||
        cpx_locale_parse(files[1], lengths[1], NULL, &locale, &error) ||
        cpx_references_parse(files[2], lengths[2], NULL, &references, &error) ||
        cpx_references_ids(references, &ids, &error)) {
        goto end;
    }
    const cpx_locale *locales[] = {locale};
    if (cpx_document_new(style, NULL, 0, locales, 1, CPX_FORMAT_PLAIN, NULL,
                         &document, &error) ||
        cpx_document_add_references(document, references, &error)) {
        goto end;
    }

    /* Cite everything at once. */
    for (size_t i = 0; i < cpx_texts_count(ids); i++) {
        size_t length;
        const char *id = cpx_texts_get(ids, i, &length);
        if (cpx_citation_add(citation, id, length, &error)) {
            goto end;
        }
    }
    if (cpx_document_push_citation(document, citation, &error) ||
        cpx_document_update(document, NULL, &error) ||
        cpx_document_citations(document, &citations, &error) ||
        cpx_document_bibliography(document, NULL, &entries, &error)) {
        goto end;
    }
    print(citations);
    print(entries);
    result = EXIT_SUCCESS;

end:
    if (error != NULL) {
        size_t length;
        const char *message = cpx_error_message(error, &length);
        fprintf(stderr, "error: %.*s\n", (int)length, message);
    }
    cpx_error_free(error);
    cpx_texts_free(entries);
    cpx_texts_free(citations);
    cpx_document_free(document);
    cpx_citation_free(citation);
    cpx_texts_free(ids);
    cpx_references_free(references);
    cpx_locale_free(locale);
    cpx_style_free(style);
    for (int i = 0; i < 3; i++) {
        free(files[i]);
    }
    return result;
}
