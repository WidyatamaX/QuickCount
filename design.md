# design.md — Crypto-Larp Root UI (Bybit-Style Terminal)

Source: screenshot [1000231987.png](C:\Users\NXA1S\.t3\userdata\attachments\21476d18-1968-421a-98c8-9330dabb1f63-b249edac-6c84-4e79-9b32-8fb0221c99da.png) (590×1258 px, 96 dpi, mobile dark).  
Method: visual extraction + sampled colors (Pillow) + PRD §4.1/4.2 mapping. Not a full `antislop-pixel` gate run (no render/gate pass) — treat as **S2 spec v1**; refine with pixel gate in S6.

## 1. Frame & Layout (measured/inferred)

| Area | Spec (v1) |
|---|---|
| Frame | 590×1258 reference (mobile). Design mobile-first 360–430px wide; scale up desktop. |
| Grid | 1 column. Horizontal padding 12–16px. Section gap 8–12px. |
| Top bar | h ~48px. Left: hamburger. Center: nav tabs (Convert/Spot/**Futures**/Options/TradFi). Right: icons. Active nav = gold text/underline. |
| Ticker row | h ~56px. Pair `BTCUSDT` + perp badge + change pill `+1,47%` (green). Right: chart/info toggle + icons. |
| Sub tabs | `Chart | Ringkasan | Data | Biaya Perdagangan` + star/bell/share. Active = underline gold, weight 600. |
| Price block | Last price large mono, colored by direction (red when down) ~36–40px. Right column: Mark/Index/High24h/Low24h/Turnover(USDT) small mono 10–11px. |
| Timeframe bar | h ~32px. `Time  15m  1h  4h  1D  1M  ▾` + fx/gear/fullscreen icons. Active tf = gold text. |
| MA legend | inline small mono: `MA(7) 111.186,8` yellow, `MA(25) 105.688,8` pink/magenta, `MA(99) 99.295,7` purple. |
| Chart | candlestick + volume pane. Right price axis. Bottom time axis. Crosshair dashed. PnL/SL markers = small pills on left. Min height 320px mobile. |
| Indicator row | `MA EMA BOLL SAR AVL MACD VOL` chips, scrollable. |
| Order panel | Sticky above bottom nav. Qty selector + Long (green) / Short (red) buttons, radius 6–8px, h 44px. |
| Bottom nav | 5 items: Beranda, Markets, **Trade** (center, emphasized), Earn, Aset. h ~64px + safe-area. Active = gold/white. |

## 2. Color Tokens (sampled + PRD-mapped)

Sampled from screenshot (approx): bg `#010101/#0B0E11`, panel `#131313/#161A1E`, green `#28A067` (btn) / `#12BB69` (tag) / up candle, red `#C9414F/#F4344A`, text light gray/white. PRD §4.1 is the source of truth; sampled values confirm direction.

| Token (CSS var) | Value (PRD / confirmed) | Use |
|---|---|---|
| `--bg-primary` | `#0B0E11` | app background |
| `--bg-surface` | `#161A1E` | cards/panels |
| `--bg-elevated` | `#1E2329` | inputs/pills/orderbook cells |
| `--text-primary` | `#EAECEF` | main text |
| `--text-secondary` | `#848E9C` | labels/subtext |
| `--accent-primary` | `#F7A600` | active tab, MA highlight, accent CTA |
| `--accent-text` | `#0B0E11` | text on gold |
| `--color-positive` | `#00C076` | up/long/income |
| `--color-negative` | `#F6465D` | down/short/expense |
| `--border-color` | `#2B3139` | hairline borders |
| `--chart-grid` | `#1E2329` | chart grid |
| `--chart-area-top` | `rgba(247,166,0,0.25)` | area gradient top |
| `--chart-area-bottom` | `rgba(247,166,0,0.00)` | area gradient bottom |

## 3. Typography

| Role | Spec |
|---|---|
| UI sans | `Inter`, system-ui, sans-serif (already loaded) |
| Numbers / prices / mono | `JetBrains Mono`, monospace (`--font-mono`, already loaded) |
| Pair/title | 16–18px, 700, tight tracking |
| Last price | 34–40px, 700, mono, tabular-nums, colored |
| Stat labels | 10–11px, secondary |
| Stat values | 11–12px, mono, primary |
| Tab labels | 12–13px, 600 |
| Buttons | 13–14px, 700 |

Rule: every price/amount/% uses `font-variant-numeric: tabular-nums` + mono in crypto theme.

## 4. Components (root map)

1. **Topbar** — brand/pair left, nav center (desktop) / compact (mobile), icons right.
2. **Ticker strip** — symbol, direction pill, PnL%.
3. **Segment tabs** — Chart/Ringkasan/Data/Biaya (maps to existing Dashboard/History/Settings where possible; no new routes).
4. **Price block** — last price + mark + H/L/turnover (turnover = period volume proxy or net flow; must be honest label).
5. **Timeframe segmented** — `1D 1W 1M` (maps to existing candle timeframe; add 15m/1h/4h only if data supports, else keep PRD 1D/1W/1M).
6. **MA legend** — MA7/MA14/MA28 computed from balance series (deterministic, no new indicator lib).
7. **CandleChart** — canvas, OHLC + volume, crosshair, tooltip, pan/zoom.
8. **Order panel** — Long=`+ Pemasukan`, Short=`- Pengeluaran`, Rebalance=`Kalibrasi` (same actions, Bybit wording in crypto theme).
9. **Bottom nav** — Beranda/Markets/Trade/Earn/Aset. Map: Beranda=dashboard, Markets=dashboard(chart focus), Trade=action sheet, Earn/Asset=settings/history as closest fit OR keep 3-tab but styled like 5-tab bar; **do not add fake features**. (Decision needed in S3.)

## 5. Token Gap (current [styles.css](src/styles.css) vs needed)

| Gap | Current | Needed |
|---|---|---|
| Token names | uses `--bg`, `--surface`, `--surface-alt`, `--ink`, `--muted`, `--border` etc. | add PRD aliases (`--bg-primary`, `--bg-surface`, `--bg-elevated`, `--text-primary`, `--text-secondary`, `--border-color`, `--accent-primary`, `--accent-text`) mapped to existing vars to avoid breaking other themes. |
| Chart gradient | hardcoded in charts/components | expose `--chart-area-top/bottom` vars (PRD §4.1). |
| Radius | crypto `8px/6px` | PRD wants card 4px/button 4px for crypto-larp; screenshot reads ~6-8px. Pick 6px (compromise), keep token-driven. |
| Shadow | `none`-ish | keep `none` for crypto. |
| Price color | `.positive/.negative` exist | add `.price-up/.price-down` semantic alias (same colors). |
| Active tab underline | segmented pills | add underline-tab variant for crypto top tabs. |
| Safe area | partial | add `padding-bottom: env(safe-area-inset-bottom)` on bottom nav/panels (already partly there). |
| Font numeric | partial | enforce `font-variant-numeric: tabular-nums` globally for `.tx-amount,.balance-value,.pnl-chip,.stat-strip b,.chart-tooltip`. |

## 6. Explicitly NOT in scope (screenshot elements to ignore)

Order book depth, leverage slider, margin mode, real ticker feed, funding rate, TP/SL form, real trade execution, K-line indicators beyond simple MA overlays, multi-symbol market list. These are visual references only; app remains offline personal-finance tracker (PRD §1.2).

## 7. S3 Implementation Notes

- Keep data/actions identical: Dexie transactions, calibration, backup/restore.
- Rename labels via `THEME_COPY['crypto-larp']` only.
- Chart interactivity (S4): pointer events, rAF throttled crosshair, canvas redraw on pan/zoom, volume bars from tx magnitude per bucket.
- Respect `prefers-reduced-motion` (already in CSS) for crosshair/transition.
- Run `npm run test:core && npm run build` after each phase.
