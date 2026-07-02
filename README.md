# galaxy-simulation-terminal

Created By: Fable 5 (max)

<img width="1915" height="1048" alt="bimasakti" src="https://github.com/user-attachments/assets/b6b92fe6-fab8-4173-836e-517aa8ba73d8" />

Simulasi **multi-galaksi** di dalam terminal — **Bimasakti (Milky Way)** dan
**Andromeda (M31)** — dibangun dengan [ratatui](https://ratatui.rs),
**GPU-accelerated** lewat compute shader [wgpu](https://wgpu.rs) dengan
**fallback otomatis ke CPU** (rayon).
Terinspirasi [angeluriot/Galaxy_simulation](https://github.com/angeluriot/Galaxy_simulation);
tampilan Andromeda mengacu pada foto di `assets/`.

- **400.000 bintang** (GPU) / 96.000 (CPU) per galaksi dalam model *density-wave*:
  tiap bintang mengorbit elips analitik mengikuti kurva rotasi galaksinya, sehingga
  pola spiral/batang/cincinnya stabil selamanya dan galaksi berotasi otomatis.
- **Dua galaksi, satu tombol**: mulai di Bimasakti, tekan `g` untuk berpindah
  galaksi (atau `--galaxy andromeda`). Tiap galaksi punya fisika, sudut pandang,
  populasi, dan katalog objeknya sendiri.
- **Bimasakti** (SBbc, hampir face-on): batang pusat kaku yang berotasi + bulge,
  cincin molekul ~4,7 kpc, lengan spiral biru, knot HII pink, jalur debu, halo +
  gugus bola, satelit **LMC** (dengan knot 30 Doradus) & **SMC**, dan **Matahari**
  yang bisa diikuti kamera mengorbit tiap ~230 juta tahun.
- **Andromeda** (miring 77°): bulge kuning hangat, disk tua, cincin pembentukan
  bintang 10 kpc, knot gugus muda + region HII, jalur debu, halo + gugus bola,
  satelit **M32** & **M110**.
- **Navigasi objek nyata**: ↑/↓ memilih, **Enter** → kamera animasi fokus lalu
  *mengikuti* objek yang mengorbit + panel info berisi data astronomi asli.
  Bimasakti: Sgr A*, Matahari, Nebula Orion, Omega Centauri, LMC, SMC, batang
  pusat. Andromeda: M31*, NGC 206, Mayall II/G1, M32, M110, PA-99-N2, cincin
  10 kpc.
- **Sub-objek**: begitu kamera sampai dan *mengikuti*, objek menjadi pusat dan
  sub-objeknya muncul mengorbit — Matahari → 8 planet (Merkurius…Neptunus),
  Sgr A* → bintang-S + gugus pusat, LMC → 30 Doradus & SN 1987A, M31* → nukleus
  ganda P1/P2/P3, PA-99-N2 → planetnya, dst. Radius orbit artistik (skala AU
  mustahil pada unit kpc) dengan laju ala Kepler; laju simulasi default dibuat
  pelan (1,5 Myr/detik) agar perputarannya nyaman diamati.
- UI **bilingual** Indonesia/English — tombol `l` atau `--lang en`.
- Render half-block `▀` 24-bit (2 piksel per sel) + tonemap asinh ala astrofoto.

## Menjalankan

```sh
cargo run --release                        # mulai di Bimasakti, GPU bila ada
cargo run --release -- --galaxy andromeda  # mulai di Andromeda
cargo run --release -- --cpu               # paksa backend CPU (rayon)
```

Butuh terminal dengan **truecolor** (kitty, alacritty, foot, wezterm, ghostty,
GNOME Terminal, dll; `COLORTERM=truecolor`). Backend aktif tampil di status bar.

### Opsi CLI

| Flag | Arti |
|---|---|
| `--galaxy milky-way\|andromeda` | galaksi awal (default `milky-way`) |
| `--cpu` | paksa backend CPU meski GPU tersedia |
| `--stars N` | jumlah bintang per galaksi (default 400k GPU / 96k CPU) |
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
| `g` | pindah ke galaksi berikutnya |
| `Tab` | ganti panel: daftar ↔ viewport |
| `←↑↓→` | geser pandangan (panel viewport; melepas mode ikut) |
| `z` / `x` | zoom in/out (juga PgUp/PgDn) |
| `Spasi` | jeda / lanjut |
| `+` / `-` | laju simulasi ×2 / ÷2 (0.0625–64×, default 1,5 Myr/detik) |
| `,` / `.` | geser waktu ±5 Myr saat jeda |
| `[` / `]` | exposure turun / naik |
| `r` | reset kamera ke ikhtisar |
| `l` | ganti bahasa ID ↔ EN |
| `?` | bantuan · `q` keluar |

## Arsitektur

```
posisi bintang = f(parameter orbit, waktu)        ← tanpa integrasi state, bisa di-scrub
galaksi        = GalaxySpec (fisika + sudut pandang) + resep populasi + katalog POI
GPU : wgpu compute headless — kernel accumulate (atomics u32) + tonemap → readback ~80 KB
CPU : rayon — matematika fixed-point identik (paritas piksel ~100%, delta ≤ 4/255)
TUI : ratatui — widget half-block + daftar objek + panel info + overlay bantuan
```

Semua galaksi digenerate saat startup; tombol `g` hanya meng-upload ulang buffer
bintang (`SimBackend::set_stars`) dan mengganti kamera/POI — tanpa jeda berarti.
Resep per galaksi ada di `src/galaxy/milky_way.rs` & `src/galaxy/andromeda.rs`;
menambah galaksi baru = tambah varian `GalaxyKind`, spec, resep, dan katalognya.

Fallback GPU→CPU terjadi bila: tidak ada adapter, adapter software
(llvmpipe/lavapipe), `request_device` gagal, atau `--cpu`. Rumus orbit/proyeksi/
tonemap di `src/render/shader.wgsl` adalah mirror dari `orbit.rs`, `camera.rs`,
dan `tonemap.rs` — jaga tetap sinkron.

## Pengembangan

```sh
cargo test                          # 21 unit test (orbit, kamera, tonemap, generator, POI, backend)
cargo clippy --all-targets -- -D warnings
# paritas backend (per galaksi):
cargo run --release -- --galaxy milky-way --dump-frame /tmp/mw_gpu.ppm
cargo run --release -- --galaxy milky-way --cpu --stars 400000 --dump-frame /tmp/mw_cpu.ppm
```
