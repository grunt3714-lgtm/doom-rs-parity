// Random test cases. `refdoom gen KIND SEED COUNT OUTDIR` writes COUNT files
// 001.case, 002.case, ... that depend only on KIND and SEED.
#include <stdlib.h>
#include <string.h>
#include "headless.h"

static uint64_t s;
static uint32_t rnd(void)               // splitmix64
{
    uint64_t z = (s += 0x9e3779b97f4a7c15ULL);
    z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9ULL; z = (z ^ (z >> 27)) * 0x94d049bb133111ebULL;
    return (z ^ (z >> 31)) >> 32;
}
static int R(int n) { return rnd() % n; }                 // 0 .. n-1
static int B(int a, int b) { return a + R(b - a + 1); }   // a .. b
static FILE *f;

static int iwad = -1;                   // 0 doom1, 1 freedoom1, 2 freedoom2
static const char *iwads[] = { "doom1", "freedoom1", "freedoom2" };
static int pick_iwad(void) { int w = iwad >= 0 ? iwad : R(3); fprintf(f, "iwad %s\n", iwads[w]); return w; }
static void pick_map(int w, int *e, int *m)
{
    *e = w == 0 ? 1 : w == 1 ? B(1, 4) : 1;
    *m = w == 2 ? B(1, 32) : B(1, 9);
}

// A player that wanders, turns, shoots, opens doors and changes weapons.
static void walk_cmd(int *fw, int *sd, int *an, int *bt)
{
    static int left, F, S, A;
    if (left-- <= 0)
    {
        left = B(4, 45);
        F = R(5) ? (R(4) ? 50 : 25) : -25 - 25 * R(2); S = R(4) ? 0 : (R(2) ? 40 : -40);
        A = R(3) ? 0 : (R(2) ? 1 : -1) * B(1, 6);
    }
    *fw = F; *sd = S; *an = A; *bt = 0;
    if (R(3) == 0) *bt |= 1;
    if (R(8) == 0) *bt |= 2;
    if (R(90) == 0) *bt |= 4 | (R(8) << 3);
}

// level 0: stand still, no monsters. 1: walk, open doors, pick things up.
// 2: also shoot. 3: monsters too (the whole game).
static void gen_play(int level)
{
    int e, m, i, triggers = level == 4, spawns = level == 5, t, w = pick_iwad(), n = B(400, 900), fw, sd, an, bt; pick_map(w, &e, &m);
    if (triggers) for (t = B(5, 20); t < n; t += B(3, 30))
    {
        // the specials by how they are set off (p_switch.c, p_spec.c)
        static const unsigned char use[] = { 7, 9, 14, 15, 18, 20, 21, 23, 29, 41, 71, 49, 50, 55, 101, 102, 103, 111, 112, 113, 122, 127, 131, 133, 135, 137, 140, 42, 43, 45, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 114, 115, 116, 123, 132, 99, 134, 136, 138, 139 };
        static const unsigned char cross[] = { 2, 3, 4, 5, 6, 8, 10, 12, 13, 16, 17, 19, 22, 25, 30, 35, 36, 37, 38, 39, 40, 44, 53, 54, 56, 57, 58, 59, 104, 108, 109, 100, 110, 119, 121, 130, 141, 72, 73, 74, 75, 76, 77, 79, 80, 81, 82, 83, 84, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 105, 106, 107, 120, 126, 128, 129 };
        static const unsigned char shoot[] = { 24, 46, 47 }, sector[] = { 0, 4, 5, 7, 9, 11, 16 };
        int how = R(12); how = how < 5 ? 0 : how < 10 ? 1 : how == 10 ? 2 : 3;
        fprintf(f, "act %d %d %d %d\n", t, R(10000), how == 0 ? use[R(sizeof use)] : how == 1 ? cross[R(sizeof cross)] : how == 2 ? shoot[R(3)] : sector[R(7)], how);
    }
    if (spawns && w == 2 && R(4) == 0) { m = 30; fprintf(f, "spawn %d 26 300\nspawn %d 25 400\nkill %d\n", B(5, 20), B(5, 20), B(300, 500)); }
    if (spawns) for (t = B(5, 20), i = B(4, 12); i > 0; --i, t += B(2, 90))
    {
        // monsters; the last eleven are not in the shareware data
        static const unsigned char mon[] = { 1, 2, 11, 12, 13, 15, 3, 5, 8, 10, 14, 17, 18, 19, 20, 21, 22, 23, 24, 30 };
        fprintf(f, "spawn %d %d %d\n", t, mon[R(w == 0 ? 6 : w == 1 ? 6 : 20)], B(80, 500));
        if (R(4) == 0) fprintf(f, "kill %d\n", t + B(5, 150));
    }
    fprintf(f, "tics %d\ndemo 6d%02x%02x%02x00%02x%02x%02x0001000000", n, R(5), e, m, R(6) == 0, R(6) == 0, level < 3 || R(12) == 0);
    for (i = 0; i < n + 50; ++i)
    {
        walk_cmd(&fw, &sd, &an, &bt);
        if (level < 2) bt &= 2;
        if (level < 1) fw = sd = an = bt = 0;
        fprintf(f, "%02x%02x%02x%02x", fw & 255, sd & 255, an & 255, bt); }
    fprintf(f, "80\n");
}

static void key(int t, int k, int hold) { fprintf(f, "key %d 1 %d\nkey %d 0 %d\n", t, k, t + hold, k); }
static int type(int t, const char *w) { for (; *w; ++w, ++t) key(t, *w, 1); return t + 2; }
static void warp(int w, int skill)
{
    int e, m; pick_map(w, &e, &m);
    if (w == 2) fprintf(f, "args -skill %d -warp %d\n", skill, m); else fprintf(f, "args -skill %d -warp %d %d\n", skill, e, m);
}

// The keyboard: cheats, automap, weapons, status bar, messages, screen size.
static void gen_keys(void)
{
    static const char *cheats[] = { "iddqd", "idkfa", "idfa", "idbeholdv", "idbeholds", "idbeholdi", "idbeholdr", "idbeholda", "idbeholdl", "idchoppers", "idmypos", "iddt", "idclip", "idspispopd", "idmus" };
    static const int keys[] = { 0xad, 0xaf, 0xac, 0xae, 0xad, 0xad, 157, ' ', ',', '.', 9, 9, '1', '2', '3', '4', '5', '6', '7', '=', '-', 'f', 'g', 'm', 'c', '0', 0x80 + 0x57 };
    int w = pick_iwad(), n = B(500, 900), t = 5;
    warp(w, B(1, 5)); fprintf(f, "tics %d\n", n);
    if (R(2)) t = type(t, "iddqd");
    if (R(3)) t = type(t, "idkfa");
    while (t < n)
    {
        if (R(9) == 0)
        {
            const char *c = cheats[R(sizeof cheats / sizeof *cheats)];
            if (!strcmp(c, "idmus")) c = w == 0 ? "idmypos" : w == 1 ? (R(2) ? "idmus11" : "idmus13") : (R(2) ? "idmus01" : "idmus15");
            t = type(t, c);
        }
        else if (R(9) == 0) { key(t, R(3) ? '1' + R(7) : '7', 2); t += 40; key(t, 157, 45); t += 60; }      // pick a weapon and use it
        else if (R(14) == 0) { key(t, 0xff, 1); t += B(5, 40); key(t, 0xff, 1); t += 3; }      // pause
        else if (R(14) == 0) { key(t, 0x80 + 0x40, 1); t += 4; key(t, 13, 1); t += 6; key(t, 0x80 + 0x40, 1); t += 4; key(t, 'y', 1); t += B(5, 60); key(t, 0x80 + 0x43, 1); t += 4; key(t, 'y', 1); t += 8; }   // quick save, quick load
        else if (R(8) == 0) { fprintf(f, "mouse %d %d %d %d\n", t, R(2), B(-60, 60), B(-30, 60)); t += 2; }
        else { int h = B(1, 40); key(t, keys[R(sizeof keys / sizeof *keys)], h); t += R(3) ? h + 1 : 1; }
    }
}

// The menus: every page, options, sliders, saving and loading.
static void gen_menu(void)
{
    int w = pick_iwad(), n = B(400, 800), t = 10, i;
    if (R(3)) warp(w, B(1, 5));
    fprintf(f, "tics %d\n", n);
    while (t < n)
    {
        int r = R(9);
        if (r == 0) { key(t, 0x80 + 0x3c, 1); t += 3; for (i = R(5); i > 0; --i, t += 2) key(t, 0xaf, 1); key(t, 13, 1); t += 3; t = type(t, "save"); key(t, 13, 1); t += 8; }   // F2 save
        else if (r == 1) { key(t, 0x80 + 0x3d, 1); t += 3; for (i = R(5); i > 0; --i, t += 2) key(t, 0xaf, 1); key(t, 13, 1); t += 8; }   // F3 load
        else if (r == 2) { static const int fk[] = { 0x3b, 0x3e, 0x3f, 0x40, 0x41, 0x42, 0x43, 0x57 }; key(t, 0x80 + fk[R(8)], 1); t += 4; if (R(2)) { key(t, R(2) ? 'y' : 'n', 1); t += 3; } }
        else
        {
            key(t, 27, 1); t += 3;
            for (i = B(2, 9); i > 0; --i, t += 3) { static const int nav[] = { 0xaf, 0xaf, 0xad, 13, 13, 0xac, 0xae, 0x7f }; key(t, nav[R(8)], 1); }
            if (R(2)) { key(t, 27, 1); t += 3; }
        }
        t += R(30);
    }
}

// Level exits: intermission screens, story texts, finales, the next level.
static void gen_flow(void)
{
    int w = pick_iwad(), n = B(900, 1600), t = B(20, 60), i, e, m; pick_map(w, &e, &m);
    if (R(2)) { if (w == 2) { static const int l[] = { 6, 11, 15, 20, 30, 31 }; m = l[R(6)]; } else m = 8; }
    if (w == 2) fprintf(f, "args -skill %d -warp %d\n", B(1, 5), m); else fprintf(f, "args -skill %d -warp %d %d\n", B(1, 5), e, m);
    fprintf(f, "tics %d\nexit %d %d\n", n, t, R(5) == 0);
    if (R(2)) for (i = 0, t += B(60, 300); i < 8; ++i, t += B(20, 150)) key(t, R(2) ? ' ' : 157, 2);
}

// The end of an episode or of the game: story text, pictures, the cast.
static void gen_finale(void)
{
    int w = pick_iwad(), n = w == 2 ? B(1200, 2200) : B(2200, 3400), t = B(5, 15), i;
    if (w == 2) fprintf(f, "args -skill 1 -nomonsters -warp 30\n"); else fprintf(f, "args -skill 1 -nomonsters -warp %d 8\n", w == 0 ? 1 : R(2) ? 3 : B(1, 4));
    fprintf(f, "tics %d\nexit %d 0\n", n, t);
    for (i = 0, t += 60; i < 60 && t < n; ++i, t += B(10, 60)) key(t, R(3) ? 157 : ' ', 2);
}

// The title loop with the demos that ship in the game data.
static void gen_attract(void)
{
    int w = pick_iwad();
    if (R(3) == 0) fprintf(f, "tics %d\n", B(300, 1500));
    else fprintf(f, "args -playdemo demo%d\ntics %d\n", B(1, 3), B(700, 2500));
    (void) w;
}

static void gen_wad(void)
{
    static const char *n[] = { "PLAYPAL", "COLORMAP", "E1M1", "MAP01", "THINGS", "TITLEPIC", "D_E1M1", "D_RUNNIN", "DSPISTOL", "GENMIDI", "TEXTURE1", "PNAMES", "STBAR", "DEHACKED", "NOTHERE", "stbar", "F_START", "DEMO1" };
    int i; pick_iwad(); fprintf(f, "directory\n");
    for (i = 0; i < 18; ++i) fprintf(f, "lump %s\n", n[i]);
    for (i = 0; i < 150; ++i) fprintf(f, "index %d\n", R(100000));
}

static void gen_gfx(void)
{
    static const char *p[] = { "STBAR", "M_DOOM", "M_SKULL1", "WIF", "STFST00", "STTNUM0", "TITLEPIC", "BRDR_TL", "M_PAUSE", "STCFN065", "TROOA1", "PLAYA1", "M_THERMM" };
    int i; pick_iwad();
    for (i = 0; i < 60; ++i) fprintf(f, "patch %s %d %d %d\n", p[R(13)], R(3) ? B(0, 250) : 0, R(3) ? B(0, 150) : 0, R(2));
    for (i = 0; i < 80; ++i) fprintf(f, "texture %d\nsprite %d\nframes %d\n", R(100000), R(100000), R(100000));
}

static void gen_map(void)
{
    int i, e, m, w = pick_iwad();
    for (i = 0; i < 4; ++i) { pick_map(w, &e, &m); fprintf(f, "map %d %d %d\n", e, m, R(5)); }
}

static void gen_snd(int sfx, int music)
{
    static const char *sn[] = { "plasma", "bfg", "sawup", "pistol", "shotgn", "sgcock", "sawup", "sawidl", "sawhit", "rlaunc", "rxplod", "firsht", "firxpl", "pstart", "pstop", "doropn", "dorcls", "stnmov", "swtchn", "swtchx", "plpain", "dmpain", "popain", "slop", "itemup", "wpnup", "oof", "telept", "posit1", "bgsit1", "sgtsit", "podth1", "bgdth1", "claw", "getpow", "barexp", "punch", "tink" };
    static const char *m1[] = { "D_E1M1", "D_E1M2", "D_E1M3", "D_E1M4", "D_E1M5", "D_E1M6", "D_E1M7", "D_E1M8", "D_E1M9", "D_INTER", "D_INTRO", "D_VICTOR", "D_INTROA" };
    static const char *m2[] = { "D_RUNNIN", "D_STALKS", "D_COUNTD", "D_BETWEE", "D_DOOM", "D_THE_DA", "D_SHAWN", "D_DDTBLU", "D_IN_CIT", "D_DEAD", "D_ROMERO", "D_MESSAG", "D_AMPIE", "D_ADRIAN", "D_TENSE", "D_OPENIN", "D_EVIL", "D_ULTIMA", "D_READ_M", "D_DM2TTL", "D_DM2INT" };
    int i, w = pick_iwad();
    if (music) fprintf(f, "musvol %d\nsong %s %d\n", B(20, 127), w == 2 ? m2[R(21)] : m1[R(13)], R(2));
    for (i = 0; i < 40; ++i)
    {
        if (sfx && R(3)) fprintf(f, "play %d %d %d %d %s\n", R(8), B(0, 127), B(0, 254), 127, sn[w == 0 ? B(3, 37) : R(38)]);
        if (sfx && R(5) == 0) fprintf(f, "params %d %d %d\n", R(8), B(0, 127), B(0, 254));
        if (sfx && R(12) == 0) fprintf(f, "stop %d\n", R(8));
        if (music && R(15) == 0) fprintf(f, "musvol %d\n", B(0, 127));
        if (music && R(25) == 0) fprintf(f, "pause\nmix %d\nresume\n", B(1, 20));
        if (music && R(30) == 0) fprintf(f, "song %s %d\n", w == 2 ? m2[R(21)] : m1[R(13)], R(2));
        fprintf(f, "mix %d\n", B(1, music ? 35 : 12));
    }
}

static int fx(void) { int r = rnd(); return R(2) ? r : r >> B(1, 28); }
static void gen_math(void)
{
    int i;
    for (i = 0; i < 400; ++i)
        fprintf(f, "mul %d %d\ndiv %d %d\nsin %d\ntan %d\natan %d\nangle %d %d %d %d\ndist %d %d\n", fx(), fx(), fx() >> 1, (fx() >> 1) | 1,
            R(10240), R(4096), R(2049), fx() >> 2, fx() >> 2, fx() >> 2, fx() >> 2, fx() >> 2, fx() >> 2);
    fprintf(f, "random %d\n", B(1, 600));
}

// Valid MUS songs made of random events.
static void gen_mus(void)
{
    int k, i;
    for (k = 0; k < 12; ++k)
    {
        static unsigned char b[60000]; int n = 0, ev = B(5, 1500);
        for (i = 0; i < ev; ++i)
        {
            int c = R(16), last = R(3) == 0, t = R(12);
            t = t < 4 ? 0 : t < 7 ? 1 : t < 9 ? 2 : t < 11 ? 4 : 3;
            b[n++] = c | (t << 4) | (last << 7);
            if (t == 0) b[n++] = R(128);
            else if (t == 1) { if (R(2)) { b[n++] = 128 | R(128); b[n++] = R(128); } else b[n++] = R(128); }
            else if (t == 2) b[n++] = R(256);
            else if (t == 3) b[n++] = B(10, 14);
            else { b[n++] = R(10); b[n++] = R(128); }
            if (last) { if (R(6) == 0) b[n++] = 128 | B(1, 3); b[n++] = R(128); }
        }
        b[n++] = 0x60;
        fprintf(f, "mus 4d55531a%02x%02x1000090000000000", n & 255, n >> 8);
        for (i = 0; i < n; ++i) fprintf(f, "%02x", b[i]);
        fprintf(f, "\n");
    }
}

static void gen_opl(void)
{
    static const int op[] = { 0, 1, 2, 3, 4, 5, 8, 9, 10, 11, 12, 13, 16, 17, 18, 19, 20, 21 };
    int i, k, opl3 = R(3) == 0;
    if (opl3) fprintf(f, "w 105 1\n");
    fprintf(f, "w 1 20\n");
    for (i = 0; i < 60; ++i)
    {
        for (k = B(1, 30); k > 0; --k)
        {
            static const int regs[] = { 0x20, 0x40, 0x60, 0x80, 0xe0 }; int bank = opl3 ? R(2) << 8 : 0;
            if (R(3)) { int r = regs[R(5)]; fprintf(f, "w %x %x\n", (r + op[R(18)]) | bank, r == 0x40 ? R(64) | (R(4) << 6) : R(256)); }
            else { int c = R(9); fprintf(f, "w %x %x\nw %x %x\nw %x %x\n", (0xc0 + c) | bank, 0x30 | R(16), (0xa0 + c) | bank, R(256), (0xb0 + c) | bank, R(64)); }
            if (R(20) == 0) fprintf(f, "w bd %x\n", R(256));
            if (R(40) == 0) fprintf(f, "w 8 %x\n", R(2) << 6);
            if (opl3 && R(40) == 0) fprintf(f, "w 104 %x\n", R(64));
        }
        fprintf(f, "gen %d\n", B(1, 2000));
    }
}

static void gen_tables(void)
{
    int i; pick_iwad();
    for (i = 0; i < 9; ++i) fprintf(f, "weapon %d\nammo %d\n", i, i);
    for (i = 0; i < 250; ++i) fprintf(f, "state %d\nmobj %d\nsfx %d\n", R(100000), R(100000), R(100000));
}

static void gen_view(int things)
{
    int i, j, e, m, w = pick_iwad();
    for (i = 0; i < 3; ++i)
    {
        pick_map(w, &e, &m); fprintf(f, "map %d %d %d\n", e, m, B(0, 4));
        for (j = 0; j < 25; ++j) fprintf(f, "view %d %d %d %d\n", B(20, 980), B(20, 980), R(8192), things);
    }
}

int generate(int argc, char **argv)
{
    int n, i, again = 0; char kind[32], p[1024], *c; const char *k = kind;
    if (argc < 4) { fprintf(stderr, "refdoom gen KIND[:IWAD] SEED COUNT OUTDIR\n"); return 2; }
    snprintf(kind, sizeof kind, "%s", argv[0]);
    if ((c = strchr(kind, ':'))) { *c++ = 0; for (i = 0; i < 3; ++i) if (!strcmp(iwads[i], c)) iwad = i; if (iwad < 0) return 2; }
    s = fnv(fnv(FNV_INIT, argv[0], strlen(argv[0])), argv[1], strlen(argv[1]));
    n = atoi(argv[2]);
    for (i = 1; i <= n; ++i)
    {
        snprintf(p, sizeof p, "%s/%03d.case", argv[3], i);
        if (!(f = fopen(p, "w"))) { perror(p); return 1; }
        fprintf(f, "# %s\n", kind);
        if (!strcmp(k, "all")) { static const char *mixk[] = { "play", "keys", "flow", "attract", "menu", "triggers", "monsters", "finale" }; k = mixk[(i - 1) % 8]; again = 1; }
        if (!strcmp(k, "play")) gen_play(3);
        else if (!strcmp(k, "idle")) gen_play(0);
        else if (!strcmp(k, "walk")) gen_play(1);
        else if (!strcmp(k, "shoot")) gen_play(2);
        else if (!strcmp(k, "triggers")) gen_play(4);
        else if (!strcmp(k, "monsters")) gen_play(5);
        else if (!strcmp(k, "tables")) gen_tables();
        else if (!strcmp(k, "walls")) gen_view(0);
        else if (!strcmp(k, "view")) gen_view(1);
        else if (!strcmp(k, "keys")) gen_keys();
        else if (!strcmp(k, "menu")) gen_menu();
        else if (!strcmp(k, "flow")) gen_flow();
        else if (!strcmp(k, "finale")) gen_finale();
        else if (!strcmp(k, "attract")) gen_attract();
        else if (!strcmp(k, "wad")) gen_wad();
        else if (!strcmp(k, "gfx")) gen_gfx();
        else if (!strcmp(k, "map")) gen_map();
        else if (!strcmp(k, "sfx")) gen_snd(1, 0);
        else if (!strcmp(k, "music")) gen_snd(0, 1);
        else if (!strcmp(k, "mix")) gen_snd(1, 1);
        else if (!strcmp(k, "math")) gen_math();
        else if (!strcmp(k, "mus")) gen_mus();
        else if (!strcmp(k, "opl")) gen_opl();
        else { fprintf(stderr, "unknown kind %s\n", k); return 2; }
        if (again) { k = "all"; again = 0; }
        fclose(f);
    }
    return 0;
}
