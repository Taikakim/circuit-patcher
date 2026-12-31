import("stdfaust.lib");
size = hslider("[0]size", 0.6, 0, 1, 0.001);
damp = hslider("[1]damp", 0.4, 0, 1, 0.001);
mix = hslider("[2]mix", 0.3, 0, 1, 0.001);
// The library's all-pass filters hold 4096 samples, enough for 192 kHz. HQ runs at 384 kHz: twice that.
hq = re[fi = environment { allpass_comb(n) = library("filters.lib").allpass_comb(2*n); };];
// Its treble loss is a fixed coefficient, meant for 44.1 kHz. The same loss per second at any rate:
loss = (0.9*damp)^(44100/ma.SR);
room = *(0.1) : hq.mono_freeverb(0.7 + 0.28*size, 0.5, loss, 0);
process = _ <: _, room : *(1 - mix), *(mix) : +;
