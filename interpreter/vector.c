#include "headers/vector.h"
#include "headers/debug.h"
#include <assert.h>
#include <stdlib.h>

void VecInit(size_t elementSize, ElementFreeFn elementFreeFn, Vector *out) {
    if (out == NULL || elementSize == 0) {
        return;
    }

    void *data = calloc(1, elementSize);
    if (data == NULL) {
        DEBUG_PRINT("Could not allocate new array\n");
        return;
    }
    *out =
        (Vector){.data = data, .length = 0, .capacity = 1, .elementSize = elementSize, .elementFreeFn = elementFreeFn};
}

void VecInitWithCapacity(size_t elementSize, ElementFreeFn elementFreeFn, size_t capacity, Vector *out) {
    if (out == NULL || elementSize == 0 || capacity == 0) {
        return;
    }

    void *data = calloc(capacity, elementSize);
    if (data == NULL) {
        DEBUG_PRINT("Could not allocate new array\n");
        return;
    }
    *out =
        (Vector){.data = data, .length = 0, .capacity = 1, .elementSize = elementSize, .elementFreeFn = elementFreeFn};
}

bool VecClear(Vector *vec) {
    if (vec == NULL) {
        return false;
    }
    if (vec->elementFreeFn != NULL) {
        for (size_t i = 0; i < vec->length; i++) {
            vec->elementFreeFn(VecGet(i, vec));
        }
    }
    vec->length = 0;
    return true;
}

bool VecDestroy(Vector *vec) {
    if (!VecClear(vec)) {
        return false;
    }
    free(vec->data);
    *vec = (Vector){0};
    return true;
}

void *VecGet(size_t index, Vector *vec) {
    assert(vec != NULL && index < vec->length);
    return ((char *)vec->data) + (index * vec->elementSize);
}
