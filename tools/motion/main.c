// prybar-motion: one clip from a text prompt, with the SprongMotion runtime.
//
//     prybar-motion <model.gguf> <prompt.txt> <out.bvh> <seconds> <seed> [<path.txt>]
//
// The prompt and the path come from files: an argument would lose letters on
// Windows and be seen in the list of processes. path.txt holds "x z" in metres
// per line. Prints one line of JSON; a failure goes to stderr, exit code 1.
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "sprongmotion.h"
#ifdef _WIN32
#  include <windows.h>
#  include <shellapi.h>
#endif

enum { MAX_PROMPT = 4096, MAX_POINTS = 64 };

static int fail(const char *why) {
    fprintf(stderr, "prybar-motion: %s\n", why);
    return 1;
}

// The model may lie in a folder with any letters; the runtime wants UTF-8.
static const char *model_path(char **argv) {
#ifdef _WIN32
    static char utf8[4 * 32768];
    int count = 0;
    wchar_t **wide = CommandLineToArgvW(GetCommandLineW(), &count);
    const int n = wide && count > 1
        ? WideCharToMultiByte(CP_UTF8, 0, wide[1], -1, utf8, (int)sizeof utf8, NULL, NULL) : 0;
    LocalFree(wide);
    return n > 0 ? utf8 : argv[1];
#else
    return argv[1];
#endif
}

static bool read_prompt(const char *file, char *out) {
    FILE *f = fopen(file, "rb");
    if (!f) return false;
    const size_t n = fread(out, 1, MAX_PROMPT, f);
    fclose(f);
    out[n < MAX_PROMPT ? n : 0] = '\0';
    return n > 0 && n < MAX_PROMPT;
}

static int read_path(const char *file, sm_path_point *points) {
    FILE *f = fopen(file, "rb");
    int n = 0;
    while (f && n < MAX_POINTS && fscanf(f, "%f %f", &points[n].x, &points[n].z) == 2) {
        points[n].time = NAN;
        points[n].heading = NAN;
        n++;
    }
    if (f) fclose(f);
    return n;
}

static void print_string(const char *s, size_t n) {
    putchar('"');
    for (size_t i = 0; i < n; i++) {
        const unsigned char c = (unsigned char)s[i];
        if (c == '"' || c == '\\') printf("\\%c", c);
        else if (c < 0x20) printf("\\u%04x", c);
        else putchar(c);
    }
    putchar('"');
}

static void print_words(const char *lines) {
    putchar('[');
    for (bool first = true; *lines; first = false) {
        const size_t n = strcspn(lines, "\n");
        if (!first) putchar(',');
        print_string(lines, n);
        lines += n + (lines[n] == '\n');
    }
    putchar(']');
}

static void report(sm_model model, sm_motion motion, const char *prompt) {
    sm_text text = sm_encode_text(model, prompt);
    printf("{\"model\":");
    print_string(model.id, strlen(model.id));
    printf(",\"runtime\":");
    print_string(sm_get_version(), strlen(sm_get_version()));
    printf(",\"frames\":%d,\"fps\":%d,\"unknown_words\":", motion.frame_count, motion.fps);
    print_words(sm_is_text_valid(text) ? text.unknown_words : "");
    printf("}\n");
    sm_unload_text(text);
}

int main(int argc, char **argv) {
    static char prompt[MAX_PROMPT + 1];
    static sm_path_point points[MAX_POINTS];
    if (argc != 6 && argc != 7) return fail("usage: model.gguf prompt.txt out.bvh seconds seed [path.txt]");
    if (!read_prompt(argv[2], prompt)) return fail("no prompt, or one that is too long");
    sm_model model = sm_load_model(model_path(argv));
    if (!sm_is_model_valid(model)) return fail(sm_get_error());
    sm_options options = sm_default_options(model);
    options.seconds = strtof(argv[4], NULL);
    options.seed = (int)strtol(argv[5], NULL, 10);
    if (argc == 7) {
        options.path_count = read_path(argv[6], points);
        options.path = points;
        if (options.path_count < 2) return fail("a path needs two points or more");
    }
    sm_motion motion = sm_generate_motion_ex(model, prompt, options);
    const bool ok = sm_export_motion_bvh(motion, argv[3]);
    if (ok) report(model, motion, prompt);
    else fail(sm_get_error());
    sm_unload_motion(motion);
    sm_unload_model(model);
    return ok ? 0 : 1;
}
