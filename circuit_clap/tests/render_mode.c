// A host that switches between playing live and rendering while the plugin is active, as Bitwig 6 does for a bounce. Fails if the plugin asks for a restart
// (Bitwig hangs on that) or changes its latency, if it asks for a restart while it is being activated, or if a state loaded while active is not heard.
//   gcc -I<clap 1.2>/include -o r render_mode.c -ldl && ./r circuit_clap.clap [a.state b.state]
#include <clap/clap.h>
#include <dlfcn.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static int cb, restarts, bad, activating, told, told_wrong;
static const clap_plugin_t *P;
static void on_main(const clap_host_t *h) { cb = 1; }
static void restart(const clap_host_t *h) { restarts++; }
static void nothing(const clap_host_t *h) {}
static void changed(const clap_host_t *h) { told++; told_wrong += !activating; } // allowed only during activate()
static const clap_host_latency_t latency = {changed};
static const void *ext(const clap_host_t *h, const char *id) { return strcmp(id, CLAP_EXT_LATENCY) ? 0 : &latency; }
static const clap_host_t host = {CLAP_VERSION_INIT, 0, "r", "r", "", "1", ext, restart, nothing, on_main};
static void settle(void) { for (int k = 0; k < 5 && cb; k++) { cb = 0; P->on_main_thread(P); } }
static int64_t rd(const clap_istream_t *s, void *b, uint64_t n) { return fread(b, 1, n, (FILE *)s->ctx); }
static void load(const char *name) {
    FILE *f = fopen(name, "rb"); clap_istream_t s = {f, rd};
    if (!((const clap_plugin_state_t *)P->get_extension(P, CLAP_EXT_STATE))->load(P, &s)) { puts("FAILED: state refused"); bad = 1; }
    fclose(f); settle();
}
static int notes; static clap_event_note_t key;
static uint32_t size(const clap_input_events_t *l) { return notes; }
static const clap_event_header_t *get(const clap_input_events_t *l, uint32_t i) { return &key.header; }
static bool push(const clap_output_events_t *l, const clap_event_header_t *e) { return 1; }
static void play(float *to, int blocks) {
    static float zero[2][512]; float out[2][512], *in[2] = {zero[0], zero[1]}, *o[2] = {out[0], out[1]};
    clap_audio_buffer_t ib = {in, 0, 2}, ob = {o, 0, 2}; clap_input_events_t ie = {0, size, get}; clap_output_events_t oe = {0, push};
    memset(&key, 0, sizeof key); key.header.size = sizeof key; key.header.type = CLAP_EVENT_NOTE_ON; key.note_id = 1; key.key = 45; key.velocity = 0.9; notes = 1;
    P->start_processing(P);
    for (int b = 0; b < blocks; b++, notes = 0) {
        clap_process_t p = {.steady_time = b * 512, .frames_count = 512, .audio_inputs = &ib, .audio_outputs = &ob, .audio_outputs_count = 1, .in_events = &ie, .out_events = &oe};
        P->process(P, &p); memcpy(to + 512 * b, out[0], sizeof out[0]);
    }
    P->stop_processing(P);
}
int main(int c, char **v) {
    void *d = dlopen(v[1], RTLD_NOW); const clap_plugin_entry_t *e = dlsym(d, "clap_entry"); e->init(v[1]);
    const clap_plugin_factory_t *f = e->get_factory(CLAP_PLUGIN_FACTORY_ID);
    double rates[] = {44100, 48000, 88200, 96000, 176400, 192000};
    for (int n = 0; n < f->get_plugin_count(f); n++) for (int r = 0; r < 6; r++) {
        P = f->create_plugin(f, &host, f->get_plugin_descriptor(f, n)->id); P->init(P); settle();
        restarts = told = told_wrong = 0;
        activating = 1; P->activate(P, rates[r], 1, 512); activating = 0; settle();
        int first = restarts;
        const clap_plugin_latency_t *l = P->get_extension(P, CLAP_EXT_LATENCY); const clap_plugin_render_t *m = P->get_extension(P, CLAP_EXT_RENDER);
        int was = l->get(P), off, on; restarts = 0;
        m->set(P, CLAP_RENDER_OFFLINE); settle(); off = l->get(P);
        m->set(P, CLAP_RENDER_REALTIME); settle(); on = l->get(P);
        int wrong = first || told_wrong || (was && !told) || restarts || off != was || on != was; bad |= wrong;
        printf("plugin %d at %.0f: latency %d, %d, %d, restarts asked: %d on activating, %d on rendering%s\n", n, rates[r], was, off, on, first, restarts, wrong ? "  FAILED" : "");
        P->deactivate(P); P->destroy(P);
    }
    if (c > 3) {
        static float a[2][512 * 100]; double apart = 0, all = 0;
        P = f->create_plugin(f, &host, f->get_plugin_descriptor(f, 0)->id); P->init(P); load(v[2]); P->activate(P, 48000, 1, 512); settle();
        play(a[0], 100); load(v[3]); play(a[1], 100);
        for (int i = 0; i < 512 * 100; i++) { apart += (a[0][i] - a[1][i]) * (a[0][i] - a[1][i]); all += a[0][i] * a[0][i]; }
        int wrong = !(apart > 0.1 * all); bad |= wrong;
        printf("a state loaded while active changes the sound: %s\n", wrong ? "no  FAILED" : "yes");
        P->deactivate(P); P->destroy(P);
    }
    puts(bad ? "FAILED" : "ok");
    return bad;
}
