#ifndef HEADLESS_H
#define HEADLESS_H
#include <stdint.h>
#include <stdio.h>
#include <stddef.h>
#define SAMPLE_RATE 44100
#define SAMPLES_PER_TIC 1260            // 44100 / 35, exactly
// FNV-1a, 64 bit
#define FNV_INIT 0xcbf29ce484222325ULL
uint64_t fnv(uint64_t h, const void *p, size_t n);
// Mix `n` stereo s16 frames (n <= SAMPLE_RATE) and advance the sound clock.
void mix_audio(int16_t *out, int n);
extern char home_dir[];                 // private temp dir of this process
extern FILE *out;
extern int now_tic;                     // the virtual 35 Hz clock
int generate(int argc, char **argv);
#endif
