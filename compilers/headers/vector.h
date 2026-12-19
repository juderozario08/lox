#include <stdbool.h>
#include <stddef.h>

typedef void (*ElementFreeFn)(void *);

typedef struct {
    void *data;
    size_t length;
    size_t capacity;
    size_t elementSize;
    ElementFreeFn elementFreeFn;
} Vector;

void VecInit(size_t elementSize, ElementFreeFn elementFreeFn, Vector *out);
void VecInitWithCapacity(size_t elementSize, ElementFreeFn elementFreeFn, size_t capacity, Vector *out);
bool VecClear(Vector *vec);
bool VecDestroy(Vector *vec);
void *VecGet(size_t index, Vector *vec);
bool VecRemove(size_t index, Vector *vec);
bool VecPop(Vector *vec, void *out);
bool VecShrink(Vector *vec);
bool VecGrow(Vector *vec);
bool VecReserve(size_t newCapacity, Vector *vec);
