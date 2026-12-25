#include "analyzer.h"
#include <stdio.h>
#include <math.h>

int analyze_file(const char* path, BlockInfo* out_blocks, size_t out_len) {
    FILE* f = fopen(path, "rb");
    if (!f) return -1;

    fseek(f, 0, SEEK_END);
    long file_size = ftell(f);
    fseek(f, 0, SEEK_SET);
    
    if (file_size <= 0 || out_len == 0) {
        fclose(f);
        return -1;
    }
    
    size_t chunk_size = (size_t)file_size / out_len;
    if (chunk_size == 0) chunk_size = 1;
    
    for (size_t i = 0; i < out_len; i++) {
        size_t counts[256] = {0};
        size_t total_read = 0;
        size_t null_count = 0;
        size_t ascii_count = 0;

        for (size_t j = 0; j < chunk_size; j++) {
            int c = fgetc(f);
            if (c == EOF) break;

            uint8_t byte = (uint8_t)c;
            counts[byte]++;
            total_read++;

            if (byte == 0) {
                null_count++;
            } else if (byte >= 32 && byte <= 126) {
                ascii_count++;
            }
        }

        if (total_read == 0) {
            out_blocks[i].byte_class = 0;
            out_blocks[i].entropy = 0.0f;
            continue;
        }

        // Determine dominant byte type
        if (null_count > total_read / 2) {
            out_blocks[i].byte_class = 0; // mostly null
        } else if (ascii_count > total_read / 2) {
            out_blocks[i].byte_class = 1; // mostly printable text
        } else {
            out_blocks[i].byte_class = 2; // mostly binary/high bytes
        }

        // Calculate Shannon entropy (0.0 to 8.0)
        float entropy = 0.0f;
        for (int b = 0; b < 256; b++) {
            if (counts[b] > 0) {
                float p = (float)counts[b] / (float)total_read;
                entropy -= p * log2f(p);
            }
        }
        out_blocks[i].entropy = entropy;
    }

    fclose(f);
    return 0;
}