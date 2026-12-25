#ifndef ANALYZER_H
#define ANALYZER_H

#include <stdint.h>
#include <stddef.h>

typedef struct {
    uint8_t byte_class; // 0 = null, 1 = ASCII text, 2 = binary/high
    float entropy;      // 0.0 (flat) to 8.0 (completely random)
} BlockInfo;

int analyze_file(const char* path, BlockInfo* out_blocks, size_t out_len);

#endif