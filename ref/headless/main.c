// refdoom: Chocolate Doom 3.1.0 without a window, a sound card or a real clock.
//
//   refdoom MODE CASEFILE OUTFILE [-v]     run one case (see docs/FORMAT.md)
//   refdoom gen KIND SEED COUNT OUTDIR     write random cases (gen.c)
//
// The game's own code is linked unmodified; this file replaces i_video.c,
// i_input.c, i_joystick.c, i_timer.c, i_endoom.c and i_main.c.
#include <ctype.h>
#include <signal.h>
#include <string.h>
#include <unistd.h>
#include <dirent.h>
#include <sys/stat.h>

#include "config.h"
#include "SDL.h"
#include "doomstat.h"
#include "d_event.h"
#include "d_loop.h"
#include "d_items.h"
#include "d_main.h"
#include "g_game.h"
#include "i_input.h"
#include "i_joystick.h"
#include "i_sound.h"
#include "i_swap.h"
#include "i_system.h"
#include "i_video.h"
#include "m_argv.h"
#include "m_fixed.h"
#include "m_misc.h"
#include "m_random.h"
#include "memio.h"
#include "mus2mid.h"
#include "net_client.h"
#include "p_local.h"
#include "p_setup.h"
#include "r_data.h"
#include "r_local.h"
#include "s_sound.h"
#include "sounds.h"
#include "tables.h"
#include "v_video.h"
#include "w_wad.h"
#include "z_zone.h"
#include "../chocolate-doom/opl/opl3.h"
#include "headless.h"

void D_DoomMain(void);
extern int prndindex;
extern int numtextures;
extern boolean setsizeneeded;
extern int *texturewidthmask;

FILE *out;
char home_dir[256];
int now_tic;

static enum { M_SIM, M_VIDEO, M_AUDIO, M_FULL, M_WAD, M_GFX, M_MAP, M_SND, M_TABLES, M_VIEW, M_MATH, M_MUS, M_OPL } mode;
static const char *mode_names[] = { "sim", "video", "audio", "full", "wad", "gfx", "map", "snd", "tables", "view", "math", "mus", "opl", NULL };
static int verbose, finished, tics = 350;
static char wad_path[512];

// ---- case file -------------------------------------------------------------

#define MAXLINES 20000
static char *text[MAXLINES]; static int ntext;
typedef struct { int tic; event_t ev; } input_t;
static input_t inputs[MAXLINES]; static int ninputs, input_pos, polls;
static struct { int tic, secret; } exits[64]; static int nexits;

static void die(const char *m) { fprintf(stderr, "refdoom: %s\n", m); _exit(2); }

static void read_case(const char *path)
{
    FILE *f = fopen(path, "r"); char *l = NULL; size_t n = 0; ssize_t r;
    if (!f) die("cannot read case");
    while ((r = getline(&l, &n, f)) >= 0)
    {
        while (r && isspace((unsigned char) l[r - 1])) l[--r] = 0;
        if (!r || l[0] == '#') continue;
        if (ntext == MAXLINES) die("case too long");
        text[ntext++] = strdup(l);
    }
    fclose(f);
}

static int hexbytes(const char *s, byte **buf)
{
    int n = strlen(s) / 2, i; unsigned v;
    *buf = malloc(n + 1);
    for (i = 0; i < n; ++i) { sscanf(s + i * 2, "%2x", &v); (*buf)[i] = v; }
    return n;
}

static struct { int tic, a, b, c; char what; } acts[2000]; static int nacts;

// ---- state and frame hashes --------------------------------------------------

static uint64_t state_hash;
static void put(const char *fmt, ...) __attribute__((format(printf, 1, 2)));
static void put(const char *fmt, ...)
{
    char b[1024]; va_list a; int n;
    va_start(a, fmt); n = vsnprintf(b, sizeof b, fmt, a); va_end(a);
    state_hash = fnv(state_hash, b, n);
    if (verbose) fwrite(b, 1, n, out);
}

// One line per object, hashed. docs/FORMAT.md lists the fields.
static void dump_state(void)
{
    thinker_t *t; int i, j;
    state_hash = FNV_INIT;
    put("G %d %d %d %d %d %d\n", gamestate, gameskill, gameepisode, gamemap, leveltime, paused);
    for (i = 0; i < MAXPLAYERS; ++i)
    {
        player_t *p = &players[i];
        if (!playeringame[i]) continue;
        put("P %d %d %d %d %d %d %d %d", i, p->playerstate, p->health, p->armorpoints, p->armortype, p->readyweapon, p->pendingweapon, p->refire);
        for (j = 0; j < NUMAMMO; ++j) put(" %d", p->ammo[j]);
        for (j = 0; j < NUMPOWERS; ++j) put(" %d", p->powers[j]);
        for (j = 0; j < NUMCARDS; ++j) put(" %d", p->cards[j] != 0);
        put(" %d %d %d %d %d %d %d %d", p->killcount, p->itemcount, p->secretcount, p->damagecount, p->bonuscount, p->extralight, p->fixedcolormap, p->cheats);
        put(" %d %d %d", p->viewz, p->viewheight, p->bob);
        for (j = 0; j < NUMPSPRITES; ++j)
            put(" %d %d %d %d", p->psprites[j].state ? (int) (p->psprites[j].state - states) : -1, p->psprites[j].tics, p->psprites[j].sx, p->psprites[j].sy);
        put("\n");
    }
    if (gamestate != GS_LEVEL) return;
    for (t = thinkercap.next; t && t != &thinkercap; t = t->next)
    {
        mobj_t *m = (mobj_t *) t;
        if (t->function.acp1 != (actionf_p1) P_MobjThinker) { put("T\n"); continue; }
        put("M %d %d %d %d %u %d %d %d %d %d %d %d %d %d %d %d %d\n", m->type, m->x, m->y, m->z, m->angle, m->momx, m->momy, m->momz,
            m->floorz, m->ceilingz, m->flags, m->health, (int) (m->state - states), m->tics, m->movedir, m->movecount, m->reactiontime);
    }
    for (i = 0; i < numsectors; ++i)
        put("S %d %d %d %d %d %d\n", sectors[i].floorheight, sectors[i].ceilingheight, sectors[i].floorpic, sectors[i].ceilingpic, sectors[i].lightlevel, sectors[i].special);
    for (i = 0; i < numsides; ++i)
        put("D %d %d %d %d %d\n", sides[i].textureoffset, sides[i].rowoffset, sides[i].toptexture, sides[i].bottomtexture, sides[i].midtexture);
    for (i = 0; i < numlines; ++i)
        put("L %d %d\n", lines[i].flags, lines[i].special);
}

// ---- end of run --------------------------------------------------------------

static void cleanup_dir(const char *d)
{
    DIR *dir = opendir(d); struct dirent *e; char p[1024];
    if (!dir) return;
    while ((e = readdir(dir)))
    {
        if (!strcmp(e->d_name, ".") || !strcmp(e->d_name, "..")) continue;
        snprintf(p, sizeof p, "%s/%s", d, e->d_name);
        if (unlink(p)) cleanup_dir(p);
    }
    closedir(dir); rmdir(d);
}

static void finish(const char *how)
{
    fprintf(out, "END %s\n", how);
    fclose(out); finished = 1; cleanup_dir(home_dir);
    _exit(0);
}

// The game left by itself: I_Quit() exits 0, I_Error() exits -1.
static void on_game_exit(int status, void *arg)
{
    if (!finished) finish(status == 0 ? "quit" : "error");
}

static void on_crash(int sig)
{
    static const char m[] = "refdoom: CRASH in the reference (a bad case, please report)\n";
    if (write(2, m, sizeof m - 1)) {}
    cleanup_dir(home_dir);
    _exit(70);
}

// ---- platform layer ------------------------------------------------------------

static pixel_t framebuffer[SCREENWIDTH * SCREENHEIGHT];
static byte palette[768];
pixel_t *I_VideoBuffer; boolean screenvisible = true, screensaver_mode = false;
int usegamma, usemouse = 1, screen_width, screen_height, fullscreen, aspect_ratio_correct, integer_scaling, vga_porch_flash, force_software_renderer, png_screenshots;
int vanilla_keyboard_mapping = 1, use_analog, joystick_turn_sensitivity, joystick_move_sensitivity, joystick_look_sensitivity;
char *video_driver = "", *window_position = "";
float mouse_acceleration = 1; int mouse_threshold;
unsigned int joywait;

int I_GetTime(void) { return now_tic; }
int I_GetTimeMS(void) { return (int) ((int64_t) now_tic * 1000 / TICRATE); }
void I_Sleep(int ms) {}
void I_WaitVBL(int count) {}
void I_InitTimer(void) {}
void I_Endoom(byte *d) {}
void I_InitJoystick(void) {} void I_ShutdownJoystick(void) {} void I_UpdateJoystick(void) {} void I_BindJoystickVariables(void) {}
void I_BindInputVariables(void) {} void I_StartTextInput(int a, int b, int c, int d) {} void I_StopTextInput(void) {}
void I_BindVideoVariables(void) {} void I_GraphicsCheckCommandLine(void) {} void I_ShutdownGraphics(void) {}
void I_UpdateNoBlit(void) {} void I_BeginRead(void) {} void I_SetWindowTitle(const char *t) {} void I_CheckIsScreensaver(void) {}
void I_SetGrabMouseCallback(grabmouse_callback_t f) {} void I_DisplayFPSDots(boolean b) {} void I_InitWindowTitle(void) {}
void I_RegisterWindowIcon(const unsigned int *i, int w, int h) {} void I_InitWindowIcon(void) {} void I_EnableLoadingDisk(int x, int y) {}
void I_ReadScreen(pixel_t *s) { memcpy(s, I_VideoBuffer, SCREENWIDTH * SCREENHEIGHT); }
void NET_WaitForLaunch(void) {}
void NET_DedicatedServer(void) {}
char *music_pack_path = "", *timidity_cfg_path = "";

// Not used by the reference: other music back ends.
static boolean no_init(void) { return false; }
static boolean no_init_sfx(GameMission_t m) { return false; }
const music_module_t music_sdl_module = { NULL, 0, no_init };
const music_module_t music_pack_module = { NULL, 0, no_init };
const sound_module_t sound_pcsound_module = { NULL, 0, no_init_sfx };
void I_InitTimidityConfig(void) {}

// Chocolate Doom converts songs through the fixed name /tmp/doom.mid; linked
// with --wrap so that runs at the same time do not disturb each other.
char *__wrap_M_TempFile(const char *s) { return M_StringJoin(home_dir, s, NULL); }

// Zone memory. In a few places the original reads bytes nobody wrote: gaps in
// composite textures, and up to 127 bytes past the end of short textures (or 3
// before their start). In C those are heap leftovers, different on every run.
// The specification makes them 0: every zone block is zero-filled, and has PAD
// zero bytes before and after it. The engine itself is not changed.
#define PAD 256
void *__real_Z_Malloc(int size, int tag, void *user);
void __real_Z_Free(void *p);
void __real_Z_ChangeTag2(void *p, int tag, const char *file, int line);
void __real_Z_ChangeUser(void *p, void **user);
void *__wrap_Z_Malloc(int size, int tag, void *user)
{
    byte *p = __real_Z_Malloc(size + 2 * PAD, tag, user);
    memset(p, 0, size + 2 * PAD);
    p += PAD;
    if (user) *(void **) user = p;
    return p;
}
void __wrap_Z_Free(void *p) { __real_Z_Free((byte *) p - PAD); }
void __wrap_Z_ChangeTag2(void *p, int tag, const char *f, int l) { __real_Z_ChangeTag2((byte *) p - PAD, tag, f, l); }
void __wrap_Z_ChangeUser(void *p, void **user) { __real_Z_ChangeUser((byte *) p - PAD, user); *user = p; }

void I_SetPalette(byte *p)
{
    int i;
    for (i = 0; i < 768; ++i) palette[i] = gammatable[usegamma][p[i]] & ~3;
}

int I_GetPaletteIndex(int r, int g, int b)
{
    int best = 0, bd = 1 << 30, i;
    for (i = 0; i < 256; ++i)
    {
        int x = r - palette[i * 3], y = g - palette[i * 3 + 1], z = b - palette[i * 3 + 2], d = x * x + y * y + z * z;
        if (d < bd) { best = i; bd = d; }
        if (d == 0) break;
    }
    return best;
}

static void run_probe(void);

// Called once, when the game is fully set up and about to enter its loop.
void I_InitGraphics(void)
{
    I_VideoBuffer = framebuffer;
    I_SetPalette(W_CacheLumpName("PLAYPAL", PU_CACHE));
    V_RestoreBuffer();
    singletics = true;                  // one game tic per displayed frame
    if (mode >= M_WAD) { run_probe(); finish("ok"); }
}

// Test directives that reach what a random player seldom does, through the
// game's own functions. `act TIC LINE SPECIAL HOW` works on the LINEth line that
// has a sector tag; `spawn TIC TYPE DISTANCE` puts a thing before the player;
// `kill TIC` deals 10000 damage to everything shootable but the player.
static void do_act(int a, int b, int c, char what)
{
    mobj_t *mo = players[consoleplayer].mo; int i, n = 0;
    if (gamestate != GS_LEVEL || !mo) return;
    if (what == 's')
    {
        int an = mo->angle >> ANGLETOFINESHIFT;
        mobj_t *t = P_SpawnMobj(mo->x + FixedMul(c * FRACUNIT, finecosine[an]), mo->y + FixedMul(c * FRACUNIT, finesine[an]), ONFLOORZ, a % NUMMOBJTYPES);
        t->angle = mo->angle + ANG180;
        return;
    }
    if (what == 'k')
    {
        thinker_t *t, *next;
        for (t = thinkercap.next; t != &thinkercap; t = next)
        {
            next = t->next;
            if (t->function.acp1 == (actionf_p1) P_MobjThinker && (((mobj_t *) t)->flags & MF_SHOOTABLE) && !((mobj_t *) t)->player)
                P_DamageMobj((mobj_t *) t, NULL, mo, 10000);
        }
        return;
    }
    if (c == 3) { mo->subsector->sector->special = b % 18; return; }
    for (i = 0; i < numlines; ++i) n += lines[i].tag != 0;
    if (!n) return;
    a %= n;
    for (i = 0; lines[i].tag == 0 || a-- > 0; ++i) {}
    lines[i].special = b;
    if (c == 0) P_UseSpecialLine(mo, &lines[i], 0);
    else if (c == 1) P_CrossSpecialLine(i, 0, mo);
    else P_ShootSpecialLine(mo, &lines[i]);
}

// Start of every displayed frame that is not part of a screen melt: the state
// is the result of the previous game tic.
void I_StartFrame(void)
{
    static int n; int i;
    if (mode == M_SIM && n > 0)
    {
        dump_state();
        fprintf(out, "T %d %d %016llx\n", n, prndindex, (unsigned long long) state_hash);
    }
    if (mode == M_SIM && n == tics) finish("ok");
    ++n;
    for (i = 0; i < nexits; ++i)
        if (exits[i].tic == n && gamestate == GS_LEVEL) { if (exits[i].secret) G_SecretExitLevel(); else G_ExitLevel(); }
    for (i = 0; i < nacts; ++i)
        if (acts[i].tic == n) do_act(acts[i].a, acts[i].b, acts[i].c, acts[i].what);
}

// Input is polled once per game tic.
void I_StartTic(void)
{
    ++polls;
    while (input_pos < ninputs && inputs[input_pos].tic <= polls) D_PostEvent(&inputs[input_pos++].ev);
}

// End of every displayed frame, screen melts included.
void I_FinishUpdate(void)
{
    static int n; int16_t pcm[SAMPLES_PER_TIC * 2];
    ++n;
    mix_audio(pcm, SAMPLES_PER_TIC);
    ++now_tic;
    if (mode == M_VIDEO || mode == M_FULL)
    {
        uint64_t h = fnv(fnv(FNV_INIT, I_VideoBuffer, SCREENWIDTH * SCREENHEIGHT), palette, 768);
        fprintf(out, "F %d %016llx\n", n, (unsigned long long) h);
        if (verbose)
        {
            char p[600]; FILE *f; int i;
            snprintf(p, sizeof p, "%s.%05d.ppm", getenv("REFDOOM_DUMP") ? getenv("REFDOOM_DUMP") : "frame", n);
            if ((f = fopen(p, "wb")))
            {
                fprintf(f, "P6 320 200 255\n");
                for (i = 0; i < 64000; ++i) fwrite(palette + 3 * I_VideoBuffer[i], 1, 3, f);
                fclose(f);
            }
        }
    }
    if (mode == M_AUDIO || mode == M_FULL)
    {
        fprintf(out, "A %d %016llx\n", n, (unsigned long long) fnv(FNV_INIT, pcm, sizeof pcm));
        if (verbose)
        {
            static FILE *f; char p[600];
            snprintf(p, sizeof p, "%s.s16", getenv("REFDOOM_DUMP") ? getenv("REFDOOM_DUMP") : "audio");
            if (f || (f = fopen(p, "wb"))) fwrite(pcm, 1, sizeof pcm, f), fflush(f);
        }
    }
    if (mode != M_SIM && n == tics) finish("ok");
}

// ---- component probes ------------------------------------------------------------

#define H(p, n) ((unsigned long long) fnv(FNV_INIT, (p), (n)))

static void probe_gfx(const char *l)
{
    char name[32]; int x, y, f, n, w;
    if (sscanf(l, "patch %8s %d %d %d", name, &x, &y, &f) == 4)
    {
        patch_t *p = W_CacheLumpName(name, PU_CACHE);
        int px = x - SHORT(p->leftoffset), py = y - SHORT(p->topoffset);
        memset(framebuffer, 0, sizeof framebuffer);
        // Off-screen patches are fatal in the original: report, do not draw.
        if (px < 0 || py < 0 || px + SHORT(p->width) > SCREENWIDTH || py + SHORT(p->height) > SCREENHEIGHT)
            { fprintf(out, "patch %s offscreen %d %d\n", name, SHORT(p->width), SHORT(p->height)); return; }
        if (f) V_DrawPatchFlipped(x, y, p); else V_DrawPatch(x, y, p);
        fprintf(out, "patch %s %016llx\n", name, H(framebuffer, sizeof framebuffer));
    }
    else if (sscanf(l, "texture %d", &n) == 1)
    {
        uint64_t h = FNV_INIT; n %= numtextures;
        w = texturewidthmask[n] + 1;
        for (x = 0; x < w; ++x) h = fnv(h, R_GetColumn(n, x), textureheight[n] >> FRACBITS);
        fprintf(out, "texture %d %d %d %016llx\n", n, w, textureheight[n] >> FRACBITS, (unsigned long long) h);
    }
    else if (sscanf(l, "sprite %d", &n) == 1)
    {
        n %= numspritelumps;
        fprintf(out, "sprite %d %d %d %d\n", n, spritewidth[n], spriteoffset[n], spritetopoffset[n]);
    }
    else if (sscanf(l, "frames %d", &n) == 1)
    {
        n %= numsprites;
        fprintf(out, "frames %d %d", n, sprites[n].numframes);
        for (x = 0; x < sprites[n].numframes; ++x)
            for (y = 0; y < 8; ++y)
                if (sprites[n].spriteframes[x].rotate || y == 0) fprintf(out, " %d:%d", sprites[n].spriteframes[x].lump[y], sprites[n].spriteframes[x].flip[y]);
        fprintf(out, "\n");
    }
}

static void probe_map(const char *l)
{
    int e, m, s, i; thinker_t *t;
    if (sscanf(l, "map %d %d %d", &e, &m, &s) != 3) return;
    G_InitNew(s, e, m);
    fprintf(out, "map %d %d %d\n", e, m, s);
#define ARR(tag, count, ...) state_hash = FNV_INIT; for (i = 0; i < (count); ++i) put(__VA_ARGS__); \
    fprintf(out, tag " %d %016llx\n", (int) (count), (unsigned long long) state_hash)
    ARR("vertexes", numvertexes, "%d %d\n", vertexes[i].x, vertexes[i].y);
    ARR("sectors", numsectors, "%d %d %d %d %d %d %d %d %d %d %d %d %d %d\n", sectors[i].floorheight, sectors[i].ceilingheight, sectors[i].floorpic, sectors[i].ceilingpic,
        sectors[i].lightlevel, sectors[i].special, sectors[i].tag, sectors[i].linecount, sectors[i].blockbox[0], sectors[i].blockbox[1], sectors[i].blockbox[2], sectors[i].blockbox[3], sectors[i].soundorg.x, sectors[i].soundorg.y);
    ARR("sides", numsides, "%d %d %d %d %d %d\n", sides[i].textureoffset, sides[i].rowoffset, sides[i].toptexture, sides[i].bottomtexture, sides[i].midtexture, (int) (sides[i].sector - sectors));
    ARR("lines", numlines, "%d %d %d %d %d %d %d %d %d %d %d %d %d %d %d\n", (int) (lines[i].v1 - vertexes), (int) (lines[i].v2 - vertexes), lines[i].dx, lines[i].dy,
        lines[i].flags, lines[i].special, lines[i].tag, lines[i].sidenum[0], lines[i].sidenum[1], lines[i].bbox[0], lines[i].bbox[1], lines[i].bbox[2], lines[i].bbox[3], lines[i].slopetype,
        lines[i].backsector ? (int) (lines[i].backsector - sectors) : -1);
    ARR("segs", numsegs, "%d %d %d %u %d %d\n", (int) (segs[i].v1 - vertexes), (int) (segs[i].v2 - vertexes), segs[i].offset, segs[i].angle, (int) (segs[i].sidedef - sides), (int) (segs[i].linedef - lines));
    ARR("subsectors", numsubsectors, "%d %d %d\n", (int) (subsectors[i].sector - sectors), subsectors[i].numlines, subsectors[i].firstline);
    ARR("nodes", numnodes, "%d %d %d %d %d %d %d %d %d %d %d %d %d %d\n", nodes[i].x, nodes[i].y, nodes[i].dx, nodes[i].dy, nodes[i].bbox[0][0], nodes[i].bbox[0][1], nodes[i].bbox[0][2], nodes[i].bbox[0][3],
        nodes[i].bbox[1][0], nodes[i].bbox[1][1], nodes[i].bbox[1][2], nodes[i].bbox[1][3], nodes[i].children[0], nodes[i].children[1]);
    ARR("blockmap", bmapwidth * bmapheight, "%d\n", blockmap[i]);
    state_hash = FNV_INIT; i = 0;
    for (t = thinkercap.next; t != &thinkercap; t = t->next)
        if (t->function.acp1 == (actionf_p1) P_MobjThinker)
        {
            mobj_t *o = (mobj_t *) t; ++i;
            put("%d %d %d %d %u %d %d %d %d\n", o->type, o->x, o->y, o->z, o->angle, o->flags, o->health, (int) (o->state - states), o->tics);
        }
    fprintf(out, "things %d %d %016llx\n", i, prndindex, (unsigned long long) state_hash);
}

static void probe_snd(const char *l)
{
    static int16_t pcm[SAMPLE_RATE * 2]; static void *song;
    char name[32]; int ch, vol, sep, pitch, n, i;
    if (sscanf(l, "play %d %d %d %d %8s", &ch, &vol, &sep, &pitch, name) == 5)
    {
        for (i = 1; i < NUMSFX && strcasecmp(S_sfx[i].name, name); ++i) {}
        if (i == NUMSFX) { fprintf(out, "play none\n"); return; }
        S_sfx[i].lumpnum = I_GetSfxLumpNum(&S_sfx[i]);
        fprintf(out, "play %d\n", I_StartSound(&S_sfx[i], ch, vol, sep, pitch));
    }
    else if (sscanf(l, "params %d %d %d", &ch, &vol, &sep) == 3) I_UpdateSoundParams(ch, vol, sep);
    else if (sscanf(l, "stop %d", &ch) == 1) I_StopSound(ch);
    else if (sscanf(l, "song %8s %d", name, &n) == 2)
    {
        int lump = W_CheckNumForName(name);
        if (song) { I_StopSong(); I_UnRegisterSong(song); song = NULL; }
        if (lump >= 0 && (song = I_RegisterSong(W_CacheLumpNum(lump, PU_STATIC), W_LumpLength(lump)))) I_PlaySong(song, n);
        fprintf(out, "song %s %d\n", name, song != NULL);
    }
    else if (sscanf(l, "musvol %d", &vol) == 1) I_SetMusicVolume(vol);
    else if (!strcmp(l, "pause")) I_PauseSong();
    else if (!strcmp(l, "resume")) I_ResumeSong();
    else if (sscanf(l, "mix %d", &n) == 1)
    {
        for (; n > 0; --n)
        {
            I_UpdateSound(); mix_audio(pcm, SAMPLES_PER_TIC);
            fprintf(out, "A %016llx\n", H(pcm, SAMPLES_PER_TIC * 4));
        }
        for (i = 0; i < 16; ++i) fputc('0' + I_SoundIsPlaying(i), out);
        fprintf(out, "\n");
    }
}

static void probe_wad(const char *l)
{
    char name[32]; int n; uint64_t h = FNV_INIT;
    if (sscanf(l, "lump %8s", name) == 1)
    {
        n = W_CheckNumForName(name);
        if (n < 0) { fprintf(out, "lump %s none\n", name); return; }
        fprintf(out, "lump %s %d %d %016llx\n", name, n, W_LumpLength(n), H(W_CacheLumpNum(n, PU_CACHE), W_LumpLength(n)));
    }
    else if (sscanf(l, "index %d", &n) == 1)
    {
        n %= numlumps;
        fprintf(out, "index %d %.8s %d %016llx\n", n, lumpinfo[n]->name, W_LumpLength(n), H(W_CacheLumpNum(n, PU_CACHE), W_LumpLength(n)));
    }
    else if (!strcmp(l, "directory"))
    {
        for (n = 0; n < numlumps; ++n) { h = fnv(h, lumpinfo[n]->name, 8); h = fnv(h, &lumpinfo[n]->size, 4); }
        fprintf(out, "directory %u %016llx\n", numlumps, (unsigned long long) h);
    }
}

// The tables of info.c, d_items.c and sounds.c, after the game data's DEHACKED
// patch (the Freedoom files have one) has been applied.
static void probe_tables(const char *l)
{
    int n;
    if (sscanf(l, "state %d", &n) == 1)
    {
        n %= NUMSTATES;
        fprintf(out, "state %d %d %d %d %d %d %d %d\n", n, states[n].sprite, states[n].frame, states[n].tics, states[n].nextstate, states[n].action.acv != NULL, states[n].misc1, states[n].misc2);
    }
    else if (sscanf(l, "mobj %d", &n) == 1)
    {
        const mobjinfo_t *m = &mobjinfo[n %= NUMMOBJTYPES];
        fprintf(out, "mobj %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d\n", n, m->doomednum, m->spawnstate, m->spawnhealth, m->seestate, m->seesound, m->reactiontime, m->attacksound,
            m->painstate, m->painchance, m->painsound, m->meleestate, m->missilestate, m->deathstate, m->xdeathstate, m->deathsound, m->speed, m->radius, m->height, m->mass, m->damage, m->activesound, m->flags, m->raisestate);
    }
    else if (sscanf(l, "weapon %d", &n) == 1)
    {
        const weaponinfo_t *w = &weaponinfo[n %= NUMWEAPONS];
        fprintf(out, "weapon %d %d %d %d %d %d %d\n", n, w->ammo, w->upstate, w->downstate, w->readystate, w->atkstate, w->flashstate);
    }
    else if (sscanf(l, "sfx %d", &n) == 1)
    {
        n = n % (NUMSFX - 1) + 1;
        fprintf(out, "sfx %d %s %d %d %d\n", n, S_sfx[n].name, S_sfx[n].priority, S_sfx[n].pitch, S_sfx[n].volume);
    }
    else if (sscanf(l, "ammo %d", &n) == 1) { n %= NUMAMMO; fprintf(out, "ammo %d %d %d\n", n, maxammo[n], clipammo[n]); }
}

// One picture from one place, without running the game: `view X Y ANGLE THINGS`
// after a `map` line. X and Y are per mille of the map's bounding box, ANGLE is
// in 1/8192 turns. THINGS 0 draws walls, floors and ceilings only.
static void probe_view(const char *l)
{
    int a, b, c, d, i, x0, x1, y0, y1; player_t *p = &players[0];
    if (sscanf(l, "map %d %d %d", &a, &b, &c) == 3)
    {
        G_InitNew(c, a, b); fprintf(out, "map %d %d %d\n", a, b, c);
        if (setsizeneeded) R_ExecuteSetViewSize();
        return;
    }
    if (sscanf(l, "view %d %d %d %d", &a, &b, &c, &d) != 4) return;
    x0 = x1 = vertexes[0].x >> FRACBITS; y0 = y1 = vertexes[0].y >> FRACBITS;
    for (i = 1; i < numvertexes; ++i)
    {
        int x = vertexes[i].x >> FRACBITS, y = vertexes[i].y >> FRACBITS;
        if (x < x0) x0 = x; if (x > x1) x1 = x; if (y < y0) y0 = y; if (y > y1) y1 = y;
    }
    P_UnsetThingPosition(p->mo);
    p->mo->x = (x0 + (x1 - x0) * a / 1000) * FRACUNIT; p->mo->y = (y0 + (y1 - y0) * b / 1000) * FRACUNIT;
    P_SetThingPosition(p->mo);
    p->mo->z = p->mo->subsector->sector->floorheight; p->mo->angle = (angle_t) c << 19;
    p->viewz = p->mo->z + 41 * FRACUNIT; p->psprites[0].state = p->psprites[1].state = NULL;
    if (!d) for (i = 0; i < numsectors; ++i) sectors[i].thinglist = NULL;
    memset(framebuffer, 0, sizeof framebuffer);
    R_RenderPlayerView(p);
    fprintf(out, "view %016llx\n", H(framebuffer, sizeof framebuffer));
    if (verbose)
    {
        static int n; char q[600]; FILE *f;
        snprintf(q, sizeof q, "%s.view%03d.ppm", getenv("REFDOOM_DUMP") ? getenv("REFDOOM_DUMP") : "frame", ++n);
        if ((f = fopen(q, "wb"))) { fprintf(f, "P6 320 200 255\n"); for (i = 0; i < 64000; ++i) fwrite(palette + 3 * framebuffer[i], 1, 3, f); fclose(f); }
    }
}

static void run_probe(void)
{
    int i;
    for (i = 0; i < ntext; ++i)
        switch (mode)
        {
            case M_WAD: probe_wad(text[i]); break;
            case M_GFX: probe_gfx(text[i]); break;
            case M_MAP: probe_map(text[i]); break;
            case M_SND: probe_snd(text[i]); break;
            case M_TABLES: probe_tables(text[i]); break;
            case M_VIEW: probe_view(text[i]); break;
            default: break;
        }
}

static char *args[64]; static int nargs;
static void arg(const char *s) { if (nargs < 63) args[nargs++] = M_StringDuplicate(s); }

// Probes that need no game data.
static void run_plain(void)
{
    static opl3_chip chip; static int16_t pcm[4096 * 2];
    int i, a, b, c, d; unsigned r, v;
    if (mode == M_MUS) { arg("refdoom"); myargc = nargs; myargv = args; Z_Init(); }
    if (mode == M_OPL) OPL3_Reset(&chip, SAMPLE_RATE);
    for (i = 0; i < ntext; ++i)
    {
        const char *l = text[i];
        if (mode == M_MATH)
        {
            if (sscanf(l, "mul %d %d", &a, &b) == 2) fprintf(out, "%d\n", FixedMul(a, b));
            else if (sscanf(l, "div %d %d", &a, &b) == 2) fprintf(out, "%d\n", FixedDiv(a, b));
            else if (sscanf(l, "sin %d", &a) == 1) fprintf(out, "%d\n", finesine[a % (5 * FINEANGLES / 4)]);
            else if (sscanf(l, "tan %d", &a) == 1) fprintf(out, "%d\n", finetangent[a % (FINEANGLES / 2)]);
            else if (sscanf(l, "atan %d", &a) == 1) fprintf(out, "%u\n", tantoangle[a % (SLOPERANGE + 1)]);
            else if (sscanf(l, "angle %d %d %d %d", &a, &b, &c, &d) == 4) fprintf(out, "%u\n", R_PointToAngle2(a, b, c, d));
            else if (sscanf(l, "dist %d %d", &a, &b) == 2) fprintf(out, "%d\n", P_AproxDistance(a, b));
            else if (sscanf(l, "random %d", &a) == 1) { M_ClearRandom(); while (a-- > 0) fprintf(out, "%d ", P_Random()); fprintf(out, "%d\n", M_Random()); }
        }
        else if (mode == M_OPL)
        {
            if (sscanf(l, "w %x %x", &r, &v) == 2) OPL3_WriteRegBuffered(&chip, r, v);
            else if (sscanf(l, "gen %d", &a) == 1)
            {
                OPL3_GenerateStream(&chip, pcm, a);
                fprintf(out, "A %016llx\n", H(pcm, a * 4));
            }
        }
        else if (mode == M_MUS && !strncmp(l, "mus ", 4))
        {
            byte *b; MEMFILE *in, *o; void *res; size_t len; int bad;
            a = hexbytes(l + 4, &b); in = mem_fopen_read(b, a); o = mem_fopen_write();
            bad = mus2mid(in, o); mem_get_buf(o, &res, &len);
            fprintf(out, "%s %zu %016llx\n", bad ? "bad" : "ok", bad ? 0 : len, bad ? 0ULL : H(res, len));
        }
    }
}

// ---- start -------------------------------------------------------------------------


int main(int argc, char **argv)
{
    int i, j; const char *wads = getenv("WADS") ? getenv("WADS") : "wads"; char tmp[300];
    if (argc >= 2 && !strcmp(argv[1], "gen")) return generate(argc - 2, argv + 2);
    if (argc < 4) die("usage: refdoom MODE CASE OUT [-v] | refdoom gen KIND SEED COUNT DIR");
    for (i = 0; mode_names[i] && strcmp(mode_names[i], argv[1]); ++i) {}
    if (!mode_names[i]) die("unknown mode");
    mode = i; verbose = argc > 4;
    read_case(argv[2]);
    if (!(out = fopen(argv[3], "w"))) die("cannot write output");
    snprintf(home_dir, sizeof home_dir, "%s/refdoom.XXXXXX", getenv("TMPDIR") ? getenv("TMPDIR") : "/tmp");
    if (!mkdtemp(home_dir)) die("cannot make a temp dir");
    strcat(home_dir, "/");
    signal(SIGSEGV, on_crash); signal(SIGBUS, on_crash); signal(SIGFPE, on_crash); signal(SIGABRT, on_crash);
    if (!verbose && !freopen("/dev/null", "w", stdout)) {}
    if (mode >= M_MATH) { run_plain(); finish("ok"); }

    arg("refdoom"); arg("-nogui"); arg("-noautoload"); arg("-nomusicpacks"); arg("-mb"); arg("64");
    for (i = 0; i < ntext; ++i)
    {
        char *l = text[i]; int t, a, b, c; char w[32];
        if (sscanf(l, "iwad %16[a-z0-9]", w) == 1) { snprintf(wad_path, sizeof wad_path, "%s/%s.wad", wads, w); if (access(wad_path, R_OK)) die("game data not found: set WADS to the wads/ directory"); arg("-iwad"); arg(wad_path); }
        else if (!strncmp(l, "args ", 5)) { char *s = strtok(l + 5, " "); while (s) { arg(s); s = strtok(NULL, " "); } }
        else if (sscanf(l, "tics %d", &t) == 1) tics = t;
        else if (sscanf(l, "exit %d %d", &t, &a) == 2) { if (nexits < 64) { exits[nexits].tic = t; exits[nexits++].secret = a; } }
        else if (sscanf(l, "act %d %d %d %d", &t, &a, &b, &c) == 4 && nacts < 2000) { acts[nacts].tic = t; acts[nacts].a = a; acts[nacts].b = b; acts[nacts].c = c; acts[nacts++].what = 'a'; }
        else if (sscanf(l, "spawn %d %d %d", &t, &a, &c) == 3 && nacts < 2000) { acts[nacts].tic = t; acts[nacts].a = a; acts[nacts].c = c; acts[nacts++].what = 's'; }
        else if (sscanf(l, "kill %d", &t) == 1 && nacts < 2000) { acts[nacts].tic = t; acts[nacts++].what = 'k'; }
        else if (sscanf(l, "key %d %d %d", &t, &a, &b) == 3)
        {
            input_t *n = &inputs[ninputs++]; n->tic = t;
            n->ev.type = a ? ev_keydown : ev_keyup; n->ev.data1 = b;
            if (a) n->ev.data2 = b, n->ev.data3 = b < 128 ? b : 0;
        }
        else if (sscanf(l, "mouse %d %d %d %d", &t, &a, &b, &c) == 4)
        {
            input_t *n = &inputs[ninputs++]; n->tic = t;
            n->ev.type = ev_mouse; n->ev.data1 = a; n->ev.data2 = b; n->ev.data3 = c;
        }
        else if (!strncmp(l, "demo ", 5))
        {
            byte *b2; FILE *f; j = hexbytes(l + 5, &b2);
            snprintf(tmp, sizeof tmp, "%scase.lmp", home_dir);
            if (!(f = fopen(tmp, "wb"))) die("cannot write demo");
            fwrite(b2, 1, j, f); fclose(f); arg("-playdemo"); arg(tmp);
        }
    }
    myargc = nargs; myargv = args;
    M_SetExeDir();
    on_exit(on_game_exit, NULL);
    D_DoomMain();
    return 0;
}
