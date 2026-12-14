#include <assert.h>
#include <unistd.h>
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
    trie_t *trie = trie_read_postcodes(file);
    assert(trie && (trie->mapping != NULL) == mapped);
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

int main(void) {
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
    assert(!trie_read_postcodes(codes));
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
