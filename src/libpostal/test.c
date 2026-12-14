#include <assert.h>
#include "graph.h"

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

int main(void) {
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
