// Stand-in for SDL2_mixer. See ../fake_sdl.c for the exact mixing arithmetic.
#ifndef FAKE_SDL_MIXER_H
#define FAKE_SDL_MIXER_H
#include "SDL.h"
#define MIX_MAX_VOLUME 128
#define MIX_CHANNEL_POST (-2)
typedef struct { int allocated; Uint8 *abuf; Uint32 alen; Uint8 volume; } Mix_Chunk;
typedef void (*Mix_EffectFunc_t)(int chan, void *stream, int len, void *udata);
typedef void (*Mix_EffectDone_t)(int chan, void *udata);
int Mix_OpenAudioDevice(int freq, Uint16 fmt, int ch, int chunk, const char *dev, int allow);
void Mix_CloseAudio(void);
int Mix_QuerySpec(int *freq, Uint16 *fmt, int *ch);
#define Mix_GetError() "fake SDL_mixer"
int Mix_AllocateChannels(int n);
int Mix_PlayChannel(int ch, Mix_Chunk *chunk, int loops);
int Mix_HaltChannel(int ch);
int Mix_Playing(int ch);
int Mix_SetPanning(int ch, Uint8 left, Uint8 right);
int Mix_RegisterEffect(int ch, Mix_EffectFunc_t f, Mix_EffectDone_t d, void *arg);
void Mix_HookMusic(void (*f)(void *, Uint8 *, int), void *arg);
#endif
