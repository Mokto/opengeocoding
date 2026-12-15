#include <assert.h>
#include <unistd.h>
#include "crf.h"
#include "graph.h"
#include "trie_search.h"

static void check(FILE *file, bool mapped) {
    assert(file);
    graph_t *graph = graph_read_postcodes(file);
    assert(graph && (graph->mapped_indices != NULL) == mapped);
    assert(fgetc(file) == EOF);
    fclose(file);
    assert(graph_has_edge(graph, 0, 1));
    assert(!graph_has_edge(graph, 0, 2));
    assert(graph_has_edge(graph, 0, 65537));
    assert(!graph_has_edge(graph, 1, 1));
    assert(graph_has_edge(graph, 2, 256));
    assert(!graph_has_edge(graph, 3, 256));
    if (mapped) {
        FILE *copy = tmpfile();
        assert(copy && graph_write(graph, copy));
        rewind(copy);
        graph_t *heap = graph_read(copy);
        assert(heap && graph_has_edge(heap, 0, 65537) && graph_has_edge(heap, 2, 256));
        graph_destroy(heap);
        fclose(copy);
    }
    graph_destroy(graph);
}

static void check_trie(FILE *file, bool mapped) {
    assert(file);
    trie_t *trie = trie_read_mapped(file);
    assert(trie && (trie->mapping.data != NULL) == mapped);
    assert(fgetc(file) == 42);
    fclose(file);
    uint32_t value;
    assert(trie_get_data(trie, "123", &value) && value == 65537);
    assert(!trie_get_data(trie, "12346", &value));
    token_array *tokens = token_array_new();
    token_array_push(tokens, (token_t){0, 5, NUMERIC});
    phrase_array *phrases = trie_search_tokens(trie, "12345", tokens);
    assert(phrases && phrases->n == 1 && phrases->a[0].data == 256);
    phrase_array_destroy(phrases);
    token_array_destroy(tokens);
    if (mapped) {
        FILE *copy = tmpfile();
        assert(copy && trie_write(trie, copy) && fputc(42, copy) == 42);
        rewind(copy);
        trie_t *heap = trie_read(copy);
        assert(heap && trie_get_data(heap, "12345", &value) && value == 256);
        assert(fgetc(copy) == 42);
        trie_destroy(heap);
        fclose(copy);
    }
    trie_destroy(trie);
}

static bool features(void *state, void *trans, tokenized_string_t *tokens, uint32_t t) {
    cstring_array_add_string(state, "word");
    cstring_array_add_string(trans, "pair");
    return true;
}

static void check_crf(FILE *f, bool mapped) {
    crf_t *crf = crf_read(f);
    assert(crf && fgetc(f) == EOF);
    fclose(f);
    assert(!!crf->state_features->mapping.data == mapped);
    assert(!!crf->state_trans_features->mapping.data == mapped);
    assert(!!crf->weights->mapped_weights.data == mapped && crf->weights->ids8);
    assert(!!crf->state_trans_weights->mapped_weights.data == mapped && crf->state_trans_weights->ids16);
    cstring_array *state = cstring_array_new(), *trans = cstring_array_new();
    tokenized_string_t input = {.tokens = token_array_new()};
    token_array_push(input.tokens, (token_t){0, 1, WORD});
    assert(crf_tagger_score(crf, state, trans, state, trans, features, &input, false));
    assert(state_score(crf->context, 0)[16] == 0x1.0000000000001p-1);
    assert(state_trans_score_all(crf->context, 0)[288] == -1.25);
    token_array_destroy(input.tokens);
    cstring_array_destroy(state);
    cstring_array_destroy(trans);
    if (mapped) {
        FILE *copy = tmpfile();
        assert(copy && crf_write(crf, copy));
        long len = ftell(copy);
        rewind(copy);
        char *data = malloc(len);
        assert(data && fread(data, 1, len, copy) == (size_t)len);
        fclose(copy);
        check_crf(fmemopen(data, len, "r"), false);
        free(data);
    }
    crf_destroy(crf);
}

static void test_class_ids(uint32_t columns, uint32_t id) {
    FILE *f = tmpfile();
    assert(f && file_write_uint32(f, 1) && file_write_uint32(f, columns));
    assert(file_write_uint64(f, 2) && file_write_uint32(f, 0) && file_write_uint32(f, 1));
    assert(file_write_uint64(f, 1) && file_write_uint32(f, id) && file_write_uint64(f, 1));
    long offset = ftell(f);
    rewind(f);
    assert(!sparse_matrix_read_crf(f, columns));
    assert(!fseek(f, offset, SEEK_SET) && file_write_double(f, 2.5));
    rewind(f);
    sparse_matrix_t *sp = sparse_matrix_read_crf(f, columns);
    if (id >= columns) {
        assert(!sp);
    } else {
        assert(sp && sparse_matrix_class(sp, 0) == id);
        assert(!!sp->ids8 == (columns <= 256));
        assert(!!sp->ids16 == (columns > 256 && columns <= 65536));
        assert(!!sp->indices == (columns > 65536));
        sparse_matrix_destroy(sp);
    }
    fclose(f);
}

static void test_crf(void) {
    test_class_ids(256, 255);
    test_class_ids(256, 256);
    test_class_ids(65536, 65535);
    test_class_ids(65536, 65536);
    test_class_ids(65537, 65536);

    crf_t *crf = calloc(1, sizeof(*crf));
    crf->num_classes = 17;
    crf->classes = cstring_array_new();
    for (char c = 'a'; c <= 'q'; c++) cstring_array_add_string(crf->classes, (char[]){c, 0});
    crf->state_features = trie_new();
    crf->state_trans_features = trie_new();
    assert(trie_add(crf->state_features, "word", 0));
    assert(trie_add(crf->state_trans_features, "pair", 0));
    crf->weights = sparse_matrix_new();
    crf->state_trans_weights = sparse_matrix_new();
    sparse_matrix_append(crf->weights, 16, 0x1.0000000000001p-1);
    sparse_matrix_finalize_row(crf->weights);
    sparse_matrix_append(crf->state_trans_weights, 288, -1.25);
    sparse_matrix_finalize_row(crf->state_trans_weights);
    crf->trans_weights = double_matrix_new_zeros(17, 17);
    FILE *f = tmpfile();
    assert(f && crf_write(crf, f));
    crf_destroy(crf);
    rewind(f);
    check_crf(f, true);
}

int main(void) {
    test_crf();
    FILE *codes = tmpfile();
    trie_t *trie = trie_new();
    assert(codes && trie && trie_add(trie, "123", 65537) && trie_add(trie, "12345", 256));
    assert(trie_write(trie, codes) && fputc(42, codes) == 42);
    trie_destroy(trie);
    long len = ftell(codes);
    rewind(codes);
    char *data = malloc(len);
    assert(data && fread(data, 1, len, codes) == (size_t)len);
    rewind(codes);
    assert(ftruncate(fileno(codes), len - 2) == 0);
    assert(!trie_read_mapped(codes));
    rewind(codes);
    assert(fwrite(data, 1, len, codes) == (size_t)len);
    rewind(codes);
    check_trie(codes, true);
    check_trie(fmemopen(data, len, "r"), false);
    free(data);

    FILE *file = tmpfile();
    assert(file);
    assert(file_write_uint32(file, 3) && file_write_uint32(file, 65538));
    assert(file_write_uint8(file, 0) && file_write_uint64(file, 4));
    assert(file_write_uint32(file, 0) && file_write_uint32(file, 2));
    assert(file_write_uint32(file, 2) && file_write_uint32(file, 3));
    assert(file_write_uint64(file, 3));
    assert(file_write_uint32(file, 1) && file_write_uint32(file, 65537));
    assert(!fseek(file, 0, SEEK_SET));
    assert(!graph_read_postcodes(file));
    assert(!fseek(file, 0, SEEK_END));
    assert(file_write_uint32(file, 256));
    rewind(file);
    char bytes[128];
    size_t n = fread(bytes, 1, sizeof(bytes), file);
    rewind(file);
    check(file, true);
    check(fmemopen(bytes, n, "r"), false);
}
