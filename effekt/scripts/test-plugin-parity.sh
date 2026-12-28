#!/usr/bin/env bash
# Cross-format parity scan for installed plugins.
#
# This wrapper lives with Effekt, but the parity harness itself currently
# lives in the Notwig workspace (`notwig-engine`).
#
# Scans the platform plugin locations, groups the same plugin across the
# formats that are installed, compares native editor size/content, randomizes
# matched parameters, renders a generated clip through
# each format, aligns by reported latency, and writes a JSON report plus failure
# artifacts.
#
# Usage:
#   effekt/scripts/test-plugin-parity.sh
#   effekt/scripts/test-plugin-parity.sh --filter=pro
#   effekt/scripts/test-plugin-parity.sh --formats=clap,vst3 --rounds=1
#   effekt/scripts/test-plugin-parity.sh --no-gui --audio-tolerance=0.005
#   effekt/scripts/test-plugin-parity.sh --au3
#   effekt/scripts/test-plugin-parity.sh --cache --jobs=4
#   effekt/scripts/test-plugin-parity.sh --no-cache --rescan
#   effekt/scripts/test-plugin-parity.sh --quick
#   NOTWIG_PLUGIN_PARITY_FEATURES=clap,vst3,lv2 effekt/scripts/test-plugin-parity.sh
#
# Requirements:
#   macOS, Linux (X11), or Windows 11.
#   Linux editor windows use X11; run under Xvfb on headless machines.
#   LV2 additionally needs the system `lilv` library (pkg-config lilv-0).
#   AU/AU v3 are macOS-only; AU v3 is opt-in.
#
# The same workflow is available without this script:
#   cargo test --manifest-path /path/to/notwig/Cargo.toml -p notwig-engine --test plugin_format_parity \
#     --features clap,vst3,vst2 -- --no-audio [harness args]
#
# The report defaults to target/plugin-parity/run-<timestamp>/report.json.
# Set NOTWIG_PLUGIN_PARITY_DIR or pass --report/--artifacts to choose another
# location. Other arguments are forwarded to the harness, for example:
#   --filter=TEXT --formats=clap,vst3 --rounds=N --seconds=N
#   --audio-tolerance=F --audio-max-tolerance=F --gui-mean-tolerance=F
#   --gui-exact-match-fraction=F --gui-shift-search=N --no-gui --no-audio
#   --include-instruments --ignore-latency --keep-all-artifacts --max-groups=N
#   --group-timeout-seconds=N --jobs=N --scan-cache=PATH --refresh-scan-cache
#
# Script shortcuts:
#   --cache[=PATH]   Use the app plugin cache (or PATH); default is auto
#   --no-cache       Do a fresh scan and do not use/save a cache
#   --rescan         Ignore and rewrite the scan cache
#   --jobs=N         Concurrent plugin groups (default: 4)
#   --instruments    Include instruments for GUI-only comparison
#   --quick          1 round, 0.5s audio, 250ms GUI settle
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
NOTWIG_ROOT="$ROOT"
if [[ -f "$ROOT/notwig/Cargo.toml" ]]; then
  NOTWIG_ROOT="$ROOT/notwig"
fi

run_dir="${NOTWIG_PLUGIN_PARITY_DIR:-$ROOT/target/plugin-parity/run-$(date +%Y%m%d-%H%M%S)}"
report="${NOTWIG_PLUGIN_PARITY_REPORT:-$run_dir/report.json}"
artifacts="${NOTWIG_PLUGIN_PARITY_ARTIFACTS:-$run_dir/artifacts}"
mkdir -p "$run_dir"

want_lv2="${NOTWIG_PLUGIN_PARITY_LV2:-auto}"
want_au3="${NOTWIG_PLUGIN_PARITY_AU3:-0}"
cache_mode="${NOTWIG_PLUGIN_PARITY_CACHE:-auto}"
jobs="${NOTWIG_PLUGIN_PARITY_JOBS:-4}"
refresh_cache=0
quick=0
forward=()
has_forward=0
for arg in "$@"; do
  case "$arg" in
    --no-lv2) want_lv2=0 ;;
    --lv2) want_lv2=1 ;;
    --au3) want_au3=1 ;;
    --no-cache) cache_mode=0 ;;
    --cache) cache_mode=auto ;;
    --cache=*) cache_mode="${arg#--cache=}" ;;
    --rescan|--refresh-cache) refresh_cache=1 ;;
    --instruments)
      forward+=(--include-instruments)
      has_forward=1
      ;;
    --quick) quick=1 ;;
    -h|--help)
      sed -n '2,40p' "$0"
      exit 0
      ;;
    *)
      forward+=("$arg")
      has_forward=1
      ;;
  esac
done

host_os="$(uname -s)"
case "$host_os" in
  Darwin) platform=macos ;;
  Linux) platform=linux ;;
  MINGW*|MSYS*|CYGWIN*) platform=windows ;;
  *)
    echo "error: unsupported host $host_os" >&2
    exit 1
    ;;
esac

if [[ -n "${NOTWIG_PLUGIN_PARITY_FEATURES:-}" ]]; then
  feature_list="$NOTWIG_PLUGIN_PARITY_FEATURES"
else
  features=(clap vst3 vst2)
  if [[ "$want_lv2" == "auto" ]]; then
    if command -v pkg-config >/dev/null 2>&1 && pkg-config --exists lilv-0 2>/dev/null; then
      features+=(lv2)
    elif [[ "$platform" == "linux" ]]; then
      echo "note: lilv-0 not found; skipping LV2 (install liblilv-dev or pass --lv2)" >&2
    fi
  elif [[ "$want_lv2" == "1" ]]; then
    features+=(lv2)
  fi
  if [[ "$platform" == "macos" ]]; then
    features+=(au)
    if [[ "$want_au3" == "1" ]]; then
      features+=(au3)
    fi
  fi
  feature_list="$(IFS=,; echo "${features[*]}")"
fi

if [[ "$platform" == "linux" && -z "${DISPLAY:-}" ]]; then
  echo "note: DISPLAY is not set; pass --no-gui or run under Xvfb for editor capture" >&2
fi

export NOTWIG_PLUGIN_PARITY=1
export NOTWIG_PLUGIN_PARITY_REPORT="$report"
export NOTWIG_PLUGIN_PARITY_ARTIFACTS="$artifacts"
export NOTWIG_PLUGIN_PARITY_DIR="$run_dir"

case "$platform" in
  macos) default_cache="$HOME/Library/Caches/notwig/plugin-cache.json" ;;
  linux) default_cache="${XDG_CACHE_HOME:-$HOME/.cache}/notwig/plugin-cache.json" ;;
  windows) default_cache="${LOCALAPPDATA:-$HOME/AppData/Local}/notwig/plugin-cache.json" ;;
esac
parity_cache="$ROOT/target/plugin-parity/plugin-cache.json"
cache_path=""
if [[ "$cache_mode" != "0" ]]; then
  if [[ "$cache_mode" == "auto" ]]; then
    if [[ -f "$default_cache" ]]; then
      cache_path="$default_cache"
    else
      cache_path="$parity_cache"
    fi
  else
    cache_path="$cache_mode"
  fi
fi

harness_args=(--jobs "$jobs")
if [[ -n "$cache_path" ]]; then
  harness_args+=(--scan-cache "$cache_path")
fi
if [[ "$refresh_cache" == "1" ]]; then
  harness_args+=(--refresh-scan-cache)
fi
if [[ "$quick" == "1" ]]; then
  harness_args+=(
    --rounds 1
    --seconds 0.5
    --gui-settle-ms 250
    --group-timeout-seconds 60
  )
fi

echo "==> scanning installed plugins (features: $feature_list)"
if [[ -n "$cache_path" ]]; then
  echo "==> scan cache: $cache_path$([[ "$refresh_cache" == "1" ]] && echo ' (refresh)')"
else
  echo "==> scan cache: disabled"
fi
echo "==> jobs: $jobs"
echo "==> report: $report"
echo "==> artifacts: $artifacts"
if [[ "$has_forward" == "1" ]]; then
  cargo test --manifest-path "$NOTWIG_ROOT/Cargo.toml" -p notwig-engine \
    --test plugin_format_parity \
    --features "$feature_list" \
    -- "${harness_args[@]}" "${forward[@]}"
else
  cargo test --manifest-path "$NOTWIG_ROOT/Cargo.toml" -p notwig-engine \
    --test plugin_format_parity \
    --features "$feature_list" \
    -- "${harness_args[@]}"
fi
