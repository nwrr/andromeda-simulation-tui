# galaxy-simulation-terminal

Created By: Fable 5 (max)

Simulasi galaksi **Andromeda (M31)** di dalam terminal — dibangun dengan
[ratatui](https://ratatui.rs), **GPU-accelerated** lewat compute shader
[wgpu](https://wgpu.rs) dengan **fallback otomatis ke CPU** (rayon).
Terinspirasi [angeluriot/Galaxy_simulation](https://github.com/angeluriot/Galaxy_simulation);
tampilan mengacu pada foto Andromeda di `assets/`.

- **400.000 bintang** (GPU) / 96.000 (CPU) dalam model *density-wave*: tiap bintang
  mengorbit elips analitik mengikuti kurva rotasi Andromeda, sehingga pola
  spiral/cincin 10-kpc-nya stabil selamanya dan galaksi berotasi otomatis.
- Populasi realistis: bulge kuning hangat, disk tua, cincin pembentukan bintang
  biru-putih, knot gugus muda + region HII pink, jalur debu (ekstingsi memerah),
  halo + gugus bola, satelit **M32** & **M110**, dan taburan bintang latar.
- **Navigasi objek nyata**: ↑/↓ memilih, **Enter** → kamera animasi fokus lalu
  *mengikuti* objek yang mengorbit + panel info berisi data astronomi asli
  (M31\*, NGC 206, Mayall II/G1, M32, M110, kandidat eksoplanet PA-99-N2,
  cincin 10 kpc).
- UI **bilingual** Indonesia/English — tombol `l` atau `--lang en`.
- Render half-block `▀` 24-bit (2 piksel per sel) + tonemap asinh ala astrofoto.

## Menjalankan

```sh
cargo run --release            # otomatis pakai GPU bila ada
cargo run --release -- --cpu   # paksa backend CPU (rayon)
```

Butuh terminal dengan **truecolor** (kitty, alacritty, foot, wezterm, ghostty,
GNOME Terminal, dll; `COLORTERM=truecolor`). Backend aktif tampil di status bar.

### Opsi CLI

| Flag | Arti |
|---|---|
| `--cpu` | paksa backend CPU meski GPU tersedia |
| `--stars N` | jumlah bintang (default 400k GPU / 96k CPU) |
| `--lang id\|en` | bahasa awal UI (default `id`) |
| `--fps N` | target FPS (default 30) |
| `--seed N` | seed generator galaksi (deterministik) |
| `--cell-aspect F` | koreksi aspek piksel utk font non-standar |
| `--paused` | mulai dalam keadaan jeda |
| `--dump-frame PATH` | render 1 frame 256×128 ke PPM lalu keluar (uji paritas GPU/CPU) |

### Kontrol

| Tombol | Aksi |
|---|---|
| `↑/↓` | pilih objek (panel daftar) |
| `Enter` | fokuskan kamera ke objek (animasi → mengikuti) |
| `Esc` | lepas fokus → kembali ke ikhtisar / tutup bantuan |
| `Tab` | ganti panel: daftar ↔ viewport |
| `←↑↓→` | geser pandangan (panel viewport; melepas mode ikut) |
| `z` / `x` | zoom in/out (juga PgUp/PgDn) |
| `Spasi` | jeda / lanjut |
| `+` / `-` | laju simulasi ×2 / ÷2 (0.25–64×, default 15 Myr/detik) |
| `,` / `.` | geser waktu ±5 Myr saat jeda |
| `[` / `]` | exposure turun / naik |
| `r` | reset kamera ke ikhtisar |
| `l` | ganti bahasa ID ↔ EN |
| `?` | bantuan · `q` keluar |

## Arsitektur

```
posisi bintang = f(parameter orbit, waktu)        ← tanpa integrasi state, bisa di-scrub
GPU : wgpu compute headless — kernel accumulate (atomics u32) + tonemap → readback ~80 KB
CPU : rayon — matematika fixed-point identik (paritas piksel ~100%, delta ≤ 4/255)
TUI : ratatui — widget half-block + daftar objek + panel info + overlay bantuan
```

Fallback GPU→CPU terjadi bila: tidak ada adapter, adapter software
(llvmpipe/lavapipe), `request_device` gagal, atau `--cpu`. Rumus orbit/proyeksi/
tonemap di `src/render/shader.wgsl` adalah mirror dari `orbit.rs`, `camera.rs`,
dan `tonemap.rs` — jaga tetap sinkron.

## Pengembangan

```sh
cargo test                          # 18 unit test (orbit, kamera, tonemap, generator, POI)
cargo clippy --all-targets -- -D warnings
# paritas backend:
cargo run --release -- --dump-frame /tmp/gpu.ppm
cargo run --release -- --cpu --stars 400000 --dump-frame /tmp/cpu.ppm
```
