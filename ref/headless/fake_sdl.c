// Fake SDL2 / SDL2_mixer. This file DEFINES the audio output format that the
// port must match, so its arithmetic is part of the specification:
//
//  * output: 44100 Hz, stereo, signed 16 bit;
//  * SDL_BuildAudioCVT always declines, so sound effects are converted by
//    Chocolate Doom's own code (the `else` branch of ExpandSoundData_SDL in
//    i_sdlsound.c: nearest sample, then its low-pass filter, in float32);
//  * channels are mixed in channel order 0..n-1 into silence; panning is
//    trunc((float)s * (left/255.0f)), as SDL_mixer does; each addition is
//    clamped to [-32768, 32767];
//  * then the "post" effect runs: the OPL emulator's music is added, clamped;
//  * volume and panning changes take effect at the next mix_audio() call.
#include <string.h>
#include "SDL.h"
#include "SDL_mixer.h"
#include "headless.h"

#define MAXCH 64
static struct { const Uint8 *p; Uint32 left; int playing; int l, r; } chans[MAXCH];
static int nchans, opened;
static Mix_EffectFunc_t post; static void *post_arg;

uint64_t fnv(uint64_t h, const void *p, size_t n)
{
    const uint8_t *b = p;
    while (n--) { h ^= *b++; h *= 0x100000001b3ULL; }
    return h;
}

char *SDL_GetPrefPath(const char *o, const char *a) { return strdup(home_dir); }
int SDL_Init(Uint32 f) { return 0; }
void SDL_Quit(void) {}
void SDL_QuitSubSystem(Uint32 f) {}
int SDL_ShowSimpleMessageBox(Uint32 f, const char *t, const char *m, void *w) { return 0; }
SDL_mutex *SDL_CreateMutex(void) { return calloc(1, sizeof(SDL_mutex)); }
SDL_cond *SDL_CreateCond(void) { return calloc(1, sizeof(SDL_cond)); }

// Only OPL_Delay() waits (twice, 1 ms each, while detecting the chip). Time
// passes only when samples are generated: make 64 and throw them away.
int SDL_CondWait(SDL_cond *c, SDL_mutex *m)
{
    int16_t junk[64 * 2];
    mix_audio(junk, 64);
    return 0;
}

int SDL_BuildAudioCVT(SDL_AudioCVT *c, Uint16 sf, Uint8 sc, int sr, Uint16 df, Uint8 dc, int dr) { return 0; }
int SDL_ConvertAudio(SDL_AudioCVT *c) { return -1; }

void SDL_MixAudioFormat(Uint8 *dst, const Uint8 *src, SDL_AudioFormat f, Uint32 len, int volume)
{
    Sint16 *d = (Sint16 *) dst; const Sint16 *s = (const Sint16 *) src;
    for (len /= 2; len--; ++d, ++s)
    {
        int v = *d + (*s * volume) / SDL_MIX_MAXVOLUME;
        *d = v > 32767 ? 32767 : v < -32768 ? -32768 : v;
    }
}

int Mix_OpenAudioDevice(int freq, Uint16 fmt, int ch, int chunk, const char *dev, int allow) { opened = 1; return 0; }
void Mix_CloseAudio(void) { opened = 0; post = NULL; }
int Mix_QuerySpec(int *freq, Uint16 *fmt, int *ch)
{
    *freq = SAMPLE_RATE; *fmt = AUDIO_S16SYS; *ch = 2;
    return opened;
}
int Mix_AllocateChannels(int n) { return nchans = n < MAXCH ? n : MAXCH; }
int Mix_PlayChannel(int ch, Mix_Chunk *c, int loops)
{
    chans[ch].p = c->abuf; chans[ch].left = c->alen & ~3u;
    chans[ch].playing = chans[ch].left > 0; chans[ch].l = chans[ch].r = 255;
    return ch;
}
int Mix_HaltChannel(int ch) { chans[ch].playing = 0; return 0; }
int Mix_Playing(int ch) { return chans[ch].playing; }
int Mix_SetPanning(int ch, Uint8 l, Uint8 r) { chans[ch].l = l; chans[ch].r = r; return 1; }
int Mix_RegisterEffect(int ch, Mix_EffectFunc_t f, Mix_EffectDone_t d, void *arg) { post = f; post_arg = arg; return 1; }
void Mix_HookMusic(void (*f)(void *, Uint8 *, int), void *arg) {}

void mix_audio(int16_t *buf, int n)
{
    int c, i;
    memset(buf, 0, n * 4);
    for (c = 0; c < nchans; ++c)
    {
        static int16_t tmp[SAMPLE_RATE * 2];
        const int16_t *s = (const int16_t *) chans[c].p;
        Uint32 bytes = n * 4;
        float l = chans[c].l / 255.0f, r = chans[c].r / 255.0f;

        if (!chans[c].playing) continue;
        if (bytes > chans[c].left) bytes = chans[c].left;
        for (i = 0; i < bytes / 4; ++i)
        {
            tmp[i * 2] = (Sint16) ((float) s[i * 2] * l);
            tmp[i * 2 + 1] = (Sint16) ((float) s[i * 2 + 1] * r);
        }
        SDL_MixAudioFormat((Uint8 *) buf, (Uint8 *) tmp, AUDIO_S16SYS, bytes, SDL_MIX_MAXVOLUME);
        chans[c].p += bytes; chans[c].left -= bytes;
        if (chans[c].left == 0) chans[c].playing = 0;
    }
    if (post) post(MIX_CHANNEL_POST, buf, n * 4, post_arg);
}
