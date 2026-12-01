#!/usr/bin/env bash
# Startup budget check for the standalone apps.
#
# Each app is launched with a fake Rofi that exits immediately, so the
# measurement covers process start, theme resolution, config reads, and row
# construction. The budget is deliberately loose (0.4s) so slow CI runners do
# not flake; regressions should compare the printed medians, not just pass/fail.
set -euo pipefail

ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
WORK="$(mktemp -d "${TMPDIR:-/tmp}/rofi-apps-perf.XXXXXX")"
trap 'rm -rf -- "$WORK"' EXIT INT TERM
PASS=0
FAIL=0
BUDGET_MS=400

pass() { PASS=$((PASS + 1)); printf 'ok   %s\n' "$1"; }
fail() { FAIL=$((FAIL + 1)); printf 'FAIL %s\n' "$1" >&2; }

BIN_DIR="${ROFI_APPS_BIN_DIR:-$ROOT/target/release}"
if [[ -z "${ROFI_APPS_BIN_DIR:-}" && ! -x "$BIN_DIR/rofi-calendar" ]]; then
    (cd "$ROOT" && cargo build --release --locked --workspace) >/dev/null
fi

mkdir -p "$WORK/home" "$WORK/bin" "$WORK/state" "$WORK/config/hypr" \
    "$WORK/data/rofi-apps/providers" "$WORK/run"
cp "$ROOT"/crates/*/providers/*.toml "$WORK/data/rofi-apps/providers/"
printf '[High] Review sample task\n' >"$WORK/home/.atomic_tasks"
cat >"$WORK/bin/rofi" <<'EOF'
#!/bin/sh
: >"$ROFI_STARTED" || exit 2
cat >/dev/null || exit 2
exit 1
EOF
cat >"$WORK/bin/cliphist" <<'EOF'
#!/bin/sh
case "$1" in
    list) printf '1\tentry\n' ;;
esac
exit 0
EOF
cat >"$WORK/bin/wl-copy" <<'EOF'
#!/bin/sh
exit 0
EOF
cat >"$WORK/bin/nmcli" <<'EOF'
#!/bin/sh
case "$*" in
    'radio wifi') echo enabled ;;
    *DEVICE,TYPE,STATE*) printf 'wlan0:wifi:connected\n' ;;
    *IN-USE,SSID,SIGNAL,SECURITY,FREQ*) printf '*:Home:80:WPA2:5180\n' ;;
esac
exit 0
EOF
chmod 755 "$WORK/bin"/*
cat >"$WORK/config/hypr/hyprland.conf" <<'EOF'
$mainMod = SUPER
# --- Windows ---
bind = $mainMod, Q, killactive,
EOF

printf '%-24s %8s\n' "APP" "MEDIAN_MS"
perf_bin="$WORK/perf-bin"
mkdir -p "$perf_bin"
if [[ -x "$BIN_DIR/screen-time" ]]; then
    cp -- "$BIN_DIR/screen-time" "$perf_bin/screen-time"
fi
cp -- "$ROOT/crates/screen-time/share/rofi-screen-time" "$perf_bin/rofi-screen-time"
chmod 755 "$perf_bin"/*

run_popup() {
    local status=0
    rm -f -- "$WORK/rofi-started"
    env -i HOME="$WORK/home" XDG_STATE_HOME="$WORK/state" XDG_CONFIG_HOME="$WORK/config" \
        XDG_DATA_HOME="$WORK/data" XDG_DATA_DIRS="$WORK/data" XDG_RUNTIME_DIR="$WORK/run" \
        PATH="$WORK/bin:$BIN_DIR:$perf_bin:$ROOT/crates/atomic-note/share:$PATH" TZ=UTC \
        ROFI_BIN="$WORK/bin/rofi" ROFI_STARTED="$WORK/rofi-started" \
        timeout 10 "$1" </dev/null >"$WORK/stdout" 2>"$WORK/stderr" || status=$?
    # Screen Time forwards Rofi's cancel status. The other launchers return 0.
    if [[ ! -f "$WORK/rofi-started" || "$status" != "$2" ]]; then
        fail "${1##*/} did not complete the Rofi startup check (status $status, expected $2)"
        cat "$WORK/stderr" >&2
        return 1
    fi
}

for app in rofi-calendar rofi-clipboard rofi-keybinds rofi-network rofi-screen-time atomic-note rofi-hub-menu; do
    bin="$BIN_DIR/$app"
    expected=0
    case "$app" in
        rofi-screen-time) bin="$perf_bin/rofi-screen-time"; expected=1 ;;
        atomic-note) bin="$ROOT/crates/atomic-note/share/atomic-note" ;;
    esac
    [[ -x "$bin" ]] || { fail "missing $bin"; continue; }
    times=()
    for _ in 1 2 3 4 5; do
        start=$(date +%s%N)
        run_popup "$bin" "$expected" || break
        end=$(date +%s%N)
        times+=( $(( (end - start) / 1000000 )) )
    done
    (( ${#times[@]} == 5 )) || continue
    median="$(printf '%s\n' "${times[@]}" | sort -n | sed -n '3p')"
    printf '%-24s %8s\n' "$app" "$median"
    if (( median <= BUDGET_MS )); then
        pass "$app startup under ${BUDGET_MS}ms (median ${median}ms)"
    else
        fail "$app startup budget exceeded (median ${median}ms > ${BUDGET_MS}ms)"
    fi
done

# The theme cache must not rewrite on a second identical launch.
theme="$WORK/run/rofi/theme-calendar.rasi"
if [[ -s "$theme" ]]; then
    cache_stat="$(stat -c '%i %y %z' "$theme")"
    if run_popup "$BIN_DIR/rofi-calendar" 0; then
        if [[ -s "$theme" && "$cache_stat" = "$(stat -c '%i %y %z' "$theme")" ]]; then
            pass "theme cache hit does not rewrite the generated file"
        else
            fail "theme cache hit rewrote or removed the generated file"
        fi
    fi
else
    fail "Calendar did not generate a theme cache"
fi

printf '\n%d passed, %d failed\n' "$PASS" "$FAIL"
((FAIL == 0))
