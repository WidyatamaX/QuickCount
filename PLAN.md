# PLAN: Skill Sync + Crypto-Larp Root UI (Bybit-Style Terminal)

Status: **PLAN ONLY — belum ada implementasi UI.** Tidak ada `git commit` (lihat AGENTS.md §3).

Referensi visual: `1000231987.png` (screenshot Bybit Futures, BTCUSDT 15m).
Acuan produk: PRD.md §1.1 butir 3, §3.5, §4.1, §4.2 (tema `crypto-larp`).

---

## 0. Prinsip Kerja (invariants — berlaku di semua sesi)

| # | Aturan |
| :- | :--- |
| I1 | **Root UI = tema `crypto-larp`.** Layout/token/grid tema ini jadi acuan. Tema `default` & `cute-pink` mengikuti struktur yang sama, hanya ganti token warna/radius/font/copy. |
| I2 | **Tidak menambah dependency baru** kalau bisa. Chart tetap custom canvas/SVG (sudah ada di [Charts.tsx](src/components/Charts.tsx)). `lightweight-charts` di PRD hanya dipakai kalau canvas custom tidak cukup. |
| I3 | **Tidak melebihi scope PRD** (§1.2): no login, no cloud, no multi-currency, no RSI/MACD/BOLL, no CRUD kategori. Angka tetap integer Rupiah. |
| I4 | **Token visual wajib dari CSS variables** ([styles.css](src/styles.css)), copy wajib dari `THEME_COPY` ([themes.ts](src/constants/themes.ts)). Dilarang hardcode warna/label di JSX. |
| I5 | **Logika finansial tidak diubah** ([finance.ts](src/core/finance.ts), [charts.ts](src/core/charts.ts)). UI hanya konsumen. |
| I6 | **Setiap sesi berakhir hijau**: `npm run test:core` + `npm run build` lulus. |
| I7 | Skill yang dipakai: `antislop` (core) + `antislop-ui` + `antislop-pixel` + `antislop-human` + `antislop-layoutmobile` + `20-micro-interactions` + `animate`. |

---

## 1. FASE 0 — Sinkronisasi & Update Seluruh Skill

Kondisi hasil audit:

- Backup sumber: `…\releases\skills-backup` → **67 folder skill**
- Terpasang global: `C:\Users\NXA1S\.claude\skills` → **36 folder**
- **31 skill belum terpasang**: `mengto-illustration`, `mengto-ui-antislop`, `mengto-web-design`, `mobile-native`, `naskah-cerita`, `open-design`, `playwright`, `ponytail`, `ponytail-review`, `posts-design`, `prd-architect`, `remotion-programmatic-recreator`, `retrieving-developer-knowledge`, `review-animations`, `riset-viral`, `social`, `social-media-content-calendar`, `solid-glass`, `stageshow`, `studio-produksi`, `taste-skill`, `threads-comment-firewall`, `threads-viral-seo-id`, `transitions-dev`, `transitions-polish`, `transitions-ui-generation`, `trybuzzer-campaign-scout`, `ui-ux-pro-max`, `ultra-laprak-anjay`, `web-design-guidelines`, `zero-error-guardrails`

### Upstream GitHub yang terdeklarasi di dalam skill (bukan hasil karangan)

| Skill | Upstream |
| :--- | :--- |
| antislop | `github.com/miqdadbadjuber/anti-slop` |
| caveman / -commit / -review / -compress | `github.com/JuliusBrussee/caveman` |
| liquid-glass | `github.com/bilalgursen/liquid-glass` |
| humanizer | `github.com/blader/humanizer` |
| open-design | `github.com/nexu-io/open-design`, `github.com/sugarforever/open-design-skill` |
| copywriting | `github.com/retieedra-profound/skills-marketing-library` |
| social | `github.com/coreyhaines31/marketingskills` |
| posts-design | `github.com/posts-design/mcp` |

Sisanya **tidak mendeklarasikan upstream** → dianggap skill lokal; tidak dicari-cari paksa.

### Task

- [ ] T0.1 Salin 31 skill yang hilang dari backup ke target skill dir.
- [ ] T0.2 Untuk skill yang punya upstream GitHub: cek rilis/versi terbaru, bandingkan (`SKILL.md` header + `.graphify_version` / `VERSION` bila ada), update kalau lebih baru.
- [ ] T0.3 Laporkan tabel: skill → status (`sudah terbaru` / `diupdate` / `tanpa upstream`) → versi.
- [ ] T0.4 Konfirmasi target dir (satu saja, jangan duplikat 33 MB):
  - **A. Global** `C:\Users\NXA1S\.claude\skills` — terbaca semua proyek, sudah berisi 36 skill. *(rekomendasi)*
  - **B. Project-local** `R:\PROJECT\Softwate\QuickCount\.claude\skills` — terpin per proyek, ikut repo.

**Output Fase 0:** semua 67 skill tersedia, daftar status update.

---

## 2. FASE 1 — Referensi Visual → Design Spec (`design.md`)

Pakai skill **antislop-pixel** (Step 0 preflight → ekstraksi spec terukur).

- [ ] T1.1 `antislop-pixel` pada `1000231987.png` → `design.md`: grid, spacing, radius, tipografi, palet, ukuran tap target.
- [ ] T1.2 Petakan tiap elemen screenshot ke token yang sudah ada di PRD §4.1 (`--bg-primary`, `--bg-surface`, `--accent-primary`, `--color-positive/negative`, `--font-mono`, `--radius-*`).
- [ ] T1.3 Daftar gap: token yang belum ada di [styles.css](src/styles.css) (mis. `--bg-elevated`, `--chart-area-top/bottom`) → tambahkan sebagai variable, bukan hardcode.
- [ ] T1.4 Catat elemen yang **tidak** boleh ditiru (bukan scope): order book realtime, funding rate, leverage slider, API key.

**Output Fase 1:** `design.md` + tabel mapping token + daftar gap token.

---

## 3. FASE 2 — Peta Komponen Root UI `crypto-larp`

Dari screenshot + PRD, susunan root:

```
┌ Topbar        : menu | nav (Convert/Spot/Futures/Options/TradFi) | ikon
├ Ticker row    : IDR/USDT Perp ▾ · badge PnL (± x,xx%) · toggle Chart|Info
├ Tab row       : Chart | Ringkasan | Data | Biaya   ⭐ 🔔 ↗
├ Price block   : Last Price besar (mono) | Mark price | High 24h / Low 24h / Turnover
├ Timeframe bar : 15m 1h 4h 1D 1M  (segmented)   | alat: hapus, setelan, grid
├ MA legend     : MA7 / MA14 / MA28 (warna + nilai)   ← live ikut crosshair
├ Chart         : candlestick + volume pane + crosshair + drag marker
├ Indicator bar : MA EMA BOLL Mark SAR MAVOL
├ Order panel   : Long (hijau) | Quantity | Short (merah)
└ Bottom nav    : Beranda | Markets | Trade | Earn | Aset
```

- [ ] T2.1 Petakan tiap baris ke komponen: `AppShell` (topbar/nav/order panel) + `Charts` (price block, timeframe, MA legend, candle, volume).
- [ ] T2.2 Tentukan state baru yang dibutuhkan (timeframe, MA on/off, mode panel) — masukkan ke `AppSettings` hanya kalau memang perlu persist; kalau tidak, cukup `useState`.
- [ ] T2.3 Update `THEME_COPY['crypto-larp']` untuk label baru (PRD §4.2 sudah menyediakan sebagian).
- [ ] T2.4 Mobile-first: 1 kolom, bottom nav fixed, order panel sticky di bawah chart; desktop: chart dominan + panel kanan.

**Output Fase 2:** peta komponen + daftar state + daftar token/copy baru.

---

## 4. FASE 3 — Bangun Root UI `crypto-larp` (statis, tanpa interaksi dulu)

Pakai **antislop-ui** + **antislop-human** + **antislop-layoutmobile**.

- [ ] T3.1 Tambah token yang kurang di [styles.css](src/styles.css) blok `[data-theme='crypto-larp']`.
- [ ] T3.2 Bangun Topbar + Ticker + Tab row + Bottom nav (5 tab: Beranda/Markets/Trade/Earn/Aset) dengan hairline border & radius 4–8 px.
- [ ] T3.3 Bangun Price block (angka besar tabular-nums, warna PnL dinamis) + statistik High/Low/Turnover.
- [ ] T3.4 Pindahkan tombol `+ / − / Rebalance` jadi gaya order panel (Long hijau / Short merah) — tetap memanggil modal yang sudah ada.
- [ ] T3.5 Riwayat transaksi tampil sebagai "Order History" (kolom: pair, tipe, nominal, waktu, status).
- [ ] T3.6 Cek kontras (`antislop-human`), tap target ≥ 44 px, fokus keyboard terlihat.

**Output Fase 3:** root UI crypto-larp tampil penuh, data asli dari Dexie, belum ada gesture chart.

---

## 5. FASE 4 — Chart Interaktif (inti "Kendo")

Target: terasa seperti terminal, bukan gambar.

- [ ] T4.1 **Crosshair + tooltip** OHLC yang mengikuti jari/mouse, diperbarui ≤ 16 ms (rAF), posisi tooltip auto-flip biar tidak keluar layar.
- [ ] T4.2 **Pan & zoom** horizontal: drag = geser rentang, pinch/wheel = zoom jumlah candle. Pakai pointer events + `setPointerCapture`, bukan `scroll` listener.
- [ ] T4.3 **Volume pane** di bawah candle (bar hijau/merah, ikut rentang zoom).
- [ ] T4.4 **MA legend live**: nilai MA7/MA14/MA28 pada candle yang di-hover (garis MA boleh deterministik dari data yang ada; kalau perlu, hitung dari seri saldo harian — bukan indikator baru).
- [ ] T4.5 **Marker posisi** (badge entry/S-L seperti di screenshot) untuk transaksi `calibration` — murni penanda visual.
- [ ] T4.6 **Micro-interactions**: feedback tekan tombol timeframe, animasi crosshair masuk/keluar (pakai **20-micro-interactions** / **animate**, hormati `prefers-reduced-motion`).
- [ ] T4.7 Performa: pakai `antislop-ui` (composite-only props), `animation-performance` kalau ada frame drop.

**Output Fase 4:** grafik interaktif penuh, dibuktikan lewat rekaman/verifikasi visual.

---

## 6. FASE 5 — Tema Lain Mengikuti Layout Root

- [ ] T5.1 Pastikan `default` & `cute-pink` memakai grid/struktur Fase 3, hanya beda token (radius, font, warna, copy).
- [ ] T5.2 Tema non-crypto tetap pakai **area chart** (PRD §1.2), tapi tetap dapat crosshair + pan/zoom dari Fase 4.
- [ ] T5.3 Cek regresi: tidak ada layout shift saat ganti tema (`fix-layout-shift`), tidak ada jank.
- [ ] T5.4 Perbarui screenshot/dokumentasi tema bila perlu.

**Output Fase 5:** tiga tema satu layout, tiga wajah.

---

## 7. FASE 6 — Verifikasi & Penutup

- [ ] T6.1 `npm run test:core` → harus `core self-check passed`.
- [ ] T6.2 `npm run build` → harus 0 error.
- [ ] T6.3 Ukur ulang hasil vs `design.md` (gate pixel/stuktural ala `antislop-pixel`) dan laporkan selisihnya.
- [ ] T6.4 Audit akhir: kontras, safe-area Android, `prefers-reduced-motion`, keyboard nav.
- [ ] T6.5 Serahkan diff + daftar file yang berubah. **Tidak commit** — menunggu perintah eksplisit.

---

## 8. Pembagian Sesi

Usulan **6 sesi**, satu sesi = satu fase, tiap sesi berakhir dengan build & test hijau.

| Sesi | Isi | Fase | Keluaran |
| :- | :--- | :--- | :--- |
| **S1** | Sinkron & update seluruh skill | 0 | 67 skill siap + tabel status update |
| **S2** | Analisis screenshot → `design.md` | 1 | spec terukur + mapping token |
| **S3** | Bangun root UI crypto-larp (statis) | 2–3 | terminal Bybit-style tampil |
| **S4** | Chart interaktif + volume + MA + marker | 4 | chart "Kendo" penuh |
| **S5** | Port layout ke default & cute-pink | 5 | 3 tema satu layout |
| **S6** | Verifikasi, audit, serah terima | 6 | laporan + diff, siap commit manual |

Sesi 3 dan 4 adalah sesi terbesar. Kalau mau dipecah: S3a (topbar/ticker/nav) + S3b (price block + order panel + history), dan S4a (crosshair/tooltip) + S4b (pan/zoom + volume).

---

## 9. Definisi Selesai

1. Root UI `crypto-larp` menyerupai referensi: gelap `#0B0E11`, hairline `#2B3139`, mono untuk angka, candle hijau `#00C076` / merah `#F6465D`, aksen `#F7A600`.
2. Grafik benar-benar interaktif: crosshair, tooltip, pan, zoom, volume, MA legend.
3. Data tetap dari Dexie; tidak ada dependency baru; logika finansial tidak tersentuh.
4. Tema `default` & `cute-pink` memakai layout yang sama.
5. `test:core` & `build` hijau, tanpa commit otomatis.
