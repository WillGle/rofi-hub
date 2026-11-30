# Screen Time vs Linux trackers with a UI

Purpose: compare Screen Time with other UI-capable Linux trackers.

Screen Time stays in the low-memory group while keeping all 10 fast-switch
apps. See charts in `docs/charts/`.

## Results

- Low memory footprint among UI-capable trackers.
- Fast switching across 10 apps.
- UI latency measured under load.

## Method

Benchmarks run in a controlled environment. Setup, metrics, tested builds,
wrappers, and limits are documented in the source repo. Reproduction steps and
limitations are listed there.

## Notes

Charts are generated from `docs/benchmarks/*.json` by
`crates/screen-time/scripts/render-evaluation-charts.py`.
