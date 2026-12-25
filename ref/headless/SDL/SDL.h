// A tiny stand-in for SDL2: just enough for Chocolate Doom's game, sound and
// OPL code to compile UNMODIFIED and run without a window, a sound card,
// threads or a real clock. Implemented in ../fake_sdl.c.
#ifndef FAKE_SDL_H
#define FAKE_SDL_H
#include <stdint.h>
#include <stddef.h>
#include <stdlib.h>
#include <string.h>
#include <stdio.h>
typedef uint8_t Uint8;   typedef int8_t Sint8;
typedef uint16_t Uint16; typedef int16_t Sint16;
typedef uint32_t Uint32; typedef int32_t Sint32;
typedef uint64_t Uint64;

#define SDL_LIL_ENDIAN 1234
#define SDL_BIG_ENDIAN 4321
#define SDL_BYTEORDER SDL_LIL_ENDIAN
#define SDL_SwapLE16(x) ((Uint16)(x))
#define SDL_SwapLE32(x) ((Uint32)(x))
#define SDL_SwapBE16(x) __builtin_bswap16((Uint16)(x))
#define SDL_SwapBE32(x) __builtin_bswap32((Uint32)(x))
#define SDL_qsort qsort
#define SDL_free free
char *SDL_GetPrefPath(const char *org, const char *app);

#define SDL_INIT_AUDIO 0x10u
#define SDL_MESSAGEBOX_ERROR 0x10u
int SDL_Init(Uint32 flags);
void SDL_Quit(void);
void SDL_QuitSubSystem(Uint32 flags);
int SDL_ShowSimpleMessageBox(Uint32 flags, const char *t, const char *m, void *w);

typedef struct { int unused; } SDL_mutex;
typedef struct { int unused; } SDL_cond;
SDL_mutex *SDL_CreateMutex(void);
SDL_cond *SDL_CreateCond(void);
#define SDL_LockMutex(m) ((void)(m))
#define SDL_UnlockMutex(m) ((void)(m))
#define SDL_DestroyMutex(m) free(m)
#define SDL_DestroyCond(c) free(c)
#define SDL_CondSignal(c) ((void)(c))
int SDL_CondWait(SDL_cond *c, SDL_mutex *m);

typedef Uint16 SDL_AudioFormat;
#define AUDIO_U8 0x0008
#define AUDIO_S16SYS 0x8010
#define SDL_AUDIO_ALLOW_FREQUENCY_CHANGE 1
#define SDL_MIX_MAXVOLUME 128
#define SDL_PauseAudio(x) ((void)(x))
typedef struct { Uint8 *buf; int len; int len_cvt; int len_mult; double len_ratio; } SDL_AudioCVT;
int SDL_BuildAudioCVT(SDL_AudioCVT *c, Uint16 sf, Uint8 sc, int sr, Uint16 df, Uint8 dc, int dr);
int SDL_ConvertAudio(SDL_AudioCVT *c);
void SDL_MixAudioFormat(Uint8 *dst, const Uint8 *src, SDL_AudioFormat f, Uint32 len, int volume);

typedef struct { int type; } SDL_Event;
#define SDL_CONTROLLER_BUTTON_MAX 21
#endif
